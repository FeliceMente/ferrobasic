//! The conformance corpus in `tests/conformance` (see
//! `docs/compatibility-testing.md`), read the same way by every crate's test
//! harness: every program under it, at any depth, with its status and its
//! expected output. Also the real-world corpus that `tests/corpus/corpus.toml`
//! references ([`projects`]).
//!
//! The metadata is checked strictly, so that a typo cannot quietly turn a
//! test into one that is skipped: every `.bas` needs a `.meta.toml` with a
//! known `status`, and an empty corpus is an error.

use std::fs;
use std::path::{Path, PathBuf};

mod project;
mod projects;
mod sha256;

pub use project::project_file;
pub use projects::{Project, ProjectFile, fetched_root, projects};

/// `status` in a `.meta.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Waiting for a recording from the original toolchain.
    PendingRecording,
    /// Its `.expected` output was recorded from the original toolchain.
    Recorded,
    /// FerroBASIC differs on purpose: see `deviation`.
    Deviation,
    /// Invalid: both toolchains must reject it.
    Negative,
}

/// The main module of a test of several modules: the file that makes a
/// folder one test.
pub const MAIN_MODULE: &str = "Main.bas";

/// The `Type=` of a module's header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleKind {
    /// `Type=StaticCode`: a code module.
    StaticCode,
    /// `Type=Class`: a class module.
    Class,
}

/// A module of a test of several modules, other than `Main.bas`.
#[derive(Debug, Clone)]
pub struct Module {
    /// The file's stem: `Counter` for `Counter.bas`.
    pub name: String,
    /// From the `Type=` line of its header.
    pub kind: ModuleKind,
    /// The `.bas` file, header included.
    pub path: PathBuf,
}

impl Module {
    pub fn source(&self) -> String {
        fs::read_to_string(&self.path).unwrap_or_else(|e| panic!("{}: {e}", self.path.display()))
    }
}

/// One conformance test.
#[derive(Debug, Clone)]
pub struct Program {
    /// The `.bas` file: the test's file, or `Main.bas` in a test's folder.
    /// Its metadata and outputs sit beside it with its stem
    /// (`path.with_extension("expected")`).
    pub path: PathBuf,
    /// Its path under `tests/conformance`, without extension and with `/`
    /// separators: `level0/prices_map`. For a folder, the folder's path:
    /// `level1/counter`.
    pub name: String,
    /// The other modules of a test in a folder, in name order; empty for a
    /// single-file test. The harnesses build such a test as the project the
    /// recorder builds from it ([`write_project`](Self::write_project)).
    pub modules: Vec<Module>,
    pub status: Status,
    /// FerroBASIC refuses to compile it, on purpose: a `negative` test, or a
    /// pending or deviating one with `ferro_rejects = true` (a construct
    /// FerroBASIC rejects until a recording shows what it does, or by a
    /// documented deviation), or a recorded one of Level 1 or higher with
    /// `ferro_rejects = true` (see [`recorded_later_level`](Self::recorded_later_level)).
    pub rejected: bool,
    /// For a `deviation`: its entry in `docs/deviations.md`, e.g. `D1`.
    pub deviation: Option<String>,
    /// The kind of the uncaught error that stops the program, if any.
    pub uncaught_error: Option<String>,
    /// The exit code the program ends with: `exit_code` (a program that calls
    /// `ExitApplication2`), else 1 with an uncaught error, else 0.
    pub exit_code: i32,
    /// The language level it belongs to, from `level`.
    pub level: Option<u8>,
    /// What it tests, from `features`: the rows of the compatibility report.
    pub features: Vec<String>,
}

impl Program {
    pub fn source(&self) -> String {
        fs::read_to_string(&self.path).unwrap_or_else(|e| panic!("{}: {e}", self.path.display()))
    }

    /// The output to compare with: the recording if there is one, else the
    /// hand-derived provisional output (a recording always wins). A file that
    /// exists but cannot be read is an error, not a missing output.
    pub fn expected_output(&self) -> Option<String> {
        ["expected", "provisional"].iter().find_map(|ext| {
            let path = self.path.with_extension(ext);
            match fs::read_to_string(&path) {
                Ok(text) => Some(text),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => panic!("{}: {e}", path.display()),
            }
        })
    }

