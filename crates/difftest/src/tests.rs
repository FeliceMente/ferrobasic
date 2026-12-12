use super::*;

/// A test whose `.bas` and outputs live in a fresh directory, removed when
/// the test ends.
struct Fixture {
    program: Program,
    dir: PathBuf,
}

impl std::ops::Deref for Fixture {
    type Target = Program;
    fn deref(&self) -> &Program {
        &self.program
    }
}

impl std::ops::DerefMut for Fixture {
    fn deref_mut(&mut self) -> &mut Program {
        &mut self.program
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn program(name: &str, status: Status, rejected: bool, expected: Option<(&str, &str)>) -> Fixture {
    let dir = std::env::temp_dir().join(format!("difftest-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.bas");
    fs::write(&path, "").unwrap();
    if let Some((ext, text)) = expected {
        fs::write(path.with_extension(ext), text).unwrap();
    }
    let program = Program {
        path,
        name: name.into(),
        modules: Vec::new(),
        status,
        rejected,
        deviation: (status == Status::Deviation).then(|| "D1".into()),
        uncaught_error: None,
        exit_code: 0,
        level: Some(0),
        features: vec!["f".into()],
    };
    Fixture { program, dir }
}

fn ran(stdout: &str) -> Run {
    Run::Ran {
        stdout: stdout.into(),
        error: None,
        exit_code: 0,
    }
}

#[test]
fn judges_each_kind_of_test() {
    let recorded = program("rec", Status::Recorded, false, Some(("expected", "1\n")));
    assert_eq!(verdict(&recorded, ran("1\n")).state, State::Pass);
    assert!(!verdict(&recorded, ran("1\n")).provisional);
    // Only the recording's line endings are normalized: what FerroBASIC
    // prints is compared as it is.
    assert_eq!(verdict(&recorded, ran("1\r\n")).state, State::Fail);
    let crlf = program("crlf", Status::Recorded, false, Some(("expected", "1\r\n")));
    assert_eq!(verdict(&crlf, ran("1\n")).state, State::Pass);
    let wrong = verdict(&recorded, ran("2\n"));
    assert_eq!(wrong.state, State::Fail);
    assert_eq!(
        wrong.detail,
        "stdout differs at line 1: expected \"1\", got \"2\""
    );
    assert_eq!(
        verdict(&recorded, Run::Rejected("why".into())).state,
        State::Fail
    );
    let provisional = program(
        "prov",
        Status::PendingRecording,
        false,
        Some(("provisional", "")),
    );
    let v = verdict(&provisional, ran(""));
    assert_eq!((v.state, v.provisional), (State::Pass, true));

    let negative = program("neg", Status::Negative, true, None);
    assert_eq!(
        verdict(&negative, Run::Rejected("why".into())).state,
        State::Pass
    );
    assert_eq!(verdict(&negative, ran("")).state, State::Fail);
    let pending = program("pend", Status::PendingRecording, true, None);
    assert_eq!(
        verdict(&pending, Run::Rejected("why".into())).state,
        State::Pending
    );
    assert_eq!(verdict(&pending, ran("")).state, State::Fail);
    let open = program("open", Status::PendingRecording, false, None);
    assert_eq!(verdict(&open, ran("x\n")).state, State::Pending);
    assert_eq!(
        verdict(&open, Run::Rejected("why".into())).state,
        State::Fail
    );
    let deviation = program("dev", Status::Deviation, false, None);
    assert_eq!(verdict(&deviation, ran("x\n")).state, State::Deviation);
    let no_output = program("none", Status::Recorded, false, None);
    assert_eq!(verdict(&no_output, ran("")).state, State::Fail);
    assert_eq!(
        verdict(&recorded, Run::Broken("boom".into())).detail,
        "boom"
    );
}

#[test]
fn a_recorded_test_needs_its_recording() {
    // A `.provisional` next to it does not stand in for the recording.
    let p = program(
        "recprov",
        Status::Recorded,
        false,
        Some(("provisional", "1\n")),
    );
    assert_eq!(
        verdict(&p, ran("1\n")).detail,
        "recorded, but has no .expected output"
    );
}

#[test]
fn a_refused_program_says_why() {
    let p = program("must", Status::Recorded, false, Some(("expected", "")));
    assert_eq!(
        verdict(&p, Run::Rejected("`x` is not declared".into())).detail,
        "rejected, but must build:\n`x` is not declared"
    );
    assert_eq!(
        first_error("t.bas:3:5: error: `x` is not declared\n      x\n1 error(s)\n"),
        "`x` is not declared"
    );
}

/// What `ferro run` does with a program, in process.
fn interpreted(body: &str) -> Run {
    run_text(&format!(
        "Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\n{body}\nEnd Sub\n"
    ))
}

fn run_text(source: &str) -> Run {
    let sources = ferro_cli::Sources::module(Path::new("t.bas"), source.to_string());
    interpret(&sources, &Arc::new(AtomicBool::new(false)))
}

#[test]
fn interprets_as_ferro_run_does() {
    // The module header is checked as `ferro run` checks it.
    let class = format!(
        "Type=Class\nVersion=10\n@EndOfDesignText@\n{}",
        "Sub Class_Globals\nEnd Sub\n"
    );
    assert!(matches!(run_text(&class), Run::Rejected(why) if why.contains("class module")));
    assert!(matches!(interpreted("Log(Missing)"), Run::Rejected(why) if why.contains("`Missing`")));
    // The exit code is the process's: its low 8 bits.
    assert!(matches!(
        interpreted("ExitApplication2(256 + 7)"),
        Run::Ran { exit_code: 7, .. }
    ));
}

#[test]
fn a_program_that_does_not_end_fails() {
    let p = program("loop", Status::Recorded, false, Some(("expected", "")));
    fs::write(
        &p.path,
        "Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\n    \
         Do While 1 = 1\n    Loop\nEnd Sub\n",
    )
    .unwrap();
    // The thread left behind spins until the test process ends; its
    // output, if any, is discarded.
    let v = judge(&p, &Target::Interp, Duration::from_millis(100));
    assert_eq!(
        (v.state, v.detail.as_str()),
        (State::Fail, "still running after 100ms: stopped")
    );
}

#[test]
fn a_timeout_too_long_for_a_deadline_is_none() {
    let p = program("forever", Status::Recorded, false, Some(("expected", "")));
    fs::write(
        &p.path,
        "Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\nEnd Sub\n",
    )
    .unwrap();
    assert_eq!(judge(&p, &Target::Interp, Duration::MAX).state, State::Pass);
    let out = output(Command::new(env!("CARGO")).arg("--version"), Duration::MAX);
    assert_eq!(out.unwrap().unwrap().code, Some(0));
}

#[test]
fn a_pending_test_with_a_recording_is_flagged() {
    let p = program(
        "stale",
        Status::PendingRecording,
        false,
        Some(("expected", "1\n")),
    );
    assert_eq!(
        verdict(&p, ran("1\n")).detail,
        "has a recording: set its status to \"recorded\" in its .meta.toml"
    );
}

#[test]
fn carriage_returns_show_in_the_diff() {
    assert_eq!(
        output_diff("1\n", "1\r\n"),
        "stdout differs at line 1: expected \"1\", got \"1\\r\"\n"
    );
}

#[test]
fn a_crash_is_not_a_program_ending() {
    let finished = |code, stderr: &str| Finished {
        code,
        stdout: Vec::new(),
        stderr: stderr.as_bytes().to_vec(),
        overflowed: false,
    };
    assert!(crashed(&finished(None, "")));
    // Windows: a stack overflow (0xC00000FD) ends the process with an
    // exception's code.
    assert!(crashed(&finished(Some(0xC00000FDu32 as i32), "")));
    // A program that only prints the words is not a panic.
    assert!(!crashed(&finished(Some(0), "the test panicked at noon\n")));
    assert!(crashed(&finished(
        Some(101),
        "thread 'main' panicked at src/x.rs:1:1:\nboom\n"
    )));
    // `ExitApplication2(101)` is a program's ending, not a crash.
    assert!(!crashed(&finished(Some(101), "")));
    assert!(!crashed(&finished(
        Some(1),
        "Error occurred on line: 5 (Main)\njava.lang.RuntimeException: x\n"
    )));
    assert_eq!(tail("1\n2\n3\n4\n5\n6\n7\n"), "3\n4\n5\n6\n7");
}

#[test]
fn a_missing_final_line_break_is_named() {
    assert_eq!(
        output_diff("a\n", "a"),
        "stdout differs at its end: a missing final line break\n"
    );
    assert_eq!(
        output_diff("a", "a\n"),
        "stdout differs at its end: an extra final line break\n"
    );
}

#[test]
fn output_past_the_limit_is_dropped() {
    let stop = Arc::new(AtomicBool::new(false));
    let mut out = Capture::new(&stop);
    std::io::Write::write_all(&mut out, &vec![b'x'; OUTPUT_LIMIT]).unwrap();
    assert!(!out.overflowed);
    std::io::Write::write_all(&mut out, b"y").unwrap();
    assert!(out.overflowed);
    assert_eq!(out.bytes.len(), OUTPUT_LIMIT);
}

#[test]
fn a_test_that_cannot_be_read_fails_alone() {
    let mut missing = program("missing", Status::Recorded, false, Some(("expected", "")));
    missing.path = missing.dir.join("nowhere.bas");
    let fine = program("fine", Status::Recorded, false, Some(("expected", "")));
    fs::write(
        &fine.path,
        "Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\nEnd Sub\n",
    )
    .unwrap();
    let programs = [missing.program.clone(), fine.program.clone()];
    let report = Report::run(&programs, &Target::Interp, DEFAULT_TIMEOUT);
    let states: Vec<_> = report.entries.iter().map(|e| e.verdict.state).collect();
    assert_eq!(states, [State::Fail, State::Pass]);
    assert!(
        report.entries[0]
            .verdict
            .detail
            .starts_with("could not be judged: "),
        "{}",
        report.entries[0].verdict.detail
    );
}

#[test]
fn output_must_be_utf8() {
    assert_eq!(text(b"ok\n".to_vec()).ok().as_deref(), Some("ok\n"));
    assert!(
        matches!(text(vec![0xff]), Err(Run::Broken(why)) if why == "stdout is not valid UTF-8")
    );
}

#[test]
fn output_left_behind_is_discarded() {
    let stop = Arc::new(AtomicBool::new(false));
    let mut out = Capture::new(&stop);
    std::io::Write::write_all(&mut out, b"kept").unwrap();
    stop.store(true, Ordering::Relaxed);
    std::io::Write::write_all(&mut out, b"dropped").unwrap();
    assert_eq!(out.bytes, b"kept");
}

#[test]
fn every_test_that_runs_has_its_error_and_exit_code_checked() {
    for status in [Status::Deviation, Status::PendingRecording] {
        let mut p = program(&format!("{status:?}"), status, false, None);
        p.uncaught_error = Some("java.lang.RuntimeException".into());
        p.exit_code = 1;
        let v = verdict(&p, ran("x\n"));
        assert_eq!(v.state, State::Fail, "{status:?}");
        assert!(
            v.detail
                .starts_with("uncaught error none, expected java.lang.RuntimeException"),
            "{status:?}: {}",
            v.detail
        );
        let crashed = Run::Ran {
            stdout: String::new(),
            error: Some("java.lang.RuntimeException".into()),
            exit_code: 1,
        };
        assert_ne!(verdict(&p, crashed).state, State::Fail, "{status:?}");
    }
}

#[test]
fn compares_the_error_and_the_exit_code() {
    let mut p = program("err", Status::Recorded, false, Some(("expected", "a\n")));
    p.uncaught_error = Some("java.lang.ArithmeticException".into());
    p.exit_code = 1;
    let run = |error: Option<&str>, exit_code| Run::Ran {
        stdout: "a\n".into(),
        error: error.map(String::from),
        exit_code,
    };
    assert_eq!(
        verdict(&p, run(Some("java.lang.ArithmeticException"), 1)).state,
        State::Pass
    );
    assert_eq!(
        verdict(&p, run(None, 0)).detail,
        "uncaught error none, expected java.lang.ArithmeticException\nexit code 0, expected 1"
    );
}

#[test]
fn diffs_name_the_first_differing_line() {
    assert_eq!(
        output_diff("a\nb\n", "a\n"),
        "stdout differs at line 2: expected \"b\", got end of output (2 lines expected, 1 printed)\n"
    );
}

#[test]
fn reads_the_uncaught_error_kind() {
    let stderr = "Error occurred on line: 7 (Main)\njava.lang.ArithmeticException: / by zero\n";
    assert_eq!(
        uncaught_error(stderr).as_deref(),
        Some("java.lang.ArithmeticException")
    );
    assert_eq!(uncaught_error("nothing here\n"), None);
}

#[test]
fn the_report_counts_by_state_and_group() {
    let entry = |name: &str, state, features: &[&str]| Entry {
        name: name.into(),
        level: Some(0),
        features: features.iter().map(|f| f.to_string()).collect(),
        verdict: Verdict::new(state, if state == State::Fail { "why" } else { "" }),
    };
    let report = Report {
        target: "interp",
        entries: vec![
            entry("a", State::Pass, &["for"]),
            entry("b", State::Fail, &["for", "map"]),
            entry("c", State::Pending, &["map"]),
        ],
    };
    assert_eq!(report.failed(), 1);
    let text = report.render(false, true);
    assert!(text.starts_with("FAIL b\n    why\n\n"), "{text}");
    assert!(text.contains("| level 0 | 1 | 1 | 0 | 1 |"), "{text}");
    assert!(text.contains("| for | 1 | 1 | 0 | 0 |"), "{text}");
    assert!(text.contains("| map | 0 | 1 | 0 | 1 |"), "{text}");
    assert!(text.ends_with("interp: 3 tests, 1 pass (0 against a provisional output), 1 fail, 0 deviation, 1 pending\n"), "{text}");
    assert!(report.render(true, false).contains("PENDING c\n"));
}

/// The whole corpus on the interpreter: nothing fails.
#[test]
fn the_corpus_passes_on_the_interpreter() {
    let report = Report::run(&ferro_corpus::programs(), &Target::Interp, DEFAULT_TIMEOUT);
    assert_eq!(report.failed(), 0, "\n{}", report.render(false, false));
    assert!(
        report
            .entries
            .iter()
            .any(|e| e.verdict.state == State::Pass)
    );
}

/// A test of several modules is checked and run as the project the
/// recorder builds from it. Refused with a diagnostic that names a later
/// level, it is pending, whatever its status; refused with any other, a
/// recorded one fails.
#[test]
fn a_test_of_several_modules_is_built_as_a_project() {
    const MAIN: &str =
        "Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\n    Log(1)\nEnd Sub\n";
    let with_module = |mut fixture: Fixture, kind: ferro_corpus::ModuleKind, code: &str| {
        fs::write(&fixture.path, MAIN).unwrap();
        let path = fixture.dir.join("Module2.bas");
        let header = match kind {
            ferro_corpus::ModuleKind::StaticCode => "StaticCode",
            ferro_corpus::ModuleKind::Class => "Class",
        };
        fs::write(
            &path,
            format!("B4J=true\nType={header}\nVersion=10\n@EndOfDesignText@\n{code}"),
        )
        .unwrap();
        fixture.level = Some(1);
        fixture.modules.push(ferro_corpus::Module {
            name: "Module2".into(),
            kind,
            path,
        });
        fixture
    };
    // A module that builds runs as part of the project.
    let built = with_module(
        program(
            "several-built",
            Status::Recorded,
            false,
            Some(("expected", "module2\n1\n")),
        ),
        ferro_corpus::ModuleKind::StaticCode,
        "Sub Process_Globals\n    Log(\"module2\")\nEnd Sub\n",
    );
    let v = judge(&built, &Target::Interp, DEFAULT_TIMEOUT);
    assert_eq!(v.state, State::Pass, "{}", v.detail);
    // The others use `Me` in a code module, refused as Level 1.
    let code = |fixture| {
        with_module(
            fixture,
            ferro_corpus::ModuleKind::StaticCode,
            "Sub Process_Globals\nEnd Sub\n\nSub S\n    Log(Me)\nEnd Sub\n",
        )
    };
    let recorded = code(program(
        "several-rec",
        Status::Recorded,
        false,
        Some(("expected", "1\n")),
    ));
    let v = judge(&recorded, &Target::Interp, DEFAULT_TIMEOUT);
    assert_eq!(
        (v.state, v.detail.as_str()),
        (State::Pending, "Level 1: not supported yet (recorded)")
    );
    // Nor does one that must build, whatever its status: it never ran.
    for (name, status) in [
        ("several", Status::PendingRecording),
        ("several-dev", Status::Deviation),
    ] {
        let test = code(program(name, status, false, None));
        let v = judge(&test, &Target::Interp, DEFAULT_TIMEOUT);
        assert_eq!(
            (v.state, v.detail.as_str()),
            (State::Pending, "Level 1: not supported yet"),
            "{name}"
        );
    }
    let class = with_module(
        program(
            "several-class",
            Status::Recorded,
            false,
            Some(("expected", "1\n")),
        ),
        ferro_corpus::ModuleKind::Class,
        "Sub Class_Globals\nEnd Sub\n",
    );
    let v = judge(&class, &Target::Interp, DEFAULT_TIMEOUT);
    assert_eq!(v.state, State::Pending, "{}", v.detail);
    // A negative test passes only when it is refused for an error in the
    // program, not for a construct FerroBASIC does not build yet.
    let negative = code(program("several-neg", Status::Negative, true, None));
    let v = judge(&negative, &Target::Interp, DEFAULT_TIMEOUT);
    assert_eq!(
        (v.state, v.detail.as_str()),
        (
            State::Pending,
            "refused only as Level 1: not checked yet (negative)"
        )
    );
    let firm = with_module(
        program("several-neg-firm", Status::Negative, true, None),
        ferro_corpus::ModuleKind::StaticCode,
        "Sub Process_Globals\n    Log((\nEnd Sub\n",
    );
    assert_eq!(
        judge(&firm, &Target::Interp, DEFAULT_TIMEOUT).state,
        State::Pass
    );
    // Any other refusal of a recorded test is a failure: a syntax error in
    // a module, here.
    let broken = with_module(
        program(
            "several-broken",
            Status::Recorded,
            false,
            Some(("expected", "1\n")),
        ),
        ferro_corpus::ModuleKind::StaticCode,
        "Sub Process_Globals\n    Log((\nEnd Sub\n",
    );
    let v = judge(&broken, &Target::Interp, DEFAULT_TIMEOUT);
    assert_eq!(v.state, State::Fail);
    assert!(
        v.detail
            .starts_with("rejected, but the original toolchain built it:\n"),
        "{}",
        v.detail
    );
    // Metadata that disagrees with the recording still fails.
    let unrecorded = code(program("several-unrec", Status::Recorded, false, None));
    assert_eq!(
        judge(&unrecorded, &Target::Interp, DEFAULT_TIMEOUT).detail,
        "recorded, but has no .expected output"
    );
    let stale = code(program(
        "several-stale",
        Status::PendingRecording,
        false,
        Some(("expected", "1\n")),
    ));
    assert_eq!(
        judge(&stale, &Target::Interp, DEFAULT_TIMEOUT).state,
        State::Fail
    );
}

/// A recorded test of Level 1 or higher that FerroBASIC refuses
/// (`ferro_rejects`): pending while the refusal names a later level, a
/// failure on any other refusal or when it builds. The counterpart of the
/// folder rule above; the verdict is the same on both targets.
#[test]
fn a_recorded_test_of_a_later_level_waits_for_its_construct() {
    let source = |fixture: &Fixture, body: &str| {
        fs::write(
            &fixture.path,
            format!(
                "Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\n{body}\nEnd Sub\n"
            ),
        )
        .unwrap();
    };
    let later = |name: &str, body: &str| {
        let mut fixture = program(name, Status::Recorded, true, Some(("expected", "1\n")));
        fixture.level = Some(1);
        source(&fixture, body);
        fixture
    };
    // Refused for a construct of a later level: pending.
    for (name, body) in [
        ("later-member", "    Log(Sender)"),
        ("later-type", "    Dim t As Timer"),
        ("later-keyword", "    Log(SubExists(Null, \"x\"))"),
        ("later-me", "    Log(Me)"),
    ] {
        let fixture = later(name, body);
        assert!(fixture.recorded_later_level());
        let v = judge(&fixture, &Target::Interp, DEFAULT_TIMEOUT);
        assert_eq!(v.state, State::Pending, "{name}: {}", v.detail);
        assert_eq!(v.detail, "Level 1: not supported yet (recorded)");
    }
    // The same through the text `ferro bundle` prints, as the standalone
    // target reads it.
    let fixture = later("later-bundle", "    Log(Sender)");
    let first = first_error(
        "t.bas:5:9: error: `Sender` is not supported at Level 0: it needs events (Level 1)\n",
    );
    let v = verdict(&fixture, Run::Rejected(first));
    assert_eq!(v.detail, "Level 1: not supported yet (recorded)");
    let mut level2 = later("later-level2", "    Sleep(0)");
    level2.level = Some(2);
    assert_eq!(
        judge(&level2, &Target::Interp, DEFAULT_TIMEOUT).detail,
        "Level 2: not supported yet (recorded)"
    );

    // Refused with a firm error: the original built it, so this is a bug.
    let firm = later("later-firm", "    Log(Missing(1))");
    let v = judge(&firm, &Target::Interp, DEFAULT_TIMEOUT);
    assert_eq!(v.state, State::Fail);
    assert_eq!(
        v.detail,
        "rejected, but the original toolchain built it:\n`Missing` is not declared"
    );
    // An unknown type is one too, unless it is a library type of a later
    // level the checker knows (`Timer`, above).
    let typo = later("later-typo", "    Dim n As Innt");
    let v = judge(&typo, &Target::Interp, DEFAULT_TIMEOUT);
    assert_eq!(v.state, State::Fail);
    assert_eq!(
        v.detail,
        "rejected, but the original toolchain built it:\n\
         unknown type `Innt`: library types are not supported at Level 0"
    );
    // Built: the marker goes, and the recording is compared.
    let builds = later("later-builds", "    Log(1)");
    let v = judge(&builds, &Target::Interp, DEFAULT_TIMEOUT);
    assert_eq!(v.state, State::Fail);
    assert_eq!(
        v.detail,
        "builds: remove ferro_rejects so its recording is compared"
    );
    // Its recording is still required.
    let mut unrecorded = program("later-unrec", Status::Recorded, true, None);
    unrecorded.level = Some(1);
    source(&unrecorded, "    Log(Sender)");
    assert_eq!(
        judge(&unrecorded, &Target::Interp, DEFAULT_TIMEOUT).detail,
        "recorded, but has no .expected output"
    );
    // A `.provisional` file does not stand in for it.
    let mut provisional = program(
        "later-prov",
        Status::Recorded,
        true,
        Some(("provisional", "1\n")),
    );
    provisional.level = Some(1);
    source(&provisional, "    Dim t As Timer");
    let v = verdict(
        &provisional,
        Run::Rejected(
            "`Timer` is not supported at Level 0: it needs timers and events (Level 1)".into(),
        ),
    );
    assert_eq!(
        (v.state, v.detail.as_str()),
        (State::Fail, "recorded, but has no .expected output")
    );
    assert_eq!(
        judge(&provisional, &Target::Interp, DEFAULT_TIMEOUT).detail,
        "recorded, but has no .expected output"
    );

    // At Level 0 a recorded test FerroBASIC refuses still fails, whatever
    // the diagnostic.
    let level0 = program(
        "level0-rec",
        Status::Recorded,
        false,
        Some(("expected", "1\n")),
    );
    source(&level0, "    Log(Sender)");
    let v = judge(&level0, &Target::Interp, DEFAULT_TIMEOUT);
    assert_eq!(v.state, State::Fail);
    assert!(
        v.detail.starts_with("rejected, but must build:\n"),
        "{}",
        v.detail
    );
}
