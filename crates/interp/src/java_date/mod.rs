//! Dates and times with the behaviour of `java.text.SimpleDateFormat` and
//! `java.util.GregorianCalendar` in the US locale, for jCore's `DateTime`
//! and the `$date{}`, `$time{}` and `$datetime{}` smart-string
//! formatters (B4J profile).
//!
//! This is FerroBASIC's own code, written from the JDK's documentation
//! and checked against what a JDK does with the same inputs: the hybrid
//! Julian and Gregorian calendar (`calendar.rs`), what `applyPattern`
//! accepts (`pattern.rs`), formatting (`format.rs`) and strict parsing
//! (`parse.rs`). Only zones with a fixed offset exist here: a real zone's
//! rules are refused before they reach this module.

pub mod calendar;
pub mod datetime;
pub mod format;
pub mod parse;
pub mod pattern;

pub use datetime::DateTime;
pub use parse::ParseError;
pub use pattern::{Pattern, compile};

/// A time zone with a fixed offset, and the names `z` writes for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zone {
    /// Milliseconds east of UTC.
    pub offset: i64,
    pub kind: ZoneKind,
}

/// Which names a zone has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZoneKind {
    /// `UTC`, "Coordinated Universal Time": `UTC`, `UCT`, `Universal`,
    /// `Zulu`, with or without `Etc/`.
    Utc,
    /// `GMT`, "Greenwich Mean Time": `GMT`, `GMT0`, `Greenwich`, and
    /// `Etc/GMT+0` and `Etc/GMT-0`.
    Gmt,
    /// A custom ID such as `GMT+03:00` or `GMT-00:00`, which is both of
    /// its names.
    Custom(String),
    /// A zone named after its offset: `Etc/GMT+3`, and the zones
    /// `SetTimeZone` makes.
    Offset,
}

impl Zone {
    /// The zone `TimeZone.getTimeZone` gives for a fixed-offset ID that
    /// FerroBASIC knows (`host.rs`), with its offset.
    pub fn from_id(id: &str, offset: i64) -> Zone {
        let kind = if id.starts_with("GMT+") || id.starts_with("GMT-") {
            // Java normalizes a custom ID: `GMT+3` is `GMT+03:00`.
            let sign = &id[3..4];
            let size = offset.abs() / 1_000;
            let (h, m, s) = (size / 3_600, size / 60 % 60, size % 60);
            let mut name = format!("GMT{sign}{h:02}:{m:02}");
            if s != 0 {
                name.push_str(&format!(":{s:02}"));
            }
            ZoneKind::Custom(name)
        } else {
            match id.strip_prefix("Etc/").unwrap_or(id) {
                "UTC" | "UCT" | "Universal" | "Zulu" => ZoneKind::Utc,
                "GMT" | "GMT0" | "Greenwich" => ZoneKind::Gmt,
                "GMT+0" | "GMT-0" if id.starts_with("Etc/") => ZoneKind::Gmt,
                _ => ZoneKind::Offset,
            }
        };
        Zone { offset, kind }
    }

    /// The zone `new SimpleTimeZone(offset, "")` makes.
    pub fn offset(offset: i64) -> Zone {
        Zone {
            offset,
            kind: ZoneKind::Offset,
        }
    }

    /// The short and long names `z` and `zzzz` write.
    pub fn names(&self) -> (String, String) {
        match &self.kind {
            ZoneKind::Utc => ("UTC".into(), "Coordinated Universal Time".into()),
            ZoneKind::Gmt => ("GMT".into(), "Greenwich Mean Time".into()),
            ZoneKind::Custom(id) => (id.clone(), id.clone()),
            ZoneKind::Offset => {
                let id = custom_id(self.offset);
                (id.clone(), id)
            }
        }
    }
}

/// The ID Java gives a zone named after its offset: `GMT`, the sign,
/// hours and minutes, and seconds when there are some. Each digit is
/// `'0'` plus its value, so an offset of 100 hours or more writes other
/// characters, as Java does.
pub fn custom_id(offset: i64) -> String {
    let seconds = offset / 1_000;
    let sign = if seconds < 0 { '-' } else { '+' };
    let seconds = seconds.abs();
    let (h, m, s) = (seconds / 3_600, seconds / 60 % 60, seconds % 60);
    let digit = |v: i64| char::from_u32(u32::from(b'0') + v as u32).unwrap_or('?');
    let mut id = format!(
        "GMT{sign}{}{}:{}{}",
        digit(h / 10),
        digit(h % 10),
        digit(m / 10),
        digit(m % 10)
    );
    if s != 0 {
        id.push(':');
        id.push(digit(s / 10));
        id.push(digit(s % 10));
    }
    id
}

pub use format::format;
pub use parse::parse;
