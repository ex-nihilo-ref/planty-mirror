//! Months of the year, e.g. when something can be sown.
use egui::{Color32, RichText, Ui};

use crate::{
    species::Species,
    time::{Date, add_days},
};

const LETTERS: [&str; 12] = ["J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D"];
pub const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Months(u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lifespan {
    pub name: &'static str,
    pub planted: Date,
    /// First day the plant can be harvested
    pub ready: Date,
    /// Last day of the harvest window
    pub harvest_end: Date,
}

impl Lifespan {
    #[must_use]
    pub fn new(species: Species, planted: Date) -> Self {
        let info = species.info();
        let ready = add_days(planted, i32::from(info.days_to_maturity));
        Self {
            name: info.name,
            planted,
            ready,
            harvest_end: add_days(ready, i32::from(info.harvest_days)),
        }
    }
}

impl Months {
    /// `from` to `to` inclusive, 1 = January. Wraps around the new year: `range(11, 2)` = Nov to Feb.
    #[must_use]
    pub const fn range(from: u8, to: u8) -> Self {
        let mut mask = 0u16;
        let mut month = from;
        loop {
            mask |= 1 << (month - 1);
            if month == to {
                break;
            }
            month = if month == 12 { 1 } else { month + 1 };
        }
        Self(mask)
    }

    #[must_use]
    pub const fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[must_use]
    pub fn contains(self, month: u8) -> bool {
        (1..=12).contains(&month) && self.0 & (1 << (month - 1)) != 0
    }

    /// One letter per month: green if included, the current month underlined.
    pub fn show(self, ui: &mut Ui, current: u8) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            for month in 1..=12u8 {
                let mut text = RichText::new(LETTERS[usize::from(month - 1)]).monospace();
                text = if self.contains(month) {
                    text.color(Color32::from_rgb(60, 160, 70)).strong()
                } else {
                    text.weak()
                };
                if month == current {
                    text = text.underline();
                }
                ui.label(text);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_wrap_and_combine() {
        let spring = Months::range(3, 5);
        assert!(spring.contains(3) && spring.contains(5));
        assert!(!spring.contains(2) && !spring.contains(6) && !spring.contains(0));
        let winter = Months::range(11, 2);
        assert!(winter.contains(12) && winter.contains(1) && !winter.contains(6));
        assert!(spring.or(winter).contains(1) && spring.or(winter).contains(4));
    }

    #[test]
    fn lifespan_adds_up() {
        let planted = jiff::civil::date(2026, 4, 1);
        let span = Lifespan::new(Species::Radish, planted); // 28 days to maturity, 10 to harvest
        assert_eq!(span.ready, jiff::civil::date(2026, 4, 29));
        assert_eq!(span.harvest_end, jiff::civil::date(2026, 5, 9));
    }
}
