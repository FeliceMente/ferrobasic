//! What a program reads from the machine it runs on: the process
//! environment, the default time zone and the initial system properties.
//!
//! B4J reads them from the JVM, which reads them from the host. FerroBASIC
//! takes them as a [`Host`] value rather than reading the process directly,
//! so that the harnesses can run a test in the reference settings of the
//! recordings ([`Host::reference`], `docs/compatibility-testing.md`,
//! "Machine-dependent values"), even in process, while `ferro run` and
//! standalone binaries read the real machine ([`Host::from_process`]).
//!
//! The parts that follow the JVM (the property names, the time zone IDs,
//! how the locale is derived) are the B4J profile's, like `number.rs`.

/// The environment variables a reference run sets, and their values
/// (owner decision OD5): what the recorder sets for B4J, plus what makes
/// FerroBASIC's zone and locale those of the recordings. A harness that
/// runs `ferro` or a standalone binary as a process applies these and
/// [`REFERENCE_UNSET`] to its environment.
pub const REFERENCE_ENV: &[(&str, &str)] = &[
    ("FERRO_TEST_ENV", "b4x"),
    ("TZ", "UTC"),
    ("LC_ALL", "en_US.UTF-8"),
];

/// The environment variables a reference run removes.
pub const REFERENCE_UNSET: &[&str] = &["FERRO_TEST_UNSET"];

/// The default time zone of a run, as `TZ` (or the system) gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Zone {
    /// A zone with a fixed offset and no DST: UTC, or a POSIX `TZ` with no
    /// DST rule. `id` is the Java `TimeZone` ID (`UTC`, `GMT+03:00`).
    Fixed { id: String, offset_millis: i64 },
    /// A real zone (`Europe/Rome`, or the system's when it is not UTC).
    /// Its rules, DST included, are not known yet (L1L9): the members that
    /// depend on the zone refuse to run in it. `name` is what `TZ` or the
    /// system names, the zone's ID.
    Unsupported { name: String },
    /// The system's zone, which FerroBASIC cannot read on this host
    /// (Windows, or a Unix `/etc/localtime` that is a copy, not a link):
    /// neither its ID nor its rules are known, so the members that depend
    /// on the zone, and `user.timezone`, refuse to run.
    Unknown,
}

impl Zone {
    pub fn utc() -> Zone {
        Zone::Fixed {
            id: "UTC".into(),
            offset_millis: 0,
        }
    }

    /// The zone's ID, as Java's `user.timezone` property names it, when
    /// FerroBASIC knows it.
    pub fn id(&self) -> Option<&str> {
        match self {
            Zone::Fixed { id, .. } => Some(id),
            Zone::Unsupported { name } => Some(name),
            Zone::Unknown => None,
        }
    }

    /// Why a member that needs the zone's rules cannot run in this zone,
    /// or `None` for a fixed zone.
    pub fn refusal(&self) -> Option<String> {
        let fix = "set TZ to UTC or to a fixed offset, such as UTC-3";
        match self {
            Zone::Fixed { .. } => None,
            Zone::Unsupported { name } => Some(format!(
                "the rules of the time zone `{name}` are not known yet: \
                 its DST is an open question (L1L9); {fix}"
            )),
            Zone::Unknown => Some(format!(
                "the system time zone is not known yet: FerroBASIC cannot read it \
                 on this host, and the DST of a real zone is an open question (L1L9); {fix}"
            )),
        }
    }

    /// The zone a `TZ` value names. `None` when it does not name one, as
    /// for an empty value: the system's zone applies.
    pub fn from_tz(tz: &str) -> Option<Zone> {
        // POSIX: a leading `:` introduces an implementation-defined name.
        let tz = tz.strip_prefix(':').unwrap_or(tz).trim();
        if tz.is_empty() {
            return None;
        }
        if is_utc_name(tz) {
            return Some(Zone::utc());
        }
        if let Some(offset) = posix_fixed_offset(tz) {
            return Some(fixed(offset));
        }
        Some(Zone::Unsupported {
            name: tz.to_string(),
        })
    }

