//! jCore's `DateTime` and the `$date{}`, `$time{}` and `$datetime{}`
//! formatters in running programs. The calendar, pattern, format and
//! parse engine's own tests are in `src/java_date/`; the expected values
//! here are OpenJDK's, in the reference settings (UTC, `en-US`).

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

fn reference() -> Host {
    host(&[("TZ", "UTC"), ("LC_ALL", "en_US.UTF-8")])
}

fn output_on(host: &Host, body: &str) -> String {
    let (stdout, outcome) = run_on(host, &app_start(body));
    assert_eq!(outcome.error, None, "{stdout}");
    stdout
}

fn output(body: &str) -> String {
    output_on(&reference(), body)
}

/// What the program printed before it stopped, and the error it stopped with.
fn failure_on(host: &Host, body: &str) -> (String, String) {
    let (stdout, outcome) = run_on(host, &app_start(body));
    let error = outcome.error.expect("the program to stop with an error");
    (stdout, format!("{error:?}"))
}

#[test]
fn formats_and_constants() {
    let out = output(
        r#"Dim t As Long = 1700000000123
Log(DateTime.Date(t) & " " & DateTime.Time(t))
Log(DateTime.DateFormat & " " & DateTime.TimeFormat)
Log(DateTime.TicksPerSecond & " " & DateTime.TicksPerMinute & " " & DateTime.TicksPerHour & " " & DateTime.TicksPerDay)
DateTime.DateFormat = "EEEE, d MMMM yyyy G 'w'w D F u a h K k z Z X XXX S"
Log(DateTime.Date(t))
DateTime.SetTimeZone(-3.5)
Log(DateTime.Date(t))
Log(DateTime.TimeZoneOffset & " " & DateTime.GetTimeZoneOffsetAt(0))"#,
    );
    assert_eq!(
        out,
        "11/14/2023 22:13:20\nMM/dd/yyyy HH:mm:ss\n1000 60000 3600000 86400000\n\
         Tuesday, 14 November 2023 AD w46 318 2 2 PM 10 10 22 UTC +0000 Z Z 123\n\
         Tuesday, 14 November 2023 AD w46 318 2 2 PM 6 6 18 GMT-03:30 -0330 -03 -03:30 123\n\
         -3.5 -3.5\n"
    );
}

#[test]
fn device_default_formats() {
    // JDK 19's en-US patterns (CLDR 41), before JDK 20's narrow no-break
    // space before AM and PM.
    let out =
        output("Log(DateTime.DeviceDefaultDateFormat & \"|\" & DateTime.DeviceDefaultTimeFormat)");
    assert_eq!(out, "MMM d, y|h:mm:ss a\n");
}

#[test]
fn smart_string_formatters() {
    let out = output(
        r#"Dim o As Object = "86400000"
DateTime.TimeFormat = "HH:mm"
Log($"${0} $date{0} $Time{0} $DateTime{o}"$)"#,
    );
    assert_eq!(out, "0 01/01/1970 00:00 01/02/1970 00:00\n");
}

#[test]
fn fields_and_add() {
    let out = output(
        r#"Dim t As Long = 1706702400000 ' 2024-01-31T12:00:00Z, a Wednesday
Log(DateTime.GetYear(t) & " " & DateTime.GetMonth(t) & " " & DateTime.GetDayOfMonth(t) & " " & DateTime.GetDayOfYear(t) & " " & DateTime.GetDayOfWeek(t) & " " & DateTime.GetHour(t) & " " & DateTime.GetMinute(t) & " " & DateTime.GetSecond(t))
Log(DateTime.Add(t, 0, 1, 0)) ' pinned to 29 February
Log(DateTime.Date(DateTime.Add(t, -1, 0, -31)))
Dim before As Long = -12219292800001 ' the last millisecond of the Julian calendar
Log(DateTime.GetYear(before) & " " & DateTime.GetMonth(before) & " " & DateTime.GetDayOfMonth(before) & " " & DateTime.GetDayOfYear(before) & " " & DateTime.GetDayOfWeek(before))"#,
    );
    assert_eq!(
        out,
        "2024 1 31 31 4 12 0 0\n1709208000000\n12/31/2022\n1582 10 4 277 5\n"
    );
}

