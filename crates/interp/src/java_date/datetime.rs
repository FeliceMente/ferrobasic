//! jCore's `DateTime` object: the state each B4J thread keeps (its date
//! and time patterns, its zone) and its members, over this module's
//! calendar and `SimpleDateFormat`.
//!
//! What FerroBASIC cannot reproduce stops the program with
//! `ferro.NotSupportedError`: the members that need the zone's rules,
//! while the zone is a real one (`docs/open-questions.md`, L1L9), and the
//! members that format or parse, while the locale is not `en-US`, whose
//! formats are the only ones known here.

use super::parse::Century;
use super::{Pattern, Zone, calendar, compile, format, parse};
use crate::host::{Host, Zone as HostZone};
use crate::value::{Exc, ILLEGAL_ARGUMENT, NOT_SUPPORTED, NULL_POINTER, PARSE};

/// The first patterns of jCore's `DateTime`.
const DATE_PATTERN: &str = "MM/dd/yyyy";
const TIME_PATTERN: &str = "HH:mm:ss";

/// What `DateFormat.getDateInstance()` and `getTimeInstance()` give in
/// the `en-US` locale on JDK 19 (CLDR 41, before JDK 20 put a narrow
/// no-break space before AM and PM).
const DEVICE_DATE_PATTERN: &str = "MMM d, y";
const DEVICE_TIME_PATTERN: &str = "h:mm:ss a";

const HOUR: f64 = 3_600_000.0;

/// The largest offset, either way, a Java zone can have: 18 hours.
const MAX_OFFSET: i64 = 18 * 3_600_000;

pub struct DateTime {
    date: Pattern,
    time: Pattern,
    /// The application's zone, the calendar's, or why FerroBASIC does not
    /// know its rules.
    zone: Result<Zone, String>,
    /// Each format's own zone: the application's, but for a zone name the
    /// format has parsed since `SetTimeZone` or the last `DateTimeParse`,
    /// which reset both, or, for the time format, the last `TimeParse`.
    date_zone: Result<Zone, String>,
    time_zone: Result<Zone, String>,
    /// Why the formats of the locale are not known, when they are not.
    locale: Result<(), String>,
    /// When the formats were made: a two-digit year falls in the 100
    /// years from 80 years before then.
    created: i64,
    /// Those 100 years, when the zone was known then.
    century: Option<Century>,
}

fn utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn compiled(s: &str) -> Pattern {
    compile(&utf16(s)).expect("a valid pattern")
}

impl DateTime {
    /// The state jCore makes at a thread's first use of `DateTime`, at
    /// `now`, on `host`.
    pub fn new(host: &Host, now: i64) -> DateTime {
        let zone = match &host.zone {
            HostZone::Fixed { id, offset_millis } => Ok(Zone::from_id(id, *offset_millis)),
            other => Err(other.refusal().unwrap_or_default()),
        };
        let locale = if host.language == "en" && host.country == "US" {
            Ok(())
        } else {
            Err(format!(
                "the date and time formats of the locale `{}-{}` are not known yet: FerroBASIC \
                 knows only those of en-US; set LC_ALL to en_US.UTF-8",
                host.language, host.country
            ))
        };
        let century = zone.as_ref().ok().map(|z| Century::new(now, z.offset));
        DateTime {
            date: compiled(DATE_PATTERN),
            time: compiled(TIME_PATTERN),
            date_zone: zone.clone(),
            time_zone: zone.clone(),
            zone,
            locale,
            created: now,
            century,
        }
    }

    fn zone(&self) -> Result<&Zone, Exc> {
        known(&self.zone)
    }

    /// `setTimeZone(timeZone)` on both formats, as `SetTimeZone` and the
    /// `finally` blocks of `TimeParse` and `DateTimeParse` do.
    fn reset_format_zones(&mut self) {
        self.date_zone = self.zone.clone();
        self.time_zone = self.zone.clone();
    }

    fn locale(&self) -> Result<(), Exc> {
        self.locale
            .clone()
            .map_err(|why| Exc::new(NOT_SUPPORTED, why))
    }