    /// The zone of the system when `TZ` names none. Unix systems name it by
    /// the link `/etc/localtime`; UTC when there is none, as glibc and the
    /// JVM assume. Elsewhere (Windows) FerroBASIC cannot read it yet.
    pub fn from_system() -> Zone {
        #[cfg(unix)]
        {
            match std::fs::read_link("/etc/localtime") {
                Ok(target) => {
                    let target = target.to_string_lossy().into_owned();
                    let name = zone_name_of_path(&target);
                    if is_utc_name(&name) {
                        Zone::utc()
                    } else {
                        Zone::Unsupported { name }
                    }
                }
                Err(_) if !std::path::Path::new("/etc/localtime").exists() => Zone::utc(),
                // A copied file, not a link: its zone has no name to read.
                Err(_) => Zone::Unknown,
            }
        }
        #[cfg(not(unix))]
        {
            Zone::Unknown
        }
    }
}

/// The names of UTC (and its aliases with a zero offset) in the tz
/// database and in POSIX `TZ`.
fn is_utc_name(name: &str) -> bool {
    let name = name.strip_prefix("Etc/").unwrap_or(name);
    matches!(
        name,
        "UTC"
            | "UTC0"
            | "UCT"
            | "GMT"
            | "GMT0"
            | "GMT+0"
            | "GMT-0"
            | "Universal"
            | "Zulu"
            | "Greenwich"
    )
}

#[cfg(unix)]
/// The tz-database name of a link target such as
/// `/usr/share/zoneinfo/Europe/Rome` or
/// `/var/db/timezone/zoneinfo/Etc/UTC`.
fn zone_name_of_path(target: &str) -> String {
    match target.find("zoneinfo/") {
        Some(i) => target[i + "zoneinfo/".len()..].to_string(),
        None => target.to_string(),
    }
}

/// A POSIX `TZ` of the form `std offset` with no DST part (`UTC-3`,
/// `<+03>-3`, `EST5`): the offset east of UTC, in milliseconds. POSIX
/// counts the offset west of UTC, so `UTC-3` is three hours east.
fn posix_fixed_offset(tz: &str) -> Option<i64> {
    let rest = if let Some(quoted) = tz.strip_prefix('<') {
        let end = quoted.find('>')?;
        &quoted[end + 1..]
    } else {
        let letters = tz.chars().take_while(char::is_ascii_alphabetic).count();
        if letters < 3 {
            return None;
        }
        &tz[letters..]
    };
    let (sign, digits) = match rest.as_bytes().first()? {
        b'+' => (1, &rest[1..]),
        b'-' => (-1, &rest[1..]),
        b'0'..=b'9' => (1, rest),
        _ => return None,
    };
    let mut parts = digits.split(':');
    let mut millis = 0i64;
    for (i, unit) in [3_600_000i64, 60_000, 1_000].iter().enumerate() {
        let Some(part) = parts.next() else {
            if i == 0 {
                return None;
            }
            break;
        };
        if part.is_empty() || part.len() > 2 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let value = part.parse::<i64>().ok()?;
        // POSIX: hours 0-24, minutes and seconds 0-59.
        if i > 0 && value > 59 {
            return None;
        }
        millis += value * unit;
    }
    if parts.next().is_some() || millis > 24 * 3_600_000 {
        return None;
    }
    Some(-sign * millis)
}

/// A fixed zone, with the ID Java gives a custom zone (`GMT+03:00`).
fn fixed(offset_millis: i64) -> Zone {
    if offset_millis == 0 {
        return Zone::utc();
    }
    let sign = if offset_millis < 0 { '-' } else { '+' };
    let minutes = offset_millis.abs() / 60_000;
    Zone::Fixed {
        id: format!("GMT{sign}{:02}:{:02}", minutes / 60, minutes % 60),
        offset_millis,
    }
}

/// The machine a program runs on, as the program sees it.
#[derive(Debug, Clone)]
pub struct Host {
    /// The process environment, in its order.
    env: Vec<(String, String)>,
    /// The default time zone.
    pub zone: Zone,
    /// The default locale's language and country (`en`, `US`).
    pub language: String,
    pub country: String,
}

