//! The steps `ferro` runs a program with, shared with `ferro-difftest` so
//! that its `interp` target behaves exactly as `ferro run`: what is
//! printed, and how, stays in the `ferro` binary.

use std::path::{Path, PathBuf};

use ferro_syntax::{TextRange, TextSize};

/// The exit code of `ferro check`, `run` and `bundle` on a program with
/// errors (`docs/spec/cli.md`).
pub const EXIT_COMPILE_ERRORS: u8 = 3;

/// Stack for all of `ferro`'s work. The parser limits nesting
/// (`MAX_NESTING` in `ferro-syntax`), but the later stages and the
/// interpreter still recurse over trees and values; a large stack keeps any
/// remaining deep recursion from crashing. Only touched pages use memory.
pub const STACK_SIZE: usize = 256 * 1024 * 1024;

/// What Level 0 cannot honour in a header: a project's type, libraries,
/// modules and files, or a module's type. Each error is at the offset of
/// its header line.
pub fn header_errors(text: &str, is_project: bool) -> Vec<(TextRange, String)> {
    let problems = if is_project {
        ferro_project::check_project(text)
    } else {
        ferro_project::check_module(text)
    };
    problems
        .into_iter()
        .map(|p| {
            let at = TextSize::try_from(p.offset).unwrap_or_default();
            (TextRange::empty(at), p.message)
        })
        .collect()
}

/// Parses and type-checks `text`. Its errors follow `header_errors`; the
/// module comes back only when there is none. Type checking runs only on a
/// tree without syntax errors.
pub fn check(
    text: &str,
    header_errors: Vec<(TextRange, String)>,
) -> (Option<ferro_hir::Module>, Vec<(TextRange, String)>) {
    let parse = ferro_syntax::parse(text);
    let mut errors = header_errors;
    let module = if parse.errors().is_empty() {
        let (module, diags) = ferro_hir::check(&parse.syntax());
        errors.extend(diags.into_iter().map(|d| (d.range, d.message)));
        Some(module)
    } else {
        let syntax = parse.errors().iter().map(|e| (e.range, e.message.clone()));
        errors.extend(syntax);
        None
    };
    (module.filter(|_| errors.is_empty()), errors)
}

/// One file of a program: its main module (a module file, or a project
/// file holding the main module's code) or another module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// The module's name: `Main` for the main module.
    pub name: String,
    /// Where it was read from, as diagnostics show it.
    pub path: PathBuf,
    pub text: String,
}

/// An error in one file of a program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// The file it is in: an index into [`Sources::files`].
    pub file: usize,
    pub range: TextRange,
    pub message: String,
}

/// A program's files, its main module first and its other modules in the
/// project's `Module<n>` order, with the errors found in reading them: what
/// their headers ask that FerroBASIC cannot honour, and modules that
/// cannot be found or read.
#[derive(Debug, Clone, Default)]
pub struct Sources {
    pub files: Vec<SourceFile>,
    pub errors: Vec<Error>,
}

/// The name of every program's main module.
pub const MAIN_MODULE: &str = "Main";

impl Sources {
    /// A program of one module file (`.bas`), read already.
    pub fn module(path: &Path, text: String) -> Sources {
        let errors = file_errors(0, ferro_project::check_module(&text));
        Sources {
            files: vec![SourceFile {
                name: MAIN_MODULE.into(),
                path: path.to_path_buf(),
                text,
            }],
            errors,
        }
    }

    /// A project file's text and its other modules, read already: the
    /// project's header is checked, and each module's.
    pub fn project(path: &Path, text: String, modules: Vec<SourceFile>) -> Sources {
        let mut errors = file_errors(0, ferro_project::check_project_with_modules(&text));
        for (i, module) in modules.iter().enumerate() {
            errors.extend(file_errors(
                i + 1,
                ferro_project::check_module(&module.text),
            ));
        }
        let main = SourceFile {
            name: MAIN_MODULE.into(),
            path: path.to_path_buf(),
            text,
        };
        Sources {
            files: std::iter::once(main).chain(modules).collect(),
            errors,
        }
    }

