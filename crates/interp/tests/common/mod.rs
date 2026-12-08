//! What the interpreter's integration tests share.

// Each test file uses its own part of it.
#![allow(dead_code)]

use ferro_interp::Outcome;

/// Parses, checks, lowers and runs `source`, which must compile cleanly;
/// returns stdout and the outcome.
pub fn run(source: &str) -> (String, Outcome) {
    run_on(&ferro_interp::Host::from_process(), source)
}

/// [`run`] on `host`.
pub fn run_on(host: &ferro_interp::Host, source: &str) -> (String, Outcome) {
    let parse = ferro_syntax::parse(source);
    assert!(parse.errors().is_empty(), "{:?}", parse.errors());
    let (module, diags) = ferro_hir::check(&parse.syntax());
    assert!(diags.is_empty(), "{diags:?}");
    let program = ferro_mir::lower(&module);
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let outcome = ferro_interp::run_on(host, &program, &[], &mut stdout, &mut stderr);
    (String::from_utf8(stdout).unwrap(), outcome)
}

/// A main module whose `AppStart` runs `body`, with the empty
/// `Process_Globals` every main module needs.
pub fn app_start(body: &str) -> String {
    format!("Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\n{body}\nEnd Sub\n")
}