impl Host {
    /// The process's own environment, zone and locale.
    pub fn from_process() -> Host {
        let env = std::env::vars_os()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.to_string_lossy().into_owned(),
                )
            })
            .collect();
        Host::from_env(env)
    }

    /// The reference settings of the recordings (owner decision OD5): the
    /// process's environment with [`REFERENCE_ENV`] set and
    /// [`REFERENCE_UNSET`] removed, so UTC and `en-US`.
    pub fn reference() -> Host {
        let mut env: Vec<(String, String)> = std::env::vars_os()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.to_string_lossy().into_owned(),
                )
            })
            .collect();
        let overridden = |k: &str| {
            REFERENCE_UNSET.iter().any(|u| u.eq_ignore_ascii_case(k))
                || REFERENCE_ENV.iter().any(|(r, _)| r.eq_ignore_ascii_case(k))
        };
        env.retain(|(k, _)| !overridden(k));
        env.extend(
            REFERENCE_ENV
                .iter()
                .map(|&(k, v)| (k.to_string(), v.to_string())),
        );
        Host::from_env(env)
    }

    /// A host with this environment, its zone (`TZ`) and its locale
    /// (`LC_ALL`, `LC_MESSAGES`, `LANG`) read from it.
    pub fn from_env(env: Vec<(String, String)>) -> Host {
        let exact = |name: &str| {
            env.iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.as_str())
                .filter(|v| !v.is_empty())
        };
        let zone = exact("TZ")
            .and_then(Zone::from_tz)
            .unwrap_or_else(Zone::from_system);
        let locale = exact("LC_ALL")
            .or_else(|| exact("LC_MESSAGES"))
            .or_else(|| exact("LANG"));
        let (language, country) = posix_locale(locale.unwrap_or("C"));
        Host {
            env,
            zone,
            language,
            country,
        }
    }

    /// `System.getenv(Name)`. Names match whatever their case, as on
    /// Windows, where the recordings are made, on every host (owner
    /// decision, recording run 25): an exact match first, then the first
    /// name equal ignoring case. The name is UTF-16, as Java's.
    pub fn env_var(&self, name: &[u16]) -> Option<&str> {
        self.env
            .iter()
            .find(|(k, _)| k.encode_utf16().eq(name.iter().copied()))
            .or_else(|| self.env.iter().find(|(k, _)| eq_ignore_case(k, name)))
            .map(|(_, v)| v.as_str())
    }

    /// The system properties the JVM starts with that FerroBASIC knows,
    /// as `(name, value)` pairs. `user.timezone` is missing when the zone
    /// is [`Zone::Unknown`]: reading it then refuses to run.
    pub fn initial_properties(&self) -> Vec<(String, String)> {
        let mut props = Vec::new();
        if let Some(id) = self.zone.id() {
            props.push(("user.timezone".to_string(), id.to_string()));
        }
        // `SystemProps.fillI18nProps`: the `.display` and `.format`
        // variants exist only when they differ from the base property, and
        // FerroBASIC reads one locale (deviation D10).
        props.push(("user.language".to_string(), self.language.clone()));
        props.push(("user.country".to_string(), self.country.clone()));
        let (line, file, path) = if cfg!(windows) {
            ("\r\n", "\\", ";")
        } else {
            ("\n", "/", ":")
        };
        props.push(("line.separator".into(), line.into()));
        props.push(("file.separator".into(), file.into()));
        props.push(("path.separator".into(), path.into()));
        props
    }
}

/// Java's `ProcessEnvironment` on Windows compares names one UTF-16 code
/// unit at a time, each upper-cased alone by `Character.toUpperCase(char)`:
/// a unit maps to one unit, so `ß` stays `ß` and differs from `SS`, and a
/// surrogate stays as it is.
fn eq_ignore_case(a: &str, b: &[u16]) -> bool {
    fn upper(unit: u16) -> u32 {
        if (0xD800..0xE000).contains(&unit) {
            return u32::from(unit);
        }
        match crate::case_mapping::upper(u32::from(unit)) {
            // `(char) toUpperCase(int)`; no BMP letter maps outside it.
            mapped if mapped <= 0xFFFF => mapped,
            _ => u32::from(unit),
        }
    }
    a.encode_utf16().map(upper).eq(b.iter().map(|&u| upper(u)))
}

/// The language and country of a POSIX locale name
/// (`language[_COUNTRY][.charset][@modifier]`), as the JVM derives its
/// default locale on Unix: `C` and `POSIX` are `en_US`.
fn posix_locale(name: &str) -> (String, String) {
    let base = name.split(['.', '@']).next().unwrap_or("");
    if base.is_empty() || base == "C" || base == "POSIX" {
        return ("en".into(), "US".into());
    }
    let mut parts = base.splitn(2, '_');
    let language = parts.next().unwrap_or("").to_ascii_lowercase();
    let country = parts.next().unwrap_or("").to_ascii_uppercase();
    if language.is_empty() || !language.bytes().all(|b| b.is_ascii_alphabetic()) {
        return ("en".into(), "US".into());
    }
    (language, country)
}

