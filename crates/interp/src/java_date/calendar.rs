//! The calendar of `java.util.GregorianCalendar` in the US locale: the
//! Julian calendar before 15 October 1582 and the Gregorian one from it,
//! weeks starting on Sunday, and the first week of a year the one that
//! holds 1 January.
//!
//! Days are counted as fixed dates: day 1 is 1 January of year 1 in the
//! proleptic Gregorian calendar. Years are proleptic too: year 0 is 1 BC.

/// Milliseconds in a day.
pub const DAY: i64 = 86_400_000;
/// 1 January 1970, the epoch, as a fixed date.
pub const EPOCH: i64 = 719_163;
/// 15 October 1582, the first Gregorian day, as a fixed date.
pub const CUTOVER: i64 = 577_736;
/// The year of the change: its days before [`CUTOVER`] are Julian.
pub const CUTOVER_YEAR: i64 = 1582;

pub fn fdiv(a: i64, b: i64) -> i64 {
    a.div_euclid(b)
}

pub fn fmod(a: i64, b: i64) -> i64 {
    a.rem_euclid(b)
}

pub fn gregorian_leap(year: i64) -> bool {
    fmod(year, 4) == 0 && (fmod(year, 100) != 0 || fmod(year, 400) == 0)
}

pub fn julian_leap(year: i64) -> bool {
    fmod(year, 4) == 0
}

/// Days before the first of `month` (1 to 12) in a year, as the
/// common formula counts them, then corrected for February.
fn days_before_month(month: i64, leap: bool) -> i64 {
    let correction = if month <= 2 {
        0
    } else if leap {
        -1
    } else {
        -2
    };
    fdiv(367 * month - 362, 12) + correction
}

/// The fixed date of a proleptic Gregorian date; `month` is 1 to 12.
pub fn gregorian_fixed(year: i64, month: i64, day: i64) -> i64 {
    let y = year - 1;
    365 * y + fdiv(y, 4) - fdiv(y, 100)
        + fdiv(y, 400)
        + days_before_month(month, gregorian_leap(year))
        + day
}

/// The fixed date of a proleptic Julian date; `month` is 1 to 12.
pub fn julian_fixed(year: i64, month: i64, day: i64) -> i64 {
    let y = year - 1;
    -2 + 365 * y + fdiv(y, 4) + days_before_month(month, julian_leap(year)) + day
}

/// The proleptic Gregorian year, month (1 to 12) and day of a fixed date.
pub fn gregorian_date(fixed: i64) -> (i64, i64, i64) {
    let d0 = fixed - 1;
    let n400 = fdiv(d0, 146_097);
    let d1 = fmod(d0, 146_097);
    let n100 = d1 / 36_524;
    let d2 = d1 % 36_524;
    let n4 = d2 / 1_461;
    let d3 = d2 % 1_461;
    let n1 = d3 / 365;
    let mut year = 400 * n400 + 100 * n100 + 4 * n4 + n1;
    if n100 != 4 && n1 != 4 {
        year += 1;
    }
    let prior = fixed - gregorian_fixed(year, 1, 1);
    let correction = if fixed < gregorian_fixed(year, 3, 1) {
        0
    } else if gregorian_leap(year) {
        1
    } else {
        2
    };
    let month = fdiv(12 * (prior + correction) + 373, 367);
    let day = fixed - gregorian_fixed(year, month, 1) + 1;
    (year, month, day)
}

/// The proleptic Julian year, month (1 to 12) and day of a fixed date.
pub fn julian_date(fixed: i64) -> (i64, i64, i64) {
    // Day 1 of the Julian calendar is fixed date -1.
    let year = fdiv(4 * (fixed + 1) + 1_464, 1_461);
    let prior = fixed - julian_fixed(year, 1, 1);
    let correction = if fixed < julian_fixed(year, 3, 1) {
        0
    } else if julian_leap(year) {
        1
    } else {
        2
    };
    let month = fdiv(12 * (prior + correction) + 373, 367);
    let day = fixed - julian_fixed(year, month, 1) + 1;
    (year, month, day)
}

/// The year, month (1 to 12) and day of a fixed date in the hybrid
/// calendar.
pub fn date(fixed: i64) -> (i64, i64, i64) {
    if fixed >= CUTOVER {
        gregorian_date(fixed)
    } else {
        julian_date(fixed)
    }
}

/// The fixed date of 1 January of `year` in the hybrid calendar.
pub fn year_start(year: i64) -> i64 {
    if year > CUTOVER_YEAR {
        gregorian_fixed(year, 1, 1)
    } else {
        julian_fixed(year, 1, 1)
    }
}

