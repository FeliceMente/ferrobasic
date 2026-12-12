//! `SimpleDateFormat.parse` in the US locale, with the formatter and its
//! calendar not lenient, as jCore sets them.
//!
//! Parsing reads the pattern's fields from the start of the text and may
//! leave text over. What it reads sets calendar fields; the most recently
//! set combination of fields gives the date and the time
//! (`java.util.Calendar`, "Calendar Fields Resolution"), and a strict
//! calendar refuses a field out of its range, or one that the instant it
//! gives does not have (30 February).

use super::calendar::{self, DAY, EPOCH};
use super::format::{AM_PM, DAYS, ERAS, MONTHS, SHORT_DAYS, SHORT_MONTHS};
use super::pattern::{Item, Pattern};
use super::{Zone, ZoneKind};

/// Why a text cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// `ParseException`: "Unparseable date: …".
    Unparseable,
    /// What FerroBASIC cannot parse yet, with the reason.
    NotSupported(String),
}

// Calendar fields, as indexes.
const ERA: usize = 0;
const YEAR: usize = 1;
const MONTH: usize = 2;
const WEEK_OF_YEAR: usize = 3;
const WEEK_OF_MONTH: usize = 4;
const DAY_OF_MONTH: usize = 5;
const DAY_OF_YEAR: usize = 6;
const DAY_OF_WEEK: usize = 7;
const DAY_OF_WEEK_IN_MONTH: usize = 8;
const AM_PM_FIELD: usize = 9;
const HOUR: usize = 10;
const HOUR_OF_DAY: usize = 11;
const MINUTE: usize = 12;
const SECOND: usize = 13;
const MILLISECOND: usize = 14;
const ZONE_OFFSET: usize = 15;
const WEEK_YEAR: usize = 16;
const FIELDS: usize = 17;

/// The smallest and largest value a strict `GregorianCalendar` accepts in
/// each field.
const RANGES: [(i64, i64); FIELDS] = [
    (0, 1),
    (1, 292_278_994),
    (0, 11),
    (1, 53),
    (0, 6),
    (1, 31),
    (1, 366),
    (1, 7),
    (-1, 6),
    (0, 1),
    (0, 11),
    (0, 23),
    (0, 59),
    (0, 59),
    (0, 999),
    (-13 * 3_600_000, 14 * 3_600_000),
    (i64::MIN, i64::MAX),
];

/// The fields parsing set, each with when it was set.
struct Set {
    values: [Option<(i64, u32)>; FIELDS],
    next: u32,
}

impl Set {
    fn set(&mut self, field: usize, value: i64) {
        self.next += 1;
        self.values[field] = Some((value, self.next));
    }
    fn get(&self, field: usize) -> Option<i64> {
        self.values[field].map(|(v, _)| v)
    }
    fn stamp(&self, field: usize) -> u32 {
        self.values[field].map_or(0, |(_, s)| s)
    }
}

/// Whether a field is written with digits.
fn numeric(letter: u8, count: usize) -> bool {
    match letter {
        b'G' | b'E' | b'a' | b'z' | b'Z' | b'X' => false,
        b'M' | b'L' => count <= 2,
        _ => true,
    }
}

/// The hundred years a two-digit year falls in: from 80 years before the
/// format was made, and the year that starts in, both taken once in the
/// zone of then, as `SimpleDateFormat` takes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Century {
    /// The start, in milliseconds.
    pub start: i64,
    /// The calendar year of the start, in that zone.
    pub year: i64,
}

impl Century {
    /// The century of a format made at `created` in a zone `offset`
    /// milliseconds east of UTC.
    pub fn new(created: i64, offset: i64) -> Century {
        let start = calendar::add(created, offset, -80, 0, 0);
        Century {
            start,
            year: calendar::fields(start, offset).year,
        }
    }
}