#[test]
fn parsing() {
    let out = output(
        r#"Log(DateTime.DateParse("02/29/2024"))
Log(DateTime.DateParse("2/3/2020xyz")) ' a prefix is enough
Log(DateTime.DateParse(" 01/02/2020"))
For Each s As String In Array As String("02/30/2023", "13/01/2020")
    Try
        Log(DateTime.DateParse(s))
    Catch
        Log(LastException.Message)
    End Try
Next
DateTime.SetTimeZone(2) ' 01:30 at +2 is 23:30 the day before in UTC
Log(DateTime.DateTimeParse("01/01/2020", "01:30:00"))
Dim today As Long = DateTime.TimeParse("00:00:00")
Log((today + 2 * DateTime.TicksPerHour) Mod DateTime.TicksPerDay)"#,
    );
    assert_eq!(
        out,
        "1709164800000\n1580688000000\n1577923200000\n\
         java.text.ParseException: Unparseable date: \"02/30/2023\"\n\
         java.text.ParseException: Unparseable date: \"13/01/2020\"\n\
         1577835000000\n0\n"
    );
}

#[test]
fn invalid_patterns_raise_at_the_setters() {
    let out = output(
        r#"For Each p As String In Array As String("yyyy-MM-dd'T", "bad", "XXXX")
    Try
        DateTime.DateFormat = p
    Catch
        Log(LastException.Message)
    End Try
Next
Log(DateTime.DateFormat & " " & DateTime.TimeFormat)"#,
    );
    assert_eq!(
        out,
        "java.lang.IllegalArgumentException: Unterminated quote\n\
         java.lang.IllegalArgumentException: Illegal pattern character 'b'\n\
         java.lang.IllegalArgumentException: invalid ISO 8601 format: length=4\n\
         MM/dd/yyyy HH:mm:ss\n"
    );
}

#[test]
fn a_real_zone_is_refused_until_set_time_zone() {
    let h = host(&[("TZ", "Europe/Rome"), ("LC_ALL", "en_US.UTF-8")]);
    let (out, error) = failure_on(&h, "Log(DateTime.TicksPerDay)\nLog(DateTime.Date(0))");
    assert_eq!(out, "86400000\n");
    assert!(
        error.contains("NotSupported") || error.contains("L1L9"),
        "{error}"
    );
    let out = output_on(&h, "DateTime.SetTimeZone(1)\nLog(DateTime.Time(0))");
    assert_eq!(out, "01:00:00\n");
    // A two-digit year far from the edge of its hundred years does not
    // depend on the zone the formats were made in.
    let out = output_on(
        &h,
        "DateTime.SetTimeZone(1)\nDateTime.DateFormat = \"yy\"\nLog(DateTime.GetYear(DateTime.DateParse(\"05\")))",
    );
    assert_eq!(out, "2005\n");
}

#[test]
fn another_locale_is_refused_where_it_formats() {
    let h = host(&[("TZ", "UTC"), ("LC_ALL", "it_IT.UTF-8")]);
    let out = output_on(&h, "Log(DateTime.GetYear(0) & \" \" & DateTime.DateFormat)");
    assert_eq!(out, "1970 MM/dd/yyyy\n");
    let (out, error) = failure_on(&h, "Log(DateTime.Date(0))");
    assert_eq!(out, "");
    assert!(
        error.contains("it-IT") && error.contains("en_US.UTF-8"),
        "{error}"
    );
}

#[test]
fn a_parsed_zone_name_becomes_the_format_zone() {
    // `SimpleDateFormat` takes a zone name it parses as its own zone, even
    // when the parse then fails; `SetTimeZone`, `TimeParse` and
    // `DateTimeParse` set the formats back to the application's zone.
    let out = output(
        r#"DateTime.SetTimeZone(2)
DateTime.DateFormat = "yyyy-MM-dd HH:mm z"
DateTime.TimeFormat = "HH:mm z"
Log(DateTime.DateParse("1970-01-01 00:00 UTC"))
Log(DateTime.Date(0) & " | " & DateTime.Time(0) & " | " & DateTime.TimeZoneOffset)
Log(DateTime.DateTimeParse("1970-01-01 00:00 Greenwich Mean Time", "00:00 UTC"))
Log(DateTime.Date(0) & " | " & DateTime.Time(0))
Log(DateTime.DateParse("1970-01-01 00:00 GMT+03:00")) ' an offset is not a name
Log(DateTime.Date(0))
DateTime.DateFormat = "yyyy-MM-dd HH:mm z 'x'"
Try
    Log(DateTime.DateParse("1970-01-01 00:00 Greenwich Mean Time y"))
Catch
    Log("error")
End Try
Log(DateTime.Date(0))
DateTime.SetTimeZone(2)
Log(DateTime.Date(0))"#,
    );
    assert_eq!(
        out,
        "0\n1970-01-01 00:00 UTC | 02:00 GMT+02:00 | 2\n-7200000\n\
         1970-01-01 02:00 GMT+02:00 | 02:00 GMT+02:00\n-10800000\n\
         1970-01-01 02:00 GMT+02:00\nerror\n1970-01-01 00:00 GMT x\n\
         1970-01-01 02:00 GMT+02:00 x\n"
    );
}