    /// `DateTime.Date(Ticks)`.
    pub fn date(&self, ticks: i64) -> Result<Vec<u16>, Exc> {
        self.locale()?;
        Ok(format(&self.date, ticks, known(&self.date_zone)?))
    }

    /// `DateTime.Time(Ticks)`.
    pub fn time(&self, ticks: i64) -> Result<Vec<u16>, Exc> {
        self.locale()?;
        Ok(format(&self.time, ticks, known(&self.time_zone)?))
    }

    /// `$date{}`, `$time{}` and `$datetime{}` (`Common.SmartStringFormatter`).
    pub fn smart(&self, format: &str, ticks: i64) -> Result<Vec<u16>, Exc> {
        match format {
            "date" => self.date(ticks),
            "time" => self.time(ticks),
            _ => {
                let mut text = self.date(ticks)?;
                text.push(u16::from(b' '));
                text.extend(self.time(ticks)?);
                Ok(text)
            }
        }
    }

    /// `DateTime.DateFormat`.
    pub fn date_format(&self) -> Vec<u16> {
        self.date.text.clone()
    }

    /// `DateTime.TimeFormat`.
    pub fn time_format(&self) -> Vec<u16> {
        self.time.text.clone()
    }

    /// `DateTime.DateFormat = Pattern` (`applyPattern`).
    pub fn set_date_format(&mut self, pattern: Option<&[u16]>) -> Result<(), Exc> {
        self.date = apply(pattern)?;
        Ok(())
    }

    /// `DateTime.TimeFormat = Pattern`.
    pub fn set_time_format(&mut self, pattern: Option<&[u16]>) -> Result<(), Exc> {
        self.time = apply(pattern)?;
        Ok(())
    }

    /// `DateTime.DeviceDefaultDateFormat`.
    pub fn device_date_format(&self) -> Result<Vec<u16>, Exc> {
        self.locale()?;
        Ok(utf16(DEVICE_DATE_PATTERN))
    }

    /// `DateTime.DeviceDefaultTimeFormat`.
    pub fn device_time_format(&self) -> Result<Vec<u16>, Exc> {
        self.locale()?;
        Ok(utf16(DEVICE_TIME_PATTERN))
    }

    /// `format.parse(text)` with `format`'s pattern, in `zone`; a zone name
    /// read goes into `named`.
    fn parse_with(
        &self,
        pattern: &Pattern,
        text: Option<&[u16]>,
        zone: &Zone,
        named: &mut Option<Zone>,
    ) -> Result<i64, Exc> {
        self.locale()?;
        let text = text.ok_or_else(|| Exc::bare(NULL_POINTER))?;
        let error = |e| match e {
            super::ParseError::Unparseable => Exc::new(
                PARSE,
                format!("Unparseable date: \"{}\"", String::from_utf16_lossy(text)),
            ),
            super::ParseError::NotSupported(why) => Exc::new(NOT_SUPPORTED, why),
        };
        if let Some(century) = self.century {
            // The century is known when the default zone is.
            return parse(pattern, text, zone, century, true, named).map_err(error);
        }
        // Java took the start of the hundred years a two-digit year falls
        // in, 80 years before the formats were made, in the zone of then,
        // which FerroBASIC did not know: any offset a zone can have gives
        // the same answer, or the answer is not known.
        let start = |offset| Century::new(self.created, offset);
        let early = parse(pattern, text, zone, start(MAX_OFFSET), false, named);
        let late = parse(pattern, text, zone, start(-MAX_OFFSET), false, &mut None);
        if early != late {
            return Err(Exc::new(
                NOT_SUPPORTED,
                "this two-digit year falls in the century the default time zone gave when \
                 DateTime was first used, and that zone's rules are not known yet"
                    .to_string(),
            ));
        }
        early.map_err(error)
    }

