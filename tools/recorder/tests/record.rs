//! The whole recording flow on a small corpus, with a fake builder and a
//! fake Java instead of the original toolchain.
//!
//! The fake tools read instructions from the test's code, in comments:
//! `' OUT: text` prints a line in every locale, `' OUT-EN:` / `' OUT-IT:`
//! only in the reference locale / the machine's, `' THROW: kind` ends with
//! an uncaught error, `' HANG` never ends, `' NO BUILD` fails the build,
//! `' NO LIBRARY` fails it with a Java compiler error about the class path, and
//! `' REFUSE` fails it as the Java compiler did in recording run 21, naming
//! the line that holds `For Each`. In a module of a test of several modules,
//! `' REFUSE HERE` fails it with the toolchain's error on the line after it,
//! naming the module, `' JAVAC HERE` with a Java compiler error in the
//! module's generated file, and `' JAVAC ELSEWHERE` with one in a generated
//! file that is no module's. `' ENV: name` prints `name=` and what the
//! run's environment changes make of it (its value, `removed`, or
//! `inherited`), and `' ZONE` prints the JVM's `user.timezone` option.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ferro_corpus::Status;
use ferro_recorder::{Config, Environment, Run, Runner, Verdict, java, record, select};

struct Fake {
    builder: PathBuf,
}

impl Runner for Fake {
    fn run_in(
        &self,
        program: &Path,
        args: &[String],
        dir: &Path,
        _: Duration,
        env: &Environment,
    ) -> io::Result<Run> {
        // The builder runs in the recorder's environment; the settings query
        // and the programs without `_JAVA_OPTIONS`, the programs with the
        // test variables too.
        let expected = if program == self.builder {
            Environment::default()
        } else if args.iter().any(|a| a == "-jar") {
            java::test_environment()
        } else {
            java::settings_environment()
        };
        assert_eq!(*env, expected, "{args:?}");
        if program == self.builder {
            assert_eq!(args[0], "-Task=Build");
            let project = args.last().unwrap().strip_prefix("-Project=").unwrap();
            let text = fs::read_to_string(dir.join(project))?;
            if text.contains("' REFUSE") {
                // The builder counts lines from the one after the header.
                let code = text.split_once("@EndOfDesignText@").unwrap().1;
                let line = code
                    .lines()
                    .skip(1)
                    .position(|l| l.contains("For Each"))
                    .unwrap()
                    + 1;
                let error = format!(
                    "Error: B4J line: {line}\r\nFor Each v In o\r\n\
                     src\\b4j\\example\\main.java:46: error: incompatible types: Object cannot be converted to IterableList\r\n\
                     final anywheresoftware.b4a.BA.IterableList group3 = _o;\r\n1 error\r\n"
                );
                return Ok(Run {
                    code: Some(1),
                    stdout: format!("Compiling generated Java code.\r\nSystem.Exception: {error}\r\n   in h8.a(a A_0)\r\n{error}").into_bytes(),
                    ..Run::default()
                });
            }
            if let Some(error) = module_refusal(dir)? {
                return Ok(Run {
                    code: Some(1),
                    stdout: error.into_bytes(),
                    ..Run::default()
                });
            }
            if text.contains("' NO LIBRARY") {
                return Ok(Run {
                    code: Some(1),
                    stdout: b"Compiling generated Java code.\r\n\
                        src\\b4j\\example\\main.java:3: error: package anywheresoftware.b4a does not exist\r\n\
                        1 error\r\n"
                        .to_vec(),
                    ..Run::default()
                });
            }
            if text.contains("' NO BUILD") {
                return Ok(Run {
                    code: Some(1),
                    stdout: b"Error compiling program.\r\n".to_vec(),
                    ..Run::default()
                });
            }
            fs::create_dir_all(dir.join("Objects"))?;
            let jar = project.replace(".b4j", ".jar");
            fs::write(dir.join("Objects").join(jar), text)?;
            return Ok(Run {
                code: Some(0),
                ..Run::default()
            });
        }
        if args.iter().any(|a| a == "-XshowSettings:properties") {
            return Ok(Run {
                code: Some(0),
                stderr: b"Property settings:\r\n    java.version = 19.0.2\r\n    java.vendor = Oracle Corporation\r\n    os.name = Windows 10\r\n    os.version = 10.0\r\n    user.country = IT\r\n    user.language = it\r\n".to_vec(),
                ..Run::default()
            });
        }
        assert!(args.contains(&"-Dstdout.encoding=UTF-8".to_string()));
        let forced = args.iter().any(|a| a == "-Duser.language.format=en");
        let jar = args.last().unwrap();
        let text = fs::read_to_string(jar)?;
        let mut run = Run {
            code: Some(0),
            ..Run::default()
        };
        for line in text.lines() {
            let line = line.trim();
            if let Some(out) = line.strip_prefix("' OUT: ") {
                run.stdout.extend(format!("{out}\r\n").bytes());
            } else if let Some(out) =
                line.strip_prefix(if forced { "' OUT-EN: " } else { "' OUT-IT: " })
            {
                run.stdout.extend(format!("{out}\r\n").bytes());
            } else if let Some(kind) = line.strip_prefix("' THROW: ") {
                run.stderr.extend(
                    format!(
                        "main._appstart (java line: 9)\r\n{kind}: boom\r\n\tat x.y(Z.java:1)\r\n"
                    )
                    .bytes(),
                );
                run.code = Some(1);
            } else if let Some(n) = line.strip_prefix("' TRACE ") {
                for _ in 0..n.parse::<usize>().unwrap() {
                    run.stderr.extend(
                        b"	at java.util.ArrayList.equals(ArrayList.java:529)
",
                    );
                }
            } else if let Some(name) = line.strip_prefix("' ENV: ") {
                let value = match env.set.iter().find(|(k, _)| k == name) {
                    Some((_, v)) => v.as_str(),
                    None if env.remove.iter().any(|k| k == name) => "removed",
                    None => "inherited",
                };
                run.stdout.extend(format!("{name}={value}\r\n").bytes());
            } else if line == "' ZONE" {
                let zone = args
                    .iter()
                    .find_map(|a| a.strip_prefix("-Duser.timezone="))
                    .unwrap_or("the machine's");
                run.stdout.extend(format!("zone={zone}\r\n").bytes());
            } else if line == "' HANG" {
                return Ok(Run {
                    timed_out: true,
                    ..Run::default()
                });
            }
        }
        Ok(run)
    }
}

