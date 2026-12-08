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
    /// A zone with a fixed offset and no DST: a Java ID such as `UTC`,
    /// `Etc/GMT+3` or `GMT+3`, or a POSIX `TZ` with no DST rule. `id` is
    /// what Java's `user.timezone` property holds: the ID as `TZ` or the
    /// system names it when Java knows it, else the `GMT+03:00` form
    /// (`GMT` for no offset) of the offset the C library derives.
    Fixed { id: String, offset_millis: i64 },
    /// Any other zone: a real one (`Europe/Rome`, or the system's when it
    /// is not UTC), or a value whose name Java takes from the time of day.
    /// Its rules, DST included, are not known yet (L1L9): the members that
    /// depend on the zone refuse to run in it. `name` is what `TZ` or the
    /// system names. It is not the zone's ID: Java keeps that spelling
    /// only when its tz database knows it, which FerroBASIC cannot tell
    /// yet, so `user.timezone` refuses to run too.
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
            Zone::Unsupported { .. } | Zone::Unknown => None,
        }
    }

    /// Why a member that needs the zone's rules cannot run in this zone,
    /// or `None` for a fixed zone.
    pub fn refusal(&self) -> Option<String> {
        let fix = "set TZ to UTC or to a fixed offset, such as UTC-3";
        match self {
            Zone::Fixed { .. } => None,
            Zone::Unsupported { name } => Some(format!(
                "the time zone `{name}` is not supported yet: FerroBASIC knows \
                 only fixed offsets, and the DST of a real zone is an open question (L1L9); {fix}"
            )),
            Zone::Unknown => Some(format!(
                "the system time zone is not known yet: FerroBASIC cannot read it \
                 on this host, and the DST of a real zone is an open question (L1L9); {fix}"
            )),
        }
    }

    /// The zone a `TZ` value names, as OpenJDK 19 reads it on Unix
    /// (`TimeZone.setDefaultZone`, `findJavaTZ_md`): an ID Java knows
    /// keeps its spelling, else the C library's offset gives a
    /// `GMT+hh:mm` ID. `None` when it names none, as for an empty value:
    /// the system's zone applies.
    pub fn from_tz(tz: &str) -> Option<Zone> {
        if tz.is_empty() {
            return None;
        }
        // A leading `:` introduces an implementation-defined name (POSIX),
        // and Java ignores a `posix/` prefix on Linux.
        let tz = tz.strip_prefix(':').unwrap_or(tz);
        let tz = match tz.strip_prefix("posix/") {
            Some(rest) if cfg!(target_os = "linux") => rest,
            _ => tz,
        };
        if let Some(zone) = java_fixed_zone(tz) {
            return Some(zone);
        }
        // Else, even for a `GMT` ID Java cannot parse (`GMT+3:5`), the C
        // library's offset names it.
        if let Some(zone) = posix_fixed_offset(tz).and_then(c_library_zone) {
            return Some(zone);
        }
        Some(Zone::Unsupported {
            name: tz.to_string(),
        })
    }

    /// The zone of the system when `TZ` names none, as OpenJDK 19 reads it
    /// (`getPlatformTimeZoneID`): on Linux the first line of
    /// `/etc/timezone` when there is one, then on Unix the link
    /// `/etc/localtime`; with neither, the C library's UTC, which Java
    /// names `GMT`. Elsewhere (Windows) FerroBASIC cannot read it yet.
    pub fn from_system() -> Zone {
        #[cfg(unix)]
        {
            let named = |name: String| java_fixed_zone(&name).unwrap_or(Zone::Unsupported { name });
            if cfg!(target_os = "linux") {
                if let Ok(text) = std::fs::read_to_string("/etc/timezone") {
                    let line = text.split('\n').next().unwrap_or("");
                    if !line.is_empty() {
                        return named(line.to_string());
                    }
                }
            }
            match std::fs::read_link("/etc/localtime") {
                Ok(target) => named(zone_name_of_path(&target.to_string_lossy())),
                Err(_) if !std::path::Path::new("/etc/localtime").exists() => gmt_offset_zone(0),
                // A copied file, not a link: Java compares it with the
                // zoneinfo files, which FerroBASIC does not do yet.
                Err(_) => Zone::Unknown,
            }
        }
        #[cfg(not(unix))]
        {
            Zone::Unknown
        }
    }
}

