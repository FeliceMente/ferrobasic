//! Diagnostics-only LSP. Full snapshots are checked serially: no worker can
//! publish results after a newer snapshot. No source is read from or written to disk.
use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

const MAX_MESSAGE: usize = 16 * 1024 * 1024;

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn read(input: &mut impl BufRead) -> io::Result<Option<Value>> {
    let mut length = None;
    let mut total = 0;
    loop {
        let mut line = String::new();
        // Bound headers as well as bodies, including a header with no newline.
        let n = std::io::Read::take(&mut *input, 8193).read_line(&mut line)?;
        if n == 0 {
            return if total == 0 {
                Ok(None)
            } else {
                Err(invalid("incomplete header"))
            };
        }
        total += n;
        if total > 8192 {
            return Err(invalid("header too large"));
        }
        if line == "\r\n" {
            break;
        }
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| invalid("invalid header"))?;
        if name.eq_ignore_ascii_case("Content-Length") {
            if length.is_some() {
                return Err(invalid("duplicate Content-Length"));
            }
            length = Some(
                value
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| invalid("invalid Content-Length"))?,
            );
        }
    }
    let length = length
        .filter(|n| *n <= MAX_MESSAGE)
        .ok_or_else(|| invalid("missing or oversized Content-Length"))?;
    let mut body = vec![0; length];
    input.read_exact(&mut body)?;
    serde_json::from_slice(&body)
        .map(Some)
        .map_err(io::Error::other)
}

fn send(output: &mut impl Write, value: Value) -> io::Result<()> {
    let body = serde_json::to_vec(&value)?;
    write!(output, "Content-Length: {}\r\n\r\n", body.len())?;
    output.write_all(&body)?;
    output.flush()
}

fn error(output: &mut impl Write, id: &Value, code: i32, message: &str) -> io::Result<()> {
    send(
        output,
        json!({"jsonrpc":"2.0", "id":id,"error":{"code":code,"message":message}}),
    )
}

struct Document {
    text: String,
    version: i64,
    /// The project it was last checked with: its project file's path.
    project: Option<PathBuf>,
    /// The diagnostics last published for it.
    published: Value,
}

/// The source part of a URI: its authority and its percent-decoded path,
/// without query or fragment, which are not part of the file name.
fn decoded_path(uri: &str) -> Option<(&str, &str, Vec<u8>)> {
    let resource = uri.split(['?', '#']).next().unwrap_or(uri);
    let (scheme, rest) = resource.split_once(':')?;
    let (authority, path) = match rest.strip_prefix("//") {
        Some(authority_path) => match authority_path.split_once('/') {
            Some((authority, path)) => (authority, path),
            None => (authority_path, ""),
        },
        None => ("", rest),
    };
    let mut decoded = Vec::with_capacity(path.len());
    let mut bytes = path.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let hex = |byte: u8| (byte as char).to_digit(16).map(|n| n as u8);
            let (high, low) = bytes.next().and_then(hex).zip(bytes.next().and_then(hex))?;
            decoded.push(high * 16 + low);
        } else {
            decoded.push(byte);
        }
    }
    Some((scheme, authority, decoded))
}

/// Classify the decoded URI path, leaving the original URI as the document key.
/// Query/fragment text and the authority are not part of the source file name.
fn is_project_uri(uri: &str) -> bool {
    decoded_path(uri).is_some_and(|(_, _, path)| {
        path.rsplit(|byte| *byte == b'/')
            .next()
            .is_some_and(|name| {
                name.len() >= 4 && name[name.len() - 4..].eq_ignore_ascii_case(b".b4j")
            })
    })
}