/// The system properties OpenJDK 19 defines whenever it starts a program
/// as B4J runs one (`jdk-19.0.2+7`: `SystemProps.initProperties` with the
/// platform values of `System.c` and `java_props_md.c`, the VM's in
/// `arguments.cpp`, `VersionProps`), but the zone, the locale and the
/// separators, which [`Host::initial_properties`] gives. Their values come
/// from the Java runtime or the machine in ways FerroBASIC does not
/// reproduce, so reading one the program has not set stops with an error
/// rather than answering differently. Properties the JVM defines only on
/// some hosts or in some launches are in [`is_jvm_property`]; another
/// name, under any prefix, is absent in Java too, so it gives the default.
const JVM_PROPERTIES: &[&str] = &[
    "file.encoding",
    "java.class.path",
    "java.class.version",
    "java.home",
    "java.io.tmpdir",
    "java.library.path",
    "java.runtime.name",
    "java.runtime.version",
    "java.specification.maintenance.version",
    "java.specification.name",
    "java.specification.vendor",
    "java.specification.version",
    "java.vendor",
    "java.vendor.url",
    "java.vendor.url.bug",
    "java.vendor.version",
    "java.version",
    "java.version.date",
    "java.vm.compressedOopsMode",
    "java.vm.info",
    "java.vm.name",
    "java.vm.specification.name",
    "java.vm.specification.vendor",
    "java.vm.specification.version",
    "java.vm.vendor",
    "java.vm.version",
    "jdk.debug",
    "native.encoding",
    "os.arch",
    "os.name",
    "os.version",
    "stderr.encoding",
    "stdout.encoding",
    "sun.arch.data.model",
    "sun.boot.library.path",
    "sun.cpu.endian",
    "sun.io.unicode.encoding",
    "sun.java.command",
    "sun.java.launcher",
    "sun.jnu.encoding",
    "sun.management.compiler",
    "user.dir",
    "user.home",
    "user.name",
    "user.script",
    "user.variant",
];