    /// The path of its `.bas` under `tests/conformance`, without extension:
    /// [`name`](Self::name), with `/Main` for a test in a folder
    /// (`level1/counter/Main`). Its metadata and outputs are this path with
    /// their extension.
    pub fn stem_path(&self) -> String {
        if self.path.file_name().is_some_and(|n| n == MAIN_MODULE) {
            format!("{}/Main", self.name)
        } else {
            self.name.clone()
        }
    }

    /// A `recorded` test of Level 1 or higher that FerroBASIC refuses
    /// (`ferro_rejects`) until its construct is implemented (track F): the
    /// original toolchain built it, and its `.expected` output waits.
    /// `ferro-difftest` counts it as pending while FerroBASIC refuses it with
    /// a later-level diagnostic; the other harnesses treat it as refused.
    pub fn recorded_later_level(&self) -> bool {
        self.rejected && self.status == Status::Recorded
    }

    /// What FerroBASIC refusing this test means, with `first` its first
    /// diagnostic: the one rule every harness judges a refusal by
    /// (`docs/compatibility-testing.md`, "Refusals").
    pub fn refusal(&self, first: &str) -> Refusal {
        let later = names_a_later_level(first);
        let level = self.level.unwrap_or_default();
        let in_folder = !self.modules.is_empty();
        match self.status {
            // Refused only because its construct is not implemented yet:
            // whether FerroBASIC refuses it for the original's reason is not
            // checked until it is.
            Status::Negative if later => Refusal::Pending(format!(
                "refused only as Level {level}: not checked yet (negative)"
            )),
            Status::Negative => Refusal::Right,
            // The original toolchain built it: pending only while FerroBASIC
            // refuses a construct of a later level. A test of several modules
            // needs no `ferro_rejects` for that.
            Status::Recorded if self.recorded_later_level() || in_folder => {
                if !self.path.with_extension("expected").is_file() {
                    Refusal::Wrong("recorded, but has no .expected output".into())
                } else if later {
                    Refusal::Pending(format!("Level {level}: not supported yet (recorded)"))
                } else {
                    Refusal::Wrong(format!(
                        "rejected, but the original toolchain built it:\n{first}"
                    ))
                }
            }
            _ if !self.rejected && !(in_folder && later) => {
                Refusal::Wrong(format!("rejected, but must build:\n{first}"))
            }
            Status::PendingRecording if self.path.with_extension("expected").exists() => {
                Refusal::Wrong(
                    "has a recording: set its status to \"recorded\" in its .meta.toml".into(),
                )
            }
            // A test of several modules that must build, refused only for a
            // construct of a later level: it never ran, whatever its status.
            _ if !self.rejected => Refusal::Pending(format!("Level {level}: not supported yet")),
            Status::Deviation => Refusal::Deviation,
            _ => Refusal::Pending("rejected until recorded".into()),
        }
    }

    /// A name usable as a single path component: `level0-prices_map`.
    pub fn file_name(&self) -> String {
        self.name.replace('/', "-")
    }
}

/// What a refusal by FerroBASIC means for a test ([`Program::refusal`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// As it must be: a `negative` test, refused for an error in the program.
    Right,
    /// Waiting: for a recording, or for FerroBASIC to implement a construct
    /// of a later level. The reason.
    Pending(String),
    /// On purpose, by a documented deviation.
    Deviation,
    /// A bug: the reason.
    Wrong(String),
}

/// Whether a diagnostic refuses a construct because it belongs to a later
/// level, rather than as an error in the program: it names that level, as
/// "(Level 1)" or "arrive at Level 1" (any level from 1 to 9). The checker has
/// no diagnostic kind, and `ferro bundle` passes on only its text, so the
/// text decides. Its later-level diagnostics name the level: keywords,
/// objects and library types it knows (`builtins::LATER` and `LATER_TYPES`
/// in `crates/hir`), `Class_Globals`, `Me`, `Wait For`, class modules. Those
/// that only say "at Level 0" do not: "unknown type `X`", which every
/// unresolved type name gets (a typo included), "has no member `X` at Level
/// 0", directives. Neither do firm errors such as "is not declared".
pub fn names_a_later_level(diagnostic: &str) -> bool {
    ["(Level ", "arrive at Level "].iter().any(|prefix| {
        diagnostic.match_indices(prefix).any(|(at, _)| {
            matches!(
                diagnostic[at + prefix.len()..].chars().next(),
                Some('1'..='9')
            )
        })
    })
}

/// `tests/conformance` in this repository.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance")
}