/// The builder's error for a `' REFUSE HERE` or `' JAVAC HERE` in a module
/// beside the project, with the line counted from the one after the
/// module's header.
fn module_refusal(dir: &Path) -> io::Result<Option<String>> {
    for e in fs::read_dir(dir)? {
        let path = e?.path();
        if path.extension().is_none_or(|x| x != "bas") {
            continue;
        }
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let text = fs::read_to_string(&path)?;
        let code = text.split_once("@EndOfDesignText@").unwrap().1;
        let lines: Vec<&str> = code.lines().skip(1).collect();
        let lower = name.to_lowercase();
        for (marker, javac) in [
            ("' REFUSE HERE", None),
            ("' JAVAC HERE", Some(lower.as_str())),
            ("' JAVAC ELSEWHERE", Some("elsewhere")),
        ] {
            let Some(i) = lines.iter().position(|l| l.contains(marker)) else {
                continue;
            };
            let (line, shown) = (i + 2, lines[i + 1].trim());
            return Ok(Some(if let Some(java) = javac {
                format!(
                    "Error: B4J line: {line}\r\n{shown}\r\n\
                     src\\b4j\\example\\{java}.java:12: error: cannot find symbol\r\n1 error\r\n"
                )
            } else {
                format!(
                    "Error parsing program.\r\nError description: Unknown member: x\r\n\
                     Error occurred on line: {line} ({name})\r\n{shown}\r\nWord: x\r\n"
                )
            }));
        }
    }
    Ok(None)
}

const PENDING: &str =
    "status = \"pending-recording\"   # pending-recording | recorded | deviation | negative
level = 0

# Hand-derived output, used until a recording exists. See docs/compatibility-testing.md.
[provisional]
basis = \"source\"

# Filled in by tools/recorder when the expected output is recorded:
# [recording]
# product = \"B4J\"
# version = \"\"
";