#[test]
fn a_parse_that_reads_nothing_fails() {
    let out = output(
        r#"DateTime.DateFormat = ""
DateTime.TimeFormat = ""
Log("[" & DateTime.Date(0) & "]")
For Each s As String In Array As String("xyz", "")
    Try
        Log(DateTime.DateParse(s))
    Catch
        Log(LastException.Message)
    End Try
Next
Try
    Log(DateTime.TimeParse("12"))
Catch
    Log(LastException.Message)
End Try"#,
    );
    assert_eq!(
        out,
        "[]\njava.text.ParseException: Unparseable date: \"xyz\"\n\
         java.text.ParseException: Unparseable date: \"\"\n\
         java.text.ParseException: Unparseable date: \"12\"\n"
    );
}

#[test]
fn adding_months_in_1582() {
    // In a year numbered 1582, `Calendar.add` does not pin the day to the
    // month's length: it overflows into the next month, and October's
    // longest day is the 31st, though the month has 21 days.
    let out = output(
        r#"DateTime.DateFormat = "yyyy-MM-dd G"
For Each d As String In Array As String("1582-09-30 AD", "1582-01-31 AD", "1581-01-31 AD", "1582-01-31 BC", "1583-01-31 AD", "1581-10-10 AD")
    Log(DateTime.Date(DateTime.Add(DateTime.DateParse(d), 0, 1, 0)) & " " & DateTime.Date(DateTime.Add(DateTime.DateParse(d), 1, 0, 0)))
Next"#,
    );
    assert_eq!(
        out,
        "1582-10-30 AD 1583-09-30 AD
1582-03-03 AD 1583-01-31 AD
\
         1581-02-28 AD 1582-01-31 AD
1582-03-03 BC 1581-01-31 BC
\
         1583-02-28 AD 1584-01-31 AD
1581-11-10 AD 1582-10-20 AD
"
    );
}

#[test]
fn a_zone_name_read_is_the_zone_of_the_fields_after_it() {
    let body = |text: &str| {
        format!(
            "DateTime.DateFormat = \"yyyy-MM-dd HH:mm z z\"\n\
             Log(DateTime.DateParse(\"{text}\"))\n\
             DateTime.DateFormat = \"yyyy-MM-dd HH:mm z\"\nLog(DateTime.Date(0))"
        )
    };
    let gmt = host(&[("TZ", "GMT"), ("LC_ALL", "en_US.UTF-8")]);
    for (host, text, zone) in [
        (
            reference(),
            "1970-01-01 00:00 Greenwich Mean Time UTC",
            "UTC",
        ),
        (
            reference(),
            "1970-01-01 00:00 UTC Greenwich Mean Time",
            "GMT",
        ),
        (gmt.clone(), "1970-01-01 00:00 UTC GMT", "UTC"),
        (
            gmt,
            "1970-01-01 00:00 Greenwich Mean Time Coordinated Universal Time",
            "UTC",
        ),
    ] {
        let out = output_on(&host, &body(text));
        assert_eq!(out, format!("0\n1970-01-01 00:00 {zone}\n"), "{text}");
    }
}

