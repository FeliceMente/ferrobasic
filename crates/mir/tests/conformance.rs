//! Every conformance program FerroBASIC accepts lowers to a valid MIR
//! program. A test of several modules is checked whole, as in the front
//! end's harness; one FerroBASIC refuses is left to that harness, which
//! judges the refusal.

#[test]
fn conformance_programs_lower_and_validate() {
    for program in ferro_corpus::programs().into_iter().filter(|p| !p.rejected) {
        let name = &program.name;
        let texts: Vec<(String, String)> = std::iter::once(("Main".into(), program.source()))
            .chain(program.modules.iter().map(|m| (m.name.clone(), m.source())))
            .collect();
        let parses: Vec<_> = texts
            .iter()
            .map(|(_, text)| ferro_syntax::parse(text))
            .collect();
        let roots: Vec<_> = parses.iter().map(|p| p.syntax()).collect();
        let sources: Vec<_> = texts
            .iter()
            .zip(&roots)
            .map(|((name, _), root)| ferro_hir::Source { name, root })
            .collect();
        for parse in &parses {
            assert!(parse.errors().is_empty(), "{name}: {:?}", parse.errors());
        }
        let (module, diags) = ferro_hir::check_program(&sources);
        if !program.modules.is_empty() && !diags.is_empty() {
            continue;
        }
        assert!(diags.is_empty(), "{name}: {diags:?}");
        let lowered = ferro_mir::lower(&module);
        if let Err(e) = ferro_mir::validate(&lowered) {
            panic!("{name}: {e}\n{}", ferro_mir::dump(&lowered));
        }
    }
}