/// A fresh copy of a tiny repository: its root.
fn repo(name: &str, tests: &[(&str, &str, &str, Option<&str>)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("recorder")
        .join(name);
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    let level0 = root.join("tests/conformance/level0");
    fs::create_dir_all(&level0).unwrap();
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(
        root.join("docs/deviations.md"),
        "| ID |\n| --- |\n| D9 | x |\n",
    )
    .unwrap();
    for (test, code, meta, provisional) in tests {
        fs::write(level0.join(format!("{test}.bas")), code).unwrap();
        fs::write(level0.join(format!("{test}.meta.toml")), meta).unwrap();
        if let Some(p) = provisional {
            fs::write(level0.join(format!("{test}.provisional")), p).unwrap();
        }
    }
    root
}

fn config(root: &Path) -> Config {
    Config {
        corpus: root.join("tests/conformance"),
        out: root.join("out"),
        builder: root.join("Builder.exe"),
        java: root.join("java.exe"),
        version: "10.30".into(),
        only: Vec::new(),
        rerecord: false,
        keep: false,
        dry_run: false,
        base_folder: true,
        build_timeout: Duration::from_secs(5),
        run_timeout: Duration::from_secs(5),
        date: "2026-10-25".into(),
    }
}

fn fake(root: &Path) -> Fake {
    Fake {
        builder: root.join("Builder.exe"),
    }
}

fn read(path: PathBuf) -> String {
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every file under `dir`, with its contents.
fn snapshot(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        if path.is_dir() {
            out.extend(snapshot(&path));
        } else {
            out.push((path.clone(), fs::read(&path).unwrap()));
        }
    }
    out.sort();
    out
}

#[test]
fn records_every_kind_of_test() {
    let uncaught = PENDING.replace(
        "level = 0\n",
        "level = 0\nuncaught_error = \"java.lang.RuntimeException\"\n",
    );
    let root = repo(
        "every_kind",
        &[
            ("same", "' OUT: 1\n' OUT: 2\n", PENDING, Some("1\n2\n")),
            (
                "differs",
                "' OUT: 1\n' OUT: three\n",
                PENDING,
                Some("1\n3\n"),
            ),
            ("open", "' OUT-EN: 1.5\n' OUT-IT: 1,5\n", PENDING, None),
            (
                "throws",
                "' OUT: a\n' THROW: java.lang.RuntimeException\n",
                &uncaught,
                Some("a\n"),
            ),
            (
                "exits",
                "' THROW: java.lang.ArithmeticException\n",
                PENDING,
                Some(""),
            ),
            (
                "rejected",
                "' NO BUILD\n",
                "status = \"negative\"\nlevel = 0\n",
                None,
            ),
            (
                "accepted",
                "' OUT: x\n",
                "status = \"negative\"\nlevel = 0\n",
                None,
            ),
            (
                "deviation",
                "' OUT: d\n",
                "status = \"deviation\"\ndeviation = \"D9\"\nlevel = 0\n",
                None,
            ),
            (
                "refused_deviation",
                "' NO BUILD\n",
                "status = \"deviation\"\ndeviation = \"D9\"\nlevel = 0\n",
                None,
            ),
        ],
    );
    let before = snapshot(&root.join("tests"));
    let summary = record(&config(&root), &fake(&root)).unwrap();
    // The repository is never changed.
    assert_eq!(snapshot(&root.join("tests")), before);

    let verdict = |name: &str| {
        let e = summary
            .entries
            .iter()
            .find(|e| e.name == format!("level0/{name}"))
            .unwrap();
        (e.verdict, e.disagrees)
    };
    assert_eq!(verdict("same"), (Verdict::Recorded, false));
    assert_eq!(verdict("differs"), (Verdict::Recorded, true));
    assert_eq!(verdict("open"), (Verdict::Recorded, true));
    assert_eq!(verdict("throws"), (Verdict::Recorded, false));
    assert_eq!(verdict("exits"), (Verdict::Recorded, true));
    assert_eq!(verdict("rejected"), (Verdict::Rejected, false));
    assert_eq!(verdict("accepted"), (Verdict::NegativeAccepted, true));
    assert_eq!(verdict("deviation"), (Verdict::DeviationOutput, false));
    // A deviation the original refuses to build is not a failure.
    assert_eq!(
        verdict("refused_deviation"),
        (Verdict::DeviationOutput, false)
    );
    assert_eq!(summary.failures(), 1);

    let out = root.join("out");
    let conf = out.join("tests/conformance/level0");
    assert_eq!(read(conf.join("same.expected")), "1\n2\n");
    let meta = read(conf.join("same.meta.toml"));
    assert!(meta.starts_with("status = \"recorded\""));
    assert!(!meta.contains("provisional"));
    assert!(meta.contains("version = \"10.30\"\n"));
    assert!(meta.contains("java = \"19.0.2 (Oracle Corporation)\"\n"));
    assert!(meta.contains("platform = \"Windows 10 10.0\"\n"));
    assert!(meta.contains("machine_locale = \"it-IT\"\nmachine_locale_output = \"same\"\n"));
    // The output in the machine's locale is kept when it differs.
    assert_eq!(read(conf.join("open.expected")), "1.5\n");
    assert_eq!(read(conf.join("open.it-IT.expected")), "1,5\n");
    assert!(read(conf.join("open.meta.toml")).contains("machine_locale_output = \"differs\""));
    assert!(!conf.join("same.it-IT.expected").exists());
    // How a program ends goes in the metadata when it was wrong there.
    assert_eq!(read(conf.join("throws.expected")), "a\n");
    assert!(
        read(conf.join("throws.meta.toml"))
            .contains("uncaught_error = \"java.lang.RuntimeException\"")
    );
    assert!(
        read(conf.join("exits.meta.toml"))
            .contains("uncaught_error = \"java.lang.ArithmeticException\"")
    );
    assert!(read(conf.join("rejected.meta.toml")).contains("rejected = true"));
    assert!(!conf.join("accepted.meta.toml").exists());
    assert!(!conf.join("deviation.expected").exists());
    assert_eq!(
        read(out.join("deviation-outputs/level0/deviation.txt")),
        "d\n"
    );
    assert_eq!(
        read(out.join("remove.txt")),
        "tests/conformance/level0/differs.provisional\n\
         tests/conformance/level0/exits.provisional\n\
         tests/conformance/level0/same.provisional\n\
         tests/conformance/level0/throws.provisional\n"
    );
    let report = read(out.join("report.md"));
    assert!(report.contains("9 tests: 1 failed, 4 disagree"));
    assert!(report.contains("The original toolchain refused to build it."));
    assert!(report.contains("- 3\n+ three\n"));
    assert!(report.contains("In the machine's locale (it-IT) the output differs"));
    assert!(report.contains("**The metadata said the program ends with exit code 0; it ends with an uncaught `java.lang.ArithmeticException`.**"));
    assert!(report.contains("main._appstart (java line: 9)"));
    // The generated projects are gone.
    assert!(!out.join("work").exists());
}

#[test]
fn reports_builds_that_fail_or_hang() {
    let root = repo(
        "failures",
        &[
            ("broken", "' NO BUILD\n", PENDING, Some("x\n")),
            ("hangs", "' HANG\n", PENDING, Some("x\n")),
            (
                "overflows",
                "' THROW: java.lang.StackOverflowError\n' TRACE 100\n",
                PENDING,
                Some(""),
            ),
        ],
    );
    let mut config = config(&root);
    config.keep = true;
    let summary = record(&config, &fake(&root)).unwrap();
    let verdicts: Vec<_> = summary.entries.iter().map(|e| e.verdict).collect();
    assert_eq!(
        verdicts,
        [Verdict::BuildFailed, Verdict::TimedOut, Verdict::Recorded]
    );
    assert_eq!(summary.failures(), 2);
    let out = root.join("out");
    let report = read(out.join("report.md"));
    assert!(report.contains("Error compiling program."));
    assert!(report.contains("3 tests: 2 failed"));
    // A long trace is cut.
    assert_eq!(report.matches("ArrayList.equals").count(), 37);
    assert!(report.contains("… 63 more lines\n"));
    // --keep leaves the generated project, a console project with the code.
    let project = read(out.join("work/level0-broken/broken.b4j"));
    assert!(project.starts_with("AppType=StandardJava\n"));
    assert!(project.ends_with("#End Region\n\n' NO BUILD\n"));
}

#[test]
fn records_the_refusal_of_a_pending_probe() {
    const REFUSED: &str = "Sub AppStart (Args() As String)\n    ' REFUSE\n    Dim o As Object = 5\n    For Each v In o\n    Next\nEnd Sub\n";
    let rejects = PENDING.replace("level = 0\n", "level = 0\nferro_rejects = true\n");
    let root = repo(
        "refused",
        &[
            ("refused", REFUSED, PENDING, Some("5\n")),
            ("refused_rejects", REFUSED, &rejects, None),
            (
                "refused_negative",
                REFUSED,
                "status = \"negative\"\nlevel = 0\n",
                None,
            ),
            // An error in no known form is not read as a refusal.
            ("broken", "' NO BUILD\n", PENDING, None),
            // Nor is a Java compiler error tied to no line of the program.
            ("no_library", "' NO LIBRARY\n", PENDING, None),
        ],
    );
    let summary = record(&config(&root), &fake(&root)).unwrap();
    let verdicts: Vec<_> = summary
        .entries
        .iter()
        .map(|e| (e.name.as_str(), e.verdict, e.disagrees))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("level0/broken", Verdict::BuildFailed, false),
            ("level0/no_library", Verdict::BuildFailed, false),
            ("level0/refused", Verdict::Refused, true),
            ("level0/refused_negative", Verdict::Rejected, false),
            ("level0/refused_rejects", Verdict::Refused, false),
        ]
    );
    // A refusal is a decision to make, not a pass.
    assert_eq!((summary.failures(), summary.refused()), (4, 2));

    let out = root.join("out");
    let conf = out.join("tests/conformance/level0");
    let error = "rejected = true   # the original toolchain refused to build it\n\
        # Error: javac: incompatible types: Object cannot be converted to IterableList\n\
        # On line 4 of the test (the builder's line 9): For Each v In o\n\
        date = \"2026-10-25\"\n";
    let meta = read(conf.join("refused.meta.toml"));
    // The status, and the hand-derived output's table, stay.
    assert!(meta.starts_with("status = \"pending-recording\""), "{meta}");
    assert!(
        meta.contains("[provisional]\nbasis = \"source\"\n"),
        "{meta}"
    );
    assert!(meta.contains("\n[recording]\nproduct = \"B4J\"\nversion = \"10.30\"\n"));
    assert!(
        meta.contains("platform = \"Windows 10 10.0\"\njava = \"19.0.2 (Oracle Corporation)\"\n")
    );
    assert!(meta.contains("machine_locale = \"it-IT\"\nrejected = true"));
    assert!(meta.ends_with(error), "{meta}");
    let meta = read(conf.join("refused_rejects.meta.toml"));
    assert!(meta.contains("ferro_rejects = true\n") && meta.ends_with(error));
    // A negative test's refusal gets the error too.
    assert!(read(conf.join("refused_negative.meta.toml")).ends_with(error));
    assert!(!conf.join("broken.meta.toml").exists());
    assert!(!conf.join("no_library.meta.toml").exists());
    assert!(!conf.join("refused.expected").exists());
    // The `.provisional` file stays until a person decides.
    assert_eq!(read(out.join("remove.txt")), "");

    let report = read(out.join("report.md"));
    assert!(report.contains("5 tests: 4 failed (2 refused by the original toolchain: decide whether they are negative), 1 disagree"));
    assert!(report.contains(
        "| `level0/refused` | **refused by the original toolchain: decide whether it is negative** | **yes** |"
    ));
    assert!(report.contains("| `level0/broken` | **build failed** |  |"));
    assert!(report.contains("| `level0/no_library` | **build failed** |  |"));
    assert!(report.contains("package anywheresoftware.b4a does not exist"));
    assert!(report.contains("still `pending-recording`: decide whether the test is `negative`"));
    assert!(report.contains("**Its `.provisional` file expected it to build.**"));
    assert!(report.contains("main.java:46: error"));

    // Applied to the repository, the probes still load as pending.
    for name in ["refused", "refused_rejects"] {
        let meta = format!("{name}.meta.toml");
        fs::copy(
            conf.join(&meta),
            root.join("tests/conformance/level0").join(&meta),
        )
        .unwrap();
    }
    fs::remove_file(root.join("tests/conformance/level0/refused.provisional")).unwrap();
    let programs = ferro_corpus::programs_in(&root.join("tests/conformance"));
    let loaded = |name: &str| {
        let p = programs
            .iter()
            .find(|p| p.name == format!("level0/{name}"))
            .unwrap();
        (p.status, p.rejected)
    };
    assert_eq!(loaded("refused"), (Status::PendingRecording, false));
    assert_eq!(loaded("refused_rejects"), (Status::PendingRecording, true));
}

