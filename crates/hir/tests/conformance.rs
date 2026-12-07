//! The front end on every conformance test: a program FerroBASIC accepts
//! must parse and type-check without diagnostics, and one it rejects (a
//! negative test, or `ferro_rejects = true`, also on a recorded test of a
//! later level) must get at least one error. A test of several modules is
//! checked whole, its main module first and its others in name order, as
//! the project the recorder builds from it names them. A refusal is judged
//! by the corpus's one rule ([`ferro_corpus::Program::refusal`]): only a
//! wrong one fails here.

use ferro_corpus::Refusal;

#[test]
fn conformance_corpus_type_checks() {
    let mut failures = Vec::new();
    for program in ferro_corpus::programs() {
        let texts: Vec<(String, String)> = std::iter::once(("Main".into(), program.source()))
            .chain(program.modules.iter().map(|m| (m.name.clone(), m.source())))
            .collect();
        let parses: Vec<_> = texts
            .iter()
            .map(|(_, text)| ferro_syntax::parse(text))
            .collect();
        // Each error's message, and where it is.
        let mut errors: Vec<(String, String)> = texts
            .iter()
            .zip(&parses)
            .flat_map(|((name, _), p)| {
                p.errors()
                    .iter()
                    .map(move |e| (e.message.clone(), name.clone()))
            })
            .collect();
        if errors.is_empty() {
            let roots: Vec<_> = parses.iter().map(|p| p.syntax()).collect();
            let sources: Vec<_> = texts
                .iter()
                .zip(&roots)
                .map(|((name, _), root)| ferro_hir::Source { name, root })
                .collect();
            let (_, diags) = ferro_hir::check_program(&sources);
            errors.extend(diags.into_iter().map(|d| {
                let (name, text) = &texts[d.module];
                let line = text[..usize::from(d.range.start())].lines().count();
                (d.message, format!("{name} line {line}"))
            }));
        }
        let shown = || {
            let all: Vec<String> = errors.iter().map(|(m, at)| format!("{at}: {m}")).collect();
            all.join("; ")
        };
        match errors.first() {
            Some((first, _)) => {
                if let Refusal::Wrong(why) = program.refusal(first) {
                    failures.push(format!("{}: {why}; {}", program.name, shown()));
                }
            }
            None if program.rejected => {
                failures.push(format!("{}: accepted, but must be rejected", program.name));
            }
            None => {}
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