/// Every program in the corpus, sorted by name. Panics on an empty corpus or
/// on metadata it cannot read.
pub fn programs() -> Vec<Program> {
    programs_in(&root())
}

/// Every program under `root`, the `tests/conformance` folder of a copy of
/// this repository (its `docs/deviations.md` is read too), as [`programs`].
pub fn programs_in(root: &Path) -> Vec<Program> {
    let mut files = Vec::new();
    bas_files(root, &mut files);
    files.sort();
    assert!(
        !files.is_empty(),
        "no conformance tests in {}",
        root.display()
    );
    let deviations = deviation_ids(
        &fs::read_to_string(root.join("../../docs/deviations.md")).unwrap_or_default(),
    );
    let programs: Vec<Program> = files
        .into_iter()
        .map(|path| {
            let is_folder = path.file_name().is_some_and(|n| n == MAIN_MODULE);
            let modules = if is_folder {
                modules_of(path.parent().unwrap())
            } else {
                Vec::new()
            };
            let test_path = if is_folder {
                path.parent().unwrap()
            } else {
                &path
            };
            let relative = test_path.strip_prefix(root).unwrap();
            let name = if is_folder {
                relative.to_path_buf()
            } else {
                relative.with_extension("")
            }
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
            let meta_path = path.with_extension("meta.toml");
            let meta = fs::read_to_string(&meta_path)
                .unwrap_or_else(|e| panic!("{}: {e}", meta_path.display()));
            let mut program = from_meta(path, name, &meta)
                .unwrap_or_else(|e| panic!("{}: {e}", meta_path.display()));
            program.modules = modules;
            if let Some(id) = &program.deviation {
                assert!(
                    deviations.contains(id),
                    "{}: deviation {id} is not in docs/deviations.md",
                    program.name
                );
            }
            program
        })
        .collect();
    // A flat `x.bas` and a folder `x/Main.bas` would both be `x`.
    let mut by_name: Vec<&Program> = programs.iter().collect();
    by_name.sort_by(|a, b| a.name.cmp(&b.name));
    for pair in by_name.windows(2) {
        assert!(
            pair[0].name != pair[1].name,
            "two tests are named {}: {} and {}",
            pair[0].name,
            pair[0].path.display(),
            pair[1].path.display()
        );
    }
    programs
}

/// The IDs in the first column of the table in `docs/deviations.md`.
fn deviation_ids(markdown: &str) -> Vec<String> {
    markdown
        .lines()
        .filter_map(|line| line.trim().strip_prefix('|')?.split('|').next())
        .map(str::trim)
        .filter(|id| {
            id.len() > 1 && id.starts_with('D') && id[1..].bytes().all(|b| b.is_ascii_digit())
        })
        .map(String::from)
        .collect()
}

/// The `.bas` files under `dir`: one `Main.bas` for a folder that holds it (a
/// test of several modules, not searched further), else every `.bas` file.
fn bas_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    let is_bas = |p: &PathBuf| p.is_file() && p.extension().is_some_and(|e| e == "bas");
    let main = dir.join(MAIN_MODULE);
    let has_main = entries.contains(&main);
    for path in entries.iter().filter(|p| is_bas(p)) {
        let file = path.file_name().unwrap().to_string_lossy();
        assert!(
            file == MAIN_MODULE || !file.eq_ignore_ascii_case(MAIN_MODULE),
            "{}: the main module of a test is named exactly {MAIN_MODULE}",
            path.display()
        );
    }
    if has_main {
        out.push(main);
        return;
    }
    for path in entries {
        if path.is_dir() {
            bas_files(&path, out);
        } else if is_bas(&path) {
            out.push(path);
        }
    }
}

/// The modules of the test in `dir`, other than `Main.bas`, in name order.
/// Panics, as for bad metadata, on a folder inside the test, no other
/// module, a bad header, or two names that differ only in case.
fn modules_of(dir: &Path) -> Vec<Module> {
    let mut modules: Vec<Module> = Vec::new();
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.unwrap().path();
        if path.is_dir() {
            panic!("{}: a test folder holds no subfolder", path.display());
        }
        if path.extension().is_none_or(|e| e != "bas") || path.file_name().unwrap() == MAIN_MODULE {
            continue;
        }
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let kind = module_kind(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        modules.push(Module { name, kind, path });
    }
    modules.sort_by(|a, b| a.name.cmp(&b.name));
    assert!(
        !modules.is_empty(),
        "{}: a test folder holds modules besides {MAIN_MODULE}; a single module is a flat .bas file",
        dir.display()
    );
    let mut lower: Vec<String> = modules.iter().map(|m| m.name.to_lowercase()).collect();
    lower.sort();
    assert!(
        lower.windows(2).all(|w| w[0] != w[1]),
        "{}: two modules differ only in case",
        dir.display()
    );
    modules
}