#[test]
fn fixes_the_time_zone_and_the_environment() {
    let root = repo(
        "contract",
        &[(
            "contract",
            "' ZONE\n' ENV: FERRO_TEST_ENV\n' ENV: FERRO_TEST_UNSET\n' ENV: _JAVA_OPTIONS\n' ENV: PATH\n",
            PENDING,
            None,
        )],
    );
    let summary = record(&config(&root), &fake(&root)).unwrap();
    assert_eq!(summary.entries[0].verdict, Verdict::Recorded);
    let out = root.join("out");
    let conf = out.join("tests/conformance/level0");
    assert_eq!(
        read(conf.join("contract.expected")),
        "zone=UTC\nFERRO_TEST_ENV=b4x\nFERRO_TEST_UNSET=removed\n_JAVA_OPTIONS=removed\nPATH=inherited\n"
    );
    // The run in the machine's locale has the same zone and environment.
    let meta = read(conf.join("contract.meta.toml"));
    assert!(
        meta.contains("machine_locale_output = \"same\"\n"),
        "{meta}"
    );
    assert!(meta.contains(
        "locale = \"en-US\"   # forced: the reference locale\n\
         timezone = \"UTC\"   # forced: the reference time zone\n"
    ));
    let report = read(out.join("report.md"));
    assert!(report.contains("- Time zone: UTC (forced, in every run)\n"));
    assert!(report.contains(
        "- Environment: `FERRO_TEST_ENV=b4x` set, `FERRO_TEST_UNSET` and `_JAVA_OPTIONS` removed (in every run)\n"
    ));
}