/// Whether `name` is a property the JVM may define when it starts:
/// [`JVM_PROPERTIES`], and those it defines only on some hosts or in some
/// launches, which FerroBASIC cannot tell are absent.
/// - On Windows, `sun.os.patch.level` and `sun.cpu.isalist`
///   (`java_props_md.c`; Unix leaves both undefined).
/// - On macOS, the proxy settings, when the system's proxies are enabled
///   (`System.c`); other hosts never define them.
/// - The module system's public properties `jdk.module.path`,
///   `jdk.module.upgrade.path` and `jdk.module.main`, from the launch's
///   options (`arguments.cpp`; the other `jdk.module.*` names are internal
///   and never visible), which may differ with how B4J starts a program.
pub fn is_jvm_property(name: &str) -> bool {
    const WINDOWS: &[&str] = &["sun.cpu.isalist", "sun.os.patch.level"];
    const MACOS_PROXIES: &[&str] = &[
        "ftp.nonProxyHosts",
        "ftp.proxyHost",
        "ftp.proxyPort",
        "http.nonProxyHosts",
        "http.proxyHost",
        "http.proxyPort",
        "https.proxyHost",
        "https.proxyPort",
        "socksNonProxyHosts",
        "socksProxyHost",
        "socksProxyPort",
    ];
    const MODULES: &[&str] = &[
        "jdk.module.main",
        "jdk.module.path",
        "jdk.module.upgrade.path",
    ];
    JVM_PROPERTIES.contains(&name)
        || MODULES.contains(&name)
        || (cfg!(windows) && WINDOWS.contains(&name))
        || (cfg!(target_os = "macos") && MACOS_PROXIES.contains(&name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(env: &[(&str, &str)]) -> Host {
        Host::from_env(
            env.iter()
                .map(|&(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        )
    }

    #[test]
    fn tz_names_utc_and_fixed_offsets() {
        assert_eq!(Zone::from_tz("UTC"), Some(Zone::utc()));
        assert_eq!(Zone::from_tz(":Etc/UTC"), Some(Zone::utc()));
        assert_eq!(Zone::from_tz("GMT0"), Some(Zone::utc()));
        assert_eq!(Zone::from_tz(""), None);
        let east = Zone::from_tz("UTC-3").unwrap();
        assert_eq!(
            east,
            Zone::Fixed {
                id: "GMT+03:00".into(),
                offset_millis: 3 * 3_600_000
            }
        );
        let west = Zone::from_tz("<-0530>5:30").unwrap();
        assert_eq!(west.id(), Some("GMT-05:30"));
        assert_eq!(west.refusal(), None);
        let rome = Zone::from_tz("Europe/Rome").unwrap();
        assert!(rome.refusal().unwrap().contains("L1L9"));
        assert!(Zone::Unknown.refusal().unwrap().contains("L1L9"));
        assert_eq!(
            Zone::from_tz("Europe/Rome"),
            Some(Zone::Unsupported {
                name: "Europe/Rome".into()
            })
        );
        // A DST rule makes it a real zone.
        assert!(matches!(
            Zone::from_tz("CET-1CEST,M3.5.0,M10.5.0/3"),
            Some(Zone::Unsupported { .. })
        ));
    }

    #[test]
    fn locale_comes_from_posix_variables() {
        let h = host(&[("LANG", "it_IT.UTF-8")]);
        assert_eq!((h.language.as_str(), h.country.as_str()), ("it", "IT"));
        let h = host(&[("LANG", "it_IT.UTF-8"), ("LC_ALL", "C")]);
        assert_eq!((h.language.as_str(), h.country.as_str()), ("en", "US"));
        let h = host(&[]);
        assert_eq!((h.language.as_str(), h.country.as_str()), ("en", "US"));
    }

    fn utf16(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn environment_names_match_whatever_their_case() {
        let h = host(&[("Ferro_Test_Env", "a"), ("FERRO_TEST_ENV", "b")]);
        assert_eq!(h.env_var(&utf16("FERRO_TEST_ENV")), Some("b"));
        assert_eq!(h.env_var(&utf16("ferro_test_env")), Some("a"));
        assert_eq!(h.env_var(&utf16("FERRO_TEST_UNSET")), None);
    }

    #[test]
    fn environment_names_upper_case_one_code_unit_at_a_time() {
        // `Character.toUpperCase(char)` leaves `ß` alone, so `APP_SS` is
        // another name; `é` and `É` are one.
        let h = host(&[("APP_ß", "sharp"), ("café", "accent")]);
        assert_eq!(h.env_var(&utf16("APP_SS")), None);
        assert_eq!(h.env_var(&utf16("app_ß")), Some("sharp"));
        assert_eq!(h.env_var(&utf16("CAFÉ")), Some("accent"));
        // A lone surrogate is a unit of its own, equal only to itself.
        let lone = [0x41, 0xD83D];
        assert_eq!(h.env_var(&lone), None);
    }

    #[test]
    fn posix_offsets_keep_minutes_and_seconds_below_60() {
        assert_eq!(Zone::from_tz("UTC-1:30").unwrap().id(), Some("GMT+01:30"));
        assert_eq!(Zone::from_tz("UTC-1:59:59").unwrap().refusal(), None);
        for tz in ["UTC-1:99", "UTC-1:60", "UTC-1:00:60", "UTC-25"] {
            assert!(
                matches!(Zone::from_tz(tz), Some(Zone::Unsupported { .. })),
                "{tz}"
            );
        }
    }

    #[test]
    fn jvm_properties_are_known_by_name() {
        for name in [
            "java.version",
            "os.name",
            "user.home",
            "file.encoding",
            "jdk.module.path",
        ] {
            assert!(is_jvm_property(name), "{name}");
        }
        // An application's own names, whatever their prefix, and names the
        // JVM defines only from command-line options.
        for name in [
            "user.myapp.theme",
            "java.myapp",
            "os.custom",
            "myapp.mode",
            "jdk.module.myapp.theme",
            "jdk.module.addexports",
            "sun.stdout.encoding",
            "sun.arch.abi",
        ] {
            assert!(!is_jvm_property(name), "{name}");
        }
        // Proxies only on macOS, where the system's settings may define them.
        assert_eq!(is_jvm_property("http.proxyHost"), cfg!(target_os = "macos"));
        assert_eq!(is_jvm_property("sun.os.patch.level"), cfg!(windows));
        // The locale's variants exist only when they differ.
        let names: Vec<String> = Host::reference()
            .initial_properties()
            .into_iter()
            .map(|(k, _)| k)
            .collect();
        assert!(names.contains(&"user.language".to_string()));
        assert!(
            !names
                .iter()
                .any(|k| k.ends_with(".format") || k.ends_with(".display"))
        );
    }
}
