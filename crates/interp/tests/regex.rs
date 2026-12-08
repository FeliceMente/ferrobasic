//! jCore's `Regex` and `Matcher` in running programs. The engine's own
//! tests are in `src/java_regex/`.

mod common;

use common::{app_start, run};
fn output(body: &str) -> String {
    let (out, outcome) = run(&app_start(body));
    assert!(outcome.error.is_none(), "{out}{:?}", outcome.error);
    out
}

#[test]
fn members() {
    let out = output(
        r#"Log(Regex.IsMatch("a+", "aaa") & " " & Regex.IsMatch("a+", "aab"))
    Log(Regex.IsMatch2("a", Regex.CASE_INSENSITIVE, "A") & " " & Regex.MULTILINE)
    Log(Regex.Replace2("^x", Regex.MULTILINE, "x" & CRLF & "x", "y"))
    Dim parts() As String = Regex.Split2("A", Regex.CASE_INSENSITIVE, "1a2A3")
    Log(parts.Length & parts(2))
    Dim m As Matcher = Regex.Matcher("(\d)(x)?", "a1b2")
    Do While m.Find
        Log(m.Match & m.GetStart(0) & m.GetEnd(1) & m.Group(2) & m.GroupCount)
    Loop"#,
    );
    assert_eq!(out, "true false\ntrue 8\ny\ny\n33\n112null2\n234null2\n");
}

#[test]
fn matcher_wrapper() {
    // An uninitialised Matcher raises, as `AbsObjectWrapper.getObject` does;
    // copies share the Matcher, whose position `Find` moves.
    let out = output(
        r#"Dim m As Matcher
    Log(m.IsInitialized)
    Try
        m.Find
    Catch
        Log(LastException.Message)
    End Try
    m = Regex.Matcher("a", "aa")
    Dim n As Matcher = m
    Log(m.Find & n.Find & m.Find & n.IsInitialized)
    m = Null
    Log(m.IsInitialized)"#,
    );
    assert_eq!(
        out,
        "false\njava.lang.RuntimeException: Object should first be initialized (Matcher).\n\
         truetruefalsetrue\nfalse\n"
    );
}

#[test]
fn java_exceptions_are_caught() {
    let out = output(
        r#"Dim m As Matcher = Regex.Matcher("(a)", "b")
    Try
        Log(m.Group(1))
    Catch
        Log(LastException.Message)
    End Try
    m.Find
    Try
        Log(m.GetStart(2))
    Catch
        Log(LastException.Message)
    End Try
    Try
        Log(Regex.Replace("a", "a", "$1"))
    Catch
        Log(LastException.Message)
    End Try
    Try
        Log(Regex.IsMatch2("a", 512, "a"))
    Catch
        Log(LastException.Message)
    End Try
    ' An unmatched group is Null, not "null".
    Dim g As Matcher = Regex.Matcher("(a)?", "")
    g.Find
    Try
        Log(Regex.IsMatch("a", g.Group(1)))
    Catch
        Log(LastException.Message)
    End Try
    Log(Regex.Replace("x", "abc", g.Group(1)))
    Try
        Log(Regex.IsMatch("(", "a"))
    Catch
        Log(LastException.Message.Contains("PatternSyntaxException: Unclosed group near index 1"))
    End Try"#,
    );
    assert_eq!(
        out,
        "java.lang.IllegalStateException: No match found\n\
         java.lang.IllegalStateException: No match available\n\
         java.lang.IndexOutOfBoundsException: No group 1\n\
         java.lang.IllegalArgumentException: Unknown flag 0x200\n\
         java.lang.NullPointerException\n\
         abc\n\
         true\n"
    );
}

#[test]
fn unsupported_constructs_stop_the_program() {
    // `Catch` does not catch a refusal: the program would go on with a
    // different answer.
    let (out, outcome) = run(&app_start(
        r#"Try
        Log(Regex.IsMatch("\p{IsLatin}", "a"))
    Catch
        Log("caught")
    End Try"#,
    ));
    assert_eq!(out, "");
    let e = outcome.error.expect("a refusal");
    assert_eq!(e.kind, "ferro.NotSupportedError");
    assert_eq!(
        e.message,
        "the script \\p{IsLatin} in a regular expression is not supported yet"
    );
}

#[test]
fn matchers_in_arrays_and_initialized() {
    let out = output(
        r#"Dim matchers(1) As Matcher
    matchers(0) = Regex.Matcher("a", "a")
    Log(matchers(0).Find)
    Dim m As Matcher
    Log(Initialized(m) & " " & NotInitialized(m))
    m = matchers(0)
    Log(Initialized(m) & " " & NotInitialized(m))"#,
    );
    assert_eq!(out, "true\nfalse true\ntrue false\n");
}

#[test]
fn printing_a_record_with_a_matcher_is_refused() {
    let source = "Sub Process_Globals\n    Type Holder (M As Matcher)\nEnd Sub\n\n\
                  Sub AppStart (Args() As String)\n    Dim h As Holder\n    h.Initialize\n    \
                  h.M = Regex.Matcher(\"a\", \"a\")\n    Log(h)\nEnd Sub\n";
    let (out, outcome) = run(source);
    assert_eq!(out, "");
    let e = outcome.error.expect("a refusal");
    assert_eq!(e.kind, "ferro.NotSupportedError");
}