/// The file a `file:` URI names on this machine, if it names one: no other
/// scheme, and no host but `localhost`.
fn file_path(uri: &str) -> Option<PathBuf> {
    let (scheme, authority, path) = decoded_path(uri)?;
    if !scheme.eq_ignore_ascii_case("file")
        || !(authority.is_empty() || authority.eq_ignore_ascii_case("localhost"))
    {
        return None;
    }
    let path = String::from_utf8(path).ok()?;
    // `file:///C:/App/App.b4j` is `C:/App/App.b4j` on Windows.
    #[cfg(windows)]
    let path = match path.as_bytes() {
        [letter, b':', ..] if letter.is_ascii_alphabetic() => path,
        _ => format!("/{path}"),
    };
    #[cfg(not(windows))]
    let path = format!("/{path}");
    Some(PathBuf::from(path))
}

/// The same file whatever path names it (`..`, links), when it exists.
fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// One pass builds line starts and cumulative UTF-8/UTF-16 differences.
/// Lookups never rescan the source, even for many errors on one long line.
struct PositionIndex<'a> {
    text: &'a str,
    starts: Vec<usize>,
    /// (byte offset after a non-ASCII character, cumulative byte/unit excess).
    utf16_excess: Vec<(usize, usize)>,
}

impl<'a> PositionIndex<'a> {
    fn new(text: &'a str) -> Self {
        let mut starts = vec![0];
        let mut utf16_excess = Vec::new();
        let mut excess = 0;
        for (at, ch) in text.char_indices() {
            match ch {
                '\r' => starts.push(
                    at + if text.as_bytes().get(at + 1) == Some(&b'\n') {
                        2
                    } else {
                        1
                    },
                ),
                '\n' if at == 0 || text.as_bytes()[at - 1] != b'\r' => starts.push(at + 1),
                _ => {}
            }
            let difference = ch.len_utf8() - ch.len_utf16();
            if difference != 0 {
                excess += difference;
                utf16_excess.push((at + ch.len_utf8(), excess));
            }
        }
        Self {
            text,
            starts,
            utf16_excess,
        }
    }

    fn excess_at(&self, offset: usize) -> usize {
        let end = self.utf16_excess.partition_point(|&(at, _)| at <= offset);
        end.checked_sub(1).map_or(0, |i| self.utf16_excess[i].1)
    }

    /// CRLF is one line break; a position inside it is clamped to the preceding
    /// line's end. Lone CR and LF work too, and EOF ranges remain empty.
    fn position(&self, offset: usize, utf8: bool) -> Value {
        let mut end = offset.min(self.text.len());
        while !self.text.is_char_boundary(end) {
            end -= 1;
        }
        let line = self.starts.partition_point(|&start| start <= end) - 1;
        let start = self.starts[line];
        let mut line_end = self
            .starts
            .get(line + 1)
            .copied()
            .unwrap_or(self.text.len());
        if line_end > start && self.text.as_bytes()[line_end - 1] == b'\n' {
            line_end -= 1;
        }
        if line_end > start && self.text.as_bytes()[line_end - 1] == b'\r' {
            line_end -= 1;
        }
        end = end.min(line_end);
        let mut character = end - start;
        if !utf8 {
            character -= self.excess_at(end) - self.excess_at(start);
        }
        json!({"line":line,"character":character})
    }
}

const ERROR: u8 = 1;
const INFORMATION: u8 = 3;

/// An open document's path, when it is a file: the key that links it to
/// a project's modules.
fn document_path(uri: &str) -> Option<PathBuf> {
    file_path(uri).map(|path| canonical(&path))
}