/// Parses `text` with `pattern` in `zone`. A two-digit year is placed in
/// `century`.
///
/// A zone name that `z` or `Z` reads becomes the format's own zone, as
/// `SimpleDateFormat` sets it while it parses, even when the parse then
/// fails: `named` is that zone, when a name was read. Java looks a name
/// up among the default zone's names before the others: `default_known`
/// says whether that zone is one FerroBASIC knows (UTC, GMT or a fixed
/// offset, whose names are UTC's or GMT's or none).
pub fn parse(
    pattern: &Pattern,
    text: &[u16],
    zone: &Zone,
    century: Century,
    default_known: bool,
    named: &mut Option<Zone>,
) -> Result<i64, ParseError> {
    let mut set = Set {
        values: [None; FIELDS],
        next: 0,
    };
    let mut pos = 0usize;
    let mut ambiguous_year: Option<usize> = None;
    let items = &pattern.items;
    for (i, item) in items.iter().enumerate() {
        match item {
            Item::Literal(lit) => {
                for &c in lit {
                    if text.get(pos) != Some(&c) {
                        return Err(ParseError::Unparseable);
                    }
                    pos += 1;
                }
            }
            Item::Field { letter, count } => {
                // A zone name read earlier is the format's zone from then on.
                let current = named.clone().unwrap_or_else(|| zone.clone());
                let obey_count = numeric(*letter, *count)
                    && matches!(items.get(i + 1), Some(Item::Field { letter, count }) if numeric(*letter, *count));
                pos = field(
                    text,
                    pos,
                    *letter,
                    *count,
                    obey_count,
                    &current,
                    century,
                    default_known,
                    &mut set,
                    &mut ambiguous_year,
                    named,
                )?;
            }
        }
    }
    // `DateFormat.parse(String)` fails when nothing was read, as with an
    // empty pattern.
    if pos == 0 {
        return Err(ParseError::Unparseable);
    }
    // A name read sets no offset: the format's zone, as the parse leaves
    // it, gives the offset when no field set one.
    let zone = named.as_ref().unwrap_or(zone);
    let millis = resolve(&set, zone).ok_or(ParseError::Unparseable)?;
    if ambiguous_year.is_some() && millis < century.start {
        // The year of the century's start itself, before it: a hundred
        // years on, for every year read, whichever gave the date.
        for field in [YEAR, WEEK_YEAR] {
            if let Some(year) = set.get(field) {
                set.values[field] = Some((year + 100, set.stamp(field)));
            }
        }
        return resolve(&set, zone).ok_or(ParseError::Unparseable);
    }
    Ok(millis)
}

/// Skips the spaces and tabs before a field; `None` at the end.
fn skip_blanks(text: &[u16], mut pos: usize) -> Option<usize> {
    loop {
        let c = *text.get(pos)?;
        if c != u16::from(b' ') && c != u16::from(b'\t') {
            return Some(pos);
        }
        pos += 1;
    }
}

/// A decimal digit's value, of any script, as `Character.digit(c, 10)`
/// gives it: each script's digits run from its zero.
fn digit(c: u16) -> Option<i64> {
    use crate::case_mapping::{Gc, general_category};
    let c = u32::from(c);
    if general_category(c) != Gc::Nd {
        return None;
    }
    let mut zero = c;
    while zero > 0 && general_category(zero - 1) == Gc::Nd {
        zero -= 1;
    }
    Some(i64::from((c - zero) % 10))
}

/// An integer as `DecimalFormat` parses it with only integers and no
/// grouping: an optional `-`, then digits. `None` without digits. The
/// value is what `Number.intValue` gives.
fn number(text: &[u16], pos: usize, end: usize) -> Option<(i64, usize)> {
    let mut i = pos;
    let negative = text.get(i) == Some(&u16::from(b'-')) && i < end;
    if negative {
        i += 1;
    }
    let start = i;
    let mut value: i128 = 0;
    let mut overflow = false;
    while i < end {
        let Some(d) = text.get(i).copied().and_then(digit) else {
            break;
        };
        if !overflow {
            value = value * 10 + i128::from(d);
            if value > i128::from(u64::MAX) {
                overflow = true;
            }
        }
        i += 1;
    }
    if i == start {
        return None;
    }
    let value = if negative { -value } else { value };
    let int = if overflow || value > i128::from(i64::MAX) || value < i128::from(i64::MIN) {
        // A Double: `intValue` saturates.
        if negative {
            i64::from(i32::MIN)
        } else {
            i64::from(i32::MAX)
        }
    } else {
        // A Long: `intValue` keeps the low 32 bits.
        i64::from(value as i64 as i32)
    };
    Some((int, i))
}

