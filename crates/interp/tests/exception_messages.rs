//! `LastException.Message` texts the conformance runner cannot check.
//! `level0/exception_message_index` is a deviation test (D9), so the runner
//! does not compare its output: these keep the lines it shares with the
//! recording checked.

use std::path::Path;

mod common;

/// The lines a deviation test's `.meta.toml` records from B4J, as comments
/// after "the reference output … is:".
fn reference_output(meta: &str) -> Vec<String> {
    let mut lines = meta.lines().skip_while(|l| !l.trim_end().ends_with("is:"));
    lines.next().expect("no reference output in the metadata");
    lines
        .map_while(|l| l.strip_prefix("#   "))
        .map(str::to_owned)
        .collect()
}

#[test]
fn index_messages_match_the_recording_but_substring2() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance/level0");
    let source = std::fs::read_to_string(dir.join("exception_message_index.bas")).unwrap();
    let meta = std::fs::read_to_string(dir.join("exception_message_index.meta.toml")).unwrap();
    let recorded = reference_output(&meta);
    let (stdout, outcome) = common::run(&source);
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    let ours: Vec<&str> = stdout.lines().collect();
    assert_eq!(ours.len(), recorded.len(), "{stdout}");
    // D9: B4J's SubString2 text is not JDK 19's checkBoundsBeginEnd one.
    let deviation = ["substring begin=", "substring end=", "substring length="];
    for (ours, recorded) in ours.iter().zip(&recorded) {
        if deviation.iter().any(|d| recorded.starts_with(d)) {
            continue;
        }
        assert_eq!(*ours, recorded.as_str());
    }
    let checked = recorded
        .iter()
        .filter(|r| !deviation.iter().any(|d| r.starts_with(d)))
        .count();
    assert_eq!(checked, 10, "{recorded:?}");
}

#[test]
fn record_cast_names_the_generated_classes() {
    let source = "Sub Process_Globals\n    Type Foo (N As Int)\n    Type Bar (N As Int)\nEnd Sub\n\
                  Sub AppStart (Args() As String)\n    Dim F As Foo\n    F.Initialize\n    \
                  Dim O As Object = F\n    Try\n        Dim B As Bar = O\n        \
                  Log(B.N)\n    Catch\n        Log(LastException.Message)\n    End Try\nEnd Sub\n";
    let (stdout, outcome) = common::run(source);
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    assert_eq!(
        stdout,
        "java.lang.ClassCastException: class b4j.example.main$_foo cannot be cast to class \
         b4j.example.main$_bar (b4j.example.main$_foo and b4j.example.main$_bar are in \
         unnamed module of loader 'app')\n"
    );
}