/// The kind a module's header gives: its `Type=` line before
/// `@EndOfDesignText@`.
fn module_kind(text: &str) -> Result<ModuleKind, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut kind = None;
    let mut closed = false;
    for line in text.lines() {
        let line = line.trim_end();
        if line == "@EndOfDesignText@" {
            closed = true;
            break;
        }
        if let Some(value) = line.strip_prefix("Type=") {
            if kind.is_some() {
                return Err("Type is set twice in the module header".into());
            }
            kind = Some(match value.trim() {
                "StaticCode" => ModuleKind::StaticCode,
                "Class" => ModuleKind::Class,
                other => {
                    return Err(format!(
                        "Type={other}: a module is StaticCode or Class in a conformance test"
                    ));
                }
            });
        }
    }
    if !closed {
        return Err("a module of a test needs its header, ending with @EndOfDesignText@".into());
    }
    kind.ok_or_else(|| "the module header has no Type= line".into())
}

fn from_meta(path: PathBuf, name: String, meta: &str) -> Result<Program, String> {
    let status = match string(meta, "status")?.as_deref() {
        Some("pending-recording") => Status::PendingRecording,
        Some("recorded") => Status::Recorded,
        Some("deviation") => Status::Deviation,
        Some("negative") => Status::Negative,
        Some(other) => return Err(format!("unknown status {other:?}")),
        None => return Err("no status".into()),
    };
    let ferro_rejects = match value(meta, "ferro_rejects")?.as_deref() {
        None | Some("false") => false,
        Some("true") => true,
        Some(other) => return Err(format!("ferro_rejects must be true or false, not {other}")),
    };
    let level = match value(meta, "level")? {
        None => None,
        Some(v) => Some(
            v.parse::<u8>()
                .map_err(|_| format!("level must be a number, not {v}"))?,
        ),
    };
    // A test of a later level that the original toolchain built stays
    // `recorded` with `ferro_rejects` until FerroBASIC implements its
    // construct: the counterpart of the folder rule (`modules`). At Level 0,
    // and for a `negative` test, the combination is still an error.
    let allowed = match status {
        Status::PendingRecording | Status::Deviation => true,
        Status::Recorded => level.is_some_and(|l| l >= 1),
        Status::Negative => false,
    };
    if ferro_rejects && !allowed {
        return Err(
            "ferro_rejects is only for pending-recording and deviation tests, \
            and for recorded tests of Level 1 or higher"
                .into(),
        );
    }
    let deviation = string(meta, "deviation")?;
    if (status == Status::Deviation) != deviation.is_some() {
        return Err("a deviation test, and only one, names its entry in `deviation`".into());
    }
    let uncaught_error = string(meta, "uncaught_error")?;
    let rejected = ferro_rejects || status == Status::Negative;
    let exit_code = match value(meta, "exit_code")? {
        None => i32::from(uncaught_error.is_some()),
        Some(_) if uncaught_error.is_some() => {
            return Err("exit_code and uncaught_error exclude each other".into());
        }
        // A recorded one (of a later level, see above) keeps the original's
        // ending, for when FerroBASIC builds it.
        Some(_) if rejected && status != Status::Recorded => {
            return Err("a program FerroBASIC rejects has no exit code".into());
        }
        Some(v) => match v.parse::<i32>() {
            Ok(code) if (0..=255).contains(&code) => code,
            _ => return Err(format!("exit_code must be a number from 0 to 255, not {v}")),
        },
    };
    let features = match value(meta, "features")? {
        None => Vec::new(),
        Some(v) => {
            strings(&v).ok_or_else(|| format!("features must be a list of strings, not {v}"))?
        }
    };
    let program = Program {
        modules: Vec::new(),
        level,
        features,
        rejected,
        uncaught_error,
        exit_code,
        path,
        name,
        status,
        deviation,
    };
    if program.recorded_later_level() {
        // Nothing reads its recording until FerroBASIC builds it: check now
        // that it is one, so a broken import fails when it is loaded.
        let expected = program.path.with_extension("expected");
        match fs::read(&expected) {
            Ok(bytes) if std::str::from_utf8(&bytes).is_ok() => {}
            Ok(_) => return Err("its .expected output is not UTF-8 text".into()),
            // `ferro-difftest` fails it: "recorded, but has no .expected output".
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("its .expected output cannot be read: {e}")),
        }
    } else if program.rejected && program.expected_output().is_some() {
        return Err("a program FerroBASIC rejects has no output to compare".into());
    }
    Ok(program)
}