#[test]
fn selects_tests_by_name() {
    let recorded = PENDING.replace("pending-recording\"", "recorded\"");
    let root = repo(
        "select",
        &[("a", "", PENDING, None), ("b", "", &recorded, None)],
    );
    let mut config = config(&root);
    let names =
        |c: &Config| -> Vec<String> { select(c).unwrap().into_iter().map(|p| p.name).collect() };
    assert_eq!(names(&config), ["level0/a"]);
    config.rerecord = true;
    assert_eq!(names(&config), ["level0/a", "level0/b"]);
    config.only = vec!["b".into(), "level0/a.bas".into(), "a".into()];
    assert_eq!(names(&config), ["level0/a", "level0/b"]);
    config.only = vec!["c".into()];
    assert_eq!(
        select(&config).unwrap_err(),
        "no conformance test is called c"
    );
    // A dry run writes nothing.
    config.only = Vec::new();
    config.dry_run = true;
    record(&config, &fake(&root)).unwrap();
    assert!(!root.join("out").exists());
}

const STATIC: &str = "B4J=true\r\nGroup=Default Group\r\nModulesStructureVersion=1\r\nType=StaticCode\r\nVersion=10\r\n@EndOfDesignText@\r\n";
const CLASS: &str = "B4J=true\r\nGroup=Default Group\r\nModulesStructureVersion=1\r\nType=Class\r\nVersion=10\r\n@EndOfDesignText@\r\n";
/// A pending probe of several modules: FerroBASIC does not build it yet,
/// with no `ferro_rejects`, as the corpus counts such tests apart.
const PROBE: &str = "status = \"pending-recording\"\nlevel = 1\n";

