//! What the recorder asks of Java: its settings, and how a program run on it
//! is reported.

use std::collections::BTreeMap;

use crate::process::Environment;

/// The settings `java -XshowSettings:properties -version` prints (on stderr):
/// lines `    key = value` under `Property settings:`.
pub fn properties(output: &str) -> BTreeMap<String, String> {
    let mut props = BTreeMap::new();
    let mut last: Option<String> = None;
    for line in output.lines() {
        // An empty value may have lost its trailing space.
        let pair = line
            .split_once(" = ")
            .or_else(|| line.strip_suffix(" =").map(|key| (key, "")));
        if let Some((key, value)) = pair {
            let key = key.trim();
            if !key.is_empty() && !key.contains(' ') {
                props.insert(key.to_string(), value.trim().to_string());
                last = Some(key.to_string());
                continue;
            }
        }
        // A list value (`java.class.path`, …) continues on indented lines.
        if !line.starts_with("        ") {
            last = None;
        } else if let Some(key) = &last {
            let value = props.get_mut(key).expect("just inserted");
            value.push(' ');
            value.push_str(line.trim());
        }
    }
    props
}

/// The JVM and machine a recording comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    /// `19.0.2 (Oracle Corporation)`.
    pub java: String,
    /// `Windows 10 10.0`.
    pub platform: String,
    /// The default locale for formatting, as a tag: `it-IT`.
    pub locale: String,
}

impl Machine {
    pub fn from_properties(props: &BTreeMap<String, String>) -> Machine {
        let get = |k: &str| props.get(k).map(String::as_str).unwrap_or("");
        let java = match get("java.vendor") {
            "" => get("java.version").to_string(),
            vendor => format!("{} ({vendor})", get("java.version")),
        };
        let platform = format!("{} {}", get("os.name"), get("os.version"))
            .trim()
            .to_string();
        // Formatting follows the FORMAT category, which Windows can set
        // apart from the display language. As in Java, each FORMAT property
        // falls back to the base one only when it is absent: an empty one
        // means no country (or language).
        let pick = |format: &str, plain: &str| match props.get(format) {
            Some(v) => v.clone(),
            None => get(plain).to_string(),
        };
        let language = pick("user.language.format", "user.language");
        let country = pick("user.country.format", "user.country");
        let locale = match (language.as_str(), country.as_str()) {
            ("", _) => "unknown".to_string(),
            (l, "") => l.to_string(),
            (l, c) => format!("{l}-{c}"),
        };
        Machine {
            java,
            platform,
            locale,
        }
    }
}

/// The reference locale every recording is made in.
pub const REFERENCE_LOCALE: &str = "en-US";

/// The default time zone every recording is made in (owner decision OD5,
/// `docs/compatibility-testing.md`, "Machine-dependent values").
pub const REFERENCE_TIME_ZONE: &str = "UTC";

/// The environment variable every recording sets, and its value.
pub const TEST_ENV: (&str, &str) = ("FERRO_TEST_ENV", "b4x");

/// The environment variable every recording removes.
pub const TEST_UNSET: &str = "FERRO_TEST_UNSET";

/// The JVM options read from the environment that HotSpot applies after
/// the command line's, so they could override the reference locale and
/// time zone ([OpenJDK 19, `arguments.cpp`][order]). `JAVA_TOOL_OPTIONS`
/// and `JDK_JAVA_OPTIONS` come before the command line's flags, which win.
///
/// [order]: https://github.com/openjdk/jdk/blob/jdk-19%2B36/src/hotspot/share/runtime/arguments.cpp#L2062-L2070
pub const LATE_JVM_OPTIONS: &str = "_JAVA_OPTIONS";

/// The environment the settings query runs in: [`LATE_JVM_OPTIONS`]
/// removed, as for the programs, so the machine's locale it reports is the
/// one a run in the machine's locale gets.
pub fn settings_environment() -> Environment {
    Environment {
        set: Vec::new(),
        remove: vec![LATE_JVM_OPTIONS.into()],
    }
}

/// The environment a program runs in: [`TEST_ENV`] set, [`TEST_UNSET`]
/// and [`LATE_JVM_OPTIONS`] removed, the rest inherited.
pub fn test_environment() -> Environment {
    Environment {
        set: vec![(TEST_ENV.0.into(), TEST_ENV.1.into())],
        remove: vec![TEST_UNSET.into(), LATE_JVM_OPTIONS.into()],
    }
}

/// The arguments that run `jar`: in `en-US` when `forced` (every locale
/// category), else in the machine's own locale. The default time zone is
/// always [`REFERENCE_TIME_ZONE`], so that a run in the machine's locale
/// differs from the reference run only in its locale. Output is always
/// UTF-8, whatever the console's code page.
pub fn run_args(jar: &str, forced: bool) -> Vec<String> {
    let mut args = Vec::new();
    if forced {
        for category in ["", ".format", ".display"] {
            args.push(format!("-Duser.language{category}=en"));
            args.push(format!("-Duser.country{category}=US"));
        }
    }
    args.push(format!("-Duser.timezone={REFERENCE_TIME_ZONE}"));
    args.push("-Dstdout.encoding=UTF-8".into());
    args.push("-Dstderr.encoding=UTF-8".into());
    args.push("-jar".into());
    args.push(jar.into());
    args
}