/// The longest of `names` the text starts with at `pos`, ignoring case:
/// its index and where it ends.
fn match_name(text: &[u16], pos: usize, names: &[&str]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for (index, name) in names.iter().enumerate() {
        let name: Vec<u16> = name.encode_utf16().collect();
        if name.is_empty() || pos + name.len() > text.len() {
            continue;
        }
        let same = text[pos..pos + name.len()]
            .iter()
            .zip(&name)
            .all(|(&a, &b)| crate::strings::eq_ignore_case_unit(a, b));
        if same && best.is_none_or(|(_, len)| name.len() > len) {
            best = Some((index, name.len()));
        }
    }
    best.map(|(index, len)| (index, pos + len))
}

/// Where a field's text ends: `count` characters from `start` (before
/// any blanks) when the field must keep its width, else the text's end.
fn field_end(text: &[u16], start: usize, count: usize, obey_count: bool) -> Option<usize> {
    if !obey_count {
        return Some(text.len());
    }
    let end = start + count;
    (end <= text.len()).then_some(end)
}

#[allow(clippy::too_many_arguments)]
fn field(
    text: &[u16],
    start: usize,
    letter: u8,
    count: usize,
    obey_count: bool,
    zone: &Zone,
    century: Century,
    default_known: bool,
    set: &mut Set,
    ambiguous_year: &mut Option<usize>,
    named: &mut Option<Zone>,
) -> Result<usize, ParseError> {
    let fail = ParseError::Unparseable;
    let pos = skip_blanks(text, start).ok_or(fail.clone())?;
    let int = |set: &mut Set, field: usize| -> Result<(i64, usize), ParseError> {
        let end = field_end(text, start, count, obey_count).ok_or(ParseError::Unparseable)?;
        let (value, end) = number(text, pos, end).ok_or(ParseError::Unparseable)?;
        set.set(field, value);
        Ok((value, end))
    };
    let end = match letter {
        b'G' => {
            let (era, end) = match_name(text, start, &ERAS).ok_or(fail)?;
            set.set(ERA, era as i64);
            end
        }
        b'y' | b'Y' => {
            let field = if letter == b'y' { YEAR } else { WEEK_YEAR };
            let (value, end) = int(set, field)?;
            let two_digits =
                count <= 2 && end - pos == 2 && text[pos..end].iter().all(|&c| digit(c).is_some());
            if two_digits {
                let start_year = century.year;
                let ambiguous = start_year % 100;
                *ambiguous_year = (value == ambiguous).then_some(field);
                let year = value + start_year / 100 * 100 + if value < ambiguous { 100 } else { 0 };
                set.values[field] = Some((year, set.stamp(field)));
            }
            end
        }
        b'M' | b'L' if count <= 2 => {
            let (value, end) = int(set, MONTH)?;
            set.values[MONTH] = Some((value - 1, set.stamp(MONTH)));
            end
        }
        b'M' | b'L' => {
            let (month, end) = match_name(text, start, &MONTHS)
                .or_else(|| match_name(text, start, &SHORT_MONTHS))
                .ok_or(fail)?;
            set.set(MONTH, month as i64);
            end
        }
        b'd' => int(set, DAY_OF_MONTH)?.1,
        b'k' => {
            let (value, end) = int(set, HOUR_OF_DAY)?;
            if !(1..=24).contains(&value) {
                return Err(fail);
            }
            if value == 24 {
                set.values[HOUR_OF_DAY] = Some((0, set.stamp(HOUR_OF_DAY)));
            }
            end
        }
        b'H' => int(set, HOUR_OF_DAY)?.1,
        b'm' => int(set, MINUTE)?.1,
        b's' => int(set, SECOND)?.1,
        b'S' => int(set, MILLISECOND)?.1,
        b'E' => {
            let (day, end) = match_name(text, start, &DAYS)
                .or_else(|| match_name(text, start, &SHORT_DAYS))
                .ok_or(fail)?;
            set.set(DAY_OF_WEEK, day as i64 + 1);
            end
        }
        b'u' => {
            // An ISO day (1 for Monday) becomes Calendar's; a value out
            // of range is kept, for the strict calendar to refuse unless a
            // later field replaces it.
            let (value, end) = int(set, DAY_OF_WEEK)?;
            let day = match value {
                7 => 1,
                1..=6 => value + 1,
                _ => value,
            };
            set.values[DAY_OF_WEEK] = Some((day, set.stamp(DAY_OF_WEEK)));
            end
        }
        b'D' => int(set, DAY_OF_YEAR)?.1,
        b'F' => int(set, DAY_OF_WEEK_IN_MONTH)?.1,
        b'w' => int(set, WEEK_OF_YEAR)?.1,
        b'W' => int(set, WEEK_OF_MONTH)?.1,
        b'a' => {
            let (half, end) = match_name(text, start, &AM_PM).ok_or(fail)?;
            set.set(AM_PM_FIELD, half as i64);
            end
        }
        b'h' => {
            let (value, end) = int(set, HOUR)?;
            if !(1..=12).contains(&value) {
                return Err(fail);
            }
            if value == 12 {
                set.values[HOUR] = Some((0, set.stamp(HOUR)));
            }
            end
        }
        b'K' => int(set, HOUR)?.1,
        b'z' | b'Z' => {
            let (offset, end, name) = zone_text(text, start, pos, zone, default_known)?;
            if name.is_some() {
                *named = name;
            }
            if let Some(offset) = offset {
                set.set(ZONE_OFFSET, offset);
            }
            end
        }
        b'X' => {
            let c = *text.get(pos).ok_or(fail.clone())?;
            let (offset, end) = if c == u16::from(b'Z') {
                (0, pos + 1)
            } else {
                let sign = sign_of(c).ok_or(fail.clone())?;
                let (minutes, end) = numeric_zone(text, pos + 1, count, count == 3).ok_or(fail)?;
                (sign * minutes * 60_000, end)
            };
            set.set(ZONE_OFFSET, offset);
            end
        }
        _ => return Err(fail),
    };
    Ok(end)
}

