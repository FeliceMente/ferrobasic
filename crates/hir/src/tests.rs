use crate::hir::*;
use crate::{Module, Ty, check};

fn module(text: &str) -> (Module, Vec<String>) {
    let parse = ferro_syntax::parse(text);
    assert!(
        parse.errors().is_empty(),
        "syntax errors: {:?}",
        parse.errors()
    );
    let (module, diags) = check(&parse.syntax());
    (module, diags.into_iter().map(|d| d.message).collect())
}

/// A program whose `AppStart` body is `body`.
fn program(body: &str) -> String {
    format!("Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\n{body}\nEnd Sub\n")
}

fn ok(text: &str) -> Module {
    let (module, diags) = module(text);
    assert!(diags.is_empty(), "unexpected diagnostics: {diags:?}");
    module
}

fn errors(text: &str) -> Vec<String> {
    let (_, diags) = module(text);
    assert!(!diags.is_empty(), "expected diagnostics");
    diags
}

fn has(diags: &[String], fragment: &str) -> bool {
    diags.iter().any(|d| d.contains(fragment))
}

fn app_start(module: &Module) -> &Sub {
    module.sub(module.app_start.unwrap())
}

/// The value of the last assignment or Dim in `AppStart`.
fn last_value(module: &Module) -> Expr {
    app_start(module)
        .body
        .iter()
        .rev()
        .find_map(|s| match &s.kind {
            StmtKind::Assign { value, .. } => Some(value.clone()),
            StmtKind::Dim {
                init: DimInit::Value(value),
                ..
            } => Some(value.clone()),
            _ => None,
        })
        .expect("no assignment")
}

/// A compact rendering of an expression: `conv(Int->Double, 1)` etc.
fn show(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Literal(Literal::Int(i)) => i.to_string(),
        ExprKind::Literal(Literal::Long(i)) => format!("{i}L"),
        ExprKind::Literal(Literal::Double(d)) => format!("{d:?}"),
        ExprKind::Literal(Literal::String(s)) => format!("{s:?}"),
        ExprKind::Literal(lit) => format!("{lit:?}"),
        ExprKind::Var(_) => "var".into(),
        ExprKind::Convert(inner) => format!("conv({}->{}, {})", inner.ty, e.ty, show(inner)),
        ExprKind::Held(inner) => format!("held({})", show(inner)),
        ExprKind::Neg(inner) => format!("-{}", show(inner)),
        ExprKind::Arith(op, l, r) => format!("{op:?}:{}({}, {})", e.ty, show(l), show(r)),
        ExprKind::Concat(l, r) => format!("concat({}, {})", show(l), show(r)),
        ExprKind::Compare(op, kind, l, r) => format!("{op:?}:{kind:?}({}, {})", show(l), show(r)),
        ExprKind::Logic(op, l, r) => format!("{op:?}({}, {})", show(l), show(r)),
        ExprKind::Builtin { builtin, .. } => format!("{builtin:?}"),
        other => format!("{other:?}"),
    }
}