/// A repository whose one test is the folder `level1/<test>`, holding
/// `files` (name, text).
fn folder_repo(name: &str, test: &str, files: &[(&str, String)]) -> PathBuf {
    let root = repo(name, &[]);
    let folder = root.join("tests/conformance/level1").join(test);
    fs::create_dir_all(&folder).unwrap();
    for (file, text) in files {
        fs::write(folder.join(file), text).unwrap();
    }
    root
}

#[test]
fn records_a_test_of_several_modules() {
    let counter = format!("{CLASS}Sub Class_Globals\r\nEnd Sub\r\n");
    let module2 = format!("{STATIC}Sub Process_Globals\r\n    ' OUT: module2\r\nEnd Sub\r\n");
    let root = folder_repo(
        "several_modules",
        "order",
        &[
            ("Main.bas", "' OUT: main\n".into()),
            ("Main.meta.toml", PROBE.into()),
            ("Module2.bas", module2.clone()),
            ("Counter.bas", counter.clone()),
        ],
    );
    let mut config = config(&root);
    config.keep = true;
    config.dry_run = true;
    record(&config, &fake(&root)).unwrap();
    config.dry_run = false;
    let summary = record(&config, &fake(&root)).unwrap();
    assert_eq!(summary.entries.len(), 1);
    assert_eq!(summary.entries[0].name, "level1/order");
    assert_eq!(summary.entries[0].verdict, Verdict::Recorded);

    // The project names the modules, which sit beside it byte for byte.
    let work = root.join("out/work/level1-order");
    let project = read(work.join("Main.b4j"));
    assert!(
        project.starts_with(
            "AppType=StandardJava\nBuild1=Default,b4j.example\nGroup=Default Group\n\
             Library1=jcore\nModule1=Counter\nModule2=Module2\nNumberOfFiles=0\n\
             NumberOfLibraries=1\nNumberOfModules=2\nVersion=10\n@EndOfDesignText@\n"
        ),
        "{project}"
    );
    assert!(project.ends_with("#End Region\n\n' OUT: main\n"));
    assert_eq!(read(work.join("Counter.bas")), counter);
    assert_eq!(read(work.join("Module2.bas")), module2);
    assert!(work.join("Objects/Main.jar").is_file());

    // The outputs sit beside `Main.bas`, with its stem.
    let conf = root.join("out/tests/conformance/level1/order");
    assert_eq!(read(conf.join("Main.expected")), "main\n");
    assert!(read(conf.join("Main.meta.toml")).contains("[recording]"));
    assert!(
        !root
            .join("out/tests/conformance/level1/order.expected")
            .exists()
    );

    // Applied to the repository, the recording loads: recorded, with its
    // output, though FerroBASIC does not build several modules yet.
    let folder = root.join("tests/conformance/level1/order");
    for file in ["Main.meta.toml", "Main.expected"] {
        fs::copy(conf.join(file), folder.join(file)).unwrap();
    }
    let programs = ferro_corpus::programs_in(&root.join("tests/conformance"));
    let order = &programs[0];
    assert_eq!(order.name, "level1/order");
    assert_eq!(order.status, Status::Recorded);
    assert!(!order.rejected);
    assert_eq!(order.expected_output().as_deref(), Some("main\n"));
    assert_eq!(order.modules.len(), 2);
}

