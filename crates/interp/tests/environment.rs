//! The process environment, system properties and `IsDevTool`
//! (`docs/research/level1-library.md`, "Environment, system properties
//! and product identity").

mod common;

use common::{app_start, run_on};
use ferro_interp::Host;

fn host(env: &[(&str, &str)]) -> Host {
    Host::from_env(
        env.iter()
            .map(|&(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    )
}

fn output(host: &Host, body: &str) -> String {
    let (stdout, outcome) = run_on(host, &app_start(body));
    assert_eq!(outcome.error, None, "{stdout}");
    stdout
}

#[test]
fn environment_variables_with_a_default() {
    let h = host(&[("NAME", "value"), ("EMPTY", "")]);
    let out = output(
        &h,
        r#"Log(GetEnvironmentVariable("NAME", "d"))
Log(GetEnvironmentVariable("name", "d"))
Log(GetEnvironmentVariable("EMPTY", "d") & "|")
Log(GetEnvironmentVariable("MISSING", "d"))
Log(GetEnvironmentVariable("MISSING", Null))"#,
    );
    assert_eq!(out, "value\nvalue\n|\nd\nnull\n");
}

#[test]
fn properties_set_and_read() {
    let h = host(&[("TZ", "UTC-2"), ("LANG", "de_AT.UTF-8")]);
    let out = output(
        &h,
        r#"Log(GetSystemProperty("app.key", "none"))
SetSystemProperty("app.key", "one")
SetSystemProperty("app.key", "two")
Log(GetSystemProperty("app.key", "none"))
Log(GetSystemProperty("App.Key", "none"))
Log(GetSystemProperty("user.timezone", "none"))
Log(GetSystemProperty("user.language", "none") & "_" & GetSystemProperty("user.country", "none"))
SetSystemProperty("user.timezone", "mine")
Log(GetSystemProperty("user.timezone", "none"))"#,
    );
    assert_eq!(out, "none\ntwo\nnone\nGMT+02:00\nde_AT\nmine\n");
}

/// `Null` passed as a String is the text `"null"` (`docs/spec/level0.md`),
/// so only the empty key reaches `System.checkKey`'s refusal.
#[test]
fn property_keys_must_not_be_empty() {
    let out = output(
        &host(&[]),
        r#"Try
    Log(GetSystemProperty("", "x"))
Catch
    Log(LastException.Message)
End Try
Try
    SetSystemProperty("", "x")
Catch
    Log(LastException.Message)
End Try
SetSystemProperty(Null, Null)
Log(GetSystemProperty("null", "none"))"#,
    );
    assert_eq!(
        out,
        "java.lang.IllegalArgumentException: key can't be empty\n\
         java.lang.IllegalArgumentException: key can't be empty\n\
         null\n"
    );
}

/// A property the JVM defines and FerroBASIC does not reproduce stops the
/// program, even inside `Try`, rather than answering with the default.
#[test]
fn jvm_properties_are_refused_at_run_time() {
    let h = host(&[]);
    let (stdout, outcome) = run_on(
        &h,
        &app_start(
            r#"Try
    Log(GetSystemProperty("java.version", "none"))
Catch
    Log("caught")
End Try"#,
        ),
    );
    assert_eq!(stdout, "");
    let error = outcome.error.unwrap();
    assert_eq!(error.kind, "ferro.NotSupportedError");
    assert!(error.message.contains("java.version"), "{}", error.message);
    // Set by the program itself, it is an ordinary property.
    let out = output(
        &h,
        r#"SetSystemProperty("java.version", "mine")
Log(GetSystemProperty("java.version", "none"))"#,
    );
    assert_eq!(out, "mine\n");
}

/// An unset property of the application's own gives the default, whatever
/// its prefix; so do the locale's `.format` and `.display` variants, which
/// the JVM defines only when they differ from the base property.
#[test]
fn application_properties_give_the_default_under_any_prefix() {
    let out = output(
        &host(&[]),
        r#"Log(GetSystemProperty("user.myapp.theme", "light"))
Log(GetSystemProperty("java.myapp", "d"))
Log(GetSystemProperty("jdk.module.myapp.theme", "fallback"))
Log(GetSystemProperty("user.language.format", "f"))
Log(GetSystemProperty("user.country.display", "d"))"#,
    );
    assert_eq!(out, "light\nd\nfallback\nf\nd\n");
}

/// Keys and values keep every UTF-16 code unit, a lone surrogate included,
/// as Java's `Properties` does.
#[test]
fn properties_keep_utf16_code_units() {
    let out = output(
        &host(&[]),
        r#"Dim Emoji As String = "😀"
Dim High As String = Emoji.SubString2(0, 1)
Dim Low As String = Emoji.SubString2(1, 2)
SetSystemProperty("app.value", High)
Dim Back As String = GetSystemProperty("app.value", "none")
Log(Back = High)
Log(Back.Length)
SetSystemProperty(High, "high")
SetSystemProperty(Low, "low")
Log(GetSystemProperty(High, "none"))
Log(GetSystemProperty(Low, "none"))"#,
    );
    assert_eq!(out, "true\n1\nhigh\nlow\n");
}

#[test]
fn is_dev_tool_names_b4j() {
    let out = output(
        &host(&[]),
        r#"Log(IsDevTool("B4J"))
Log(IsDevTool("b4j"))
Log(IsDevTool("B4A"))
Log(IsDevTool(" b4j"))"#,
    );
    assert_eq!(out, "true\ntrue\nfalse\nfalse\n");
}

/// A system zone FerroBASIC cannot read (Windows without `TZ`) is not
/// taken as UTC: what depends on it refuses to run, naming L1L9.
#[test]
fn an_unknown_system_zone_is_refused() {
    let mut h = host(&[]);
    h.zone = ferro_interp::host::Zone::Unknown;
    let (stdout, outcome) = run_on(
        &h,
        &app_start(
            r#"Log(GetSystemProperty("user.language", "none"))
Log(GetSystemProperty("user.timezone", "none"))"#,
        ),
    );
    assert_eq!(stdout, "en\n");
    let error = outcome.error.unwrap();
    assert_eq!(error.kind, "ferro.NotSupportedError");
    assert!(error.message.contains("L1L9"), "{}", error.message);
}

/// A `TZ` whose ID Java would take from its tz database or from the time
/// of day does not become `user.timezone` under its own spelling: reading
/// it refuses to run, while a fixed offset Java names keeps its ID.
#[test]
fn a_zone_id_java_may_not_know_is_refused() {
    for tz in ["UTC+0:0:30", "GMT+é", "Europe/Rome", "Not/AZone"] {
        let (stdout, outcome) = run_on(
            &host(&[("TZ", tz)]),
            &app_start(
                r#"Log(GetSystemProperty("user.language", "none"))
Log(GetSystemProperty("user.timezone", "none"))"#,
            ),
        );
        assert_eq!(stdout, "en\n", "{tz}");
        let error = outcome.error.unwrap();
        assert_eq!(error.kind, "ferro.NotSupportedError", "{tz}");
        assert!(error.message.contains("L1L9"), "{tz}: {}", error.message);
    }
    let out = output(
        &host(&[("TZ", "GMT+3:5")]),
        r#"Log(GetSystemProperty("user.timezone", "none"))"#,
    );
    assert_eq!(out, "GMT-03:05\n");
}