fn sign_of(c: u16) -> Option<i64> {
    match u8::try_from(c) {
        Ok(b'+') => Some(1),
        Ok(b'-') => Some(-1),
        _ => None,
    }
}

/// The offset `z` and `Z` read: an RFC 822 offset (`-0800`), `GMT` with
/// an optional `+hh:mm` (`GMT-08:00`, `GMT-8:00`), or a zone's name.
/// `GMT` is looked for where the field starts, before any blanks, and
/// the rest after them. A name gives no offset: it only selects a zone,
/// which comes third when it is not `zone` itself, and an offset read
/// before or after it in the same text still decides the instant.
fn zone_text(
    text: &[u16],
    start: usize,
    pos: usize,
    zone: &Zone,
    default_known: bool,
) -> Result<(Option<i64>, usize, Option<Zone>), ParseError> {
    let fail = ParseError::Unparseable;
    let c = *text.get(pos).ok_or(fail.clone())?;
    if let Some(sign) = sign_of(c) {
        let (minutes, end) = numeric_zone(text, pos + 1, 0, false).ok_or(fail)?;
        return Ok((Some(sign * minutes * 60_000), end, None));
    }
    if let Some((_, end)) = match_name(text, start, &["GMT"]) {
        let Some(sign) = text.get(end).copied().and_then(sign_of) else {
            return Ok((Some(0), end, None));
        };
        let (minutes, end) = numeric_zone(text, end + 1, 0, true).ok_or(fail)?;
        return Ok((Some(sign * minutes * 60_000), end, None));
    }
    // The zone's own names, when Java has names for it, then those of
    // the zones with no offset.
    if matches!(zone.kind, ZoneKind::Utc | ZoneKind::Gmt) {
        let (short, long) = zone.names();
        if let Some((_, end)) = match_name(text, pos, &[&long, &short]) {
            return Ok((None, end, None));
        }
    }
    let zero = [
        "Coordinated Universal Time",
        "UTC",
        "Greenwich Mean Time",
        "GMT",
    ];
    if let Some((i, end)) = match_name(text, pos, &zero) {
        let kind = if i < 2 { ZoneKind::Utc } else { ZoneKind::Gmt };
        // GMT's names are also those of real zones (Europe/London, …),
        // which Java prefers when the default zone is one of them.
        if kind == ZoneKind::Gmt && !default_known {
            return Err(ParseError::NotSupported(
                "parsing the name `Greenwich Mean Time` or `GMT` is not supported yet while the \
                 default time zone is not known: it may be the default zone's own name"
                    .into(),
            ));
        }
        return Ok((None, end, Some(Zone { offset: 0, kind })));
    }
    if is_zone_name_at(text, pos) {
        return Err(ParseError::NotSupported(
            "parsing the name of a time zone other than UTC or GMT is not supported yet".into(),
        ));
    }
    Err(fail)
}