#[test]
fn maps_a_refusal_to_the_module_named() {
    let meta = |root: &Path| read(root.join("out/tests/conformance/level1/t/Main.meta.toml"));
    let counter = format!("{CLASS}Sub Class_Globals\r\nEnd Sub\r\n' REFUSE HERE\r\nLog(x)\r\n");
    // In the toolchain's form: the module is named.
    let root = folder_repo(
        "refused_module",
        "t",
        &[
            ("Main.bas", "Sub AppStart\nLog(x)\nEnd Sub\n".into()),
            ("Main.meta.toml", PROBE.into()),
            ("Counter.bas", counter.clone()),
        ],
    );
    let summary = record(&config(&root), &fake(&root)).unwrap();
    assert_eq!(summary.entries[0].verdict, Verdict::Refused);
    assert!(
        meta(&root).contains("# On line 10 of Counter.bas (the builder's line 4): Log(x)\n"),
        "{}",
        meta(&root)
    );

    // In the Java compiler's form: the module's name in lower case, and the
    // code shown verified in that file.
    let javac = counter.replace("REFUSE HERE", "JAVAC HERE");
    let root = folder_repo(
        "javac_module",
        "t",
        &[
            ("Main.bas", "Sub AppStart\nLog(x)\nEnd Sub\n".into()),
            ("Main.meta.toml", PROBE.into()),
            ("Counter.bas", javac.clone()),
        ],
    );
    record(&config(&root), &fake(&root)).unwrap();
    assert!(
        meta(&root).contains("# On line 10 of Counter.bas (the builder's line 4): Log(x)\n"),
        "{}",
        meta(&root)
    );

    // A generated file that is no module's: a single verified match is
    // kept, two are not, as nothing tells them apart.
    let elsewhere = counter.replace("REFUSE HERE", "JAVAC ELSEWHERE");
    let files = |other: Option<&str>| {
        let mut files = vec![
            ("Main.bas", "Sub AppStart\nLog(x)\nEnd Sub\n".to_string()),
            ("Main.meta.toml", PROBE.to_string()),
            ("Counter.bas", elsewhere.clone()),
        ];
        if let Some(text) = other {
            files.push(("Other.bas", text.to_string()));
        }
        files
    };
    let root = folder_repo("unique_module", "t", &files(Some(CLASS)));
    record(&config(&root), &fake(&root)).unwrap();
    assert!(
        meta(&root).contains("# On line 10 of Counter.bas (the builder's line 4): Log(x)\n"),
        "{}",
        meta(&root)
    );
    let root = folder_repo("ambiguous_module", "t", &files(Some(&elsewhere)));
    record(&config(&root), &fake(&root)).unwrap();
    assert!(
        meta(&root).contains("# On the builder's line 4: Log(x)\n"),
        "{}",
        meta(&root)
    );
}

