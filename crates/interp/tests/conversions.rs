//! `BytesToString`, `CharsToString`, `Initialized` and `NotInitialized`
//! (`docs/research/level1-library.md`).

mod common;

use common::{app_start, run};

fn output(body: &str) -> String {
    let (stdout, outcome) = run(&app_start(body));
    assert_eq!(outcome.error, None, "{stdout}");
    stdout
}

#[test]
fn bytes_to_string_decodes_a_range() {
    let out = output(
        r#"Dim B() As Byte = "aé€".GetBytes("UTF8")
Log(BytesToString(B, 0, B.Length, "UTF-8"))
Log(BytesToString(B, 1, 2, "utf8"))
Log(BytesToString(B, 0, -1, "UTF-8"))
Log(BytesToString(B, 1, 0, "UTF-8") & "|")"#,
    );
    assert_eq!(out, "aé€\né\naé€\n|\n");
}

/// A legal name no JDK charset has raises a catchable
/// `UnsupportedEncodingException`, as in Java.
#[test]
fn unknown_charset_names_can_be_caught() {
    let out = output(
        r#"Dim B() As Byte = Array As Byte(65)
Try
    Log(BytesToString(B, 0, 1, "X-NO-SUCH-CHARSET"))
Catch
    Log(LastException.Message)
End Try"#,
    );
    assert_eq!(
        out,
        "java.io.UnsupportedEncodingException: X-NO-SUCH-CHARSET\n"
    );
}

/// A charset of the JDK that FerroBASIC does not decode passes the lookup:
/// a null array and a bad range raise as in Java, an empty slice is `""`,
/// and only bytes to decode stop the program.
#[test]
fn jdk_charsets_not_decoded_yet_stop() {
    let (stdout, outcome) = run(&app_start(
        r#"Dim B() As Byte = Array As Byte(65)
Dim Nothing() As Byte
Dim O As Object = Null
Nothing = O
Try
    Log(BytesToString(B, 1, 1, "windows-1252"))
Catch
    Log(LastException.Message)
End Try
Try
    Log(BytesToString(Nothing, 0, 1, "windows-1252"))
Catch
    Log(LastException.Message)
End Try
Log(BytesToString(B, 1, 0, "windows-1252") & "|")
Try
    Log(BytesToString(B, 0, 1, "windows-1252"))
Catch
    Log("caught")
End Try"#,
    ));
    assert_eq!(
        stdout,
        "java.lang.StringIndexOutOfBoundsException: Range [1, 1 + 1) out of bounds for length 1\n\
         java.lang.NullPointerException\n\
         |\n"
    );
    assert_eq!(outcome.error.unwrap().kind, "ferro.NotSupportedError");
}

#[test]
fn errors_follow_the_jdk() {
    let out = output(
        r#"Dim Nothing() As Byte
Dim B() As Byte = Array As Byte(65)
Dim O As Object = Null
Nothing = O
Try
    Log(BytesToString(Nothing, 0, 1, "UTF-8"))
Catch
    Log(LastException.Message)
End Try
Try
    Log(BytesToString(B, 0, 1, "bad name!"))
Catch
    Log(LastException.Message)
End Try
' The charset is looked up before the range is checked.
Try
    Log(BytesToString(B, 5, 1, "bad name!"))
Catch
    Log(LastException.Message)
End Try
Try
    Log(BytesToString(B, -1, 1, "UTF-8"))
Catch
    Log(LastException.Message)
End Try"#,
    );
    assert_eq!(
        out,
        "java.lang.NullPointerException\n\
         java.io.UnsupportedEncodingException: bad name!\n\
         java.io.UnsupportedEncodingException: bad name!\n\
         java.lang.StringIndexOutOfBoundsException: Range [-1, -1 + 1) out of bounds for length 1\n"
    );
}