/// Whether the text at `pos` starts with the name of a zone Java knows
/// (`zone_names.txt`), whatever its case.
fn is_zone_name_at(text: &[u16], pos: usize) -> bool {
    static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    let names = NAMES.get_or_init(|| {
        include_str!("zone_names.txt")
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect()
    });
    match_name(text, pos, names).is_some()
}

/// The hours and minutes of an offset after its sign, in minutes: `hh`,
/// then `mm` unless `count` is 1. With `colon`, a `:` comes before the
/// minutes, and when `count` is 0 the hours may be one digit.
fn numeric_zone(text: &[u16], pos: usize, count: usize, colon: bool) -> Option<(i64, usize)> {
    let digit_at = |i: usize| {
        text.get(i)
            .filter(|&&c| (u16::from(b'0')..=u16::from(b'9')).contains(&c))
            .map(|&c| i64::from(c - u16::from(b'0')))
    };
    let mut i = pos;
    let mut hours = digit_at(i)?;
    i += 1;
    match digit_at(i) {
        Some(d) => {
            hours = hours * 10 + d;
            i += 1;
        }
        None if count == 0 && colon => {}
        None => return None,
    }
    if hours > 23 {
        return None;
    }
    let mut minutes = 0;
    if count != 1 {
        if colon {
            if text.get(i) != Some(&u16::from(b':')) {
                return None;
            }
            i += 1;
        }
        minutes = digit_at(i)? * 10 + digit_at(i + 1)?;
        i += 2;
        if minutes > 59 {
            return None;
        }
    }
    Some((hours * 60 + minutes, i))
}

