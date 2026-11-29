//! The only place that knows which date library is used.
use jiff::{ToSpan, civil};

pub type Date = civil::Date;

#[must_use]
pub fn today() -> Date {
    jiff::Zoned::now().date()
}

/// Whole days from `from` to `to` (negative if `to` is earlier).
#[must_use]
pub fn days_between(from: Date, to: Date) -> i32 {
    (to - from).get_days()
}

#[must_use]
pub fn add_days(date: Date, days: i32) -> Date {
    date.checked_add(days.days()).unwrap_or(date)
}

/// Month of the year, 1 = January.
#[must_use]
pub fn month(date: Date) -> u8 {
    date.month().unsigned_abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_days() {
        let a = civil::date(2026, 2, 27);
        assert_eq!(days_between(a, civil::date(2026, 3, 2)), 3);
        assert_eq!(days_between(civil::date(2026, 3, 2), a), -3);
        assert_eq!(add_days(a, 3), civil::date(2026, 3, 2));
        assert_eq!(month(a), 2);
    }
}
