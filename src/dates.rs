//! Calendar dates without a time or a time zone.
//!
//! The library never reads the clock (it has to run on Cloudflare Workers and
//! other WebAssembly hosts), so "today" is always something you pass in.

use std::fmt;

/// A day in the Gregorian calendar.
///
/// ```
/// use logosid_ui::Date;
///
/// let d = Date::new(2026, 12, 8).unwrap();
/// assert_eq!(d.to_string(), "2026-12-08");
/// assert_eq!(d.add_days(30).to_string(), "2027-01-07");
/// assert_eq!(Date::parse_iso("2026-02-30"), None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

/// A span of days. Either end can be open while a person is still choosing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateRange {
    /// First day of the range.
    pub from: Option<Date>,
    /// Last day of the range.
    pub to: Option<Date>,
}

impl DateRange {
    /// A complete range.
    pub fn new(from: Date, to: Date) -> Self {
        DateRange { from: Some(from), to: Some(to) }
    }
}

const fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

const fn month_len(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
    }
}

impl Date {
    /// A date, or `None` when the day does not exist (30 February, month 13). Years 1 to 9999.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Date> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) || day < 1 || day > month_len(year, month) {
            return None;
        }
        Some(Date { year, month: month as u8, day: day as u8 })
    }

    /// Reads `YYYY-MM-DD`, the format of `<input type="date">` and of form posts.
    pub fn parse_iso(text: &str) -> Option<Date> {
        let b = text.trim().as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return None;
        }
        let n = |s: &[u8]| -> Option<u32> { s.iter().try_fold(0u32, |acc, c| c.is_ascii_digit().then(|| acc * 10 + u32::from(c - b'0'))) };
        Date::new(n(&b[0..4])? as i32, n(&b[5..7])?, n(&b[8..10])?)
    }

    /// The year.
    pub fn year(self) -> i32 {
        self.year
    }
    /// The month, 1 to 12.
    pub fn month(self) -> u32 {
        u32::from(self.month)
    }
    /// The day of the month, 1 to 31.
    pub fn day(self) -> u32 {
        u32::from(self.day)
    }

    /// Days since 1970-01-01.
    pub fn to_days(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The date a number of days after 1970-01-01, kept within years 1 to 9999.
    pub fn from_days(days: i64) -> Date {
        let days = days.clamp(-719_162, 2_932_896);
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = yoe + era * 400 + i64::from(m <= 2);
        Date { year: y as i32, month: m as u8, day: d as u8 }
    }

    /// Day of the week: 0 is Sunday, 6 is Saturday.
    pub fn weekday(self) -> u32 {
        (self.to_days() + 4).rem_euclid(7) as u32
    }

    /// The date `n` days later (earlier when negative).
    pub fn add_days(self, n: i64) -> Date {
        Date::from_days(self.to_days() + n)
    }

    /// The same day `n` months later, or the last day of that month when it is shorter.
    pub fn add_months(self, n: i32) -> Date {
        let total = (self.year * 12 + i32::from(self.month) - 1 + n).clamp(12, 9999 * 12 + 11);
        let (y, m) = (total.div_euclid(12), (total.rem_euclid(12) + 1) as u32);
        Date { year: y, month: m as u8, day: u32::from(self.day).min(month_len(y, m)) as u8 }
    }

    /// The first day of this date's month.
    pub fn start_of_month(self) -> Date {
        Date { day: 1, ..self }
    }

    /// How many days this date's month has.
    pub fn days_in_month(self) -> u32 {
        month_len(self.year, u32::from(self.month))
    }

    /// True when both dates fall in the same month of the same year.
    pub fn is_same_month(self, other: Date) -> bool {
        self.year == other.year && self.month == other.month
    }

    /// True when the date lies between the two ends, ends included.
    pub fn is_between(self, from: Date, to: Date) -> bool {
        self >= from && self <= to
    }

    /// The date, moved inside the given limits.
    pub fn clamp_to(self, min: Option<Date>, max: Option<Date>) -> Date {
        match (min, max) {
            (Some(min), _) if self < min => min,
            (_, Some(max)) if self > max => max,
            _ => self,
        }
    }

    /// The weeks shown for this date's month: full rows of seven days, starting on `week_start` (0 is Sunday).
    pub fn month_grid(self, week_start: u32) -> Vec<[Date; 7]> {
        let first = self.start_of_month();
        let lead = (first.weekday() + 7 - week_start % 7) % 7;
        let rows = (lead + self.days_in_month()).div_ceil(7);
        let start = first.add_days(-i64::from(lead));
        (0..rows).map(|r| std::array::from_fn(|c| start.add_days(i64::from(r) * 7 + c as i64))).collect()
    }
}

impl fmt::Display for Date {
    /// Writes `YYYY-MM-DD`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl crate::html::AttrValue for Date {
    fn attr_value(&self) -> crate::html::AttrOut<'_> {
        crate::html::AttrOut::Value(std::borrow::Cow::Owned(self.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> Date {
        Date::new(y, m, day).unwrap()
    }

    #[test]
    fn validity() {
        assert!(Date::new(2024, 2, 29).is_some());
        assert!(Date::new(2026, 2, 29).is_none());
        assert!(Date::new(2026, 13, 1).is_none());
        assert!(Date::new(0, 1, 1).is_none());
        assert_eq!(Date::parse_iso("2026-12-08"), Some(d(2026, 12, 8)));
        assert_eq!(Date::parse_iso("2026-1-08"), None);
        assert_eq!(Date::parse_iso("abcd-12-08"), None);
    }

    #[test]
    fn arithmetic() {
        assert_eq!(d(1970, 1, 1).to_days(), 0);
        assert_eq!(Date::from_days(0), d(1970, 1, 1));
        for days in [-719_162i64, -1, 0, 59, 60, 11_016, 20_000, 2_932_896] {
            assert_eq!(Date::from_days(days).to_days(), days);
        }
        assert_eq!(d(2026, 12, 8).weekday(), 2);
        assert_eq!(d(2026, 1, 4).weekday(), 0);
        assert_eq!(d(2026, 12, 31).add_days(1), d(2027, 1, 1));
        assert_eq!(d(2026, 1, 31).add_months(1), d(2026, 2, 28));
        assert_eq!(d(2026, 1, 15).add_months(-2), d(2025, 11, 15));
        assert_eq!(d(2026, 11, 30).add_months(14), d(2028, 1, 30));
    }

    #[test]
    fn grid() {
        let g = d(2026, 12, 8).month_grid(1);
        assert_eq!(g.len(), 5);
        assert_eq!(g[0][0], d(2026, 11, 30));
        assert_eq!(g[4][6], d(2027, 1, 3));
        let g = d(2026, 8, 1).month_grid(0);
        assert_eq!(g.len(), 6);
        assert_eq!(g[0][0], d(2026, 7, 26));
        // February 2026 starts on a Sunday and fits four rows exactly.
        assert_eq!(d(2026, 2, 1).month_grid(0).len(), 4);
    }
}
