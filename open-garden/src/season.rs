//! Months of the year, e.g. when something can be sown.
use egui::{Color32, RichText, Ui};

const LETTERS: [&str; 12] = ["J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Months(u16);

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
}