    /// `DateTime.DateParse(Date)`. A zone name read stays the date
    /// format's zone.
    pub fn date_parse(&mut self, text: Option<&[u16]>) -> Result<i64, Exc> {
        self.zone()?;
        let zone = known(&self.date_zone)?;
        let mut named = None;
        let result = self.parse_with(&self.date, text, zone, &mut named);
        if let Some(zone) = named {
            self.date_zone = Ok(zone);
        }
        result
    }

    /// `DateTime.TimeParse(Time)`: the time read in a zone with no offset,
    /// on the day of `now` in the application's zone.
    pub fn time_parse(&mut self, text: Option<&[u16]>, now: i64) -> Result<i64, Exc> {
        self.zone()?;
        let time = self.parse_with(&self.time, text, &Zone::offset(0), &mut None);
        self.time_zone = self.zone.clone();
        let time = time?;
        let minutes = crate::builtins::java_round(self.time_zone_offset_at(now)? * 60.0);
        let shift = minutes.wrapping_mul(60_000);
        let mut day = now.wrapping_add(shift);
        day = day.wrapping_sub(day % calendar::DAY);
        day = day.wrapping_sub(shift);
        Ok(day.wrapping_add(time % calendar::DAY))
    }

    /// `DateTime.DateTimeParse(Date, Time)`: both read in a zone with no
    /// offset, then moved by the application zone's offsets.
    pub fn date_time_parse(
        &mut self,
        date: Option<&[u16]>,
        time: Option<&[u16]>,
    ) -> Result<i64, Exc> {
        self.zone()?;
        let zero = Zone::offset(0);
        let read = self
            .parse_with(&self.date, date, &zero, &mut None)
            .and_then(|date| Ok((date, self.parse_with(&self.time, time, &zero, &mut None)?)));
        self.reset_format_zones();
        let (date, time) = read?;
        let mut total = date.wrapping_add(time);
        let end_shift = (self.time_zone_offset_at(total)? * HOUR) as i32;
        total = total.wrapping_sub(i64::from(end_shift));
        let start_shift = (self.time_zone_offset_at(total)? * HOUR) as i32;
        Ok(total.wrapping_add(i64::from(end_shift.wrapping_sub(start_shift))))
    }

    /// `DateTime.SetTimeZone(OffsetHours)`: a zone with a fixed offset,
    /// rounded to the millisecond as an `int`.
    pub fn set_time_zone(&mut self, hours: f64) {
        let millis = crate::builtins::java_round(hours * 3600.0 * 1000.0) as i32;
        self.zone = Ok(Zone::offset(i64::from(millis)));
        self.reset_format_zones();
    }

    /// `DateTime.GetTimeZoneOffsetAt(Date)`, and `TimeZoneOffset` at the
    /// current time: the offset in hours.
    pub fn time_zone_offset_at(&self, _ticks: i64) -> Result<f64, Exc> {
        Ok(self.zone()?.offset as f64 / HOUR)
    }

    /// The calendar fields of `ticks` in the application zone.
    pub fn fields(&self, ticks: i64) -> Result<calendar::Fields, Exc> {
        Ok(calendar::fields(ticks, self.zone()?.offset))
    }

    /// `DateTime.Add(Ticks, Years, Months, Days)`.
    pub fn add(&self, ticks: i64, years: i32, months: i32, days: i32) -> Result<i64, Exc> {
        Ok(calendar::add(
            ticks,
            self.zone()?.offset,
            years,
            months,
            days,
        ))
    }
}

/// A zone FerroBASIC knows, or the refusal of one it does not.
fn known(zone: &Result<Zone, String>) -> Result<&Zone, Exc> {
    zone.as_ref()
        .map_err(|why| Exc::new(NOT_SUPPORTED, why.clone()))
}

/// `SimpleDateFormat.applyPattern`.
fn apply(pattern: Option<&[u16]>) -> Result<Pattern, Exc> {
    let pattern = pattern.ok_or_else(|| Exc::bare(NULL_POINTER))?;
    compile(pattern).map_err(|why| Exc::new(ILLEGAL_ARGUMENT, why))
}
