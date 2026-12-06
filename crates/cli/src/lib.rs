//! The steps `ferro` runs a program with, shared with `ferro-difftest` so
//! that its `interp` target behaves exactly as `ferro run`: what is
//! printed, and how, stays in the `ferro` binary.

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