/// A zone with a fixed offset that Java knows by `id`, which keeps its
/// spelling: the tz database's zero-offset zones (`UTC`, `Etc/GMT0`, …),
/// its `Etc/GMT+3` kind (counted west, as POSIX does), and Java's custom
/// IDs (`GMT+3`, `GMT-03:30`, counted east: `TimeZone.parseCustomTimeZone`).
fn java_fixed_zone(id: &str) -> Option<Zone> {
    let zone = |offset_millis| {
        Some(Zone::Fixed {
            id: id.to_string(),
            offset_millis,
        })
    };
    let name = id.strip_prefix("Etc/").unwrap_or(id);
    if matches!(
        name,
        "UTC" | "UCT" | "GMT" | "GMT0" | "GMT+0" | "GMT-0" | "Universal" | "Zulu" | "Greenwich"
    ) {
        return zone(0);
    }
    if let Some(rest) = id.strip_prefix("Etc/GMT").filter(|r| !r.is_empty()) {
        let (west, hours) = split_sign(rest)?;
        let hours: i64 = (!hours.starts_with('0'))
            .then(|| hours.parse().ok())
            .flatten()?;
        return match west {
            true if (1..=12).contains(&hours) => zone(-hours * 3_600_000),
            false if (1..=14).contains(&hours) => zone(hours * 3_600_000),
            _ => None,
        };
    }
    java_custom_offset(id).and_then(zone)
}