#[test]
fn a_zone_name_sets_the_zone_but_not_the_offset() {
    // A name read (`UTC`, `Greenwich Mean Time`) makes its zone the
    // format's, but an offset read before or after it in the same text
    // still decides the instant; `GMT` at a field's start is an offset.
    // Each case gives, from a format in UTC, in GMT and at +2 hours, the
    // ticks, then `0` formatted with `HH:mm z` afterwards (OpenJDK's).
    let cases = [
        (
            "HH:mm z z",
            "00:00 +0230 UTC",
            "-9000000|00:00 UTC",
            "-9000000|00:00 UTC",
            "-9000000|00:00 UTC",
        ),
        (
            "HH:mm z z",
            "00:00 +0230 Greenwich Mean Time",
            "-9000000|00:00 GMT",
            "-9000000|00:00 GMT",
            "-9000000|00:00 GMT",
        ),
        (
            "HH:mm z z",
            "00:00 UTC +0230",
            "-9000000|00:00 UTC",
            "-9000000|00:00 UTC",
            "-9000000|00:00 UTC",
        ),
        (
            "HH:mm z z",
            "00:00 GMT+02:30 Coordinated Universal Time",
            "-9000000|00:00 UTC",
            "-9000000|00:00 UTC",
            "-9000000|00:00 UTC",
        ),
        (
            "HH:mm z z",
            "00:00 +0230 GMT",
            "0|00:00 UTC",
            "0|00:00 GMT",
            "0|02:00 GMT+02:00",
        ),
        (
            "HH:mm z",
            "00:00 UTC",
            "0|00:00 UTC",
            "0|00:00 UTC",
            "0|00:00 UTC",
        ),
        (
            "HH:mm Z Z",
            "00:00 -0100 UTC",
            "3600000|00:00 UTC",
            "3600000|00:00 UTC",
            "3600000|00:00 UTC",
        ),
        (
            "HH:mm X z",
            "00:00 +01 UTC",
            "-3600000|00:00 UTC",
            "-3600000|00:00 UTC",
            "-3600000|00:00 UTC",
        ),
        (
            "HH:mm z X",
            "00:00 UTC +01",
            "-3600000|00:00 UTC",
            "-3600000|00:00 UTC",
            "-3600000|00:00 UTC",
        ),
        (
            "HH:mm z z",
            "00:00 +0230 utc",
            "-9000000|00:00 UTC",
            "-9000000|00:00 UTC",
            "-9000000|00:00 UTC",
        ),
    ];
    let gmt = host(&[("TZ", "GMT"), ("LC_ALL", "en_US.UTF-8")]);
    for (pattern, text, utc, in_gmt, plus_two) in cases {
        let body = |setup: &str| {
            format!(
                "{setup}DateTime.DateFormat = \"{pattern}\"\n\
                 Dim t As String\nTry\n    t = DateTime.DateParse(\"{text}\")\n\
                 Catch\n    t = \"ERR\"\nEnd Try\n\
                 DateTime.DateFormat = \"HH:mm z\"\nLog(t & \"|\" & DateTime.Date(0))"
            )
        };
        assert_eq!(output(&body("")), format!("{utc}\n"), "{text}");
        assert_eq!(output_on(&gmt, &body("")), format!("{in_gmt}\n"), "{text}");
        let plus = output(&body("DateTime.SetTimeZone(2)\n"));
        assert_eq!(plus, format!("{plus_two}\n"), "{text}");
    }
}

#[test]
fn zone_text_that_names_no_zone_does_not_parse() {
    // OpenJDK 19 raises `ParseException` for a text that starts with no
    // zone name it knows (`Z`, `UT` and `Zulu` are none, nor the generic
    // `PT`), and FerroBASIC refuses a real zone's name (`PST`, even as a
    // prefix: `PSTX`), whose rules it does not know.
    let parse = |text: &str| {
        format!(
            "DateTime.DateFormat = \"yyyy-MM-dd z\"\nTry\n    Log(DateTime.DateParse(\"2020-01-01 {text}\"))\n\
             Catch\n    Log(LastException.Message)\nEnd Try"
        )
    };
    for text in ["bananas", "Z", "UT", "Zulu", "PT", "1"] {
        let out = output(&parse(text));
        assert_eq!(
            out,
            format!("java.text.ParseException: Unparseable date: \"2020-01-01 {text}\"\n")
        );
    }
    for text in [
        "PST",
        "pstx",
        "CET",
        "Pacific Standard Time",
        "Réunion Time",
    ] {
        let (out, error) = failure_on(&reference(), &parse(text));
        assert_eq!(out, "", "{text}");
        assert!(error.contains("other than UTC or GMT"), "{text}: {error}");
    }
}

#[test]
fn gmt_names_are_refused_while_the_default_zone_is_not_known() {
    // Europe/London's names are GMT's too, and Java prefers the default
    // zone's own names: in a real default zone, which FerroBASIC does not
    // know, `Greenwich Mean Time` is refused, while `UTC`, which no real
    // zone shares, still parses.
    let rome = host(&[("TZ", "Europe/Rome"), ("LC_ALL", "en_US.UTF-8")]);
    let body = |text: &str| {
        format!(
            "DateTime.SetTimeZone(1)\nDateTime.DateFormat = \"HH:mm z\"\n\
             Log(DateTime.DateParse(\"00:00 {text}\"))"
        )
    };
    assert_eq!(output_on(&rome, &body("UTC")), "0\n");
    let (out, error) = failure_on(&rome, &body("Greenwich Mean Time"));
    assert_eq!(out, "");
    assert!(error.contains("default time zone is not known"), "{error}");
    assert_eq!(output(&body("Greenwich Mean Time")), "0\n");
}

#[test]
fn time_parse_resets_only_the_time_format_zone() {
    let out = output(
        r#"DateTime.SetTimeZone(2)
DateTime.DateFormat = "yyyy-MM-dd HH:mm z"
Log(DateTime.DateParse("1970-01-01 00:00 UTC"))
DateTime.TimeParse("00:00:00")
Log(DateTime.Date(0))"#,
    );
    assert_eq!(out, "0\n1970-01-01 00:00 UTC\n");
}