/// The project a document is checked with (`docs/language-server.md`,
/// "Project and module behavior"): a project file is its own; a module
/// file belongs to the one project file, open or in its folder, whose
/// `Module<n>` lines name it. With none, or several, it is checked alone;
/// several also give a note saying which.
fn project_of(
    documents: &HashMap<String, Document>,
    uri: &str,
) -> (Option<PathBuf>, Option<String>) {
    let Some(path) = document_path(uri) else {
        return (None, None);
    };
    if is_project_uri(uri) {
        return (Some(path), None);
    }
    // Every candidate project file, with its text: an open one's buffer,
    // or else the file in the module's folder.
    let mut candidates: Vec<(PathBuf, String)> = Vec::new();
    for (other, doc) in documents {
        if is_project_uri(other)
            && let Some(project) = document_path(other)
            && !candidates.iter().any(|(p, _)| *p == project)
        {
            candidates.push((project, doc.text.clone()));
        }
    }
    if let Some(entries) = path.parent().and_then(|dir| std::fs::read_dir(dir).ok()) {
        for entry in entries.flatten() {
            let file = entry.path();
            let is_project = file
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("b4j"));
            if !is_project || !file.is_file() {
                continue;
            }
            let file = canonical(&file);
            if candidates.iter().any(|(p, _)| *p == file) {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(&file) {
                candidates.push((file, text));
            }
        }
    }
    let mut projects: Vec<PathBuf> = candidates
        .into_iter()
        .filter(|(project, text)| {
            let dir = project.parent().unwrap_or(Path::new(""));
            ferro_project::HeaderFile::parse(text).is_some_and(|file| {
                file.numbered("Module").into_iter().any(|(_, value)| {
                    ferro_project::ModuleRef::parse(value)
                        .find(dir)
                        .is_ok_and(|found| canonical(&found) == path)
                })
            })
        })
        .map(|(project, _)| project)
        .collect();
    projects.sort();
    match projects.as_slice() {
        [] => (None, None),
        [project] => (Some(project.clone()), None),
        several => {
            let names: Vec<String> = several
                .iter()
                .map(|p| {
                    p.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect();
            let note = format!(
                "checked alone: several projects name this module ({}), so none is chosen",
                names.join(", ")
            );
            (None, Some(note))
        }
    }
}

/// A buffer's diagnostics, before conversion to LSP positions.
type Found = Vec<(ferro_syntax::TextRange, String, u8)>;

/// Checks a document on its own: a module file as `ferro check file.bas`
/// does, a project file that is not a file on disk with no modules.
fn check_alone(uri: &str, text: &str) -> Found {
    let path = PathBuf::from(uri);
    let sources = if is_project_uri(uri) {
        let mut sources = ferro_cli::Sources::project(&path, text.to_string(), Vec::new());
        // Its modules cannot be found, with no folder to look in.
        for entry in ferro_project::header(text).unwrap_or_default() {
            if is_module_key(entry.key) {
                let name = ferro_project::ModuleRef::parse(entry.value)
                    .name()
                    .to_string();
                sources.errors.push(ferro_cli::Error {
                    file: 0,
                    range: ferro_syntax::TextRange::empty(
                        ferro_syntax::TextSize::try_from(entry.offset).unwrap_or_default(),
                    ),
                    message: format!(
                        "module `{name}`: not read, as the project is not a file on disk"
                    ),
                });
            }
        }
        sources.errors.sort_by_key(|e| e.range.start());
        sources
    } else {
        ferro_cli::Sources::module(&path, text.to_string())
    };
    let checked = ferro_cli::check_program_files(&sources);
    checked
        .errors
        .into_iter()
        .map(|e| (e.range, e.message, ERROR))
        .collect()
}

/// `Module<n>`, as `ferro-project` reads it.
fn is_module_key(key: &str) -> bool {
    key.strip_prefix("Module")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Checks the project `project` with every module it names, open buffers
/// in place of their files, and gives each open document of `members`
/// (by URI) its diagnostics. The project file's text is the buffer `main`,
/// when it is open, else its file: `None` when that cannot be read.
fn check_project(
    documents: &HashMap<String, Document>,
    project: &Path,
    main: Option<&str>,
    members: &[String],
) -> Option<Vec<(String, Found)>> {
    let open: HashMap<PathBuf, &Document> = documents
        .iter()
        .filter(|(uri, _)| !is_project_uri(uri))
        .filter_map(|(uri, doc)| Some((document_path(uri)?, doc)))
        .collect();
    let text = match main {
        Some(uri) => documents[uri].text.clone(),
        None => std::fs::read_to_string(project).ok()?,
    };
    let overlay = |found: &Path| open.get(&canonical(found)).map(|doc| doc.text.clone());
    let sources = ferro_cli::Sources::load_project_with(project, text, &overlay);
    let checked = ferro_cli::check_program_files(&sources);
    let files: Vec<PathBuf> = sources
        .files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            if i == 0 {
                project.to_path_buf()
            } else {
                canonical(&f.path)
            }
        })
        .collect();
    let mut found = Vec::new();
    for uri in members {
        let Some(file) = document_path(uri).and_then(|path| files.iter().position(|f| *f == path))
        else {
            continue;
        };
        let mut diagnostics: Found = checked
            .errors
            .iter()
            .filter(|e| e.file == file)
            .map(|e| (e.range, e.message.clone(), ERROR))
            .collect();
        if !checked.unparsed.is_empty() && !checked.unparsed.contains(&file) {
            let names: Vec<String> = checked
                .unparsed
                .iter()
                .map(|&i| {
                    let path = &sources.files[i].path;
                    let name = path.file_name().unwrap_or(path.as_os_str());
                    format!("`{}`", name.to_string_lossy())
                })
                .collect();
            diagnostics.push((
                ferro_syntax::TextRange::empty(0.into()),
                format!(
                    "names are not checked: {} of this project {} a syntax error",
                    names.join(", "),
                    if names.len() == 1 { "has" } else { "have" }
                ),
                INFORMATION,
            ));
        }
        found.push((uri.clone(), diagnostics));
    }
    Some(found)
}

fn to_lsp(text: &str, found: Found, utf8: bool) -> Value {
    let positions = PositionIndex::new(text);
    found
        .into_iter()
        .map(|(range, message, severity)| {
            json!({
                "range": {"start":positions.position(usize::from(range.start()), utf8),
                           "end":positions.position(usize::from(range.end()), utf8)},
                "severity":severity,"source":"ferro","message":message
            })
        })
        .collect()
}

/// Checks again, after an open, change or close of `changed`, every
/// document whose diagnostics it can change: `changed` itself (unless it
/// was closed), and the documents of the projects it was and is checked
/// with; after a project file's, every document. `changed` is published
/// first, whatever its diagnostics; another document only when its
/// diagnostics differ from those last published.
fn analyze(
    output: &mut impl Write,
    documents: &mut HashMap<String, Document>,
    changed: &str,
    was: Option<PathBuf>,
    utf8: bool,
) -> io::Result<()> {
    let contexts: HashMap<String, (Option<PathBuf>, Option<String>)> = documents
        .keys()
        .map(|uri| (uri.clone(), project_of(documents, uri)))
        .collect();
    let mut touched: Vec<PathBuf> = was.into_iter().collect();
    if let Some((Some(project), _)) = contexts.get(changed) {
        touched.push(project.clone());
    }
    let everything = is_project_uri(changed);
    let mut uris: Vec<&String> = documents
        .iter()
        .filter(|(uri, doc)| {
            let now = &contexts[*uri].0;
            *uri == changed
                || everything
                || [now, &doc.project]
                    .into_iter()
                    .flatten()
                    .any(|p| touched.contains(p))
        })
        .map(|(uri, _)| uri)
        .collect();
    uris.sort_by_key(|uri| (*uri != changed, uri.as_str()));
    let mut results: HashMap<String, Found> = HashMap::new();
    for uri in &uris {
        if results.contains_key(*uri) {
            continue;
        }
        let (project, note) = &contexts[*uri];
        if let Some(project) = project {
            // A project file's buffer is checked with its own text; the
            // modules take the first open project buffer's, or the file's.
            let in_project = |u: &&&String| contexts[**u].0.as_ref() == Some(project);
            let main = if is_project_uri(uri) {
                Some(uri.as_str())
            } else {
                uris.iter()
                    .filter(in_project)
                    .find(|u| is_project_uri(u))
                    .map(|u| u.as_str())
            };
            let members: Vec<String> = uris
                .iter()
                .filter(in_project)
                .filter(|u| !is_project_uri(u) || Some(u.as_str()) == main)
                .map(|u| (*u).clone())
                .collect();
            if let Some(found) = check_project(documents, project, main, &members) {
                for (member, diagnostics) in found {
                    results.entry(member).or_insert(diagnostics);
                }
                if results.contains_key(*uri) {
                    continue;
                }
            }
        }
        let mut found = check_alone(uri, &documents[*uri].text);
        if let Some(note) = note {
            found.push((
                ferro_syntax::TextRange::empty(0.into()),
                note.clone(),
                INFORMATION,
            ));
        }
        results.insert((*uri).clone(), found);
    }
    let uris: Vec<String> = uris.into_iter().cloned().collect();
    for uri in uris {
        let found = results.remove(&uri).unwrap_or_default();
        let doc = documents.get_mut(&uri).expect("an open document");
        doc.project = contexts[&uri].0.clone();
        let diagnostics = to_lsp(&doc.text, found, utf8);
        if uri != changed && diagnostics == doc.published {
            continue;
        }
        doc.published = diagnostics.clone();
        let params = json!({"uri":uri,"diagnostics":diagnostics,"version":doc.version});
        send(
            output,
            json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":params}),
        )?;
    }
    Ok(())
}

/// Serve until exit or EOF. Exit without shutdown is unsuccessful, as LSP requires.
pub fn run(input: &mut impl BufRead, output: &mut impl Write) -> io::Result<u8> {
    let mut documents = HashMap::<String, Document>::new();
    let (mut initialized, mut shutdown, mut utf8) = (false, false, false);
    while let Some(message) = read(input)? {
        let id = message.get("id");
        let method = message["method"].as_str().unwrap_or("");
        if method == "exit" {
            return Ok(if shutdown { 0 } else { 1 });
        }
        if shutdown {
            if let Some(id) = id {
                error(output, id, -32600, "server has shut down")?;
            }
            continue;
        }
        if method == "initialize" && !initialized && id.is_some() {
            utf8 = message
                .pointer("/params/capabilities/general/positionEncodings")
                .and_then(Value::as_array)
                .is_some_and(|encodings| encodings.iter().any(|v| v == "utf-8"));
            initialized = true;
            send(
                output,
                json!({"jsonrpc":"2.0","id":id,"result":{
                    "capabilities":{"positionEncoding":if utf8 {"utf-8"} else {"utf-16"},
                    "textDocumentSync":{"openClose":true,"change":1}},
                    "serverInfo":{"name":"FerroBASIC","version":env!("CARGO_PKG_VERSION")}
                }}),
            )?;
            continue;
        }
        if !initialized {
            if let Some(id) = id {
                error(output, id, -32002, "server not initialized")?;
            }
            continue;
        }
        if method == "shutdown" && id.is_some() {
            shutdown = true;
            send(output, json!({"jsonrpc":"2.0","id":id,"result":null}))?;
            continue;
        }
        if let Some(id) = id {
            error(output, id, -32601, "method not supported")?;
            continue;
        }
        let params = &message["params"];
        let Some(uri) = params["textDocument"]["uri"].as_str() else {
            continue;
        };
        match method {
            "textDocument/didOpen" => {
                let doc = &params["textDocument"];
                if let (Some(text), Some(version)) = (doc["text"].as_str(), doc["version"].as_i64())
                {
                    if documents.contains_key(uri) {
                        continue;
                    }
                    documents.insert(
                        uri.into(),
                        Document {
                            text: text.into(),
                            version,
                            project: None,
                            published: Value::Null,
                        },
                    );
                    analyze(output, &mut documents, uri, None, utf8)?;
                }
            }
            "textDocument/didChange" => {
                let Some(doc) = documents.get_mut(uri) else {
                    continue;
                };
                let Some(version) = params["textDocument"]["version"].as_i64() else {
                    continue;
                };
                if version <= doc.version {
                    continue;
                }
                let Some(changes) = params["contentChanges"].as_array() else {
                    continue;
                };
                // Full synchronization only. Never partially apply a malformed
                // update or interpret an incremental edit as a full snapshot.
                if changes.is_empty()
                    || changes
                        .iter()
                        .any(|c| c.get("range").is_some() || c["text"].as_str().is_none())
                {
                    continue;
                }
                doc.text = changes.last().unwrap()["text"].as_str().unwrap().into();
                doc.version = version;
                let was = doc.project.clone();
                analyze(output, &mut documents, uri, was, utf8)?;
            }
            "textDocument/didClose" => {
                let closed = documents.remove(uri);
                send(
                    output,
                    json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics",
                           "params":{"uri":uri,"diagnostics":[]}}),
                )?;
                // Its project's other open documents now see its file instead.
                if let Some(closed) = closed {
                    analyze(output, &mut documents, uri, closed.project, utf8)?;
                }
            }
            _ => {}
        }
    }
    Ok(if shutdown { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_uri_components() {
        for uri in [
            "file:///App.b4j",
            "git:/App%2eb4%6A?ref=HEAD#main",
            "untitled:App.B4J",
        ] {
            assert!(is_project_uri(uri), "{uri}");
        }
        for uri in [
            "file://host.b4j",
            "file:///App.bas?name=App.b4j",
            "file:///App.bas#App.b4j",
            "file:///App.b4j%3Fref",
            "file:///App%xy.b4j",
            "file:///App%.b4j",
        ] {
            assert!(!is_project_uri(uri), "{uri}");
        }
    }

    #[test]
    fn file_uris_name_local_files() {
        #[cfg(not(windows))]
        for (uri, path) in [
            ("file:///home/a/App.b4j", "/home/a/App.b4j"),
            ("file://localhost/home/a%20b/T.bas?x#y", "/home/a b/T.bas"),
            ("FILE:///T%C3%BC.bas", "/T\u{fc}.bas"),
        ] {
            assert_eq!(file_path(uri), Some(PathBuf::from(path)), "{uri}");
        }
        #[cfg(windows)]
        assert_eq!(
            file_path("file:///C:/App/App.b4j"),
            Some(PathBuf::from("C:/App/App.b4j"))
        );
        for uri in [
            "untitled:App.bas",
            "git:/home/a/App.b4j",
            "file://server/share/App.b4j",
            "file:///App%xy.bas",
            "file:///%FF.bas",
        ] {
            assert_eq!(file_path(uri), None, "{uri}");
        }
    }

    #[test]
    fn unicode_columns_restart_after_line_breaks() {
        let index = PositionIndex::new("\u{feff}é😀x\r\n界😀z\ry\n");
        for (offset, line, utf16_column, utf8_column) in [
            (0, 0, 0, 0),
            (3, 0, 1, 3),
            (5, 0, 2, 5),
            (9, 0, 4, 9),
            (10, 0, 5, 10),
            (11, 0, 5, 10),
            (12, 1, 0, 0),
            (15, 1, 1, 3),
            (19, 1, 3, 7),
            (20, 1, 4, 8),
            (21, 2, 0, 0),
            (22, 2, 1, 1),
            (23, 3, 0, 0),
        ] {
            assert_eq!(
                index.position(offset, false),
                json!({"line":line,"character":utf16_column})
            );
            assert_eq!(
                index.position(offset, true),
                json!({"line":line,"character":utf8_column})
            );
        }
    }

    #[test]
    fn positions() {
        let text = "\u{feff}é😀x\r\ny\rz\n";
        let index = PositionIndex::new(text);
        assert_eq!(index.position(9, false), json!({"line":0,"character":4}));
        assert_eq!(index.position(9, true), json!({"line":0,"character":9}));
        assert_eq!(index.position(12, false), json!({"line":1,"character":0}));
        assert_eq!(index.position(14, false), json!({"line":2,"character":0}));
        assert_eq!(
            index.position(text.len(), false),
            json!({"line":3,"character":0})
        );
    }
}
