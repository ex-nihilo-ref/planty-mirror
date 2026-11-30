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

#[must_use]
pub fn day_of_year(date: Date) -> i32 {
    i32::from(date.day_of_year())
}

#[must_use]
pub fn days_in_year(date: Date) -> i32 {
    i32::from(date.days_in_year())
}

#[must_use]
pub fn start_of_year(date: Date) -> Date {
    civil::date(date.year(), 1, 1)
}

/// First day of `month` (1 = January) in the year of `date`.
#[must_use]
pub fn start_of_month(date: Date, month: u8) -> Date {
    civil::date(date.year(), i8::try_from(month).unwrap_or(1), 1)
}

#[must_use]
pub fn add_years(date: Date, years: i32) -> Date {
    date.checked_add(years.years()).unwrap_or(date)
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

    #[test]
    fn year_helpers() {
        let a = civil::date(2026, 5, 17);
        assert_eq!(day_of_year(civil::date(2026, 3, 1)), 60);
        assert_eq!(days_in_year(civil::date(2028, 6, 1)), 366);
        assert_eq!(start_of_year(a), civil::date(2026, 1, 1));
        assert_eq!(start_of_month(a, 3), civil::date(2026, 3, 1));
        assert_eq!(
            add_years(civil::date(2028, 2, 29), 1),
            civil::date(2029, 2, 28)
        );
    }
}