/// The fixed date of the first of `month` (1 to 12) of `year`.
pub fn month_start(year: i64, month: i64) -> i64 {
    let gregorian = gregorian_fixed(year, month, 1);
    if year > CUTOVER_YEAR || (year == CUTOVER_YEAR && gregorian >= CUTOVER) {
        gregorian
    } else {
        julian_fixed(year, month, 1)
    }
}

/// The fixed date of `year`, `month` (1 to 12) and `day` in the hybrid
/// calendar: Gregorian when that date is on or after the change.
pub fn fixed(year: i64, month: i64, day: i64) -> i64 {
    if year > CUTOVER_YEAR {
        return gregorian_fixed(year, month, day);
    }
    if year < CUTOVER_YEAR {
        return julian_fixed(year, month, day);
    }
    let gregorian = gregorian_fixed(year, month, day);
    if gregorian >= CUTOVER {
        gregorian
    } else {
        julian_fixed(year, month, day)
    }
}

/// The number of days of `month` (1 to 12) of `year`, as the calendar
/// counts them: October 1582 has 21.
pub fn month_length(year: i64, month: i64) -> i64 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    month_start(next_year, next_month) - month_start(year, month)
}

/// The day of the week of a fixed date: 1 for Sunday to 7 for Saturday.
pub fn day_of_week(fixed: i64) -> i64 {
    fmod(fixed, 7) + 1
}

/// The Sunday on or before a fixed date.
pub fn week_start(fixed: i64) -> i64 {
    fixed - fmod(fixed, 7)
}

/// The fields of an instant, as `Calendar.get` gives them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fields {
    /// 0 for BC, 1 for AD.
    pub era: i64,
    /// The year of the era, from 1.
    pub year: i64,
    /// The proleptic year: 0 is 1 BC.
    pub proleptic_year: i64,
    /// 0 to 11.
    pub month: i64,
    pub day_of_month: i64,
    pub day_of_year: i64,
    /// 1 for Sunday to 7 for Saturday.
    pub day_of_week: i64,
    pub day_of_week_in_month: i64,
    pub week_of_year: i64,
    pub week_of_month: i64,
    /// The proleptic year the week of the year belongs to.
    pub week_year: i64,
    pub hour_of_day: i64,
    pub minute: i64,
    pub second: i64,
    pub millisecond: i64,
    pub fixed: i64,
}

/// The fields of `millis` in a zone `offset` milliseconds east of UTC.
pub fn fields(millis: i64, offset: i64) -> Fields {
    let local = millis as i128 + offset as i128;
    let fixed = EPOCH + local.div_euclid(DAY as i128) as i64;
    let time = local.rem_euclid(DAY as i128) as i64;
    fields_of(fixed, time)
}

/// The fields of a fixed date and a time of day in milliseconds.
pub fn fields_of(fixed: i64, time: i64) -> Fields {
    let (year, month, day) = date(fixed);
    let day_of_year = fixed - year_start(year) + 1;
    let day_of_week = day_of_week(fixed);
    let week_of_year = week_of_year(fixed, year);
    let week_year = week_year(year, month, day_of_year, week_of_year);
    let first_of_month = month_start(year, month);
    let week_of_month = (fixed - week_start(first_of_month)) / 7 + 1;
    Fields {
        era: if year > 0 { 1 } else { 0 },
        year: if year > 0 { year } else { 1 - year },
        proleptic_year: year,
        month: month - 1,
        day_of_month: day,
        day_of_year,
        day_of_week,
        // Days are counted from the first of the month: in October 1582,
        // the 15th is the 5th day.
        day_of_week_in_month: (fixed - first_of_month) / 7 + 1,
        week_of_year,
        week_of_month,
        week_year,
        hour_of_day: time / 3_600_000,
        minute: time / 60_000 % 60,
        second: time / 1_000 % 60,
        millisecond: time % 1_000,
        fixed,
    }
}

/// The week of the year of a fixed date in `year`: week 1 holds
/// 1 January, and the days of December in the week of the next
/// 1 January are in week 1 of the next year.
fn week_of_year(fixed: i64, year: i64) -> i64 {
    let next = week_start(year_start(year + 1));
    if fixed >= next {
        return (fixed - next) / 7 + 1;
    }
    (fixed - week_start(year_start(year))) / 7 + 1
}