/// A pending probe FerroBASIC refuses (`ferro_rejects`) that the original
/// toolchain builds: recorded, with `ferro_rejects` kept and its output
/// written. At Level 1 and higher the corpus loads that as it is, pending
/// until FerroBASIC implements its construct; at Level 0 it is refused, and
/// the report says a decision is needed.
#[test]
fn records_a_built_probe_that_ferro_rejects() {
    const PROBE: &str = "# Conformance test metadata.\nstatus = \"pending-recording\"\n\
        ferro_rejects = true   # until FerroBASIC implements it\nlevel = 1\n\
        features = [\"x\"]\n\n\
        # Filled in by tools/recorder when the expected output is recorded:\n\
        # [recording]\n# product = \"B4J\"\n";
    let level0 = PROBE.replace("level = 1", "level = 0");
    let root = repo(
        "built_rejects",
        &[("probe0", "' OUT: zero\n", &level0, None)],
    );
    let level1 = root.join("tests/conformance/level1");
    fs::create_dir_all(&level1).unwrap();
    let level2 = PROBE.replace("level = 1", "level = 2");
    for (name, code, meta) in [
        ("probe1", "' OUT: one\n", PROBE),
        (
            "probe1_throws",
            "' OUT: a\n' THROW: java.lang.RuntimeException\n",
            &level2,
        ),
    ] {
        fs::write(level1.join(format!("{name}.bas")), code).unwrap();
        fs::write(level1.join(format!("{name}.meta.toml")), meta).unwrap();
    }
    let summary = record(&config(&root), &fake(&root)).unwrap();
    let verdicts: Vec<_> = summary
        .entries
        .iter()
        .map(|e| (e.name.as_str(), e.verdict))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("level0/probe0", Verdict::Recorded),
            ("level1/probe1", Verdict::Recorded),
            ("level1/probe1_throws", Verdict::Recorded),
        ]
    );

    let out = root.join("out/tests/conformance");
    for (name, output) in [
        ("level0/probe0", "zero\n"),
        ("level1/probe1", "one\n"),
        ("level1/probe1_throws", "a\n"),
    ] {
        assert_eq!(read(out.join(format!("{name}.expected"))), output);
        let meta = read(out.join(format!("{name}.meta.toml")));
        assert!(meta.contains("status = \"recorded\"\n"), "{meta}");
        assert!(meta.contains("ferro_rejects = true"), "{meta}");
        assert!(meta.contains("\n[recording]\n"), "{meta}");
    }
    assert!(
        read(out.join("level1/probe1_throws.meta.toml"))
            .contains("uncaught_error = \"java.lang.RuntimeException\"")
    );
    // Every one of them is left to a decision in the report.
    let report = read(root.join("out/report.md"));
    assert_eq!(
        report
            .matches("FerroBASIC rejects this test (`ferro_rejects`): decide what to do")
            .count(),
        3,
        "{report}"
    );

    // Applied to the repository, the Level 1 and 2 tests load: recorded,
    // still refused by FerroBASIC, with their output and how they end.
    for name in ["level1/probe1", "level1/probe1_throws"] {
        for ext in ["meta.toml", "expected"] {
            let file = format!("{name}.{ext}");
            fs::copy(out.join(&file), root.join("tests/conformance").join(&file)).unwrap();
        }
    }
    let programs = ferro_corpus::programs_in(&root.join("tests/conformance"));
    let later: Vec<_> = programs
        .iter()
        .filter(|p| p.name.starts_with("level1/"))
        .map(|p| {
            (
                p.name.as_str(),
                p.status,
                p.recorded_later_level(),
                p.uncaught_error.as_deref(),
                p.expected_output(),
            )
        })
        .collect();
    assert_eq!(
        later,
        [
            (
                "level1/probe1",
                Status::Recorded,
                true,
                None,
                Some("one\n".into())
            ),
            (
                "level1/probe1_throws",
                Status::Recorded,
                true,
                Some("java.lang.RuntimeException"),
                Some("a\n".into())
            ),
        ]
    );
    // The Level 0 one is not: the import decides.
    for ext in ["meta.toml", "expected"] {
        let file = format!("level0/probe0.{ext}");
        fs::copy(out.join(&file), root.join("tests/conformance").join(&file)).unwrap();
    }
    let root_conf = root.join("tests/conformance");
    let refused =
        std::panic::catch_unwind(move || ferro_corpus::programs_in(&root_conf)).unwrap_err();
    let message = refused
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_default();
    assert!(
        message.contains("recorded tests of Level 1 or higher"),
        "{message}"
    );
}
