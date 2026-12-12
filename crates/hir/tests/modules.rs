//! Programs of several modules: the module table (`docs/spec/level1.md`,
//! "Modules").

use ferro_hir::hir::{ExprKind, Literal, StmtKind};
use ferro_hir::{Diagnostic, Module, Source, check_program};

const HEADER: &str = "B4J=true\nGroup=Default Group\nModulesStructureVersion=1\n\
                      Type=StaticCode\nVersion=10\n@EndOfDesignText@\n";

/// Checks a main module and other code modules, each `(name, code)`; the
/// other modules get a module header.
fn check(main: &str, others: &[(&str, &str)]) -> (Module, Vec<Diagnostic>) {
    let mut texts = vec![main.to_string()];
    texts.extend(others.iter().map(|(_, code)| format!("{HEADER}{code}")));
    let parses: Vec<_> = texts.iter().map(|t| ferro_syntax::parse(t)).collect();
    for parse in &parses {
        assert!(parse.errors().is_empty(), "{:?}", parse.errors());
    }
    let roots: Vec<_> = parses.iter().map(|p| p.syntax()).collect();
    let names: Vec<&str> = std::iter::once("Main")
        .chain(others.iter().map(|(name, _)| *name))
        .collect();
    let sources: Vec<Source> = names
        .iter()
        .zip(&roots)
        .map(|(name, root)| Source { name, root })
        .collect();
    check_program(&sources)
}

fn main_with(body: &str, rest: &str) -> String {
    format!(
        "Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\n{body}\nEnd Sub\n{rest}"
    )
}

fn messages(diags: &[Diagnostic]) -> Vec<String> {
    diags.iter().map(|d| d.message.clone()).collect()
}

fn ok(main: &str, others: &[(&str, &str)]) -> Module {
    let (module, diags) = check(main, others);
    assert!(
        diags.is_empty(),
        "unexpected diagnostics: {:?}",
        messages(&diags)
    );
    module
}

/// The one diagnostic of a program, which must contain `fragment`.
fn refused(main: &str, others: &[(&str, &str)], fragment: &str) -> Diagnostic {
    let (_, diags) = check(main, others);
    assert_eq!(diags.len(), 1, "{:?}", messages(&diags));
    assert!(
        diags[0].message.contains(fragment),
        "{:?} does not contain {fragment:?}",
        diags[0].message
    );
    diags[0].clone()
}

const MODULE2: &str = "Sub Process_Globals\n\tPublic X As Int = 5\n\tDim D As Int = 8\n\t\
                       Private P As Int = 7\n\tType Pt (X As Int)\nEnd Sub\n\n\
                       Sub F (n As Int) As Int\n\tReturn n + X\nEnd Sub\n\n\
                       Private Sub G\nEnd Sub\n\nPublic Sub H\nEnd Sub\n";

#[test]
fn a_module_is_reached_through_its_name() {
    let main = main_with(
        "Log(Module2.X)\nLog(module2.d)\nLog(Module2.F(1))\nModule2.H\nDim p As Pt\nLog(p)",
        "",
    );
    let module = ok(&main, &[("Module2", MODULE2)]);
    let names: Vec<&str> = module.modules.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["Main", "Module2"]);
    assert!(module.modules.iter().all(|m| m.process_globals.is_some()));
    assert_eq!(module.records[0].module, 1);
    let f = module.subs.iter().find(|s| s.name == "F").unwrap();
    assert_eq!(f.module, 1);
    let app = module.sub(module.app_start.unwrap());
    assert_eq!(app.module, 0);
    assert!(
        matches!(&app.body[3].kind, StmtKind::Expr(e) if matches!(e.kind, ExprKind::Call { .. }))
    );
}

#[test]
fn each_module_has_its_own_names() {
    let main = "Sub Process_Globals\n\tPublic X As String\nEnd Sub\n\n\
                Sub AppStart (Args() As String)\n\tF\n\tModule2.F(2)\nEnd Sub\n\n\
                Sub F\nEnd Sub\n";
    ok(main, &[("Module2", MODULE2)]);
    // Another module reads the main module's variables.
    let other = "Sub Process_Globals\n\tLog(Main.X)\nEnd Sub\n\nSub F (n As Int)\nEnd Sub\n";
    ok(main, &[("Module2", other)]);
}

#[test]
fn private_members_are_unknown_to_other_modules() {
    refused(
        &main_with("Log(Module2.P)", ""),
        &[("Module2", MODULE2)],
        "`Module2` has no member `P` for other modules: it is Private",
    );
    refused(
        &main_with("Module2.G", ""),
        &[("Module2", MODULE2)],
        "`G` is a Private Sub",
    );
    refused(
        &main_with("Module2.Missing", ""),
        &[("Module2", MODULE2)],
        "`Module2` has no member `Missing`",
    );
}

#[test]
fn a_sub_of_another_module_needs_its_name() {
    refused(
        &main_with("Log(F(1))", ""),
        &[("Module2", MODULE2)],
        "`F` is not declared",
    );
}

#[test]
fn a_type_is_named_without_its_module() {
    refused(
        &main_with("Dim p As Module2.Pt", ""),
        &[("Module2", MODULE2)],
        "unknown type `Module2`",
    );
}