/// The raw value of top-level `key = value` (before the first `[table]`),
/// without its comment.
fn value(meta: &str, key: &str) -> Result<Option<String>, String> {
    let mut found = None;
    for line in meta.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            break;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.trim() != key {
            continue;
        }
        if found.is_some() {
            return Err(format!("{key} is set twice"));
        }
        found = Some(strip_comment(v).trim().to_string());
    }
    Ok(found)
}

/// The value of top-level `key = "text"`.
fn string(meta: &str, key: &str) -> Result<Option<String>, String> {
    match value(meta, key)? {
        None => Ok(None),
        Some(v) => match v.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
            Some(text) if !text.contains('"') => Ok(Some(text.to_string())),
            _ => Err(format!("{key} must be a string, not {v}")),
        },
    }
}

/// The strings of a one-line TOML array of basic strings without escapes:
/// `["a", "b, c"]`. A comma inside quotes belongs to its string.
fn strings(value: &str) -> Option<Vec<String>> {
    let mut rest = value.strip_prefix('[')?.strip_suffix(']')?.trim();
    let mut items = Vec::new();
    while !rest.is_empty() {
        let after = rest.strip_prefix('"')?;
        let end = after.find('"')?;
        items.push(after[..end].to_string());
        rest = after[end + 1..].trim_start();
        match rest.strip_prefix(',') {
            // A trailing comma is not accepted: one more string must follow.
            Some(next) => {
                rest = next.trim_start();
                if rest.is_empty() {
                    return None;
                }
            }
            None if rest.is_empty() => {}
            None => return None,
        }
    }
    Some(items)
}