/// The instant the fields give, or `None` when a strict calendar refuses
/// them.
fn resolve(set: &Set, zone: &Zone) -> Option<i64> {
    let s = |f| set.stamp(f);
    let week_date = s(WEEK_YEAR) > s(YEAR);
    // A week date replaces the era, the year, the month and the day of
    // the month before the calendar checks them.
    let replaced = |field| week_date && [ERA, YEAR, MONTH, DAY_OF_MONTH].contains(&field);
    for (field, &(min, max)) in RANGES.iter().enumerate() {
        if let Some(v) = set.get(field)
            && (v < min || v > max)
            && !replaced(field)
        {
            return None;
        }
    }
    let era = set.get(ERA).unwrap_or(1);
    let year_of_era = set.get(YEAR).unwrap_or(1970);
    let year = if era == 1 {
        year_of_era
    } else {
        1 - year_of_era
    };
    let fixed = if week_date {
        // Java takes the week year as a year of the era the other fields
        // give, then requires the date's week year to be the number read.
        let week_year = set.get(WEEK_YEAR)?;
        let base = if year > 0 { week_year } else { 1 - week_year };
        let week = set.get(WEEK_OF_YEAR).unwrap_or(1);
        let day = set.get(DAY_OF_WEEK).unwrap_or(1);
        calendar::week_start(calendar::year_start(base)) + (week - 1) * 7 + day - 1
    } else {
        date_fixed(set, year)?
    };
    let hour_of_day = s(HOUR_OF_DAY);
    let hour = both(s(HOUR), s(AM_PM_FIELD));
    let best = hour.max(hour_of_day);
    let best = if best == 0 {
        s(HOUR).max(s(AM_PM_FIELD))
    } else {
        best
    };
    let hours = if best != 0 && best == hour_of_day {
        set.get(HOUR_OF_DAY).unwrap_or(0)
    } else {
        set.get(HOUR).unwrap_or(0) + 12 * set.get(AM_PM_FIELD).unwrap_or(0)
    };
    let time = hours * 3_600_000
        + set.get(MINUTE).unwrap_or(0) * 60_000
        + set.get(SECOND).unwrap_or(0) * 1_000
        + set.get(MILLISECOND).unwrap_or(0);
    let offset = set.get(ZONE_OFFSET).unwrap_or(zone.offset);
    let millis = (fixed - EPOCH)
        .wrapping_mul(DAY)
        .wrapping_add(time)
        .wrapping_sub(offset);
    // A strict calendar checks that the instant has the fields set.
    let f = calendar::fields(millis, offset);
    let mut checks = vec![
        (AM_PM_FIELD, (f.hour_of_day >= 12) as i64),
        (HOUR, f.hour_of_day % 12),
        (HOUR_OF_DAY, f.hour_of_day),
        (MINUTE, f.minute),
        (SECOND, f.second),
        (MILLISECOND, f.millisecond),
        (DAY_OF_WEEK, f.day_of_week),
        (WEEK_OF_YEAR, f.week_of_year),
    ];
    checks.extend([
        (WEEK_OF_MONTH, f.week_of_month),
        (DAY_OF_YEAR, f.day_of_year),
        (DAY_OF_WEEK_IN_MONTH, f.day_of_week_in_month),
    ]);
    if week_date {
        // The week date replaces the era, year, month and day of the
        // month.
        checks.push((WEEK_YEAR, f.week_year));
    } else {
        checks.extend([
            (ERA, f.era),
            (YEAR, f.year),
            (MONTH, f.month),
            (DAY_OF_MONTH, f.day_of_month),
        ]);
    }
    for (field, value) in checks {
        if set.get(field).is_some_and(|v| v != value) {
            return None;
        }
    }
    Some(millis)
}

/// When the later of two fields was set, or 0 unless both were.
fn both(a: u32, b: u32) -> u32 {
    if a == 0 || b == 0 { 0 } else { a.max(b) }
}