#[test]
fn sample_program_resolves() {
    let module = ok(&std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/conformance/level0/prices_map.bas"
    ))
    .unwrap());
    assert_eq!(module.globals.len(), 1);
    assert_eq!(module.globals[0].ty, Ty::Map);
    assert!(module.process_globals.is_some());
    // `Total = Total + Prices.Get(K)`: the Object from Get becomes a Double.
    let sum = app_start(&module)
        .body
        .iter()
        .find_map(|s| match &s.kind {
            StmtKind::ForEach { body, element, .. } => {
                assert_eq!(*element, Ty::Object);
                match &body[0].kind {
                    StmtKind::Assign { value, .. } => Some(value.clone()),
                    _ => None,
                }
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(show(&sum), "Add:Double(var, conv(Object->Double, MapGet))");
}

#[test]
fn implicit_conversions_are_explicit() {
    assert_eq!(
        show(&last_value(&ok(&program("Dim d As Double = 1")))),
        "conv(Int->Double, 1)"
    );
    assert_eq!(
        show(&last_value(&ok(&program("Dim s As String = \"n = \" & 5")))),
        "concat(\"n = \", conv(Int->String, 5))"
    );
    assert_eq!(
        show(&last_value(&ok(&program("Dim i As Int = \"12\"")))),
        "conv(String->Int, \"12\")"
    );
}

#[test]
fn any_value_converts_to_string() {
    ok(&program(
        "Try
  Log(1)
Catch
  Log(LastException)
  Log(\"error: \" & LastException)
End Try",
    ));
}

#[test]
fn arithmetic_types() {
    let m = ok(&program(
        "Dim a As Int = 55\nDim b As Int = 10\nDim d As Double = a / b",
    ));
    assert_eq!(
        show(&last_value(&m)),
        "Div:Double(conv(Int->Double, var), conv(Int->Double, var))"
    );
    let m = ok(&program("Dim a As Int = 1\nDim l As Long = a * 2"));
    assert_eq!(show(&last_value(&m)), "conv(Int->Long, Mul:Int(var, 2))");
    let m = ok(&program("Dim x As Long = 3000000000"));
    assert_eq!(show(&last_value(&m)), "3000000000L");
    let m = ok(&program("Dim h As Int = 0xFF000000"));
    assert_eq!(show(&last_value(&m)), "-16777216");
}

#[test]
fn comparisons() {
    let m = ok(&program("Dim b As Boolean = 1 < 2.5"));
    assert_eq!(
        show(&last_value(&m)),
        "Lt:Numeric(conv(Int->Double, 1), 2.5)"
    );
    let m = ok(&program("Dim b As Boolean = \"a\" = \"b\""));
    assert_eq!(show(&last_value(&m)), "Eq:String(\"a\", \"b\")");
    let m = ok(&program("Dim L As List\nDim b As Boolean = L = Null"));
    assert!(show(&last_value(&m)).starts_with("Eq:Object("));
}

#[test]
fn comparison_chains_are_refused() {
    // B4J parses one comparison, then expects what follows it (recorded:
    // `chained_comparison_less`, `chained_comparison_equal`).
    for chain in ["1 < 2 < 3", "1 = 2 = False", "1 = 2 < 3"] {
        let d = errors(&program(&format!("Dim b As Boolean = {chain}")));
        assert_eq!(
            d,
            ["comparisons cannot be chained: put one of them in parentheses"],
            "{chain}"
        );
    }
    // In parentheses, or assigning one comparison, is fine.
    ok(&program("Dim b As Boolean = (1 = 2) = False"));
    ok(&program("Dim b As Boolean\nDim n As Int = 1\nb = n = 1"));
}

#[test]
fn ordering_compares_numbers() {
    // A String operand is parsed as a number (recorded:
    // `string_compare_less`, `mixed_compare_string_left`).
    let m = ok(&program("Dim b As Boolean = \"a\" < \"b\""));
    assert_eq!(
        show(&last_value(&m)),
        "Lt:Numeric(conv(String->Double, \"a\"), conv(String->Double, \"b\"))"
    );
    let m = ok(&program("Dim b As Boolean = \"10\" > 9"));
    assert!(show(&last_value(&m)).starts_with("Gt:Numeric("));
    // `=` still lets the left operand decide.
    let m = ok(&program("Dim b As Boolean = \"10.0\" = 10"));
    assert!(show(&last_value(&m)).starts_with("Eq:String("));
    // A Char does not convert to a number (recorded: `char_string_compare`).
    for other in ["\"B\"", "c"] {
        let d = errors(&program(&format!(
            "Dim c As Char = \"A\"\nDim b As Boolean = c < {other}"
        )));
        assert!(has(&d, "a Char cannot be compared with `<`"), "{d:?}");
    }
    // A number `=` Null converts the Null as text, `"null"` (recorded:
    // `null_number_compare`), and so does `<` next to an Int or a String,
    // on either side (recording run 24: `number_less_null` and the
    // others); `>` is not recorded.
    let m = ok(&program("Dim n As Int\nDim b As Boolean = n = Null"));
    assert!(show(&last_value(&m)).starts_with("Eq:Numeric("));
    for expr in ["n < Null", "Null < n", "s < Null", "Null < s"] {
        let m = ok(&program(&format!(
            "Dim n As Int\nDim s As String = \"0\"\nDim b As Boolean = {expr}"
        )));
        assert!(show(&last_value(&m)).starts_with("Lt:Numeric("), "{expr}");
    }
    let d = errors(&program("Dim n As Int\nDim b As Boolean = n > Null"));
    assert!(
        has(
            &d,
            "`Null` compared with Int with `>`: whether this builds is not known yet"
        ),
        "{d:?}"
    );
    // `b = Null` and `c = Null` convert the Null as an Object, `Null = x`
    // is its own kind (recording run 24); `<>` is not recorded.
    for (expr, shown) in [("x = Null", "Eq:Boolean("), ("Null = x", "Eq:NullLeft(")] {
        let m = ok(&program(&format!(
            "Dim x As Boolean\nDim b As Boolean = {expr}"
        )));
        assert!(show(&last_value(&m)).starts_with(shown), "{expr}");
    }
    let m = ok(&program(
        "Dim x As Char = \"c\"\nDim b As Boolean = x = Null",
    ));
    assert!(show(&last_value(&m)).starts_with("Eq:Char("));
    let m = ok(&program("Dim x As Int\nDim b As Boolean = Null = x"));
    assert!(show(&last_value(&m)).starts_with("Eq:NullLeft("));
    let d = errors(&program("Dim x As Boolean\nDim b As Boolean = x <> Null"));
    assert!(has(&d, "not known yet"), "{d:?}");
    // So do a `Double` and a `Long` (recorded: `double_eq_null`,
    // `long_eq_null`).
    for ty in ["Double", "Long"] {
        let m = ok(&program(&format!(
            "Dim n As {ty}\nDim b As Boolean = n = Null"
        )));
        assert!(show(&last_value(&m)).starts_with("Eq:Numeric("));
    }
    // So do the other number types (recorded: `number_types_eq_null`);
    // `Null` on the left stays refused.
    for ty in ["Float", "Short", "Byte"] {
        for (op, shown) in [("=", "Eq:Numeric("), ("<>", "Ne:Numeric(")] {
            let m = ok(&program(&format!(
                "Dim n As {ty}\nDim b As Boolean = n {op} Null"
            )));
            assert!(show(&last_value(&m)).starts_with(shown), "{ty} {op}");
        }
    }
    let d = errors(&program("Dim n As Float\nDim b As Boolean = Null = n"));
    assert!(has(&d, "not known yet"), "{d:?}");
    // A Boolean does not convert to a number either (recorded:
    // `boolean_less`), next to a String too.
    for expr in ["\"a\" < True", "True > \"a\"", "False < True"] {
        let d = errors(&program(&format!("Dim b As Boolean = {expr}")));
        assert!(
            has(&d, "a Boolean cannot be compared with `<`"),
            "{expr}: {d:?}"
        );
    }
    // A Char `=` an Int converts the Int to a Char, the first character of
    // its text (recorded: `char_number_compare`), and so does a Long, a
    // Short, a Byte and a Double (recorded: `char_eq_long`,
    // `char_eq_double`); a Float through its object's text, `1.0E-5`
    // (recorded: `char_eq_float`). The other way round is refused
    // (recorded: `number_eq_char`).
    let m = ok(&program("Dim c As Char = \"A\"\nDim b As Boolean = c = 65"));
    assert_eq!(
        show(&last_value(&m)),
        "Eq:Char(var, conv(String->Char, conv(Object->String, conv(Int->Object, 65))))"
    );
    for ty in ["Long", "Short", "Byte", "Double"] {
        let m = ok(&program(&format!(
            "Dim c As Char = \"A\"\nDim n As {ty}\nDim b As Boolean = c = n"
        )));
        let shown = format!(
            "Eq:Char(var, conv(String->Char, conv(Object->String, conv({ty}->Object, var))))"
        );
        assert_eq!(show(&last_value(&m)), shown);
    }
    let m = ok(&program(
        "Dim c As Char = \"A\"\nDim f As Float\nDim b As Boolean = c = f",
    ));
    assert_eq!(
        show(&last_value(&m)),
        "Eq:Char(var, conv(String->Char, conv(Object->String, conv(Float->Object, var))))"
    );
    let d = errors(&program("Dim c As Char = \"A\"\nDim b As Boolean = 65 = c"));
    assert!(has(&d, "cannot compare"), "{d:?}");
    // An Object next to a String with `<` is parsed as a number too
    // (recorded: `string_less_object`).
    for expr in ["\"10\" < o", "o >= \"10\""] {
        let m = ok(&program(&format!(
            "Dim o As Object = \"5\"\nDim b As Boolean = {expr}"
        )));
        assert!(show(&last_value(&m)).contains(":Numeric("), "{expr}");
    }
}

#[test]
fn locals_are_hoisted_to_the_whole_sub() {
    let m = ok(&program(
        "For i = 1 To 3\n  If i = 2 Then\n    Dim inner As String = \"x\"\n  End If\nNext\nLog(inner)",
    ));
    let names: Vec<&str> = app_start(&m)
        .locals
        .iter()
        .map(|v| v.name.as_str())
        .collect();
    // In source order: the counter comes first.
    assert_eq!(names, ["Args", "i", "inner"]);
    assert_eq!(app_start(&m).locals[1].ty, Ty::Int);
}

#[test]
fn declaration_forms() {
    let m = ok(&program(
        "Dim a = 1, b = 2 As Int\nPrivate i, j As Long\nDim s\nDim m(3, 4) As Double\nDim days() As String = Array As String(\"x\")",
    ));
    let types: Vec<String> = app_start(&m)
        .locals
        .iter()
        .map(|v| v.ty.to_string())
        .collect();
    assert_eq!(
        types,
        [
            "String()",
            "Int",
            "Int",
            "Long",
            "Long",
            "String",
            "Double(,)",
            "String()"
        ]
    );
}

#[test]
fn conflicting_declarations() {
    let d = errors(&program("Dim x As Int\nDim x As String"));
    assert!(has(&d, "already declared as Int"), "{d:?}");
    ok(&program("Dim x As Int\nDim x As Int"));
}

#[test]
fn undeclared_names() {
    // An assignment declares a name nothing declared before it, as a String
    // (recorded: `undeclared_variable`); a read alone does not.
    let m = ok(&program("y = 5"));
    assert!(
        app_start(&m)
            .locals
            .iter()
            .any(|v| v.name == "y" && v.ty == Ty::String),
        "{:?}",
        app_start(&m).locals
    );
    // Not when a `Dim` or a loop declares the name anywhere in the Sub: the
    // hoisted declaration is that variable. Nor for a `Type`'s name.
    for body in [
        "x = 5\nDim x As Int\nLog(x)",
        "If False Then x = 1\nDim x As Int = 2\nLog(x)",
        "k = 5\nFor k = 1 To 2\nNext\nLog(k)",
    ] {
        let m = ok(&program(body));
        assert!(
            app_start(&m)
                .locals
                .iter()
                .all(|v| v.ty != Ty::String || v.name == "Args"),
            "{body}: {:?}",
            app_start(&m).locals
        );
    }
    let d = errors(
        "Sub Process_Globals\n  Type Point (X As Int)\nEnd Sub\nSub AppStart (Args() As String)\n  Point = 5\nEnd Sub\n",
    );
    assert!(has(&d, "`Point` is not declared"), "{d:?}");
    let d = errors(&program("Log(z)"));
    assert!(has(&d, "undeclared variable `z` is used before"), "{d:?}");
    // B4J's words for a read only where nothing assigns the name: in
    // `Process_Globals` FerroBASIC refuses the assignment of a value no
    // recording shows declaring it, and the read keeps "is not declared";
    // a call to an unknown name keeps it too.
    let d = errors(
        "Sub Process_Globals\n  z = \"x\"\n  Log(z)\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\n",
    );
    assert!(has(&d, "`z` is not declared"), "{d:?}");
    assert!(!has(&d, "undeclared variable"), "{d:?}");
    let d = errors(&program("Log(z(1))"));
    assert!(has(&d, "`z` is not declared"), "{d:?}");
    assert!(!has(&d, "undeclared variable"), "{d:?}");
}

#[test]
fn later_level_features_have_precise_messages() {
    let d = errors(&program("Sleep(100)"));
    assert!(has(&d, "Level 2"), "{d:?}");
    let d = errors(&program("Log(Sender)"));
    assert_eq!(
        d,
        ["`Sender` is not supported at Level 0: it needs events (Level 1)"]
    );
    let d = errors(&program("Log(SubExists(Null, \"x\"))"));
    let message = "`SubExists` is not supported at Level 0: it needs dynamic calls (Level 2)";
    assert_eq!(d, [message]);
    let d = errors("Sub Class_Globals\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\n");
    assert!(has(&d, "Level 1"), "{d:?}");
    let d = errors(&program("Dim b As Button"));
    assert!(has(&d, "unknown type `Button`"), "{d:?}");
    // A library type of a later level names its level; any other unknown
    // type stays an error.
    let d = errors(&program("Dim t As Timer"));
    assert_eq!(
        d,
        ["`Timer` is not supported at Level 0: it needs timers and events (Level 1)"]
    );
    let d = errors(&program("Dim rs As ResumableSub"));
    assert_eq!(
        d,
        ["`ResumableSub` is not supported at Level 0: it needs resumable subs (Level 2)"]
    );
    let d = errors(&program("Dim n As Innt"));
    assert_eq!(
        d,
        ["unknown type `Innt`: library types are not supported at Level 0"]
    );
    let d = errors("Sub AppStart (Form1 As Form, Args() As String)\nEnd Sub\n");
    assert!(has(&d, "UI apps"), "{d:?}");
    let d = errors("#If JAVA\n#End If\nSub AppStart (Args() As String)\nEnd Sub\n");
    assert!(has(&d, "#If"), "{d:?}");
}

/// Each gets one precise error, and nothing after it (#32).
#[test]
fn later_constructs_get_one_precise_error() {
    let only = |text: &str, message: &str| {
        let d = errors(text);
        assert_eq!(d, [message], "{text}");
    };
    only(
        &program("Dim o As Object = 1\nIf o Is Int Then Log(1)"),
        "type tests (`Is`) are not supported yet",
    );
    only(
        &program("Wait For (rs) Complete (Success As Boolean)"),
        "`Wait For` is not supported at Level 0: it needs resumable subs (Level 2)",
    );
    only(
        "Sub Process_Globals\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\n#If Java\npublic static void x() { }\n#End If\n",
        "inline Java (`#If Java`) is not supported at Level 0: it needs Java interop (Level 3)",
    );
}

/// `Const` declares a variable that cannot be assigned (#33).
#[test]
fn constants() {
    let module = |globals: &str, body: &str| {
        format!(
            "Sub Process_Globals\n    Type Point (X As Int)\n{globals}\nEnd Sub\nSub AppStart (Args() As String)\n{body}\nEnd Sub\nSub NewPoint As Point\n    Dim q As Point\n    q.Initialize\n    Return q\nEnd Sub\n"
        )
    };
    // Every form and type, with any value, in `Process_Globals` or a Sub;
    // the contents of a `List` or `Map` may change (recorded).
    for (globals, body) in [
        ("    Private Const Size As Int = 10", "    Log(Size)"),
        ("    Public const Size = 3 As Int", "    Log(Size)"),
        (
            "    Dim Const First = 1, Second = 2 As Int",
            "    Log(First + Second)",
        ),
        ("    Private Const Size = 10", "    Log(GetType(Size))"),
        ("    Private Const Pick As Int = Rnd(1, 2)", "    Log(Pick)"),
        (
            "    Private Const Names As List = Array(\"a\")",
            "    Names.Set(0, \"z\")",
        ),
        (
            "    Private Const Push As Int = 1",
            "    Select 1\n        Case Push\n            Log(1)\n    End Select",
        ),
        ("", "    Dim Const Size As Int = 5\n    Log(Size * 2)"),
    ] {
        ok(&module(globals, body));
    }
    // Refused (B4J: "Cannot modify Const variable.", "Const variable must
    // be set in the declaration line.", recorded).
    for (globals, body, message) in [
        (
            "    Private Const Size As Int = 10",
            "    Size = 11",
            "`Size` is a `Const`: it cannot be assigned",
        ),
        (
            "",
            "    Dim Const Size As Int = 5\n    Size = 6",
            "`Size` is a `Const`: it cannot be assigned",
        ),
        (
            "    Private Const Days() As String = Array As String(\"Mon\")",
            "    Days(0) = \"Sun\"",
            "`Days` is a `Const`: its items cannot be assigned",
        ),
        (
            "    Private Const Size As Int",
            "",
            "`Size` is a `Const`: give it its value where it is declared",
        ),
        (
            "    Dim Const First = 1, Second As Int",
            "",
            "`Second` is a `Const`: give it its value where it is declared",
        ),
    ] {
        assert_eq!(errors(&module(globals, body)), [message], "{globals}{body}");
    }
    // In `Process_Globals`, an `Int` declared by a `Const` and by a `Dim`
    // with a value, in either order, builds (recorded).
    for globals in [
        "    Private Const Size As Int = 10\n    Private Size As Int = 3",
        "    Private Size As Int = 3\n    Private Const Size As Int = 10",
    ] {
        ok(&module(globals, "    Log(Size)"));
    }
    // Refused (B4J: "Cannot modify Const variable.", "Cannot redeclare a
    // const variable.", "Const variable must be set in the declaration
    // line.", recorded).
    let size = "    Private Const Size As Int = 10";
    for (globals, body, message) in [
        (
            size,
            "    For Size = 1 To 2\n    Next",
            "`Size` is a `Const`: a loop cannot loop over it",
        ),
        (
            size,
            "    For Each Size As Int In Array As Int(1)\n    Next",
            "`Size` is a `Const`: a loop cannot loop over it",
        ),
        (
            size,
            "    Dim Size As Int = 4",
            "`Size` is a `Const` of the module: a `Dim` cannot declare it again",
        ),
        (
            "    Private Const P As Point = NewPoint",
            "    P.X = 4",
            "`P` is a `Const`: its fields cannot be assigned",
        ),
        (
            "    Private Const A(3) As Int",
            "",
            "`A` is a `Const`: give it its value where it is declared",
        ),
    ] {
        assert_eq!(errors(&module(globals, body)), [message], "{globals}{body}");
    }
    // Not recorded: any other loop over it or declaration again of its
    // name, and whether one declared again may change.
    let open_loop = "`Size` is a `Const`: whether a loop may loop over it here is not known \
                     yet, so use another name";
    let open_again = "`Size` is a `Const`: whether another declaration may declare it again \
                      here is not known yet, so use another name";
    let open_const = "`Size` is already declared: whether a `Const` may declare it again here \
                      is not known yet, so use another name";
    let redeclared = |what: &str| {
        format!(
            "`Size` is declared both by a `Const` and by a `Dim`: whether it {what} is not \
             known yet"
        )
    };
    let dim_after = "    Private Const Size As Int = 10\n    Private Size As Int = 3";
    let after_dim = "    Private Size As Int = 3\n    Private Const Size As Int = 10";
    for (globals, body, message) in [
        (
            size,
            "    For Each Size In Array As Int(1)\n    Next",
            open_loop.to_string(),
        ),
        (
            &format!("{size}\n    For Size = 1 To 2\n    Next"),
            "",
            open_loop.to_string(),
        ),
        (
            "    Private Const Size As Double = 10",
            "    For Size = 1 To 2\n    Next",
            open_loop.to_string(),
        ),
        (
            "",
            "    Dim Const Size As Int = 5\n    For Size = 1 To 2\n    Next",
            open_loop.to_string(),
        ),
        (size, "    Dim Size As Int", open_again.to_string()),
        // Pairs of other types than recorded.
        (
            "    Private Const Size As Double = 1\n    Private Size As Double = 2",
            "",
            open_again.to_string(),
        ),
        (
            "    Private Const Size As String = \"a\"\n    Private Const Size As String = \"b\"",
            "",
            "`Size` is already declared: whether a `Const` may declare it again here is not \
             known yet, so use another name"
                .to_string(),
        ),
        (
            &format!("{dim_after}\n    Private Size As Int = 4"),
            "",
            redeclared("may be declared again"),
        ),
        (
            &format!("{after_dim}\n    Private Const Size As Int = 4"),
            "",
            redeclared("may be declared again"),
        ),
        (
            after_dim,
            "    Size = 5",
            "`Size` is a `Const`: it cannot be assigned".to_string(),
        ),
        // In `Process_Globals`, between the declarations or after them.
        (
            &format!("{dim_after}\n    Size = 5"),
            "",
            redeclared("may be assigned"),
        ),
        (
            after_dim,
            "    For Size = 1 To 2\n    Next",
            redeclared("may be looped over"),
        ),
        (
            dim_after,
            "    Dim Size As Int = 4",
            redeclared("may be declared again"),
        ),
        // The pair, then a loop of `Process_Globals`: open on the loop.
        (
            &format!("{dim_after}\n    For Size = 1 To 2\n    Next"),
            "",
            redeclared("may be looped over"),
        ),
        // Not declared once by a `Const` alone, as recorded: inside an `If`.
        (
            "    If True Then\n        Private Const Size As Int = 10\n    End If",
            "    Dim Size As Int = 4",
            open_again.to_string(),
        ),
        (
            "    If True Then\n        Private Const Size As Int = 10\n    End If",
            "    For Size = 1 To 2\n    Next",
            open_loop.to_string(),
        ),
        (
            "    Private Const Ps() As Point = Array As Point(NewPoint)",
            "    Ps(0).X = 4",
            "`Ps` is a `Const`: whether this part of it may be assigned is not known yet"
                .to_string(),
        ),
    ] {
        assert_eq!(errors(&module(globals, body)), [message], "{globals}{body}");
    }
    // A `Const` after two declarations is a third: open.
    assert_eq!(
        errors(&module(
            "    Private Size As Int = 3\n    Private Size As Int = 4\n    Private Const Size As Int = 10",
            ""
        )),
        [open_const]
    );
    // After a declaration again refused, the program has an error already:
    // the uses of the name are refused with no error of their own.
    for body in [
        "    Size = 5",
        "    For Size = 1 To 2\n    Next",
        "    Dim Size As Double = 4",
    ] {
        assert_eq!(
            errors(&module(
                "    Private Const Size As Double = 10\n    Private Size As Double",
                body
            )),
            [open_again],
            "{body}"
        );
    }
    // The recorded pairs build: a `Const` then a `Dim` of an `Int` or a
    // `String`, with a value or not, in an `If` too, which a Sub may then
    // assign (`const_dim_after*`); two `Const`s (`const_twice`).
    for (globals, body) in [
        (dim_after, "    Size = 5"),
        (
            "    Private Const Size As Int = 10\n    Private Size As Int",
            "    Size = 5",
        ),
        (
            "    Private Const Size As Int = 10\n    Private Size As Int = Size + 1",
            "    Log(Size)",
        ),
        (
            "    Private Const Size As Int = 10\n    If True Then\n        Private Size As Int = 3\n    End If",
            "    Log(Size)",
        ),
        (
            "    Private Const Size As String = \"a\"\n    Private Size As String = \"b\"",
            "    Size = \"c\"",
        ),
        (
            "    Private Const Size As Int = 10\n    Private Const Size As Int = 3",
            "    Log(Size)",
        ),
    ] {
        ok(&module(globals, body));
    }
    // The same answers with the Sub before `Process_Globals`, and with a
    // statement between the two declarations of `Process_Globals`.
    let sub_first = |body: &str, globals: &str| {
        format!(
            "Sub AppStart (Args() As String)\n{body}\nEnd Sub\n\nSub Process_Globals\n{globals}\nEnd Sub\n"
        )
    };
    for (body, globals, message) in [
        (
            "    Size = 5",
            after_dim,
            "`Size` is a `Const`: it cannot be assigned".to_string(),
        ),
        (
            "    Dim Size As Int = 4",
            size,
            "`Size` is a `Const` of the module: a `Dim` cannot declare it again".to_string(),
        ),
        (
            "",
            "    Private Size As Int = 3\n    Size = 4\n    Private Const Size As Int = 10",
            redeclared("may be assigned"),
        ),
        // A loop between them makes the `Const` a third declaration.
        (
            "",
            "    Private Size As Int = 3\n    For Size = 1 To 2\n    Next\n    Private Const Size As Int = 10",
            open_const.to_string(),
        ),
    ] {
        assert_eq!(
            errors(&sub_first(body, globals)),
            [message],
            "{body}{globals}"
        );
    }
    ok(&sub_first("    Size = 5", dim_after));
    // A declaration inside another block of `Process_Globals` than an `If`
    // is not the recorded pair.
    assert_eq!(
        errors(&module(
            "    Private Const Size As Int = 10\n    For i = 1 To 2\n        Private Size As Int = 3\n    Next",
            ""
        )),
        [open_again]
    );
    // After a declaration again of `Process_Globals` refused as open, a use
    // in a Sub has no error of its own, before or after it; after a `Dim`
    // of a Sub refused, a use keeps its recorded error, in any order.
    for (globals, body, other, message) in [
        (
            "    Private Const Size As Double = 10\n    Private Size As Double",
            "    Size = 5",
            "",
            open_again.to_string(),
        ),
        (
            size,
            "    Dim Size As Int = 4",
            "    Size = 5",
            "`Size` is a `Const` of the module: a `Dim` cannot declare it again".to_string(),
        ),
    ] {
        let pg = format!("Sub Process_Globals\n    Type Point (X As Int)\n{globals}\nEnd Sub\n");
        let subs = format!(
            "Sub AppStart (Args() As String)\n{body}\nEnd Sub\nSub Other\n{other}\nEnd Sub\nSub NewPoint As Point\n    Dim q As Point\n    q.Initialize\n    Return q\nEnd Sub\n"
        );
        let mut expected = vec![message];
        if !other.is_empty() {
            expected.push("`Size` is a `Const`: it cannot be assigned".to_string());
        }
        for program in [format!("{pg}{subs}"), format!("{subs}{pg}")] {
            let mut found = errors(&program);
            found.sort();
            let mut want = expected.clone();
            want.sort();
            assert_eq!(found, want, "{program}");
        }
    }
    // Nor with a loop of `Process_Globals` over it: both loops are open.
    assert_eq!(
        errors(&module(
            "    Private Const Size As Int = 10\n    For Each Size In Array As Int(1)\n    Next",
            "    For Size = 1 To 2\n    Next"
        )),
        [open_loop, open_loop]
    );
    // The recorded pair with the `Dim` first has literal values: a `Const`
    // reading the name is open.
    assert_eq!(
        errors(&module(
            "    Private Size As Int = 10\n    Private Const Size As Int = Size + 1",
            ""
        )),
        [open_const]
    );
    // The recorded field answer is for a constant of `Process_Globals`
    // declared once: a local one is open.
    assert_eq!(
        errors(&module(
            "",
            "    Private Const P As Point = NewPoint\n    P.X = 4"
        )),
        ["`P` is a `Const`: whether this part of it may be assigned is not known yet"]
    );
    // A typed `For` in a Sub over a constant refused, or asked about, has
    // no error of its own.
    assert_eq!(
        errors(&module(
            "    Private Const Size As Double = 1\n    Private Const Size As Double = 2",
            "    For Size As Double = 1 To 2\n    Next"
        )),
        [open_const]
    );
    assert_eq!(
        errors(&module(
            after_dim,
            "    For Size As Int = 1 To 2\n    Next\n    Size = 4"
        ))
        .len(),
        1
    );
    // Whether it may change is asked, or answered, once.
    assert_eq!(
        errors(&module(after_dim, "    Size = 5\n    Size = 6")),
        ["`Size` is a `Const`: it cannot be assigned"]
    );
    assert_eq!(
        errors(&module(after_dim, "    Dim Size As Int = 4\n    Size = 6")),
        [redeclared("may be declared again")]
    );
    // Another type is the clash already reported, alone.
    assert_eq!(
        errors(&module(
            "    Private Size As Int = 3\n    Private Const Size As String = \"a\"",
            ""
        )),
        ["`Size` is already declared with another type"]
    );
    assert_eq!(
        errors(
            "Sub Process_Globals\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\nSub F (X As Int)\n    Dim Const X As String = \"a\"\nEnd Sub\n"
        ),
        ["`X` is already declared as Int in this Sub"]
    );
    // The value assigned to a constant is still checked.
    assert_eq!(
        errors(&module(
            "    Private Const Size As Int = 10",
            "    Size = Foo"
        )),
        [
            "`Size` is a `Const`: it cannot be assigned",
            "undeclared variable `Foo` is used before it was assigned any value",
        ]
    );
    // Empty parentheses are no bounds: the recorded refusal.
    assert_eq!(
        errors(&module("    Dim Const A() As Int", "")),
        ["`A` is a `Const`: give it its value where it is declared"]
    );
    // A `Dim` refused for a Sub's name is not reported again.
    assert_eq!(
        errors(&module(
            "",
            "    Dim Const NewPoint As Int = 1\n    NewPoint = 2"
        )),
        ["a variable cannot have the name of a Sub: `NewPoint` is a Sub"]
    );
    // The value is converted to the constant's type, and checked.
    assert_eq!(
        errors(&module(
            "    Private Const S As Int = 1",
            "    Dim m As Map\n    m.Initialize\n    S = m"
        )),
        [
            "`S` is a `Const`: it cannot be assigned",
            "cannot convert Map to Int"
        ]
    );
    // A variable named `Const` is still a variable.
    ok(&program("Dim Const As Int = 1\nLog(Const)"));
}

/// A name declared by two `Const`s (`const_twice`): what else may change it
/// is not recorded, and the refusal names the two `Const`s, not a `Dim`.
#[test]
fn constant_declared_twice() {
    let module = |globals: &str, body: &str| {
        format!(
            "Sub Process_Globals\n    Private Const Size As Int = 10\n    Private Const Size As Int = 3\n{globals}\nEnd Sub\nSub AppStart (Args() As String)\n{body}\nEnd Sub\n"
        )
    };
    let redeclared = |what: &str| {
        format!("`Size` is declared by two `Const`s: whether it {what} is not known yet")
    };
    for (globals, body, what) in [
        ("", "    Size = 5", "may be assigned"),
        ("    Size = 5", "", "may be assigned"),
        ("", "    For Size = 1 To 2\n    Next", "may be looped over"),
        ("", "    Dim Size As Int = 4", "may be declared again"),
        ("    Private Size As Int = 4", "", "may be declared again"),
        ("    For Size = 1 To 2\n    Next", "", "may be looped over"),
    ] {
        assert_eq!(
            errors(&module(globals, body)),
            [redeclared(what)],
            "{globals}{body}"
        );
    }
}

/// The error covers `#If Java` alone, not a trailing comment or spaces.
#[test]
fn inline_java_error_covers_its_directive() {
    let text = "Sub Process_Globals\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\n  #If JAVA   ' native\nint x;\n#End If 'end\n";
    let parse = ferro_syntax::parse(text);
    assert!(parse.errors().is_empty(), "{:?}", parse.errors());
    let (_, diags) = check(&parse.syntax());
    assert_eq!(diags.len(), 1);
    assert_eq!(&text[diags[0].range], "#If JAVA");
}

#[test]
fn only_one_dimensional_arrays_convert_to_a_list() {
    ok(&program(
        "Dim a(3) As Int\nDim l As List\nl.Initialize2(a)\nl.AddAll(a)",
    ));
    let d = errors(&program(
        "Dim g(2, 3) As Int\nDim l As List\nl.Initialize2(g)",
    ));
    assert_eq!(
        d,
        [
            "an array of 2 dimensions cannot be used as a List: only a one-dimensional array converts to one"
        ]
    );
}

#[test]
fn arithmetic_next_to_concat_needs_parentheses() {
    for expr in [
        "\"x\" & 1 + 2",
        "1 + 2 & \"x\"",
        "\"x\" & 2 * 3",
        "\"x\" & 3 - 1",
        "\"x\" & -1",
        "\"x\" & 6 / 2",
        "\"x\" & 7 Mod 2",
        // Deeper in the operand.
        "\"x\" & -6 / 2",
        "\"x\" & 2 * 6 / 3",
        "2 * 3 Mod 4 & \"x\"",
        "\"x\" & (1 + 2) / 3",
        "\"a\" & 1 + 2 & \"b\"",
    ] {
        let d = errors(&program(&format!("Dim r As String = {expr}")));
        assert_eq!(d.len(), 1, "{expr}: {d:?}");
        assert!(
            d[0].contains("next to `&` needs parentheses"),
            "{expr}: {d:?}"
        );
    }
    // Parentheses, calls and comparisons are fine.
    for expr in [
        "\"x\" & (1 + 2)",
        "\"x\" & (-1)",
        "\"a\" & \"b\" = \"ab\"",
        "\"x\" & (6 / 2)",
        "\"x\" & (7 Mod 2)",
        "\"x\" & Abs(1 - 2)",
        "\"a\" & \"b\" & \"c\"",
    ] {
        ok(&program(&format!("Dim r As String = {expr}")));
    }
    // An operand over two lines gets no one-line fix to copy.
    let d = errors(&program("Dim r As String = \"x\" & 1 + _\n    2"));
    assert_eq!(d, ["`+` next to `&` needs parentheses around its operand"]);
    let d = errors(&program("Dim r As String = \"x\" & 1 + 2"));
    assert_eq!(d, ["`+` next to `&` needs parentheses: write `(1 + 2)`"]);
}

#[test]
fn missing_process_globals() {
    let d = errors("Sub AppStart (Args() As String)\nEnd Sub\n");
    assert_eq!(
        d,
        ["missing `Sub Process_Globals`: the main module needs one, even an empty one"]
    );
    let d = errors("");
    assert!(
        has(&d, "missing `Sub Process_Globals`") && has(&d, "missing `Sub AppStart"),
        "{d:?}"
    );
    // A class gets its own error, not this one.
    let d = errors("Sub Class_Globals\nEnd Sub\nPublic Sub Initialize\nEnd Sub\n");
    assert!(!has(&d, "missing `Sub Process_Globals`"), "{d:?}");
}

#[test]
fn missing_entry_point() {
    let d = errors("Sub Process_Globals\nEnd Sub\n");
    assert!(has(&d, "missing `Sub AppStart"), "{d:?}");
}

#[test]
fn members_and_builtins() {
    ok(&program(
        "Dim L As List\nL.Initialize\nL.Add(1)\nLog(L.Size & \" \" & L.Get(0))\n\
         Dim s As String = \"abc\"\nLog(s.ToUpperCase.SubString2(0, 2))\n\
         Log(Bit.And(6, 3))\nDim o As Object = 5\nDim i As Int = o.As(Int)\n\
         Dim sb As StringBuilder\nsb.Initialize\nsb.Append(\"a\").Append(\"b\")\n\
         Log(Abs(-2) & cPI & CRLF)\nLog(IIf(i > 1, \"big\", \"small\"))",
    ));
    let d = errors(&program("Dim L As List\nL.Put(1, 2)"));
    assert!(has(&d, "List has no member `Put`"), "{d:?}");
    let d = errors(&program("Dim o As Object\nLog(o.Size)"));
    assert!(has(&d, "on an Object"), "{d:?}");
    let d = errors(&program("Log(1, 2)"));
    assert!(has(&d, "expects 1 argument(s) but 2"), "{d:?}");
    let d = errors(&program("Dim m As Map\nDim x As Object = m.Keys"));
    assert!(has(&d, "only be used in `For Each`"), "{d:?}");
}

#[test]
fn subs_calls_and_returns() {
    ok(
        "Sub Process_Globals\nEnd Sub\nSub AppStart (Args() As String)\n  Log(Square(12))\n  Hello\nEnd Sub\n\
        Sub Square (x As Int) As Int\n  Return x * x\nEnd Sub\nSub Hello\n  Log(\"hi\")\nEnd Sub\n",
    );
    // `Return <value>` in a Sub without `As` builds (recorded:
    // `return_value_untyped_sub`), and its call is a String (recorded:
    // `untyped_sub_return_value_used`).
    ok(
        "Sub Process_Globals\nEnd Sub\nSub AppStart (Args() As String)\n  F\n  Log(F)\nEnd Sub\nSub F\n  Return 1\nEnd Sub\n",
    );
    // Only a Sub's was recorded: `Process_Globals` returns nothing.
    let d = errors(
        "Sub Process_Globals\n  Return 1\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\n",
    );
    assert!(has(&d, "`Process_Globals` returns nothing"), "{d:?}");
    let m = ok(
        "Sub Process_Globals\nEnd Sub\nSub AppStart (Args() As String)\n  Dim s As String = F\nEnd Sub\nSub F\nEnd Sub\n",
    );
    let f = m.subs.iter().find(|s| s.name == "F").expect("Sub F");
    assert_eq!(f.ret, Ty::String);
    // `AppStart` returns nothing.
    let d = errors(
        "Sub Process_Globals\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\nSub F\n  Dim s As String = AppStart(Null)\nEnd Sub\n",
    );
    assert!(has(&d, "does not return a value"), "{d:?}");
    let d = errors(
        "Sub Process_Globals\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\n",
    );
    assert!(has(&d, "defined twice"), "{d:?}");
}

#[test]
fn exit_and_continue_placement() {
    ok(&program(
        "Select 1\n  Case 1\n    Exit\nEnd Select\nDo While True\n  Continue\nLoop",
    ));
    let d = errors(&program("Exit"));
    assert!(has(&d, "inside a loop or a `Select`"), "{d:?}");
    let d = errors(&program("Select 1\n  Case 1\n    Continue\nEnd Select"));
    assert!(has(&d, "`Continue` must be inside a loop"), "{d:?}");
}

#[test]
fn records_and_arrays() {
    ok(
        "Sub Process_Globals\n  Type Person (Name As String, Scores(3) As Int)\nEnd Sub\n\
        Sub AppStart (Args() As String)\n  Dim p As Person\n  p.Initialize\n  p.Name = \"Ann\"\n  p.Scores(0) = 10\n\
          Dim a(2, 2) As Int\n  a(1, 1) = 5\n  Log(p.Name & a(1, 1) & a.Length)\nEnd Sub\n",
    );
    let d = errors(&program("Dim a(3) As Int\na(1, 2) = 0"));
    assert!(has(&d, "1 dimension(s) but 2"), "{d:?}");
}

#[test]
fn regex_and_matcher_members() {
    let m = ok(&program(
        "Dim m As Matcher = Regex.Matcher2(\"(a)\", Regex.CASE_INSENSITIVE, \"A\")\n\
         Dim found As Boolean = m.Find\n\
         Dim parts() As String = Regex.Split(\",\", \"a,b\")\n\
         Dim g As String = m.Group(1)",
    ));
    assert_eq!(last_value(&m).ty, Ty::String);
    // Regex is used through its members; a variable may not take its name.
    let d = errors(&program("Log(Regex)"));
    assert_eq!(
        d,
        ["`Regex` is used through its members, e.g. `Regex.IsMatch(Pattern, Text)`"]
    );
    let d = errors(&program("Log(Regex.Find(\"a\"))"));
    assert_eq!(d, ["`Regex` has no member `Find`"]);
    // What a Matcher converts to is not known yet.
    let d = errors(&program("Dim m As Matcher\nLog(m)"));
    assert_eq!(
        d,
        ["converting a Matcher to String is not supported yet: what B4J does with it is not known"]
    );
    let d = errors(&program("Dim m As Matcher\nDim o As Object = m"));
    assert!(has(&d, "converting a Matcher to Object"), "{d:?}");
    let d = errors(&program("Dim o As Object\nDim m As Matcher = o"));
    assert!(has(&d, "converting Object to a Matcher"), "{d:?}");
    // Null empties one.
    ok(&program("Dim m As Matcher = Null"));
}

#[test]
fn datetime_members_and_properties() {
    ok(&program(
        "Log(DateTime.Date(DateTime.Now) & DateTime.TicksPerDay)\n\
         DateTime.DateFormat = \"yyyy\"\nDateTime.timeformat = DateTime.DateFormat\n\
         DateTime.SetTimeZone(5.5)\nLog(DateTime.Add(0, 1, 2, 3))",
    ));
    let d = errors(&program("DateTime.Now = 5"));
    assert_eq!(d, ["cannot assign to this expression"]);
    let d = errors(&program("Log(DateTime.Tomorrow)"));
    assert_eq!(d, ["`DateTime` has no member `Tomorrow`"]);
    let d = errors(&program("Log(DateTime)"));
    assert_eq!(
        d,
        ["`DateTime` is used through its members, e.g. `DateTime.Now`"]
    );
    // Arguments convert as for any other call.
    ok(&program(
        "DateTime.DateFormat = 1.5\nLog(DateTime.GetYear(\"x\"))",
    ));
}

#[test]
fn smart_string_formatters() {
    ok(&program(
        "Dim x As Double = 2.5\nLog($\"${x} $1.2{x} $XML{\"<\"}\"$)",
    ));
    // jCore takes any Object and reads it as a Long.
    ok(&program(
        "Dim o As Object = \"0\"\nLog($\"$date{1} $Time{o} $DateTime{DateTime.Now}\"$)",
    ));
    let d = errors(&program("Log($\"$foo{1}\"$)"));
    assert!(has(&d, "unknown smart string formatter"), "{d:?}");
}

#[test]
fn for_each_requires_an_iterable() {
    let d = errors(&program("Dim n As Int\nFor Each x As Int In n\nNext"));
    assert!(has(&d, "cannot iterate over Int"), "{d:?}");
    // Without `As`, a name nothing declares is an Object (recorded:
    // `for_each_untyped_undeclared`).
    ok(&program(
        "Dim L As List\nL.Initialize\nFor Each q In L\nLog(q)\nNext",
    ));
}

#[test]
fn select_kinds() {
    let m = ok(&program(
        "Dim s As String = \"a\"\nSelect s\n  Case \"a\", \"b\"\n  Case Else\nEnd Select",
    ));
    let kind = app_start(&m).body.iter().find_map(|s| match &s.kind {
        StmtKind::Select {
            kind,
            cases,
            else_block,
            ..
        } => {
            assert_eq!(cases[0].values.len(), 2);
            assert!(else_block.is_some());
            Some(*kind)
        }
        _ => None,
    });
    // Strings match as `BA.switchObjectToInt` does, with `equals`.
    assert_eq!(kind, Some(CmpKind::Switch));
}

#[test]
fn array_initializer_is_kept() {
    let m = ok(&program(
        "Dim days() As String = Array As String(\"Mon\", \"Tue\")",
    ));
    match &app_start(&m).body[0].kind {
        StmtKind::Dim {
            init: DimInit::Value(v),
            ..
        } => {
            assert!(matches!(v.kind, ExprKind::ArrayLiteral(ref items) if items.len() == 2));
        }
        other => panic!("{other:?}"),
    }
    let d = errors(&program("Dim a() As Int = missing"));
    assert!(
        has(
            &d,
            "undeclared variable `missing` is used before it was assigned any value"
        ),
        "{d:?}"
    );
    let d = errors(&program("Dim a(3) As Int = Array As Int(1)"));
    assert!(has(&d, "cannot also have an initial value"), "{d:?}");
}

#[test]
fn too_many_dimensions_is_a_diagnostic() {
    let dims = vec!["1"; 256].join(", ");
    let d = errors(&program(&format!("Dim a({dims}) As Int\nDim s As Map = a")));
    assert!(has(&d, "at most 255 dimensions"), "{d:?}");
    let d = errors(&format!(
        "Sub Process_Globals\n  Type R (F({dims}) As Int)\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\n"
    ));
    assert!(has(&d, "at most 255 dimensions"), "{d:?}");
}

#[test]
fn record_field_bounds_see_globals() {
    ok(
        "Sub Process_Globals\n  Private n As Int = 3\n  Type Row (Items(n) As Int)\nEnd Sub\n\
        Sub AppStart (Args() As String)\nEnd Sub\n",
    );
}

#[test]
fn select_matches_like_switch_object_to_int() {
    // A String scrutinee compares with `equals`: Case 1 stays a boxed Int.
    let m = ok(&program(
        "Select \"1\"\n  Case 1\n    Log(\"one\")\nEnd Select",
    ));
    match &app_start(&m).body[0].kind {
        StmtKind::Select { kind, cases, .. } => {
            assert_eq!(*kind, CmpKind::Switch);
            assert_eq!(show(&cases[0].values[0]), "conv(Int->Object, 1)");
        }
        other => panic!("{other:?}"),
    }
    // A Char scrutinee converts its cases to Char (docs: `Select Txt.CharAt(i)`).
    let m = ok(&program(
        "Dim t As String = \"AB\"\nSelect t.CharAt(0)\n  Case \"A\", \"B\"\nEnd Select",
    ));
    let kind = app_start(&m).body.iter().find_map(|s| match &s.kind {
        StmtKind::Select { kind, .. } => Some(*kind),
        _ => None,
    });
    assert_eq!(kind, Some(CmpKind::Char));
}

#[test]
fn inline_cast_to_array_type() {
    ok(&program("Dim o As Object\nLog(o.As(String()).Length)"));
}

/// The loop variables of `Process_Globals` are module variables every Sub
/// sees and shares (recorded): an undeclared `For` counter is an Int, a
/// `For Each v As T` variable a `T`, and every declaration of a name there
/// agrees on its type.
#[test]
fn loops_in_process_globals() {
    let globals = |body: &str, app: &str| {
        format!(
            "Sub Process_Globals\n    Private Total As Int\n{body}\nEnd Sub\n\nSub AppStart (Args() As String)\n{app}\nEnd Sub\n"
        )
    };
    let global = |module: &Module, name: &str| {
        module
            .globals
            .iter()
            .find(|v| v.name == name)
            .map(|v| v.ty.clone())
    };
    let counted = "    For i = 1 To 3\n        Total = Total + i\n    Next";
    let module = ok(&globals(
        counted,
        "    Log(i)\n    For I = 1 To 2\n    Next",
    ));
    assert_eq!(global(&module, "i"), Some(Ty::Int));
    assert!(app_start(&module).locals.iter().all(|v| v.name != "I"));
    let each = "    For Each n As Int In Array As Int(1, 2)\n        Total = Total + n\n    Next";
    let module = ok(&globals(each, "    Log(n)\n    For n = 1 To 2\n    Next"));
    assert_eq!(global(&module, "n"), Some(Ty::Int));

    // A counter over a declared name is that variable; declarations of one
    // name and type are one variable, in any order (recorded).
    for (body, ty) in [
        (format!("    For n = 1 To 2\n    Next\n{each}"), Ty::Int),
        (format!("{each}\n    For n = 1 To 2\n    Next"), Ty::Int),
        (format!("{each}\n{each}"), Ty::Int),
        (format!("    Dim n As Int\n{each}"), Ty::Int),
        (format!("{each}\n    Dim n As Int"), Ty::Int),
        (
            "    Dim n As Double\n    For n = 1 To 2\n    Next".to_string(),
            Ty::Double,
        ),
        (
            "    For n = 1 To 3\n    Next\n    Dim n As Int".to_string(),
            Ty::Int,
        ),
    ] {
        let module = ok(&globals(&body, "    Log(n)"));
        assert_eq!(global(&module, "n"), Some(ty), "{body}");
    }
    for (body, message) in [
        (
            "    For n = 1 To 2\n    Next\n    For Each n As String In Array As String(\"a\")\n    Next",
            "`n` is already declared as Int in `Process_Globals`: this loop cannot declare it again as String",
        ),
        (
            "    Dim n As String\n    For Each n As Int In Array As Int(1)\n    Next",
            "`n` is already declared as String in `Process_Globals`: this loop cannot declare it again as Int",
        ),
        // In source order: a later `Dim` must agree with the loop before it.
        (
            "    For n = 1 To 3\n    Next\n    Dim n As Long",
            "`n` is already declared as Int by a loop of `Process_Globals`: this `Dim` cannot declare it again as Long",
        ),
        (
            "    For Each n As String In Array As String(\"a\")\n    Next\n    Dim n As Int",
            "`n` is already declared as String by a loop of `Process_Globals`: this `Dim` cannot declare it again as Int",
        ),
        // A counter over another type's `For Each` variable: the mismatch,
        // not the open question.
        (
            "    For Each n As String In Array As String(\"a\")\n    Next\n    For n = 1 To 2\n    Next",
            "`n` is already declared as String in `Process_Globals`: this loop cannot declare it again as Int",
        ),
        // A loop's own `As` error, after its name was refused.
        (
            "    For n = 1 To 2\n    Next\n    For Each n As String In Array As String(\"a\")\n    Next\n    For n As Int = 1 To 3\n    Next",
            "",
        ),
    ] {
        let diags = errors(&globals(body, ""));
        if message.is_empty() {
            assert!(
                has(&diags, "write the loop without `As`"),
                "{body}: {diags:?}"
            );
        } else {
            assert_eq!(diags, [message], "{body}");
        }
    }

    // A Sub's name may be a loop variable there (recorded); elsewhere a
    // statement or a read calls the Sub (recorded), any other use is open.
    let sub = |body: &str, app: &str| {
        format!(
            "{}Sub Bump As Int\n    Return 9\nEnd Sub\n",
            globals(body, app)
        )
    };
    let module = ok(&sub(
        "    For Bump = 1 To 2\n    Next",
        "    Bump\n    Bump()\n    Log(Bump)",
    ));
    assert!(
        format!("{:?}", app_start(&module).body)
            .matches("Call")
            .count()
            >= 3,
        "{:?}",
        app_start(&module).body
    );
    // Every use of the name in an expression calls the Sub, in
    // `Process_Globals` too; a `For` may loop over it again anywhere, and a
    // Sub's own loop variable may have the name, also with a module variable
    // of that name and type (recorded).
    for (body, app) in [
        ("    For Bump = 1 To 2\n        Log(Bump)\n    Next", ""),
        (
            "    For Bump = 1 To 2\n    Next",
            "    For Bump = 5 To 6\n        Log(Bump)\n    Next",
        ),
        (
            "    For Bump = 1 To 2\n    Next\n    For Bump = 1 To 2\n        Log(Bump)\n    Next",
            "",
        ),
        (
            "    For Each Bump As Int In Array As Int(1)\n    Next",
            "    For Bump = 5 To 6\n        Log(Bump)\n    Next",
        ),
        ("", "    For Bump = 1 To 2\n        Log(Bump)\n    Next"),
        (
            "",
            "    For Bump = 1 To 2\n    Next\n    For Bump = 1 To 2\n        Log(Bump)\n    Next",
        ),
        (
            "",
            "    For Each Bump As Int In Array As Int(1)\n        Log(Bump)\n    Next",
        ),
        (
            "    For Bump = 1 To 2\n    Next",
            "    For Each Bump As Int In Array As Int(1)\n        Log(Bump)\n    Next",
        ),
    ] {
        let module = ok(&sub(body, app));
        let all = format!("{:?}", module.subs);
        assert!(
            !body.contains("Log")
                || format!("{:?}", module.sub(module.process_globals.unwrap()).body)
                    .contains("Call"),
            "{body}"
        );
        assert!(
            !app.contains("Log") || format!("{:?}", app_start(&module).body).contains("Call"),
            "{app}: {all}"
        );
    }
    // The name is the Sub whatever the loop variable's type (recorded):
    // as a statement and when read, it is a call; `.Length` is the Int's.
    let each = "    For Each Bump As String In Array As String(\"x\")\n";
    let module = ok(&sub(
        "",
        &format!("{each}        Bump\n        Log(Bump)\n    Next"),
    ));
    assert!(
        format!("{:?}", app_start(&module).body)
            .matches("Call")
            .count()
            >= 2,
        "{:?}",
        app_start(&module).body
    );
    let diags = errors(&sub(
        "",
        &format!("{each}        Log(Bump.Length)\n    Next"),
    ));
    assert_eq!(diags, ["Int has no member `Length` at Level 0"]);
    // A `For` may loop over it after a `For Each` declares it, in a Sub or
    // in `Process_Globals` (recorded). The other order in a Sub is open
    // (below).
    for (body, app) in [
        (
            "",
            "    For Each Bump As Int In Array As Int(1)\n    Next\n    For Bump = 1 To 2\n        Log(Bump)\n    Next",
        ),
        (
            "    For Each Bump As Int In Array As Int(1)\n    Next\n    For Bump = 1 To 2\n        Log(Bump)\n    Next",
            "",
        ),
    ] {
        let module = ok(&sub(body, app));
        let all = format!("{:?}", module.subs);
        assert!(all.contains("Call"), "{body}{app}: {all}");
    }
    // It counts with a number, as any `For` (B4J: "Loop iterator should be a
    // numeric variable", recorded).
    let diags = errors(&sub(
        "    For Each Bump As String In Array As String(\"x\")\n    Next",
        "    For Bump = 1 To 2\n    Next",
    ));
    assert_eq!(diags, ["a `For` counter must be a number, not String"]);
    // Loops over a loop variable with a Sub's name, one row per recorded
    // answer of `recorded_loop` (in `Process_Globals`, `body`, or in a
    // Sub, `app`): accepted, and the name still calls the Sub, or refused
    // with B4J's message.
    let refused = |what: &str| {
        format!(
            "`Bump` is {what} with the name of a Sub: a `For Each` without `As` cannot loop \
             over it"
        )
    };
    let (sub_var, module) = ("a loop variable of this Sub", "a module variable");
    let counter = "    For Bump = 1 To 2\n    Next\n";
    let typed = "    For Each Bump As Int In Array As Int(1)\n    Next\n";
    let typed_string = "    For Each Bump As String In Array As String(\"x\")\n    Next\n";
    let untyped = "    For Each Bump In Array As Int(5)\n    Next\n";
    let log = "    Log(Bump)\n";
    for (body, app) in [
        // The first loop: a counter, or a typed `For Each` of any type.
        (String::new(), format!("{counter}{log}")),
        (String::new(), format!("{typed}{log}")),
        (String::new(), format!("{typed_string}{log}")),
        (counter.to_string(), log.to_string()),
        (typed.to_string(), log.to_string()),
        (typed_string.to_string(), String::new()),
        // In another Sub: a counter, or a typed `For Each` of `Int`, over a
        // loop variable of `Process_Globals`, then a typed one after a
        // counter.
        (counter.to_string(), format!("{counter}{log}")),
        (typed.to_string(), format!("{counter}{log}")),
        (counter.to_string(), format!("{typed}{log}")),
        (typed.to_string(), format!("{typed}{log}")),
        (counter.to_string(), format!("{counter}{typed}{log}")),
        // One after the other, in a Sub and in `Process_Globals`: a counter
        // or a typed `For Each` of `Int` after either.
        (String::new(), format!("{counter}{counter}{log}")),
        (String::new(), format!("{typed}{counter}{log}")),
        (String::new(), format!("{counter}{typed}{log}")),
        (String::new(), format!("{typed}{typed}{log}")),
        (format!("{counter}{counter}"), log.to_string()),
        (format!("{typed}{counter}"), log.to_string()),
        (format!("{counter}{typed}"), log.to_string()),
        (format!("{typed}{typed}"), log.to_string()),
        // A typed `For Each` of `Int` inside one, in a Sub.
        (
            String::new(),
            "    For Each Bump As Int In Array As Int(1)\n        For Each Bump As Int In Array As Int(5)\n            Log(Bump)\n        Next\n    Next\n"
                .to_string(),
        ),
    ] {
        let module_ = ok(&sub(&body, &app));
        if app.contains("Log(Bump)") {
            assert!(
                format!("{:?}", app_start(&module_).body).contains("Call"),
                "{body}{app}: {:?}",
                app_start(&module_).body
            );
        }
    }
    for (body, app, what) in [
        // A `For Each` without `As` after a counter or a typed `For Each`
        // of `Int`, in a Sub or in `Process_Globals`.
        (String::new(), format!("{counter}{untyped}"), sub_var),
        (String::new(), format!("{typed}{untyped}"), sub_var),
        (format!("{counter}{untyped}"), String::new(), module),
        (format!("{typed}{untyped}"), String::new(), module),
        // In another Sub, over a loop variable of `Process_Globals`.
        (counter.to_string(), untyped.to_string(), module),
        (typed.to_string(), untyped.to_string(), module),
        // Inside a `For` of a Sub.
        (
            String::new(),
            "    For Bump = 1 To 2\n        For Each Bump In Array As Int(5)\n        Next\n    Next\n"
                .to_string(),
            sub_var,
        ),
    ] {
        assert_eq!(errors(&sub(&body, &app)), [refused(what)], "{body}{app}");
    }
    // Recording run 14: every other `For` and typed `For Each` is accepted
    // too, as the variable's own rules allow, and the name still calls the
    // Sub; a `For Each` without `As` is refused wherever it is.
    let double = "    For Each Bump As Double In Array As Double(1.5)\n    Next\n";
    let counter_half = "    For Bump = 0 To 1 Step 0.5\n    Next\n";
    for (body, app) in [
        // A `For` over a variable a `For Each` of another number type
        // declared, in a Sub or from another Sub.
        (String::new(), format!("{double}{counter_half}{log}")),
        (double.to_string(), format!("{counter_half}{log}")),
        // A typed `For Each` of another type than `Int` again.
        (String::new(), format!("{double}{double}{log}")),
        (double.to_string(), format!("{double}{log}")),
        (format!("{double}{double}"), log.to_string()),
        // Nested: a typed `For Each` inside a `For`, a `For` inside a loop,
        // in a Sub or in `Process_Globals`, of any type.
        (
            String::new(),
            "    For Bump = 1 To 3\n        For Each Bump As Int In Array As Int(7)\n        Next\n    Next\n    Log(Bump)\n".to_string(),
        ),
        (
            String::new(),
            "    For Each Bump As Int In Array As Int(1)\n        For Bump = 1 To 2\n        Next\n    Next\n    Log(Bump)\n".to_string(),
        ),
        (
            "    For Bump = 1 To 2\n        For Bump = 1 To 2\n        Next\n    Next\n".to_string(),
            log.to_string(),
        ),
        (
            "    For Each Bump As Int In Array As Int(1)\n        For Each Bump As Int In Array As Int(2)\n        Next\n    Next\n".to_string(),
            log.to_string(),
        ),
        (
            String::new(),
            "    For Each Bump As Long In Array As Long(1)\n        For Each Bump As Long In Array As Long(2)\n        Next\n    Next\n    Log(Bump)\n".to_string(),
        ),
        // Three loops, one after the other or nested, and loops in another
        // Sub after one there.
        (String::new(), format!("{counter}{counter}{counter}{log}")),
        (format!("{counter}{counter}{counter}"), log.to_string()),
        (String::new(), format!("{typed}{counter}{typed}{log}")),
        (counter.to_string(), format!("{counter}{counter}{log}")),
        (counter.to_string(), format!("{typed}{typed}{log}")),
        (
            String::new(),
            "    For Each Bump As Int In Array As Int(1)\n        For Each Bump As Int In Array As Int(2)\n            For Each Bump As Int In Array As Int(5)\n            Next\n        Next\n    Next\n    Log(Bump)\n".to_string(),
        ),
    ] {
        let module_ = ok(&sub(&body, &app));
        assert!(
            format!("{:?}", app_start(&module_).body).contains("Call"),
            "{body}{app}: {:?}",
            app_start(&module_).body
        );
    }
    for (body, app, what) in [
        // A `For Each` without `As` as the first loop, which only a later
        // typed `For Each` declares, in a Sub or in `Process_Globals`.
        (String::new(), format!("{untyped}{typed}"), sub_var),
        (format!("{untyped}{typed}"), String::new(), module),
        // Inside a `For` of `Process_Globals`.
        (
            "    For Bump = 1 To 2\n        For Each Bump In Array As Int(5)\n        Next\n    Next\n".to_string(),
            String::new(),
            module,
        ),
        // In another Sub over a loop variable of `Process_Globals` of another
        // type than `Int`.
        (
            typed_string.to_string(),
            "    For Each Bump In Array As String(\"b\")\n    Next\n".to_string(),
            module,
        ),
    ] {
        assert_eq!(errors(&sub(&body, &app)), [refused(what)], "{body}{app}");
    }
    // A `For` before it declares the name an `Int`: a `For Each` of another
    // type is refused (recorded), on the `For Each`, for any name; so are a
    // `Dim` and a typed `For` of another type after it (pending). The same
    // type after it, and any type before it, are the counter's variable.
    for (name, app) in [
        ("Bump", format!("{counter_half}{double}")),
        ("Bump", format!("{counter}{typed_string}")),
        (
            "i",
            "    For i = 1 To 2\n    Next\n    For Each i As Double In Array As Double(1.5)\n    Next\n"
                .to_string(),
        ),
        // A `Dim` or a typed `For` of another type after it, also with the
        // counter inside a block.
        (
            "i",
            "    For i = 1 To 2\n    Next\n    Dim i As Double = 2.5\n".to_string(),
        ),
        (
            "i",
            "    If True Then\n        For i = 1 To 2\n        Next\n    End If\n    Dim i As Double = 1.5\n"
                .to_string(),
        ),
        (
            "k",
            "    Do While False\n        For k = 1 To 2\n        Next\n    Loop\n    Dim k As String = \"x\"\n"
                .to_string(),
        ),
        (
            "i",
            "    For i = 1 To 2\n    Next\n    For i As Double = 3 To 4\n    Next\n".to_string(),
        ),
    ] {
        let diags = errors(&sub("", &app));
        assert_eq!(
            diags,
            [format!("`{name}` is already declared as Int in this Sub")],
            "{app}"
        );
    }
    for app in [
        "    For i = 1 To 2\n    Next\n    Dim i As Int = 5\n    Log(i)\n",
        "    Dim i As Double\n    For i = 1 To 2 Step 0.5\n    Next\n    Log(i)\n",
        "    For i = 1 To 2\n    Next\n    For i As Int = 3 To 4\n    Next\n",
    ] {
        ok(&sub("", app));
    }
    // After a refused loop, the program has an error already: the loops
    // after it are not judged, so no error follows from them.
    for (body, app) in [
        (format!("{counter}{untyped}{typed}{untyped}"), String::new()),
        (String::new(), format!("{counter}{untyped}{typed}")),
        // A `For` over anything but a number, refused when lowered.
        (String::new(), format!("{typed_string}{counter}{untyped}")),
    ] {
        assert_eq!(errors(&sub(&body, &app)).len(), 1, "{body}{app}");
    }
    // A loop over a variable of an unknown type has its error where the
    // type is: two loops give the two, and nothing else.
    let bogus = "    For Each Bump As Bogus In Array As Int(1)\n    Next\n";
    for (body, app) in [
        (String::new(), format!("{bogus}{bogus}")),
        (bogus.to_string(), bogus.to_string()),
    ] {
        let diags = errors(&sub(&body, &app));
        assert_eq!(diags.len(), 2, "{body}{app}: {diags:?}");
        assert!(diags.iter().all(|d| d.contains("Bogus")), "{diags:?}");
    }
    // A `For` with `As` in `Process_Globals` gets the message about `As`,
    // however many loops came before it.
    for before in [counter, &format!("{counter}{counter}")] {
        assert_eq!(
            errors(&sub(
                &format!("{before}    For Bump As Int = 1 To 2\n    Next\n"),
                ""
            )),
            [
                "declaring the `For` variable `Bump` in the loop is not supported in `Process_Globals` yet: `Bump` is already declared, so write the loop without `As`"
            ],
            "{before}"
        );
    }
    // So is a `For Each v As T` refused for another type than the
    // variable's.
    let diags = errors(&sub(
        "",
        &format!(
            "{typed}    For Each Bump As String In Array As String(\"x\")\n    Next\n{untyped}"
        ),
    ));
    assert_eq!(diags.len(), 1, "{diags:?}");
    let diags = errors(&sub(
        "",
        "    For Bump As Int = 1 To 2\n    Next\n    For Each Bump In Array As Int(5)\n    Next",
    ));
    assert_eq!(
        diags,
        [
            "`Bump` is a Sub: a `For` counter with its name cannot be declared with `As`, so loop \
          without `As`"
        ]
    );
    // A refused `Dim` with a Sub's name is not a loop variable: a typed
    // `For Each` over it gets no loop error of its own.
    assert_eq!(
        errors(&sub(
            "",
            "    Dim Bump As Int\n    For Bump = 1 To 2\n        For Each Bump As Int In Array As Int(5)\n        Next\n    Next"
        )),
        ["a variable cannot have the name of a Sub: `Bump` is a Sub"]
    );
    // A `For Each v As T` in another Sub over a module variable of type `T`
    // is the recorded `local_for_each_named_like_sub_over_module_variable`,
    // whichever loop of `Process_Globals` declares it.
    ok(&sub(
        "    For Each Bump As Int In Array As Int(1)\n    Next",
        "    For Each Bump As Int In Array As Int(5)\n        Log(Bump)\n    Next",
    ));
    // A refused loop's bounds and body are still checked.
    let diags = errors(&sub(
        "    For Bump = 1 To 2\n    Next",
        "    For Each Bump In Array As Int(Missing)\n        Log(Other)\n    Next",
    ));
    assert_eq!(diags.len(), 3, "{diags:?}");
    assert!(
        has(&diags, "undeclared variable `Missing` is used before"),
        "{diags:?}"
    );
    assert!(
        has(&diags, "undeclared variable `Other` is used before"),
        "{diags:?}"
    );
    // A typed `For` cannot have the name (recorded), with a module variable
    // of that name too, or after a `For Each` of that name.
    for (body, before) in [
        ("", ""),
        ("    For Bump = 1 To 2\n    Next", ""),
        (
            "",
            "    For Each Bump As Int In Array As Int(1)\n    Next\n",
        ),
    ] {
        let diags = errors(&sub(
            body,
            &format!("{before}    For Bump As Int = 1 To 2\n        Log(Bump)\n    Next"),
        ));
        assert_eq!(
            diags,
            [
                "`Bump` is a Sub: a `For` counter with its name cannot be declared with `As`, \
                 so loop without `As`"
            ],
            "{body}"
        );
    }
    // A loop local of another type than such a module variable is refused
    // as for any other name (recorded).
    let diags = errors(&sub(
        "    For Bump = 1 To 2\n    Next",
        "    For Each Bump As String In Array As String()\n    Next",
    ));
    assert_eq!(
        diags,
        ["`Bump` is a module variable of type Int: a local cannot declare it again as String"]
    );
    // Assigning it is an error, wherever it is (recorded).
    for (body, app) in [
        ("    For Bump = 1 To 2\n    Next", "    Bump = 3"),
        ("    For Bump = 1 To 2\n        Bump = 4\n    Next", ""),
        ("", "    For Bump = 1 To 2\n        Bump = 4\n    Next"),
    ] {
        let diags = errors(&sub(body, app));
        assert_eq!(
            diags,
            ["cannot assign to `Bump`: it is a Sub, not a variable"],
            "{body}{app}"
        );
    }
    // A `Dim` cannot have a Sub's name, module or local (recorded).
    let diags = errors(&sub("    Dim Bump As Int = 4", ""));
    assert_eq!(
        diags,
        ["a variable cannot have the name of a Sub: `Bump` is a Sub"]
    );
    // Reported once, also where a loop variable has that name, even a
    // loop of the same Sub before the `Dim`.
    for (body, app) in [
        ("", "    Dim Bump As Int"),
        ("    For Bump = 1 To 2\n    Next", "    Dim Bump As Int"),
        (
            "",
            "    For Each Bump As Int In Array As Int(1)\n    Next\n    Dim Bump As Int = 5",
        ),
        (
            "",
            "    For Bump = 1 To 2\n        Log(Bump)\n    Next\n    Dim Bump As Int",
        ),
        (
            "",
            "    Dim Bump As Int\n    For Bump = 1 To 2\n        Log(Bump)\n    Next",
        ),
        ("", "    Dim Bump As Int\n    Bump = 3"),
    ] {
        let diags = errors(&sub(body, app));
        assert_eq!(diags.len(), 1, "{body}{app}: {diags:?}");
        assert_eq!(
            diags,
            ["a variable cannot have the name of a Sub: `Bump` is a Sub"],
            "{body}{app}"
        );
        // The loop's reads still call the Sub.
        let (lowered, _) = self::module(&sub(body, app));
        assert!(
            !app.contains("Log") || format!("{:?}", app_start(&lowered).body).contains("Call"),
            "{app}"
        );
    }
    // A `Dim` of `Class_Globals` with a Sub's name is not recorded.
    let diags = errors(
        "Sub Class_Globals\n    Dim Bump As Int\nEnd Sub\n\nSub Initialize\n    Log(Bump)\n    \
         Bump = 1\n    Bump\nEnd Sub\n\nSub Bump As Int\n    Return 9\nEnd Sub\n",
    );
    assert!(!has(&diags, "not a statement"), "{diags:?}");
    // Classes are Level 1: only the errors about `Bump` matter here.
    let diags: Vec<&String> = diags.iter().filter(|d| d.contains("`Bump`")).collect();
    assert_eq!(
        diags,
        [
            "`Bump` is a Sub: whether a variable of `Class_Globals` may have its name is not \
             known yet, so use another name"
        ]
    );
    // `Bit` (recorded) or a keyword (open) is refused once, and the loop's
    // body is still checked, without reporting the variable again; a `Type`'s
    // name builds (recorded).
    for (body, what) in [
        (
            "    For Bit = 1 To 2\n        Log(Bit)\n    Next\n    For Bit = 1 To 2\n    Next",
            "cannot have the name of the `Bit` object",
        ),
        (
            "    For Each Abs As Int In Array As Int(1)\n    Next",
            "has the name of a keyword",
        ),
    ] {
        let diags = errors(&globals(body, "    Log(Abs(-1))"));
        assert_eq!(diags.len(), 1, "{body}: {diags:?}");
        assert!(has(&diags, what), "{body}: {diags:?}");
    }
    ok(&globals(
        "    Type Point (X As Int)\n    For Point = 1 To 2\n    Next",
        "",
    ));
    let diags = errors(&globals(
        "    For Bit = Unknown To 2\n        Log(Missing)\n    Next\n    For Each Bit As Int In Other\n    Next",
        "",
    ));
    for name in ["Unknown", "Missing", "Other"] {
        assert!(
            has(
                &diags,
                &format!("undeclared variable `{name}` is used before")
            ),
            "{diags:?}"
        );
    }

    // `For ... As` there is still refused.
    let diags = errors(&globals(
        "    For i As Double = 0 To 1 Step 0.5\n        Log(i)\n    Next",
        "",
    ));
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert!(
        has(
            &diags,
            "the `For` variable `i` must be declared first in `Process_Globals`"
        ),
        "{diags:?}"
    );
    let diags = errors(&globals(
        "    For i = 1 To 2\n    Next\n    For i As Double = 0 To 1 Step 0.5\n    Next",
        "",
    ));
    assert!(
        has(
            &diags,
            "`i` is already declared, so write the loop without `As`"
        ),
        "{diags:?}"
    );
    // In `Class_Globals` (not recorded) a loop must use a declared variable,
    // without `As`.
    let class = |body: &str| {
        errors(&format!(
            "Sub Class_Globals\n{body}\nEnd Sub\n\nSub Initialize\nEnd Sub\n"
        ))
    };
    let diags = class("    For i = 1 To 3\n    Next");
    assert!(
        has(&diags, "must be declared first in `Class_Globals`"),
        "{diags:?}"
    );
    let diags = class("    Dim v As Int\n    For Each v As Int In Array As Int(1)\n    Next");
    assert!(
        has(
            &diags,
            "not supported in `Class_Globals` yet: `v` is already declared"
        ),
        "{diags:?}"
    );
    // In a Sub an undeclared `For Each` variable is an Object (recorded:
    // `for_each_untyped_undeclared`).
    ok(&globals(
        "",
        "    For Each x In Array As Int(1)\n        Log(x)\n    Next",
    ));
}

/// A local may not take a module variable's name: B4J refuses another type
/// (recorded), and whether the same type is a new local is open.
#[test]
fn locals_named_like_module_variables() {
    let program = |app: &str| {
        format!(
            "Sub Process_Globals\n    Dim Count As Int\nEnd Sub\n\nSub AppStart (Args() As String)\n{app}\nEnd Sub\n"
        )
    };
    for (app, message) in [
        (
            "    Dim Count As String",
            "`Count` is a module variable of type Int: a local cannot declare it again as String",
        ),
        (
            "    For Each Count As String In Array As String(\"a\")\n    Next",
            "`Count` is a module variable of type Int: a local cannot declare it again as String",
        ),
        (
            "    For Count As Int = 1 To 2\n    Next",
            "`Count` is also a module variable (Int): whether this loop declares a new local or means the module variable is not known yet, so loop over it without `As`",
        ),
    ] {
        let diags = errors(&program(app));
        assert_eq!(diags.len(), 1, "{app}: {diags:?}");
        assert!(has(&diags, message), "{app}: {diags:?}");
    }
    // A `Dim` or `For Each` of its name and type is the module variable
    // (recorded), and so is its undeclared counter.
    for app in [
        "    Dim count As Int\n    count = 7",
        "    For Each Count As Int In Array As Int(1)\n    Next",
        "    For Count = 1 To 2\n    Next",
    ] {
        let module = ok(&program(app));
        assert!(
            app_start(&module)
                .locals
                .iter()
                .all(|v| v.name.to_lowercase() != "count"),
            "{app}"
        );
    }
    // A parameter cannot have its name (recorded).
    let diags = errors(&format!(
        "{}Sub Show (Count As String)\nEnd Sub\n",
        program("")
    ));
    assert_eq!(
        diags,
        [
            "the parameter `Count` has the name of a module variable: a parameter cannot hide a module variable"
        ]
    );
}

#[test]
fn assigning_to_a_constant_or_a_sub_says_so() {
    let diags = errors(&program("    CRLF = \"x\"\n    cPI = 3"));
    assert!(
        has(&diags, "cannot assign to `CRLF`: it is a built-in constant"),
        "{diags:?}"
    );
    assert!(
        has(&diags, "cannot assign to `cPI`: it is a built-in constant"),
        "{diags:?}"
    );
    let diags = errors(&format!("{}\nSub F\nEnd Sub\n", program("    F = 3")));
    assert!(
        has(&diags, "cannot assign to `F`: it is a Sub, not a variable"),
        "{diags:?}"
    );
    // An assignment to a name nothing declared declares it (recorded:
    // `undeclared_variable`).
    ok(&program("    nothing = 3"));
}

#[test]
fn for_each_without_as_over_a_declared_variable() {
    let app = |pg: &str, body: &str| {
        format!(
            "Sub Process_Globals\n{pg}End Sub\n\nSub AppStart (Args() As String)\n{body}End Sub\n"
        )
    };
    // It declares its variable an Object, so it is refused over a variable
    // of another type: a local Int or String (`for_each_untyped_local`,
    // `for_each_untyped_other_type`), after a typed loop over it, a module
    // variable from a Sub or in `Process_Globals`
    // (`for_each_untyped_module_variable`, `process_globals_for_each_untyped`).
    let refused = |ty: &str| {
        format!(
            "`n` is already declared as {ty}: a `For Each` without `As` declares its variable \
             an Object, so it cannot loop over it; write `For Each n As <type> In ...`"
        )
    };
    for (pg, body, ty) in [
        (
            "",
            "    Dim n As Int\n    For Each n In Array As Int(5)\n    Next\n",
            "Int",
        ),
        (
            "",
            "    Dim n As String\n    For Each n In Array As Int(5)\n    Next\n",
            "String",
        ),
        (
            "",
            "    For Each n As Int In Array As Int(1)\n    Next\n    For Each n In Array As Int(2)\n    Next\n",
            "Int",
        ),
        (
            "    Private n As Int\n",
            "    For Each n In Array As Int(5)\n    Next\n",
            "Int",
        ),
        (
            "    Private n As Int\n    For Each n In Array As Int(5)\n    Next\n",
            "",
            "Int",
        ),
    ] {
        assert_eq!(errors(&app(pg, body)), [refused(ty)], "{pg}{body}");
    }
    // Over a String parameter too (`for_each_untyped_parameter`).
    let diags = errors(
        "Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\n    Show(\"a\")\nEnd Sub\n\n\
         Sub Show (n As String)\n    For Each n In Array As String(\"x\")\n    Next\nEnd Sub\n",
    );
    assert_eq!(diags, [refused("String")]);
    // A later Dim of another type is refused where it is ("Previous:
    // Object", `for_each_untyped_declared_after`).
    let diags = errors(&app(
        "",
        "    For Each n In Array As Int(5)\n    Next\n    Dim n As Int\n",
    ));
    assert_eq!(diags, ["`n` is already declared as Object in this Sub"]);
    // Over a local Object declared before it, over a name nothing declares,
    // and again over that name, it builds (`for_each_untyped_object`,
    // `for_each_untyped_undeclared`).
    ok(&app(
        "",
        "    Dim n As Object\n    For Each n In Array As Int(5)\n    Next\n",
    ));
    ok(&app(
        "",
        "    For Each n In Array As Int(5)\n    Next\n    For Each n In Array As Int(6)\n    Next\n    Log(n)\n",
    ));
    // Only a typed loop before it counts: one after it, over a name the
    // untyped loop does not declare (a built-in's, a `Type`'s), leaves it
    // as it is (accepted on origin/dev; found by the review of #88).
    for name in ["Abs", "Point"] {
        ok(&app(
            "    Type Point (X As Int)\n",
            &format!(
                "    For Each {name} In Array As Int(1)\n    Next\n    For Each {name} As Object In Array As Int(1)\n    Next\n"
            ),
        ));
    }
    // After an assignment of the name, which declares a String, it is
    // refused (recorded: `for_each_untyped_assigned_before`).
    assert_eq!(
        errors(&app(
            "",
            "    n = 5\n    For Each n In Array As Int(5)\n    Next\n"
        )),
        [refused("String")]
    );
    // It builds after a typed loop `As Object`, and over a module variable
    // `Object` from a Sub (recorded: `for_each_untyped_after_typed_object`,
    // `for_each_untyped_module_object`).
    ok(&app(
        "",
        "    For Each n As Object In Array As Int(1)\n    Next\n    For Each n In Array As Int(5)\n    Next\n",
    ));
    ok(&app(
        "    Private n As Object\n",
        "    For Each n In Array As Int(5)\n    Next\n",
    ));
    // Also over a module variable that a loop of `Process_Globals`
    // declared, and over a parameter `Object` (recorded:
    // `for_each_untyped_pg_loop_object`, `for_each_untyped_param_object`).
    ok(&app(
        "    For Each n As Object In Array As Int(1)\n    Next\n",
        "    For Each n In Array As Int(5)\n    Next\n",
    ));
    ok(
        "Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\n    Show(\"a\")\nEnd Sub\n\n\
        Sub Show (n As Object)\n    For Each n In Array As String(\"x\")\n    Next\nEnd Sub\n",
    );
    // A read of the name before the loop is refused (recorded:
    // `for_each_untyped_read_before`).
    let diags = errors(&app(
        "",
        "    Log(n)\n    For Each n In Array As Int(5)\n    Next\n",
    ));
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert!(
        has(&diags, "is read here before a later `For Each` declares it"),
        "{diags:?}"
    );
    // Inside `Process_Globals`, over a variable a `Dim` declared there, it
    // builds (recorded: `process_globals_for_each_untyped_object`).
    ok(&app(
        "    Private n As Object\n    For Each n In Array As Int(5)\n    Next\n",
        "",
    ));
    // So it does with the `Dim` after it, and over one a typed loop declared
    // there (recorded: `process_globals_for_each_untyped_before_dim_object`,
    // `process_globals_for_each_untyped_after_typed_object`).
    ok(&app(
        "    For Each n In Array As Int(5)\n    Next\n    Private n As Object\n",
        "",
    ));
    ok(&app(
        "    For Each n As Object In Array As Int(1)\n    Next\n    For Each n In Array As Int(5)\n    Next\n",
        "",
    ));
    // So it does before the typed loop that declares it (recorded:
    // `process_globals_for_each_untyped_before_typed_object`), and over a
    // name nothing declares, which becomes a module variable `Object`
    // (recorded: `process_globals_for_each_untyped_undeclared`).
    ok(&app(
        "    For Each n In Array As Int(5)\n    Next\n    For Each n As Object In Array As Int(1)\n    Next\n",
        "",
    ));
    ok(&app(
        "    For Each u In Array As Int(5)\n    Next\n",
        "    Log(u)\n",
    ));
    // Run 21: the loop declares an Object sharing the Type's name;
    // the type namespace remains available to declarations.
    ok(&app(
        "    Type Point (X As Int)\n    For Each Point In Array As Int(5, 6)\n    Next\n",
        "    Log(Point)\n    Dim p As Point\n    p.Initialize\n    p.X = 7\n",
    ));
    // After a read of the name there, it declares the variable that the
    // read sees (recording run 24:
    // `process_globals_for_each_untyped_read_before`).
    ok(&app(
        "    Log(u)\n    For Each u In Array As Int(5)\n    Next\n",
        "    Log(u)\n",
    ));
    // After a read of a Type's name there too (recording run 25:
    // `process_globals_for_each_untyped_named_like_type_read_before`).
    ok(&app(
        "    Type Point (X As Int)\n    Log(Point)\n    For Each Point In Array As Int(5)\n    Next\n",
        "    Log(Point)\n",
    ));
    // After an assignment of the name there, which declares a String, it is
    // refused (recording run 24:
    // `process_globals_for_each_untyped_assign_before`). After a read of a
    // built-in type's name, the loop is refused as one over that name
    // (`process_globals_untyped_loop_named_like_builtin_type`); with a
    // `For … As` over it there, it is not recorded.
    assert_eq!(
        errors(&app(
            "    n = 9\n    For Each n In Array As Int(5)\n    Next\n",
            ""
        )),
        [refused("String")]
    );
    for name in ["Int", "string", "Map", "Exception"] {
        let diags = errors(&app(
            &format!("    Log({name})\n    For Each {name} In Array As Int(5)\n    Next\n"),
            "",
        ));
        assert!(
            has(&diags, "has the name of a built-in type"),
            "{name}: {diags:?}"
        );
    }
    // After a `For … As` over the name there, it is not recorded.
    let diags = errors(&app(
        "    For u As Int = 1 To 2\n    Next\n    For Each u In Array As Int(5)\n    Next\n",
        "",
    ));
    assert!(has(&diags, "must be declared first"), "{diags:?}");
    // Over a Sub's name nothing declares, it is not recorded.
    let diags = errors(&format!(
        "{}\nSub Helper\nEnd Sub\n",
        app("    For Each Helper In Array As Int(5)\n    Next\n", "")
    ));
    assert!(has(&diags, "must be declared first"), "{diags:?}");
    // With a `Dim` of the name as an Object after it, it builds, and the
    // `Dim` gives a new Object (recorded:
    // `for_each_untyped_object_declared_after`).
    ok(&app(
        "",
        "    For Each n In Array As Int(5)\n    Next\n    Dim n As Object\n",
    ));
    // So it does declared again by a `For Each … As Object`, or by a `Dim`
    // with a value (recorded: `for_each_untyped_then_typed_object`,
    // `for_each_untyped_then_object_valued`).
    ok(&app(
        "",
        "    For Each n In Array As Int(5)\n    Next\n    For Each n As Object In Array As Int(1)\n    Next\n",
    ));
    ok(&app(
        "",
        "    For Each n In Array As Int(5)\n    Next\n    Dim n As Object = 7\n",
    ));
    // A variable of an unknown type has its error where the type is.
    let diags = errors(&app(
        "",
        "    Dim n As Bogus\n    For Each n In Array As Int(5)\n    Next\n",
    ));
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert!(has(&diags, "`Bogus`"), "{diags:?}");
    // The body of a refused loop is still checked.
    let diags = errors(&app(
        "",
        "    Dim n As Int\n    For Each n In Array As Int(5)\n        Log(Missing)\n    Next\n",
    ));
    assert_eq!(diags.len(), 2, "{diags:?}");
    assert!(has(&diags, "`Missing`"), "{diags:?}");
}

#[test]
fn process_globals_untyped_loop_named_like_builtin_type() {
    let program = |name: &str| {
        format!(
            "Sub Process_Globals\n    For Each {name} In Array As Int(5, 6)\n    Next\nEnd Sub\n\
             Sub AppStart (Args() As String)\nEnd Sub\n"
        )
    };
    // Recorded (run 25): B4J refuses `Long`.
    assert_eq!(
        errors(&program("Long")),
        ["`Long` is not a valid identifier: use another name for the loop variable"]
    );
    // Not recorded: the other built-in types' names.
    for name in ["Int", "String", "Map"] {
        let d = errors(&program(name));
        assert!(has(&d, "has the name of a built-in type"), "{d:?}");
        assert!(has(&d, "not known yet"), "{d:?}");
    }
    // After a read of the name there, B4J reports `Long` at the read, and
    // only there (recorded, run 25:
    // `process_globals_for_each_untyped_named_like_builtin_type_read_before`).
    let read_before = |name: &str| {
        format!(
            "Sub Process_Globals\n    Log({name})\n    For Each {name} In Array As Int(5, 6)\n    \
             Next\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\n"
        )
    };
    let text = read_before("Long");
    let (_, diags) = check(&ferro_syntax::parse(&text).syntax());
    let found: Vec<_> = diags
        .iter()
        .map(|d| (&text[d.range], d.message.as_str()))
        .collect();
    assert_eq!(
        found,
        [(
            "Long",
            "`Long` is not a valid identifier: use another name for the loop variable"
        )]
    );
    assert_eq!(
        u32::from(diags[0].range.start()),
        text.find("Log(Long)").unwrap() as u32 + 4
    );
    // What comes after the loop does not move the refusal: a read after
    // it leaves it at the loop, and an assignment after it leaves it at
    // the read before.
    let at = |text: &str| {
        let (_, diags) = check(&ferro_syntax::parse(text).syntax());
        diags
            .iter()
            .map(|d| (u32::from(d.range.start()), d.message.clone()))
            .collect::<Vec<_>>()
    };
    let invalid = "`Long` is not a valid identifier: use another name for the loop variable";
    let read_after = "Sub Process_Globals\n    For Each Long In Array As Int(5, 6)\n    Next\n    \
                      Log(Long)\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\n";
    let diags = at(read_after);
    assert_eq!(
        diags.first(),
        Some(&(
            read_after.find("Long In").unwrap() as u32,
            invalid.to_string()
        )),
        "{diags:?}"
    );
    assert!(
        diags
            .iter()
            .all(|(_, m)| !m.contains("must be declared first")),
        "{diags:?}"
    );
    let assign_after = "Sub Process_Globals\n    Log(Long)\n    For Each Long In Array As Int(5, 6)\n    \
                        Next\n    Long = 1\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\n";
    let diags = at(assign_after);
    assert_eq!(
        diags.first(),
        Some(&(
            assign_after.find("Long)").unwrap() as u32,
            invalid.to_string()
        )),
        "{diags:?}"
    );
    assert!(
        diags
            .iter()
            .all(|(_, m)| !m.contains("must be declared first")),
        "{diags:?}"
    );
    // Nor does a second loop over the name after the first: the first loop
    // is refused, with or without a read or an assignment between them.
    for between in ["Log(Long)", "Long = 1"] {
        let text = format!(
            "Sub Process_Globals\n    For Each Long In Array As Int(5, 6)\n    Next\n    \
             {between}\n    For Each Long In Array As Int(5, 6)\n    Next\nEnd Sub\n\
             Sub AppStart (Args() As String)\nEnd Sub\n"
        );
        let diags = at(&text);
        assert_eq!(
            diags.first(),
            Some(&(text.find("Long In").unwrap() as u32, invalid.to_string())),
            "{between}: {diags:?}"
        );
        assert!(
            diags
                .iter()
                .all(|(_, m)| !m.contains("must be declared first")),
            "{between}: {diags:?}"
        );
    }
    // Another built-in type's name is refused at the loop, as not known
    // yet, never with a `Dim` of the type's name as advice.
    for name in ["Int", "Map"] {
        let d = errors(&read_before(name));
        assert!(has(&d, "has the name of a built-in type"), "{d:?}");
        assert!(!has(&d, "must be declared first"), "{d:?}");
    }
}

#[test]
fn process_globals_assignment_declares_a_string() {
    let globals = |line: &str| {
        format!(
            "Sub Process_Globals\n    {line}\nEnd Sub\nSub AppStart (Args() As String)\n    Log(u)\nEnd Sub\n"
        )
    };
    // Recorded (run 25): an integer literal declares a module String.
    let module = ok(&globals("u = 9"));
    assert_eq!(module.globals[0].ty, Ty::String);
    // Not recorded: any other value.
    for line in ["u = \"x\"", "u = 1.5", "u = -9", "u = 4 + 5"] {
        let d = errors(&globals(line));
        assert!(
            has(
                &d,
                "`u` is not declared: whether an assignment of this value declares it in \
                 `Process_Globals` is not known yet"
            ),
            "{line}: {d:?}"
        );
    }
    // Not recorded either: after a read of the name there
    // (pending: `process_globals_undeclared_read_before_assign`). One after
    // the assignment is the String it declares.
    let d = errors(&globals("Log(u)\n    u = 9"));
    assert!(
        has(
            &d,
            "`u` is read before it is assigned: whether this assignment declares it in \
             `Process_Globals` then is not known yet"
        ),
        "{d:?}"
    );
    ok(&globals("u = 9\n    Log(u)\n    u = 10"));
    // Only the first assignment of a name may declare it: a later integer
    // after another value declares nothing.
    for lines in ["u = \"x\"\n    u = 9", "u = 4 + 5\n    u = 9"] {
        let d = errors(&globals(lines));
        assert!(
            has(
                &d,
                "`u` is not declared: whether an assignment after the first one declares it \
                 in `Process_Globals` is not known yet"
            ),
            "{lines}: {d:?}"
        );
    }
    ok(&globals("u = 9\n    u = \"x\""));
    // Nor is one to a built-in name recorded, even after a read of it.
    let named = |line: &str, read: &str| {
        format!(
            "Sub Process_Globals\n    {line}\nEnd Sub\nSub AppStart (Args() As String)\n    Log({read})\nEnd Sub\n"
        )
    };
    for (line, read, subject) in [
        ("Long = 9", "Long", "`Long` is the name of a built-in type"),
        (
            "Log(Long)\n    Long = 9",
            "Long",
            "`Long` is the name of a built-in type",
        ),
        ("Bit = 9", "Bit", "`Bit` is a built-in name"),
        (
            "IIf = 9",
            "IIf(True, \"yes\", \"no\")",
            "`IIf` is a built-in name",
        ),
        (
            "Array = 9",
            "Array(1, 2).Length",
            "`Array` is a built-in name",
        ),
        ("Sleep = 9", "1", "`Sleep` is a built-in name"),
    ] {
        let d = errors(&named(line, read));
        assert!(
            has(
                &d,
                &format!(
                    "{subject}: whether an assignment declares a variable of that name in \
                     `Process_Globals` is not known yet"
                )
            ),
            "{line}: {d:?}"
        );
    }
    // A `Type`'s name is not declared by an assignment, in a Sub either.
    let d = errors(&format!(
        "Sub Process_Globals\n    Type Point (X As Int)\n    Point = 5\nEnd Sub\n{}",
        "Sub AppStart (Args() As String)\nEnd Sub\n"
    ));
    assert!(
        has(
            &d,
            "`Point` is not declared: declare it with `Dim Point As <type>`"
        ),
        "{d:?}"
    );
}

#[test]
fn dim_only_keyword_locals() {
    let sub = |body: &str| {
        format!("Sub Process_Globals\nEnd Sub\nSub AppStart (Args() As String)\n{body}\nEnd Sub\n")
    };
    // Recorded (run 25): a `Dim` alone of these builds.
    for name in ["Case", "Continue", "Else", "Exit", "Return"] {
        ok(&sub(&format!(
            "    Dim {name} As Int = 4\n    Log(\"declared\")"
        )));
    }
    // Recorded (run 24): a read is refused. Not recorded: a `Dim` without
    // `As`, on a line after `Then`, or of a module variable.
    for program in [
        sub("    Dim Case As Int = 4\n    Log(Case + 1)"),
        sub("    Dim Exit = 4"),
        sub("    If True Then Dim Return As Int = 4"),
        sub("    Private Else As Int = 4"),
        sub("    Dim Private As Int = 4"),
    ] {
        assert!(
            !ferro_syntax::parse(&program).errors().is_empty(),
            "{program}"
        );
    }
    // Not recorded either: a `Dim` of several variables, or without a
    // value (pending: `keyword_name_case_dim_multi_first` and the others).
    for (dim, shape) in [
        (
            "Dim Case As Int = 4, Other As Int = 5",
            "in a `Dim` of several variables",
        ),
        (
            "Dim Other As Int = 5, Case As Int = 4",
            "in a `Dim` of several variables",
        ),
        (
            "Dim Const Other As Int = 5, Case As Int = 4",
            "in a `Dim Const`",
        ),
        ("Dim Case As Int", "in a `Dim` without a value"),
    ] {
        let d = errors(&sub(&format!("    {dim}\n    Log(\"declared\")")));
        assert!(
            has(
                &d,
                &format!("`Case` is a keyword: whether it may name a local variable {shape}")
            ),
            "{dim}: {d:?}"
        );
    }
    let d = errors(
        "Sub Process_Globals\n    Dim Case As Int = 4\nEnd Sub\nSub AppStart (Args() As String)\nEnd Sub\n",
    );
    assert!(
        has(
            &d,
            "`Case` is a keyword: whether it may name a variable of `Process_Globals` is not \
             known yet"
        ),
        "{d:?}"
    );
}

#[test]
fn conversions_and_initialization_checks() {
    ok(&program(
        "Dim B() As Byte = Array As Byte(65)\nLog(BytesToString(B, 0, 1, \"UTF-8\"))\nDim C() As Char = Array As Char(\"a\")\nLog(CharsToString(C, 0, 1))\nDim L As List\nLog(Initialized(L))\nLog(NotInitialized(B))\nLog(Initialized(1))",
    ));
    // B4J lets the trailing arguments be left out; FerroBASIC says it cannot yet.
    let d = errors(&program("Dim B() As Byte\nLog(BytesToString(B, 0))"));
    assert!(
        has(
            &d,
            "`BytesToString` without `Length`, `CharSet`: leaving out an optional argument is not supported yet"
        ),
        "{d:?}"
    );
    let d = errors(&program("Log(BytesToString())"));
    assert!(has(&d, "expects 4 argument(s) but 0"), "{d:?}");
    let d = errors(&program(
        "Dim M As Map\nM.Initialize\nFor Each k As Object In M.Keys\nNext\nLog(Initialized(M.Keys))",
    ));
    assert!(
        has(&d, "`Keys` and `Values` can only be used in `For Each`"),
        "{d:?}"
    );
}

#[test]
fn process_environment_members() {
    ok(&program(
        "Log(GetEnvironmentVariable(\"A\", \"\"))\nSetSystemProperty(\"k\", \"v\")\nLog(GetSystemProperty(\"k\", \"\"))\nLog(IsDevTool(\"B4J\"))",
    ));
    // B4J lets the default be left out; FerroBASIC says it cannot yet.
    let d = errors(&program("Log(getenvironmentvariable(\"A\"))"));
    assert!(
        has(
            &d,
            "without `DefaultValue`: leaving out an optional argument is not supported yet"
        ),
        "{d:?}"
    );
    let d = errors(&program("Log(GetSystemProperty())"));
    assert!(has(&d, "expects 2 argument(s) but 0"), "{d:?}");
}

/// A user Sub with a built-in's name has its own parameters: none of them
/// is optional, whatever the built-in's, and checking never panics.
#[test]
fn user_subs_named_like_builtins_have_no_optional_parameters() {
    for (params, given) in [
        ("A As String, MyArg As String", "\"a\""),
        ("A As Int, B As Int, C As Int, D As Int", "1"),
        ("A As Int, B As Int, C As Int, D As Int", "1, 2, 3"),
    ] {
        let source = format!(
            "Sub Process_Globals\nEnd Sub\nSub AppStart (Args() As String)\n    \
             Log(GetSystemProperty({given}))\nEnd Sub\nSub GetSystemProperty ({params}) As String\n    \
             Return \"\"\nEnd Sub\n"
        );
        let d = errors(&source);
        assert!(has(&d, "expects"), "{params}: {d:?}");
        assert!(!has(&d, "optional"), "{params}: {d:?}");
    }
}