#[test]
fn a_module_name_alone_is_null_for_log() {
    let main = main_with(
        "Log(Module2)",
        "\nSub Module2 As Int\n\tReturn 9\nEnd Sub\n",
    );
    let module = ok(&main, &[("Module2", MODULE2)]);
    let app = module.sub(module.app_start.unwrap());
    let StmtKind::Expr(log) = &app.body[0].kind else {
        panic!("{:?}", app.body[0].kind)
    };
    let ExprKind::Builtin { args, .. } = &log.kind else {
        panic!("{log:?}")
    };
    let mut arg = &args[0];
    while let ExprKind::Convert(inner) = &arg.kind {
        arg = inner;
    }
    assert!(
        matches!(arg.kind, ExprKind::Literal(Literal::Null)),
        "{arg:?}"
    );
    for body in ["Dim o As Object = Module2", "Module2", "Log(Module2(1))"] {
        refused(
            &main_with(body, ""),
            &[("Module2", MODULE2)],
            "`Module2` is a module: whether its name",
        );
    }
}

#[test]
fn a_parameter_hides_a_module_but_a_local_cannot() {
    ok(
        &main_with("", "\nSub Show (Module2 As Int)\n\tLog(Module2)\nEnd Sub\n"),
        &[("Module2", MODULE2)],
    );
    refused(
        &main_with("Dim module2 As Int = 7", ""),
        &[("Module2", MODULE2)],
        "a variable cannot have the name of a module",
    );
    refused(
        &main_with("For Module2 = 1 To 2\nNext", ""),
        &[("Module2", MODULE2)],
        "is not known yet",
    );
    refused(
        &main_with(
            "",
            "\nSub Show (Module2 As Int)\n\tLog(Module2.X)\nEnd Sub\n",
        ),
        &[("Module2", MODULE2)],
        "the variable hides the module before a `.` is not known yet",
    );
}

#[test]
fn what_no_recording_settles_is_refused() {
    let module2 = &[("Module2", MODULE2)];
    for (body, fragment) in [
        (
            "Module2.X = 1",
            "whether this module may assign it is not known yet",
        ),
        (
            "Module2.Process_Globals",
            "whether another module may call it is not known yet",
        ),
        ("Main.F", "`Main` is this module"),
    ] {
        refused(&main_with(body, "\nSub F\nEnd Sub\n"), module2, fragment);
    }
    let consts =
        "Sub Process_Globals\n\tPublic Const C As Int = 1\n\tFor I = 1 To 2\n\tNext\nEnd Sub\n";
    refused(
        &main_with("Log(Module2.C)", ""),
        &[("Module2", consts)],
        "`C` is a `Const` of `Module2`",
    );
    refused(
        &main_with("Log(Module2.I)", ""),
        &[("Module2", consts)],
        "`I` is declared by a loop or an assignment of `Module2`",
    );
    let calls_main = "Sub Process_Globals\nEnd Sub\n\nSub S\n\tMain.AppStart(Null)\nEnd Sub\n";
    refused(
        &main_with("", ""),
        &[("Module2", calls_main)],
        "is called when the program starts",
    );
    let named = "Sub Process_Globals\n\tPublic Main As Int\n\tType Module2 (A As Int)\nEnd Sub\n";
    let (_, diags) = check(&main_with("", ""), &[("Module2", named)]);
    assert_eq!(
        messages(&diags),
        [
            "`Main` is a module: whether a module variable may have its name is not known yet, \
             so use another name",
            "`Module2` is a module: whether a Type may have its name is not known yet, so use \
             another name",
        ]
    );
    let twice = "Sub Process_Globals\n\tType Pt (Y As Int)\nEnd Sub\n";
    let d = refused(
        &main_with("", ""),
        &[("Module2", MODULE2), ("Module3", twice)],
        "`Pt` is a Type of another module too",
    );
    assert_eq!(d.module, 2);
}

#[test]
fn a_code_module_needs_process_globals_at_its_code() {
    let d = refused(
        &main_with("Module2.Hello", ""),
        &[("Module2", "'Static code module\nSub Hello\nEnd Sub\n")],
        "missing `Sub Process_Globals`: every code module needs one",
    );
    assert_eq!(d.module, 1);
    assert_eq!(usize::from(d.range.start()), HEADER.len());
}

#[test]
fn app_start_is_an_ordinary_sub_of_another_module() {
    let module2 = "Sub Process_Globals\nEnd Sub\n\nSub AppStart\n\tLog(1)\nEnd Sub\n";
    let module = ok(
        &main_with("Log(Module2.AppStart)", ""),
        &[("Module2", module2)],
    );
    let other = module
        .subs
        .iter()
        .find(|s| s.module == 1 && s.name == "AppStart")
        .unwrap();
    assert_eq!(other.ret, ferro_hir::Ty::String);
}

#[test]
fn diagnostics_name_their_module() {
    let (_, diags) = check(
        &main_with("Log(Undeclared)", ""),
        &[("Module2", "Sub Process_Globals\n\tLog(Missing)\nEnd Sub\n")],
    );
    let modules: Vec<usize> = diags.iter().map(|d| d.module).collect();
    assert_eq!(modules, [0, 1], "{:?}", messages(&diags));
}

#[test]
fn a_class_module_is_refused_where_it_is_named() {
    let person = "Sub Class_Globals\nEnd Sub\n\nPublic Sub Initialize\nEnd Sub\n";
    let (_, diags) = check(
        &main_with("Dim p As Person\nLog(Person.Initialize)", ""),
        &[("Person", person)],
    );
    let found: Vec<(usize, String)> = diags
        .iter()
        .map(|d| (d.module, d.message.clone()))
        .collect();
    assert_eq!(
        found,
        [
            (
                0,
                "`Person` is a class module: classes arrive at Level 1".to_string()
            ),
            (
                0,
                "`Person` is a class module: classes arrive at Level 1".to_string()
            ),
            (
                1,
                "classes (`Class_Globals`) are not supported at Level 0: they arrive at Level 1"
                    .to_string()
            ),
        ]
    );
}