/// The kind of the uncaught error in a program's stderr: the first line
/// that starts with a Java class name ending in `Exception` or `Error`
/// (after an optional `Exception in thread "main" `). `Caused by:` lines
/// and stack frames do not count.
pub fn uncaught_kind(stderr: &str) -> Option<String> {
    stderr.lines().find_map(|line| {
        let line = line.trim();
        let line = line
            .strip_prefix("Exception in thread \"main\" ")
            .unwrap_or(line);
        let name = line.split([':', ' ', '\t']).next()?;
        let is_class = name.contains('.')
            && name.split('.').all(|part| {
                !part.is_empty()
                    && part
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
            });
        (is_class && (name.ends_with("Exception") || name.ends_with("Error")))
            .then(|| name.to_string())
    })
}

/// A program's stdout as text, with Windows line ends made `\n`.
pub fn normalize(stdout: &[u8]) -> String {
    String::from_utf8_lossy(stdout).replace("\r\n", "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTINGS: &str = "Property settings:
    file.encoding = UTF-8
    java.class.path = 
    java.library.path = C:\\Java\\jdk-19.0.2\\bin
        C:\\WINDOWS\\Sun\\Java\\bin
    java.vendor = Oracle Corporation
    java.version = 19.0.2
    os.name = Windows 10
    os.version = 10.0
    user.country = IT
    user.language = it

openjdk version \"19.0.2\" 2023-01-17
";

    #[test]
    fn reads_the_machine_from_the_settings() {
        let props = properties(SETTINGS);
        assert_eq!(
            props["java.library.path"],
            "C:\\Java\\jdk-19.0.2\\bin C:\\WINDOWS\\Sun\\Java\\bin"
        );
        assert_eq!(props["java.class.path"], "");
        assert_eq!(
            Machine::from_properties(&props),
            Machine {
                java: "19.0.2 (Oracle Corporation)".into(),
                platform: "Windows 10 10.0".into(),
                locale: "it-IT".into(),
            }
        );
    }

    #[test]
    fn the_format_locale_wins() {
        let props = properties(
            "    user.language = en\n    user.country = US\n    user.language.format = it\n    user.country.format = IT\n",
        );
        assert_eq!(Machine::from_properties(&props).locale, "it-IT");
        assert_eq!(Machine::from_properties(&BTreeMap::new()).locale, "unknown");
        // An empty FORMAT country is no country, not the base one.
        for line in [
            "    user.country.format = \n",
            "    user.country.format =\n",
        ] {
            let props = properties(&format!(
                "    user.language = en\n    user.country = US\n    user.language.format = en\n{line}"
            ));
            assert_eq!(props["user.country.format"], "");
            assert_eq!(Machine::from_properties(&props).locale, "en");
        }
    }

    #[test]
    fn forcing_the_locale_sets_every_category() {
        let args = run_args("Objects\\t.jar", true);
        assert!(args.contains(&"-Duser.language.format=en".to_string()));
        assert!(args.contains(&"-Duser.country=US".to_string()));
        assert_eq!(args[args.len() - 2..], ["-jar", "Objects\\t.jar"]);
        let args = run_args("t.jar", false);
        assert!(
            !args
                .iter()
                .any(|a| a.starts_with("-Duser.language") || a.starts_with("-Duser.country"))
        );
        assert!(args.contains(&"-Dstdout.encoding=UTF-8".to_string()));
    }

    #[test]
    fn every_run_is_in_the_reference_time_zone() {
        for forced in [true, false] {
            let args = run_args("t.jar", forced);
            let zones: Vec<_> = args
                .iter()
                .filter(|a| a.starts_with("-Duser.timezone="))
                .collect();
            assert_eq!(zones, ["-Duser.timezone=UTC"]);
            // A JVM option: before `-jar`, not an argument of the program.
            let jar = args.iter().position(|a| a == "-jar").unwrap();
            assert!(args.iter().position(|a| a == zones[0]).unwrap() < jar);
        }
    }

    #[test]
    fn the_test_environment_sets_one_name_and_removes_others() {
        let env = test_environment();
        assert_eq!(env.set, [("FERRO_TEST_ENV".to_string(), "b4x".to_string())]);
        assert_eq!(env.remove, ["FERRO_TEST_UNSET", "_JAVA_OPTIONS"]);
        let env = settings_environment();
        assert!(env.set.is_empty());
        assert_eq!(env.remove, ["_JAVA_OPTIONS"]);
    }

    #[test]
    fn finds_the_uncaught_error_kind() {
        let trace = "main._appstart (java line: 52)\r\njava.lang.RuntimeException: Object should first be initialized (Map).\r\n\tat anywheresoftware.b4a.AbsObjectWrapper.getObject(AbsObjectWrapper.java:50)\r\nCaused by: java.lang.NullPointerException\r\n";
        assert_eq!(
            uncaught_kind(trace).as_deref(),
            Some("java.lang.RuntimeException")
        );
        assert_eq!(
            uncaught_kind("Exception in thread \"main\" java.lang.StackOverflowError\n").as_deref(),
            Some("java.lang.StackOverflowError")
        );
        assert_eq!(
            uncaught_kind("Program started.\nAn Exception: not a class\n"),
            None
        );
        assert_eq!(uncaught_kind(""), None);
    }

    #[test]
    fn normalizes_line_ends_only() {
        assert_eq!(normalize(b"a\r\nb\rc\n"), "a\nb\rc\n");
    }
}