/// `TimeZone.parseCustomTimeZone`: `GMT`, a sign, then `h`, `hh`, `hhmm`,
/// `h:mm`, `hh:mm` or `hh:mm:ss`, hours at most 23 and minutes and seconds
/// at most 59; the offset east of UTC, in milliseconds.
fn java_custom_offset(id: &str) -> Option<i64> {
    let (east, digits) = split_sign(id.strip_prefix("GMT")?)?;
    let parts: Vec<&str> = digits.split(':').collect();
    if parts.iter().any(|p| !p.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let number = |p: &str| p.parse::<i64>().ok();
    let (hours, minutes, seconds) = match parts.as_slice() {
        [hm] if (1..=2).contains(&hm.len()) => (number(hm)?, 0, 0),
        [hm] if (3..=4).contains(&hm.len()) => (number(hm)? / 100, number(hm)? % 100, 0),
        [h, m] if (1..=2).contains(&h.len()) && m.len() == 2 => (number(h)?, number(m)?, 0),
        [h, m, s] if (1..=2).contains(&h.len()) && m.len() == 2 && s.len() == 2 => {
            (number(h)?, number(m)?, number(s)?)
        }
        _ => return None,
    };
    if hours > 23 || minutes > 59 || seconds > 59 {
        return None;
    }
    let millis = (hours * 3_600 + minutes * 60 + seconds) * 1_000;
    Some(if east { millis } else { -millis })
}

/// An ID's ASCII sign and what follows it: `true` for `+`, `false` for
/// `-`.
fn split_sign(text: &str) -> Option<(bool, &str)> {
    match (text.strip_prefix('+'), text.strip_prefix('-')) {
        (Some(rest), _) => Some((true, rest)),
        (_, Some(rest)) => Some((false, rest)),
        _ => None,
    }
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

/// The zone Java names from the C library's offset, as OpenJDK 19 does on
/// Linux (`getGMTOffsetID`): `GMT` when the local hour and minute equal
/// UTC's, else the offset in whole minutes. An offset of a whole day thus
/// reads as `GMT`. `None` when the name depends on the time of day: an
/// offset with seconds within a minute of none or of a whole day. Other
/// hosts compare the offset itself, which is not followed yet.
fn c_library_zone(offset_millis: i64) -> Option<Zone> {
    const DAY: i64 = 86_400_000;
    let size = offset_millis.abs();
    let whole_day = size == DAY && cfg!(target_os = "linux");
    let near_a_day = size % 60_000 != 0 && !(60_000..=DAY - 60_000).contains(&size);
    match () {
        _ if whole_day => Some(gmt_offset_zone(0)),
        _ if near_a_day || size >= DAY => None,
        _ => Some(gmt_offset_zone(offset_millis)),
    }
}

/// The zone Java falls back to for a zone it does not know by name
/// (`getGMTOffsetID`): the C library's offset in whole minutes, as
/// `GMT+03:00`, or `GMT` for no offset.
fn gmt_offset_zone(offset_millis: i64) -> Zone {
    let minutes = offset_millis / 60_000;
    if minutes == 0 {
        return Zone::Fixed {
            id: "GMT".into(),
            offset_millis: 0,
        };
    }
    let sign = if minutes < 0 { '-' } else { '+' };
    Zone::Fixed {
        id: format!(
            "GMT{sign}{:02}:{:02}",
            minutes.abs() / 60,
            minutes.abs() % 60
        ),
        offset_millis: minutes * 60_000,
    }
}

/// The machine a program runs on, as the program sees it.
#[derive(Debug, Clone)]
pub struct Host {
    /// The process environment, in its order, as Java holds it: UTF-16
    /// names and values (on Windows the system's own wide strings, a lone
    /// surrogate included; on Unix the bytes decoded as UTF-8).
    env: Vec<(Vec<u16>, Vec<u16>)>,
    /// The default time zone.
    pub zone: Zone,
    /// The default locale's language and country (`en`, `US`).
    pub language: String,
    pub country: String,
}

impl Host {
    /// The process's own environment, zone and locale.
    pub fn from_process() -> Host {
        Host::from_utf16_env(process_env())
    }

    /// The reference settings of the recordings (owner decision OD5): the
    /// process's environment with [`REFERENCE_ENV`] set and
    /// [`REFERENCE_UNSET`] removed, so UTC and `en-US`. A name is removed
    /// whatever its spelling [`Host::env_var`] would find it by.
    pub fn reference() -> Host {
        Host::reference_from(process_env())
    }

    /// [`Host::reference`] over the environment `env`.
    fn reference_from(mut env: Vec<(Vec<u16>, Vec<u16>)>) -> Host {
        env.retain(|(k, _)| !is_reference_name(k));
        env.extend(
            REFERENCE_ENV
                .iter()
                .map(|&(k, v)| (k.encode_utf16().collect(), v.encode_utf16().collect())),
        );
        Host::from_utf16_env(env)
    }

    /// A host with this environment, its zone (`TZ`) and its locale
    /// (`LC_ALL`, `LC_MESSAGES`, `LANG`) read from it.
    pub fn from_env(env: Vec<(String, String)>) -> Host {
        Host::from_utf16_env(
            env.into_iter()
                .map(|(k, v)| (k.encode_utf16().collect(), v.encode_utf16().collect()))
                .collect(),
        )
    }

    /// [`Host::from_env`] with UTF-16 names and values. The settings are
    /// looked up as the host's C library and JVM look them up: ignoring
    /// case on Windows, exactly on Unix.
    pub fn from_utf16_env(env: Vec<(Vec<u16>, Vec<u16>)>) -> Host {
        let setting = |name: &str| {
            let name: Vec<u16> = name.encode_utf16().collect();
            env.iter()
                .find(|(k, _)| {
                    if cfg!(windows) {
                        eq_ignore_case(k, &name)
                    } else {
                        *k == name
                    }
                })
                .map(|(_, v)| String::from_utf16_lossy(v))
                .filter(|v| !v.is_empty())
        };
        let zone = setting("TZ")
            .and_then(|tz| Zone::from_tz(&tz))
            .unwrap_or_else(Zone::from_system);
        let locale = setting("LC_ALL")
            .or_else(|| setting("LC_MESSAGES"))
            .or_else(|| setting("LANG"));
        let (language, country) = posix_locale(locale.as_deref().unwrap_or("C"));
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
    /// name equal ignoring case.
    pub fn env_var(&self, name: &[u16]) -> Option<&[u16]> {
        self.env
            .iter()
            .find(|(k, _)| k == name)
            .or_else(|| self.env.iter().find(|(k, _)| eq_ignore_case(k, name)))
            .map(|(_, v)| v.as_slice())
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

/// The process environment in UTF-16: on Windows the system's wide
/// strings, unchanged; on Unix the bytes decoded as UTF-8, as Java decodes
/// them with `sun.jnu.encoding`, an invalid sequence becoming U+FFFD.
fn process_env() -> Vec<(Vec<u16>, Vec<u16>)> {
    std::env::vars_os()
        .map(|(k, v)| (os_utf16(&k), os_utf16(&v)))
        .collect()
}

/// An environment name or value in UTF-16, as [`process_env`] reads it.
pub fn os_utf16(s: &std::ffi::OsStr) -> Vec<u16> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        s.encode_wide().collect()
    }
    #[cfg(not(windows))]
    {
        s.to_string_lossy().encode_utf16().collect()
    }
}

/// Whether a reference run sets or removes the variable `name`
/// ([`REFERENCE_ENV`], [`REFERENCE_UNSET`]), compared as
/// [`Host::env_var`] compares names, so that no spelling of it that a
/// program could find survives.
pub fn is_reference_name(name: &[u16]) -> bool {
    REFERENCE_ENV
        .iter()
        .map(|(k, _)| *k)
        .chain(REFERENCE_UNSET.iter().copied())
        .any(|r| eq_ignore_case(name, &r.encode_utf16().collect::<Vec<u16>>()))
}

/// Java's `ProcessEnvironment` on Windows compares names one UTF-16 code
/// unit at a time, each upper-cased alone by `Character.toUpperCase(char)`:
/// a unit maps to one unit, so `ß` stays `ß` and differs from `SS`, while
/// `ſ` (U+017F) is `S`; a surrogate stays as it is.
fn eq_ignore_case(a: &[u16], b: &[u16]) -> bool {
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
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(&x, &y)| x == y || upper(x) == upper(y))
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

    /// `(TZ, user.timezone, offset in minutes)`, as OpenJDK 21 (whose zone
    /// lookup is JDK 19's) answers on Linux.
    const JAVA_ZONES: &[(&str, &str, i64)] = &[
        ("UTC", "UTC", 0),
        (":UTC", "UTC", 0),
        ("GMT", "GMT", 0),
        ("Etc/UTC", "Etc/UTC", 0),
        (":Etc/UTC", "Etc/UTC", 0),
        ("Etc/GMT", "Etc/GMT", 0),
        ("UCT", "UCT", 0),
        ("Zulu", "Zulu", 0),
        ("Universal", "Universal", 0),
        ("Greenwich", "Greenwich", 0),
        ("GMT0", "GMT0", 0),
        ("GMT+0", "GMT+0", 0),
        ("GMT-0", "GMT-0", 0),
        ("Etc/GMT+0", "Etc/GMT+0", 0),
        ("GMT+00:00", "GMT+00:00", 0),
        ("UTC0", "GMT", 0),
        ("GMT+03:00", "GMT+03:00", 180),
        ("GMT-3", "GMT-3", -180),
        ("GMT+0300", "GMT+0300", 180),
        ("GMT+3:30", "GMT+3:30", 210),
        ("GMT+3", "GMT+3", 180),
        ("Etc/GMT+3", "Etc/GMT+3", -180),
        ("Etc/GMT-14", "Etc/GMT-14", 840),
        ("Etc/GMT+12", "Etc/GMT+12", -720),
        ("UTC-3", "GMT+03:00", 180),
        ("<+03>-3", "GMT+03:00", 180),
        ("EST5", "GMT-05:00", -300),
        ("UTC-1:30", "GMT+01:30", 90),
        // Java cannot parse these IDs, so the C library's offset names them.
        ("GMT+3:5", "GMT-03:05", -185),
        ("GMT-3:5", "GMT+03:05", 185),
        ("GMT+3:5:7", "GMT-03:05", -185),
        ("GMT+24:00", "GMT", 0),
        ("UTC-23:59", "GMT+23:59", 1439),
        ("UTC-14:59:59", "GMT+14:59", 899),
    ];

    #[test]
    fn tz_names_as_java_reads_them() {
        for &(tz, id, minutes) in JAVA_ZONES {
            if tz == "GMT+24:00" && !cfg!(target_os = "linux") {
                continue;
            }
            let zone = Zone::from_tz(tz).unwrap();
            assert_eq!(
                zone,
                Zone::Fixed {
                    id: id.into(),
                    offset_millis: minutes * 60_000
                },
                "{tz}"
            );
            assert_eq!(zone.refusal(), None);
            let host = Host::from_env(vec![("TZ".into(), tz.into())]);
            let props = host.initial_properties();
            let user_timezone = props.iter().find(|(k, _)| k == "user.timezone");
            assert_eq!(user_timezone.map(|(_, v)| v.as_str()), Some(id), "{tz}");
        }
        assert_eq!(Zone::from_tz(""), None);
        let rome = Zone::from_tz("Europe/Rome").unwrap();
        assert!(rome.refusal().unwrap().contains("L1L9"));
        assert!(Zone::Unknown.refusal().unwrap().contains("L1L9"));
        assert_eq!(
            Zone::from_tz("Europe/Rome"),
            Some(Zone::Unsupported {
                name: "Europe/Rome".into()
            })
        );
        // A DST rule makes it a real zone; an `Etc/GMT` ID the tz database
        // lacks, and a name the C library rejects, are not known.
        for tz in [
            "CET-1CEST,M3.5.0,M10.5.0/3",
            "Etc/GMT+13",
            "Etc/GMT-15",
            "Etc/GMT+03",
            // A character that is not ASCII right after the prefix.
            "GMTé",
            "GMT+é",
            "GMT-€3",
            "Etc/GMTé",
            "Etc/GMT+é",
            // A name that depends on the time of day.
            "UTC-23:59:59",
            "UTC+0:0:30",
            "UTC-24:00:01",
        ] {
            assert!(
                matches!(Zone::from_tz(tz), Some(Zone::Unsupported { .. })),
                "{tz}"
            );
        }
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

    fn var(h: &Host, name: &[u16]) -> Option<String> {
        h.env_var(name).map(String::from_utf16_lossy)
    }

    #[test]
    fn environment_names_match_whatever_their_case() {
        let h = host(&[("Ferro_Test_Env", "a"), ("FERRO_TEST_ENV", "b")]);
        assert_eq!(var(&h, &utf16("FERRO_TEST_ENV")).as_deref(), Some("b"));
        assert_eq!(var(&h, &utf16("ferro_test_env")).as_deref(), Some("a"));
        assert_eq!(var(&h, &utf16("FERRO_TEST_UNSET")).as_deref(), None);
    }

    #[test]
    fn environment_names_upper_case_one_code_unit_at_a_time() {
        // `Character.toUpperCase(char)` leaves `ß` alone, so `APP_SS` is
        // another name; `é` and `É` are one.
        let h = host(&[("APP_ß", "sharp"), ("café", "accent")]);
        assert_eq!(var(&h, &utf16("APP_SS")).as_deref(), None);
        assert_eq!(var(&h, &utf16("app_ß")).as_deref(), Some("sharp"));
        assert_eq!(var(&h, &utf16("CAFÉ")).as_deref(), Some("accent"));
        // A lone surrogate is a unit of its own, equal only to itself.
        let lone = [0x41, 0xD83D];
        assert_eq!(h.env_var(&lone), None);
    }

    #[test]
    fn posix_offsets_keep_minutes_and_seconds_below_60() {
        assert_eq!(Zone::from_tz("UTC-1:30").unwrap().id(), Some("GMT+01:30"));
        // Java keeps whole minutes of the C library's offset.
        assert_eq!(
            Zone::from_tz("UTC-1:59:59").unwrap().id(),
            Some("GMT+01:59")
        );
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

    #[test]
    fn reference_host_is_utc_en_us() {
        let h = Host::reference();
        assert_eq!(h.zone, Zone::utc());
        assert_eq!((h.language.as_str(), h.country.as_str()), ("en", "US"));
        assert_eq!(var(&h, &utf16("FERRO_TEST_ENV")).as_deref(), Some("b4x"));
        assert_eq!(var(&h, &utf16("FERRO_TEST_UNSET")), None);
    }

    fn env(pairs: &[(&str, &str)]) -> Vec<(Vec<u16>, Vec<u16>)> {
        pairs.iter().map(|&(k, v)| (utf16(k), utf16(v))).collect()
    }

    /// A reference run removes every spelling of its names that a program
    /// could find: `FERRO_TEſT_UNSET` (U+017F) upper-cases to the name.
    #[test]
    fn reference_settings_replace_every_spelling() {
        let h = Host::reference_from(env(&[
            ("FERRO_TEſT_UNSET", "inherited"),
            ("ferro_test_env", "inherited"),
            ("tz", "Europe/Rome"),
            ("OTHER", "kept"),
        ]));
        assert_eq!(var(&h, &utf16("FERRO_TEST_UNSET")), None);
        assert_eq!(var(&h, &utf16("FERRO_TEST_ENV")).as_deref(), Some("b4x"));
        assert_eq!(var(&h, &utf16("OTHER")).as_deref(), Some("kept"));
        assert_eq!(h.zone, Zone::utc());
        assert!(is_reference_name(&utf16("Ferro_Test_Unset")));
        assert!(!is_reference_name(&utf16("FERRO_TEST_UNSETX")));
    }

    /// Names and values keep every UTF-16 unit, a lone surrogate included,
    /// as Windows and Java's `ProcessEnvironment` do.
    #[test]
    fn environment_strings_stay_utf16() {
        let lone = vec![0x41, 0xDC00];
        let replaced = utf16("A\u{FFFD}");
        let h = Host::from_utf16_env(vec![
            (lone.clone(), lone.clone()),
            (replaced.clone(), utf16("other")),
        ]);
        assert_eq!(h.env_var(&lone), Some(lone.as_slice()));
        assert_eq!(var(&h, &replaced).as_deref(), Some("other"));
    }

    /// On Windows the settings are looked up ignoring case, as the system
    /// looks names up; on Unix exactly.
    #[test]
    fn settings_follow_the_hosts_name_lookup() {
        let h = host(&[("tz", "UTC-3"), ("lang", "it_IT.UTF-8")]);
        if cfg!(windows) {
            assert_eq!(h.zone.id(), Some("GMT+03:00"));
            assert_eq!(h.language, "it");
        } else {
            assert_eq!(h.language, "en");
        }
    }
}