/// Cuts a `#` comment, outside quotes.
fn strip_comment(text: &str) -> &str {
    let mut quoted = false;
    for (i, c) in text.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '#' if !quoted => return &text[..i],
            _ => {}
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(text: &str) -> Result<Program, String> {
        from_meta(PathBuf::from("/nonexistent/x.bas"), "x".into(), text)
    }

    #[test]
    fn reads_the_status_by_value() {
        let p = meta("# \"negative\" in a comment\nstatus = \"pending-recording\" # or negative\n")
            .unwrap();
        assert_eq!(p.status, Status::PendingRecording);
        assert!(!p.rejected);
        assert!(meta("status = \"negative\"\n").unwrap().rejected);
        // Values after the first table are not top-level keys.
        let p = meta("status = \"recorded\"\n[provisional]\nstatus = \"negative\"\n").unwrap();
        assert_eq!(p.status, Status::Recorded);
    }

    #[test]
    fn a_refused_probe_stays_pending() {
        // The recorder writes this for a pending probe the original
        // toolchain refused: the `[recording]` table's `rejected` is not
        // `ferro_rejects`, and the status is still a person's call.
        let recording = "\n[recording]\nproduct = \"B4J\"\n\
            rejected = true   # the original toolchain refused to build it\n\
            # Error: javac: incompatible types\ndate = \"2026-11-15\"\n";
        let p = meta(&format!("status = \"pending-recording\"\n{recording}")).unwrap();
        assert_eq!(p.status, Status::PendingRecording);
        assert!(!p.rejected);
        let p = meta(&format!(
            "status = \"pending-recording\"\nferro_rejects = true\n{recording}"
        ))
        .unwrap();
        assert_eq!(p.status, Status::PendingRecording);
        assert!(p.rejected);
    }

    #[test]
    fn rejects_unreadable_metadata() {
        for bad in [
            "",
            "status = negative\n",
            "status = \"negatve\"\n",
            "status = \"recorded\"\nstatus = \"negative\"\n",
            "status = \"recorded\"\nferro_rejects = true\n",
            "status = \"recorded\"\nferro_rejects = true\nlevel = 0\n",
            "status = \"negative\"\nferro_rejects = true\n",
            "status = \"negative\"\nferro_rejects = true\nlevel = 1\n",
            "status = \"pending-recording\"\nferro_rejects = yes\n",
            "status = \"deviation\"\n",
            "status = \"pending-recording\"\ndeviation = \"D1\"\n",
        ] {
            assert!(meta(bad).is_err(), "{bad:?}");
        }
        let p = meta("status = \"deviation\"\ndeviation = \"D1\"\nferro_rejects = true\n").unwrap();
        assert!(p.rejected);
        assert_eq!(p.deviation.as_deref(), Some("D1"));
        let p =
            meta("status = \"pending-recording\"\nuncaught_error = \"a.B#C\"  # kind\n").unwrap();
        assert_eq!(p.uncaught_error.as_deref(), Some("a.B#C"));
        assert_eq!(p.exit_code, 1);
    }

    #[test]
    fn reads_the_exit_code() {
        assert_eq!(meta("status = \"recorded\"\n").unwrap().exit_code, 0);
        assert_eq!(
            meta("status = \"recorded\"\nexit_code = 3  # ExitApplication2\n")
                .unwrap()
                .exit_code,
            3
        );
        for bad in [
            "status = \"recorded\"\nexit_code = 256\n",
            "status = \"recorded\"\nexit_code = -1\n",
            "status = \"recorded\"\nexit_code = \"3\"\n",
            "status = \"recorded\"\nexit_code = 3\nuncaught_error = \"a.B\"\n",
            "status = \"negative\"\nexit_code = 3\n",
        ] {
            assert!(meta(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn reads_the_level_and_features() {
        let p = meta("status = \"recorded\"\nlevel = 0\nfeatures = [\"for\", \"scope\"]  # x\n")
            .unwrap();
        assert_eq!(p.level, Some(0));
        assert_eq!(p.features, ["for", "scope"]);
        let p = meta("status = \"recorded\"\nfeatures = [\"a, b\",\"c\"]\n").unwrap();
        assert_eq!(p.features, ["a, b", "c"]);
        let p = meta("status = \"recorded\"\nfeatures = []\n").unwrap();
        assert_eq!(p.level, None);
        assert!(p.features.is_empty());
        for bad in [
            "status = \"recorded\"\nlevel = one\n",
            "status = \"recorded\"\nfeatures = for\n",
            "status = \"recorded\"\nfeatures = [for]\n",
            "status = \"recorded\"\nfeatures = [\"for\",]\n",
            "status = \"recorded\"\nfeatures = [\"for\" \"scope\"]\n",
            "status = \"recorded\"\nfeatures = [\"for]\n",
        ] {
            assert!(meta(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn deviation_ids_come_from_the_id_column() {
        let table = "| ID | Area | Target(s) |\n| --- | --- | --- |\n| D1 | Syntax | all |\n| D12 | Runtime | all |\n";
        assert_eq!(deviation_ids(table), ["D1", "D12"]);
    }

    /// A temporary conformance folder with `files` (path, text) in it.
    fn corpus(tag: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("ferro-corpus-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (path, text) in files {
            let path = root.join("tests/conformance").join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        root.join("tests/conformance")
    }

    const META: &str = "status = \"pending-recording\"\nferro_rejects = true\n";
    const CLASS: &str = "Type=Class\nVersion=10\n@EndOfDesignText@\nSub Hi\nEnd Sub\n";

    fn panic_message(root: &Path) -> String {
        let root = root.to_path_buf();
        let err = std::panic::catch_unwind(move || programs_in(&root)).unwrap_err();
        err.downcast_ref::<String>().cloned().unwrap_or_default()
    }

    #[test]
    fn a_recorded_test_of_a_later_level_may_be_rejected() {
        let recorded = "status = \"recorded\"\nferro_rejects = true\nlevel = 1\nexit_code = 2\n";
        let root = corpus(
            "later",
            &[
                ("level1/t.bas", "Sub A\nEnd Sub\n"),
                ("level1/t.meta.toml", recorded),
                ("level1/t.expected", "x\n"),
            ],
        );
        let programs = programs_in(&root);
        let [t] = &programs[..] else {
            panic!("{programs:?}")
        };
        assert!(t.rejected && t.recorded_later_level());
        assert_eq!(t.exit_code, 2);
        assert_eq!(t.expected_output().as_deref(), Some("x\n"));
        let _ = fs::remove_dir_all(root.parent().unwrap().parent().unwrap());
        // The recorder writes how the original's run ended, when it ended
        // on an error: kept for when FerroBASIC builds the test.
        let p = meta(
            "status = \"recorded\"\nferro_rejects = true\nlevel = 2\n\
             uncaught_error = \"java.lang.RuntimeException\"\n",
        )
        .unwrap();
        assert!(p.recorded_later_level());
        assert_eq!(p.exit_code, 1);
        // Level 0 stays strict, also with an ending.
        for bad in [
            "status = \"recorded\"\nferro_rejects = true\nlevel = 0\nexit_code = 2\n",
            "status = \"recorded\"\nferro_rejects = true\nlevel = 0\nuncaught_error = \"a.B\"\n",
            "status = \"pending-recording\"\nferro_rejects = true\nlevel = 1\nexit_code = 2\n",
            "status = \"negative\"\nlevel = 1\nexit_code = 2\n",
        ] {
            assert!(meta(bad).is_err(), "{bad:?}");
        }

        // Not at Level 0, with an output or without one.
        for (tag, expected) in [("level0", true), ("level0-none", false)] {
            let mut files = vec![
                ("level0/t.bas", "Sub A\nEnd Sub\n"),
                (
                    "level0/t.meta.toml",
                    "status = \"recorded\"\nferro_rejects = true\nlevel = 0\n",
                ),
            ];
            if expected {
                files.push(("level0/t.expected", "x\n"));
            }
            let root = corpus(tag, &files);
            assert!(
                panic_message(&root).contains("recorded tests of Level 1 or higher"),
                "{tag}"
            );
            let _ = fs::remove_dir_all(root.parent().unwrap().parent().unwrap());
        }
        // Its recording must be a readable text file.
        for (tag, path, bytes) in [
            ("later-dir", "level1/t.expected/x", &b"x"[..]),
            ("later-utf8", "level1/t.expected", &b"\xff\n"[..]),
        ] {
            let root = corpus(
                tag,
                &[
                    ("level1/t.bas", "Sub A\nEnd Sub\n"),
                    ("level1/t.meta.toml", recorded),
                ],
            );
            let file = root.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, bytes).unwrap();
            assert!(panic_message(&root).contains(".expected output"), "{tag}");
            let _ = fs::remove_dir_all(root.parent().unwrap().parent().unwrap());
        }
        // A pending one still has no output to compare, at any level.
        let root = corpus(
            "later-pending",
            &[
                ("level1/t.bas", "Sub A\nEnd Sub\n"),
                (
                    "level1/t.meta.toml",
                    "status = \"pending-recording\"\nferro_rejects = true\nlevel = 1\n",
                ),
                ("level1/t.expected", "x\n"),
            ],
        );
        assert!(panic_message(&root).contains("has no output to compare"));
        let _ = fs::remove_dir_all(root.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn a_folder_with_main_is_one_test() {
        let root = corpus(
            "folder",
            &[
                ("level1/flat.bas", "Sub A\nEnd Sub\n"),
                ("level1/flat.meta.toml", "status = \"recorded\"\n"),
                ("level1/two/Main.bas", "Sub AppStart\nEnd Sub\n"),
                ("level1/two/Main.meta.toml", META),
                ("level1/two/Zed.bas", CLASS),
                // Recorded by the original toolchain, and still not built by
                // FerroBASIC: it loads all the same.
                ("level1/rec/Main.bas", "Sub AppStart\nEnd Sub\n"),
                ("level1/rec/Main.meta.toml", "status = \"recorded\"\n"),
                ("level1/rec/Main.expected", "x\n"),
                ("level1/rec/M.bas", CLASS),
                (
                    "level1/two/Alpha.bas",
                    "\u{feff}Type=StaticCode\r\n@EndOfDesignText@\r\n",
                ),
            ],
        );
        let programs = programs_in(&root);
        let names: Vec<_> = programs.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["level1/flat", "level1/rec", "level1/two"]);
        assert!(programs[0].modules.is_empty());
        let rec = &programs[1];
        assert_eq!(rec.status, Status::Recorded);
        assert!(!rec.rejected);
        assert_eq!(rec.expected_output().as_deref(), Some("x\n"));
        let two = &programs[2];
        assert!(two.path.ends_with("level1/two/Main.bas"));
        assert!(two.rejected);
        let modules: Vec<_> = two
            .modules
            .iter()
            .map(|m| (m.name.as_str(), m.kind))
            .collect();
        assert_eq!(
            modules,
            [
                ("Alpha", ModuleKind::StaticCode),
                ("Zed", ModuleKind::Class)
            ]
        );
        assert_eq!(two.modules[1].source(), CLASS);
        assert_eq!(
            two.path.with_extension("meta.toml").file_name().unwrap(),
            "Main.meta.toml"
        );
    }

    #[test]
    fn a_bad_test_folder_is_an_error() {
        let main = ("level1/t/Main.bas", "Sub AppStart\nEnd Sub\n");
        let meta = ("level1/t/Main.meta.toml", META);
        // (tag, files, part of the panic message)
        type Case<'a> = (&'a str, Vec<(&'a str, &'a str)>, &'a str);
        let cases: [Case; 9] = [
            (
                "sub",
                vec![
                    main,
                    meta,
                    ("level1/t/M.bas", CLASS),
                    ("level1/t/d/x.bas", ""),
                ],
                "subfolder",
            ),
            ("none", vec![main, meta], "besides Main.bas"),
            (
                "nohead",
                vec![main, meta, ("level1/t/M.bas", "Sub X\nEnd Sub\n")],
                "needs its header",
            ),
            (
                "notype",
                vec![
                    main,
                    meta,
                    ("level1/t/M.bas", "Version=10\n@EndOfDesignText@\n"),
                ],
                "no Type=",
            ),
            (
                "service",
                vec![
                    main,
                    meta,
                    ("level1/t/M.bas", "Type=Service\n@EndOfDesignText@\n"),
                ],
                "Type=Service",
            ),
            (
                "case",
                vec![
                    main,
                    meta,
                    ("level1/t/Ab.bas", CLASS),
                    ("level1/t/aB.bas", CLASS),
                ],
                "only in case",
            ),
            (
                "lower",
                vec![
                    main,
                    meta,
                    ("level1/t/M.bas", CLASS),
                    ("level1/t/main.bas", ""),
                ],
                "named exactly Main.bas",
            ),
            (
                "twice",
                vec![
                    main,
                    meta,
                    ("level1/t/M.bas", CLASS),
                    ("level1/t.bas", ""),
                    ("level1/t.meta.toml", META),
                ],
                "two tests are named level1/t: ",
            ),
            (
                "nometa",
                vec![main, ("level1/t/M.bas", CLASS)],
                "Main.meta.toml",
            ),
        ];
        for (tag, files, message) in cases {
            let root = corpus(tag, &files);
            // A case-insensitive file system cannot hold the two names.
            let written = fs::read_dir(root.join("level1/t")).unwrap().count();
            let wanted = files
                .iter()
                .filter(|(p, _)| p.starts_with("level1/t/") && !p[9..].contains('/'))
                .count();
            if written < wanted {
                continue;
            }
            let got = panic_message(&root);
            assert!(got.contains(message), "{tag}: {got}");
        }
    }

    #[test]
    fn the_corpus_is_found() {
        let programs = programs();
        assert!(
            programs
                .iter()
                .all(|p| p.level.is_some() && !p.features.is_empty())
        );
        assert!(programs.iter().any(|p| p.name == "level0/prices_map"));
        let order = programs
            .iter()
            .find(|p| p.name == "level1/process_globals_order")
            .unwrap();
        assert_eq!(order.modules[0].name, "Module2");
        assert_eq!(order.modules[0].kind, ModuleKind::StaticCode);
        assert!(programs.iter().any(|p| p.expected_output().is_some()));
    }

    #[test]
    fn which_diagnostics_name_a_later_level() {
        for later in [
            "`Sleep` is not supported at Level 0: it needs resumable subs (Level 2)",
            "`Timer` is not supported at Level 0: it needs timers and events (Level 1)",
            "inline Java (`#If Java`) is not supported at Level 0: it needs Java interop (Level 3)",
            "`Me` refers to a class instance: classes arrive at Level 1",
            "classes (`Class_Globals`) are not supported at Level 0: they arrive at Level 1",
            "`Wait For` is not supported at Level 0: it needs resumable subs (Level 2)",
        ] {
            assert!(names_a_later_level(later), "{later}");
        }
        for firm in [
            "`Initialized` is not declared",
            "Int has no member `Length` at Level 0",
            "undeclared variable `x` is used before it was assigned any value",
            "type tests (`Is`) are not supported yet",
            "unknown type `Innt`: library types are not supported at Level 0",
            "this directive is not supported at Level 0",
            "`x` is not supported (Level 0)",
        ] {
            assert!(!names_a_later_level(firm), "{firm}");
        }
    }
}
