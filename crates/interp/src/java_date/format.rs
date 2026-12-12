//! `SimpleDateFormat.format` in the US locale.

use super::Zone;
use super::calendar::{self, Fields};
use super::pattern::{Item, Pattern};

pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
pub const SHORT_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
/// Sunday first, as `Calendar.DAY_OF_WEEK` counts from 1.
pub const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
pub const SHORT_DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
pub const ERAS: [&str; 2] = ["BC", "AD"];
pub const AM_PM: [&str; 2] = ["AM", "PM"];

/// `value` in decimal, padded with zeros to `min` digits.
pub fn pad(out: &mut Vec<u16>, value: i64, min: usize) {
    let digits = value.unsigned_abs().to_string();
    if value < 0 {
        out.push(u16::from(b'-'));
    }
    for _ in digits.len()..min {
        out.push(u16::from(b'0'));
    }
    out.extend(digits.encode_utf16());
}

fn text(out: &mut Vec<u16>, s: &str) {
    out.extend(s.encode_utf16());
}

/// Formats `millis` with `pattern` in `zone`.
pub fn format(pattern: &Pattern, millis: i64, zone: &Zone) -> Vec<u16> {
    let f = calendar::fields(millis, zone.offset);
    let mut out = Vec::new();
    for item in &pattern.items {
        match item {
            Item::Literal(s) => out.extend_from_slice(s),
            Item::Field { letter, count } => field(&mut out, *letter, *count, &f, zone),
        }
    }
    out
}

fn field(out: &mut Vec<u16>, letter: u8, count: usize, f: &Fields, zone: &Zone) {
    match letter {
        b'G' => text(out, ERAS[f.era as usize]),
        b'y' | b'Y' => {
            // `Y` writes the week year as a proleptic year: 1 BC is 0.
            let year = if letter == b'y' { f.year } else { f.week_year };
            if count == 2 {
                // The last two digits, keeping the sign: -1100 is "-00".
                if year < 0 {
                    out.push(u16::from(b'-'));
                }
                pad(out, (year % 100).abs(), 2);
            } else {
                pad(out, year, count);
            }
        }
        b'M' | b'L' => match count {
            1 | 2 => pad(out, f.month + 1, count),
            3 => text(out, SHORT_MONTHS[f.month as usize]),
            _ => text(out, MONTHS[f.month as usize]),
        },
        b'd' => pad(out, f.day_of_month, count),
        b'k' => pad(
            out,
            if f.hour_of_day == 0 {
                24
            } else {
                f.hour_of_day
            },
            count,
        ),
        b'H' => pad(out, f.hour_of_day, count),
        b'm' => pad(out, f.minute, count),
        b's' => pad(out, f.second, count),
        b'S' => pad(out, f.millisecond, count),
        b'E' => {
            let day = (f.day_of_week - 1) as usize;
            text(
                out,
                if count >= 4 {
                    DAYS[day]
                } else {
                    SHORT_DAYS[day]
                },
            );
        }
        b'u' => pad(
            out,
            if f.day_of_week == 1 {
                7
            } else {
                f.day_of_week - 1
            },
            count,
        ),
        b'D' => pad(out, f.day_of_year, count),
        b'F' => pad(out, f.day_of_week_in_month, count),
        b'w' => pad(out, f.week_of_year, count),
        b'W' => pad(out, f.week_of_month, count),
        b'a' => text(out, AM_PM[(f.hour_of_day >= 12) as usize]),
        b'h' => {
            let h = f.hour_of_day % 12;
            pad(out, if h == 0 { 12 } else { h }, count);
        }
        b'K' => pad(out, f.hour_of_day % 12, count),
        b'z' => {
            let (short, long) = zone.names();
            text(out, if count >= 4 { &long } else { &short });
        }
        b'Z' => {
            let minutes = zone.offset / 60_000;
            out.push(u16::from(if minutes < 0 { b'-' } else { b'+' }));
            let minutes = minutes.abs();
            pad(out, minutes / 60 * 100 + minutes % 60, 4);
        }
        b'X' => {
            if zone.offset == 0 {
                out.push(u16::from(b'Z'));
                return;
            }
            let minutes = zone.offset / 60_000;
            out.push(u16::from(if minutes < 0 { b'-' } else { b'+' }));
            let minutes = minutes.abs();
            pad(out, minutes / 60, 2);
            if count == 1 {
                return;
            }
            if count == 3 {
                out.push(u16::from(b':'));
            }
            pad(out, minutes % 60, 2);
        }
        _ => unreachable!("not a pattern letter: {letter}"),
    }
}