    /// The project file `text`, read already from `path`, and every module
    /// it names, read now (`docs/spec/project-files.md`, "Reading a
    /// project"): the project file itself is not read again. A module that
    /// cannot be found or read is an error at its line of the project file.
    /// A project file with no header is an error in it, and names no
    /// module.
    pub fn load_project(path: &Path, text: String) -> Sources {
        let Ok(project) = ferro_project::load_text(path, &text) else {
            return Sources::project(path, text, Vec::new());
        };
        let modules = project
            .modules
            .iter()
            .map(|module| SourceFile {
                name: module.reference.name().to_string(),
                path: module.path.clone(),
                text: module.text.to_string(),
            })
            .collect();
        let mut sources = Sources::project(path, text, modules);
        // Among the project header's errors, in the order of their lines.
        sources.errors.extend(file_errors(0, project.problems));
        sources.errors.sort_by_key(|e| (e.file, e.range.start()));
        sources
    }

    /// The program's main module: its project file, or its module file.
    pub fn main(&self) -> &SourceFile {
        &self.files[0]
    }
}

fn file_errors(file: usize, problems: Vec<ferro_project::Problem>) -> Vec<Error> {
    problems
        .into_iter()
        .map(|p| Error {
            file,
            range: TextRange::empty(TextSize::try_from(p.offset).unwrap_or_default()),
            message: p.message,
        })
        .collect()
}

/// Parses and type-checks a program: its errors follow those of
/// [`Sources::errors`], and the module comes back only when there is none.
/// Type checking runs only when no file has a syntax error.
pub fn check_program(sources: &Sources) -> (Option<ferro_hir::Module>, Vec<Error>) {
    let mut errors = sources.errors.clone();
    let parses: Vec<_> = sources
        .files
        .iter()
        .map(|file| ferro_syntax::parse(&file.text))
        .collect();
    for (file, parse) in parses.iter().enumerate() {
        errors.extend(parse.errors().iter().map(|e| Error {
            file,
            range: e.range,
            message: e.message.clone(),
        }));
    }
    let syntax_ok = parses.iter().all(|p| p.errors().is_empty());
    let module = syntax_ok.then(|| {
        let roots: Vec<_> = parses.iter().map(|p| p.syntax()).collect();
        let modules: Vec<_> = sources
            .files
            .iter()
            .zip(&roots)
            .map(|(file, root)| ferro_hir::Source {
                name: &file.name,
                root,
            })
            .collect();
        let (module, diags) = ferro_hir::check_program(&modules);
        errors.extend(diags.into_iter().map(|d| Error {
            file: d.module,
            range: d.range,
            message: d.message,
        }));
        module
    });
    (module.filter(|_| errors.is_empty()), errors)
}

/// Lowers and interprets a module checked from `source`, whose header (a
/// project's) names the package, on `host`: the machine's own
/// ([`ferro_interp::Host::from_process`]) for `ferro run` and standalone
/// binaries, the recordings' settings ([`ferro_interp::Host::reference`])
/// in the harnesses.
pub fn run(
    host: &ferro_interp::Host,
    source: &str,
    module: &ferro_hir::Module,
    args: &[String],
    stdout: &mut dyn std::io::Write,
    stderr: &mut dyn std::io::Write,
) -> ferro_interp::Outcome {
    let mut program = ferro_mir::lower(module);
    program.package = ferro_project::package(source);
    ferro_interp::run_on(host, &program, args, stdout, stderr)
}

pub use ferro_interp::Host;

/// Gives `command`, which runs `ferro` or a standalone binary on a
/// conformance test, the settings of the recordings (owner decision OD5,
/// `docs/compatibility-testing.md`, "Machine-dependent values"): UTC,
/// `en-US`, `FERRO_TEST_ENV=b4x` and no `FERRO_TEST_UNSET`. Names are
/// removed whatever their case, as the program matches them so.
pub fn use_reference_settings(command: &mut std::process::Command) -> &mut std::process::Command {
    use ferro_interp::host::{REFERENCE_ENV, REFERENCE_UNSET};
    let names = REFERENCE_ENV
        .iter()
        .map(|(k, _)| *k)
        .chain(REFERENCE_UNSET.iter().copied());
    let names: Vec<&str> = names.collect();
    for (key, _) in std::env::vars_os() {
        let key = key.to_string_lossy();
        if names.iter().any(|n| n.eq_ignore_ascii_case(&key)) {
            command.env_remove(key.as_ref());
        }
    }
    for name in REFERENCE_UNSET {
        command.env_remove(name);
    }
    for (key, value) in REFERENCE_ENV {
        command.env(key, value);
    }
    command
}

/// A process exit status from an `ExitApplication2` code: the low 8 bits,
/// as POSIX shells see a JVM exit code.
pub fn exit_status(code: i32) -> u8 {
    (code & 0xff) as u8
}