/// The fixed date of the most recently set combination of date fields.
fn date_fixed(set: &Set, year: i64) -> Option<i64> {
    let s = |f| set.stamp(f);
    let dow = s(DAY_OF_WEEK);
    let mut dom = s(DAY_OF_MONTH);
    let mut wom = both(s(WEEK_OF_MONTH), dow);
    let mut dowim = both(s(DAY_OF_WEEK_IN_MONTH), dow);
    let doy = s(DAY_OF_YEAR);
    let mut woy = both(s(WEEK_OF_YEAR), dow);
    let mut best = dom.max(wom).max(dowim).max(doy).max(woy);
    if best == 0 {
        wom = s(WEEK_OF_MONTH);
        dowim = s(DAY_OF_WEEK_IN_MONTH).max(dow);
        woy = s(WEEK_OF_YEAR);
        best = wom.max(dowim).max(woy);
        if best == 0 {
            dom = s(MONTH);
            best = dom;
        }
    }
    let month = set.get(MONTH).unwrap_or(0) + 1;
    let day = set.get(DAY_OF_WEEK).unwrap_or(1);
    let by_month = best == dom
        || (best == wom && s(WEEK_OF_MONTH) >= s(WEEK_OF_YEAR))
        || (best == dowim && s(DAY_OF_WEEK_IN_MONTH) >= s(WEEK_OF_YEAR));
    if by_month {
        if best == dom {
            return Some(calendar::fixed(
                year,
                month,
                set.get(DAY_OF_MONTH).unwrap_or(1),
            ));
        }
        let start = calendar::month_start(year, month);
        let fixed = if best == wom {
            let week = set.get(WEEK_OF_MONTH).unwrap_or(1);
            calendar::week_start(start) + (week - 1) * 7 + day - 1
        } else {
            let n = set.get(DAY_OF_WEEK_IN_MONTH).unwrap_or(1);
            start + calendar::fmod(day - calendar::day_of_week(start), 7) + (n - 1) * 7
        };
        // Java counts such a day as a day of the month from the 1st, which
        // a strict calendar refuses in October 1582 from the 15th on.
        if year == calendar::CUTOVER_YEAR && month == 10 && fixed >= calendar::CUTOVER {
            return None;
        }
        return Some(fixed);
    }
    if best == doy {
        return Some(calendar::year_start(year) + set.get(DAY_OF_YEAR)? - 1);
    }
    let week = set.get(WEEK_OF_YEAR).unwrap_or(1);
    Some(calendar::week_start(calendar::year_start(year)) + (week - 1) * 7 + day - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::java_date::compile;

    fn utf16(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn the_century_rollover_moves_every_year_read() {
        // A century from 1946-06-01T00:00Z, in UTC: OpenJDK 19's results.
        let century = Century {
            start: -744_336_000_000,
            year: 1946,
        };
        let utc = Zone::offset(0);
        let cases = [
            ("YY yyyy-MM-dd", "46 1900-01-01", Some("2000-01-01 AD")),
            ("yyyy-MM-dd YY", "1900-01-01 46", Some("2045-12-31 AD")),
            ("yy", "46", Some("2046-01-01 AD")),
            ("yy MM", "46 01", Some("2046-01-01 AD")),
            ("YY ww EEE", "46 02 Mon", Some("2046-01-08 AD")),
            ("yy YY MM dd", "46 46 01 05", Some("2045-12-31 AD")),
            ("yy yyyy", "46 1900", Some("2000-01-01 AD")),
            ("yyyy yy", "1900 46", Some("2046-01-01 AD")),
            ("yy yy", "46 47", Some("1947-01-01 AD")),
            ("yy yy", "47 46", Some("2046-01-01 AD")),
            ("YY yy", "46 47", Some("1947-01-01 AD")),
            ("yyyy-MM-dd G YY", "0005-01-01 BC 46", None),
            ("YYYY ww EEE yy", "1900 02 Mon 46", Some("2046-01-08 AD")),
        ];
        let out = compile(&utf16("yyyy-MM-dd G")).unwrap();
        for (pattern, text, expected) in cases {
            let pattern = compile(&utf16(pattern)).unwrap();
            let got = parse(&pattern, &utf16(text), &utc, century, true, &mut None)
                .ok()
                .map(|t| String::from_utf16(&crate::java_date::format(&out, t, &utc)).unwrap());
            assert_eq!(got.as_deref(), expected, "{text}");
        }
    }

    #[test]
    fn the_century_year_is_taken_in_the_zone_the_format_was_made_in() {
        // Made at 2026-01-01T01:00Z in a zone two hours west of UTC, where
        // it was still 2025: the century starts in 1945 there, though the
        // instant is in 1946 in UTC, the zone the text is read in.
        let century = Century::new(1_767_229_200_000, -7_200_000);
        assert_eq!(century.year, 1945);
        let pattern = compile(&utf16("yy")).unwrap();
        let utc = Zone::offset(0);
        let read = |text| parse(&pattern, &utf16(text), &utc, century, true, &mut None);
        assert_eq!(read("45"), Ok(2_366_841_600_000));
        assert_eq!(read("46"), Ok(-757_382_400_000));
        assert_eq!(read("47"), Ok(-725_846_400_000));
    }
}
