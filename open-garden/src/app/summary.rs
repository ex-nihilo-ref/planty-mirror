//! Numbers about the whole garden on the viewed date.
use std::f32::consts::PI;

use egui::{Grid, Pos2, Ui};

use crate::{
    beet::Beet,
    overlap::overlapping,
    species::Species,
    time::{self, Date},
};

#[derive(Default)]
pub(crate) struct Summary {
    total: usize,
    planned: usize,
    growing: usize,
    ready: usize,
    crowded: usize,
    overdue: usize,

    /// Sum of the mature footprints in mm²
    area: f32,
    bed_area: f32,
    /// First plant to reach maturity
    next_ready: Option<(Date, Species)>,
}

impl Summary {
    pub(crate) fn new(beet: &Beet, date: Date) -> Self {
        let bed = beet.bounds();
        let circles: Vec<(Pos2, f32)> = beet
            .plants()
            .values()
            .map(|p| (p.pos(), p.size()))
            .collect();
        let mut summary = Self {
            crowded: overlapping(&circles).len(),
            bed_area: bed.width() * bed.height(),
            ..Self::default()
        };

        for plant in beet.plants().values() {
            summary.total += 1;
            summary.area += PI * plant.size() * plant.size();
            if plant.is_overdue(date) {
                summary.overdue += 1;
                continue;
            }
            if plant.is_mature(date) {
                summary.ready += 1;
                continue;
            }
            if plant.age_days(date) < 0 {
                summary.planned += 1;
            } else {
                summary.growing += 1;
            }
            let days = i32::from(plant.species().info().days_to_maturity);
            let ready_on = time::add_days(plant.planted(), days);
            if summary
                .next_ready
                .is_none_or(|(soonest, _)| ready_on < soonest)
            {
                summary.next_ready = Some((ready_on, plant.species()));
            }
        }
        summary
    }

    pub(crate) fn ui(&self, ui: &mut Ui, date: Date) {
        if self.total == 0 {
            ui.weak("The bed is empty.");
            return;
        }
        let row = |ui: &mut Ui, label: &str, value: String| {
            ui.label(label);
            ui.label(value);
            ui.end_row();
        };
        Grid::new("garden_summary")
            .num_columns(2)
            .spacing([12.0, 2.0])
            .show(ui, |ui| {
                row(ui, "Plants", self.total.to_string());
                row(ui, "Growing", self.growing.to_string());
                row(ui, "Ready to harvest", self.ready.to_string());
                if self.overdue > 0 {
                    row(ui, "Past harvest", self.overdue.to_string());
                }
                if self.planned > 0 {
                    row(ui, "Not planted yet", self.planned.to_string());
                }

                ui.label("Overlapping");
                let overlaps = self.crowded.to_string();
                let error = ui.visuals().error_fg_color;
                if self.crowded > 0 {
                    ui.colored_label(error, overlaps);
                } else {
                    ui.label(overlaps);
                }
                ui.end_row();

                ui.label("Bed used");
                ui.label(format!(
                    "{:.0} %",
                    100.0 * self.area / self.bed_area.max(1.0)
                ))
                .on_hover_text("Sum of the mature footprints. Overlaps count twice.");
                ui.end_row();

                row(ui, "Next ready", self.next_ready_text(date));
            });
    }

    fn next_ready_text(&self, date: Date) -> String {
        let Some((ready_on, species)) = self.next_ready else {
            return "–".to_owned();
        };
        let days = time::days_between(date, ready_on);
        let when = if days == 1 {
            "tomorrow".to_owned()
        } else {
            format!("in {days} days")
        };
        format!("{} · {ready_on} · {when}", species.name())
    }
}

#[cfg(test)]
mod tests {
    use egui::vec2;
    use jiff::civil::date;

    use super::*;

    #[test]
    fn counts_follow_the_date() {
        let today = date(2026, 6, 1);
        let mut beet = Beet::new(Pos2::ZERO, vec2(1200.0, 3000.0));
        beet.generate_demo_plants(today);

        let now = Summary::new(&beet, today);
        assert_eq!(now.total, beet.plants().len());
        assert_eq!(now.ready, 0);
        assert!(now.next_ready.is_some());

        let later = Summary::new(&beet, time::add_days(today, 400));
        assert_eq!(later.ready, 0);
        assert_eq!(later.overdue, later.total);
        assert!(later.next_ready.is_none());
    }
}