#[test]
fn chars_to_string_copies_units() {
    let out = output(
        r#"Dim C() As Char = Array As Char("a", "b", "c")
Log(CharsToString(C, 1, 2))
Log(CharsToString(C, 3, 0) & "|")
Try
    Log(CharsToString(C, 2, 2))
Catch
    Log(LastException.Message)
End Try"#,
    );
    assert_eq!(
        out,
        "bc\n|\njava.lang.StringIndexOutOfBoundsException: Range [2, 2 + 2) out of bounds for length 3\n"
    );
}

#[test]
fn initialization_checks() {
    let out = output(
        r#"Dim L As List
Dim M As Map
Dim SB As StringBuilder
Log(Initialized(L) & " " & Initialized(M) & " " & Initialized(SB))
L.Initialize
M.Initialize
SB.Initialize
Log(Initialized(L) & " " & Initialized(M) & " " & Initialized(SB))
Dim O As Object = L
Log(Initialized(O) & " " & NotInitialized(Null))
Log(Initialized("") & " " & Initialized(0) & " " & Initialized(Array As Int()))"#,
    );
    assert_eq!(
        out,
        "false false false\ntrue true true\ntrue true\ntrue true true\n"
    );
}

/// An uninitialised wrapper converted to `Object` raises, as
/// `AbsObjectWrapper.getObject` does (recorded:
/// `level1/initialized_wrapped_object`, `boxed=error`).
#[test]
fn an_uninitialised_wrapper_does_not_become_an_object() {
    let out = output(
        r#"Dim L As List
Try
    Dim O As Object = L
    Log(O)
Catch
    Log(LastException.Message)
End Try"#,
    );
    assert_eq!(
        out,
        "java.lang.RuntimeException: Object should first be initialized (List).\n"
    );
}

/// With an explicit length, `String` looks the charset up before it reads
/// the array's length; with -1, jCore reads `Data.length` first.
#[test]
fn a_null_array_meets_the_charset_lookup_first() {
    let out = output(
        r#"Dim Nothing() As Byte
Dim O As Object = Null
Nothing = O
Try
    Log(BytesToString(Nothing, 0, 1, "bad name!"))
Catch
    Log(LastException.Message)
End Try
Try
    Log(BytesToString(Nothing, 0, -1, "bad name!"))
Catch
    Log(LastException.Message)
End Try
Try
    Log(CharsToString(Null, 0, 1))
Catch
    Log(LastException.Message)
End Try"#,
    );
    assert_eq!(
        out,
        "java.io.UnsupportedEncodingException: bad name!\n\
         java.lang.NullPointerException\n\
         java.lang.NullPointerException\n"
    );
}

/// Only the slice read is copied: a one-byte read of a large array, many
/// times over, stays cheap.
#[test]
fn a_slice_of_a_large_array() {
    let out = output(
        r#"Dim B(4000000) As Byte
Dim C(4000000) As Char
B(3999999) = 66
C(3999999) = "c"
Dim S As String
For i = 1 To 2000
    S = BytesToString(B, 3999999, 1, "UTF-8") & CharsToString(C, 3999999, 1)
Next
Log(S)
Log(BytesToString(B, 4000000, 0, "UTF-8") & "|")"#,
    );
    assert_eq!(out, "Bc\n|\n");
}

/// A wrapper compared as an Object is taken when its operand is
/// evaluated: re-initialising the variable while the right operand runs
/// does not change the left one.
#[test]
fn a_compared_wrapper_is_taken_before_the_right_operand() {
    let (stdout, outcome) = run(r#"Sub Process_Globals
    Dim Items As List
End Sub

Sub AppStart (Args() As String)
    Items.Initialize
    Items.Add("before")
    Log(Items = ResetItems())
    Dim Other As List
    Log(Other = Null)
    Log(Null <> Other)
    Dim Same As Object = Items
    Log(Items = Same)
End Sub

Sub ResetItems As Object
    Items.Initialize
    Return Items
End Sub
"#);
    assert_eq!(outcome.error, None, "{stdout}");
    assert_eq!(stdout, "false\ntrue\nfalse\ntrue\n");
}