/// The year a date's week belongs to, as `GregorianCalendar.getWeekYear`
/// gives it (proleptic). After 1583, December days in week 1 belong to
/// the next year. Up to 1583, Java instead looks at the weekday of
/// 1 January of the year after: for a BC date, it reaches that year by
/// adding one to the year of the era, which goes back in time, and so
/// takes the weekday of 1 January of the year `-year` (1 BC looks at
/// 1 BC, 4 BC at AD 3). Some December days in week 1 of the next year
/// then keep their own year as their week year.
fn week_year(year: i64, month: i64, day_of_year: i64, week_of_year: i64) -> i64 {
    if year > CUTOVER_YEAR + 1 {
        return if month != 1 && week_of_year == 1 {
            year + 1
        } else {
            year
        };
    }
    let length = year_start(year + 1) - year_start(year);
    if day_of_year > 1 && day_of_year < length - 6 {
        return year;
    }
    let first_sunday = 1 + fmod(1 - day_of_week(year_start(year)), 7);
    if day_of_year < first_sunday {
        return year;
    }
    let next = if year <= 0 { -year } else { year + 1 };
    let delta = fmod(1 - day_of_week(year_start(next)), 7);
    let in_next_week = if delta == 0 { 0 } else { 7 - delta };
    if length - day_of_year < in_next_week {
        year + 1
    } else {
        year
    }
}

/// `Calendar.add` of `years`, then `months`, then `days` (as
/// `DAY_OF_YEAR`) to `millis` in a zone `offset` milliseconds east of
/// UTC, as jCore's `DateTime.Add` does. Years and months change the year
/// of the era and the month as Java's `int` fields do, wrapping, then keep
/// the day of the month when the new month has it, else take its last
/// day; days move the instant by whole days. Like Java's `long`, the
/// result wraps.
pub fn add(millis: i64, offset: i64, years: i32, months: i32, days: i32) -> i64 {
    let mut millis = millis;
    if years != 0 {
        millis = add_months(millis, offset, years, 0);
    }
    if months != 0 {
        millis = add_months(millis, offset, 0, months);
    }
    if days != 0 {
        millis = millis.wrapping_add(i64::from(days) * DAY);
    }
    millis
}

/// Adds `years`, or `months`, to the fields of `millis`.
fn add_months(millis: i64, offset: i64, years: i32, months: i32) -> i64 {
    let f = fields(millis, offset);
    let time = f.hour_of_day * 3_600_000 + f.minute * 60_000 + f.second * 1_000 + f.millisecond;
    let mut era = f.era;
    let mut year = f.year as i32;
    let month = (f.month as i32).wrapping_add(months);
    let year_change = if months == 0 {
        years
    } else if month >= 0 {
        month / 12
    } else {
        (month + 1) / 12 - 1
    };
    let month = if month >= 0 {
        month % 12
    } else {
        (month % 12 + 12) % 12
    };
    if year_change != 0 {
        let moved = if era == 1 {
            year.wrapping_add(year_change)
        } else {
            year.wrapping_sub(year_change)
        };
        if moved > 0 {
            year = moved;
        } else {
            year = 1i32.wrapping_sub(moved);
            era = 1 - era;
        }
    }
    let proleptic = if era == 1 {
        i64::from(year)
    } else {
        1 - i64::from(year)
    };
    let month = i64::from(month) + 1;
    // `pinDayOfMonth`: the day is kept within the month's length, but in a
    // year numbered 1582 (AD or BC) Java takes the length from a lenient
    // copy of the calendar, where a day past the month's end has already
    // moved into the next month, whose length it never exceeds: the day
    // then overflows (31 January + 1 month is 3 March), and October 1582's
    // longest day is the 31st, not the 21st.
    let day = if year == CUTOVER_YEAR as i32 {
        f.day_of_month
    } else {
        f.day_of_month.min(month_length(proleptic, month))
    };
    let fixed = fixed(proleptic, month, day);
    (fixed - EPOCH)
        .wrapping_mul(DAY)
        .wrapping_add(time)
        .wrapping_sub(offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_dates() {
        assert_eq!(gregorian_fixed(1970, 1, 1), EPOCH);
        assert_eq!(gregorian_fixed(1582, 10, 15), CUTOVER);
        assert_eq!(julian_fixed(1582, 10, 4), CUTOVER - 1);
        assert_eq!(gregorian_fixed(1, 1, 1), 1);
        for fixed in [-800_000, -1, 0, 1, CUTOVER - 1, CUTOVER, EPOCH, 1_000_000] {
            let (y, m, d) = gregorian_date(fixed);
            assert_eq!(gregorian_fixed(y, m, d), fixed);
            let (y, m, d) = julian_date(fixed);
            assert_eq!(julian_fixed(y, m, d), fixed);
        }
        assert_eq!(date(CUTOVER - 1), (1582, 10, 4));
        assert_eq!(date(CUTOVER), (1582, 10, 15));
        assert_eq!(month_length(1582, 10), 21);
        assert_eq!(day_of_week(EPOCH), 5);
    }
}
