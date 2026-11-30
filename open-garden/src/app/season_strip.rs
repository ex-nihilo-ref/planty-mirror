#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
//! The season strip under the canvas: sowing windows, harvest forecast and the viewed date.
use egui::{Align2, Color32, FontId, Painter, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::{
    activity::n_plants,
    app::OpenGarden,
    beet::Beet,
    season::{Lifespan, MONTH_NAMES},
    species::Species,
    time::{self, Date},
    tool::Tool,
};

const BAR_HEIGHT: f32 = 58.0;
const LABEL_ROW: f32 = 13.0;
const SOW_ROW: f32 = 12.0;
const SOW: Color32 = Color32::from_rgb(60, 160, 70);
const HARVEST: Color32 = Color32::from_rgb(230, 170, 30);

/// Maps days of the year to x positions.
struct Year {
    rect: Rect,
    start: Date,
    days: f32,
}

impl Year {
    fn new(rect: Rect, date: Date) -> Self {
        Self {
            rect,
            start: time::start_of_year(date),
            days: time::days_in_year(date) as f32,
        }
    }

    fn x_edge(&self, date: Date) -> f32 {
        self.x((time::days_between(self.start, date) as f32).clamp(0.0, self.days))
    }

    /// x position of the start of day `index` (0 = January 1st).
    fn x(&self, index: f32) -> f32 {
        self.rect.left() + self.rect.width() * index / self.days
    }

    /// x position of the middle of `date`.
    fn x_of(&self, date: Date) -> f32 {
        self.x((time::day_of_year(date) - 1) as f32 + 0.5)
    }

    /// x position where `month` starts. `13` is the end of the year.
    fn month_x(&self, month: u8) -> f32 {
        if month > 12 {
            return self.x(self.days);
        }
        let first = time::start_of_month(self.start, month);
        self.x((time::day_of_year(first) - 1) as f32)
    }

    fn date_at(&self, x: f32) -> Date {
        let fraction = ((x - self.rect.left()) / self.rect.width()).clamp(0.0, 1.0);
        let last = self.days as i32 - 1;
        let index = ((fraction * self.days).floor() as i32).min(last);
        time::add_days(self.start, index)
    }
}

fn draw_lifespan(painter: &Painter, year: &Year, span: &Lifespan) {
    let band = |from: Date, to: Date, colour: Color32| {
        let rect = Rect::from_x_y_ranges(year.x_edge(from)..=year.x_edge(to), year.rect.y_range());
        painter.rect_filled(rect, 0.0, colour);
    };
    band(span.planted, span.ready, SOW.gamma_multiply(0.25));
    band(span.ready, span.harvest_end, HARVEST.gamma_multiply(0.35));
    for (date, colour) in [
        (span.planted, SOW),
        (span.ready, HARVEST),
        (span.harvest_end, HARVEST),
    ] {
        painter.vline(
            year.x_edge(date),
            year.rect.y_range(),
            Stroke::new(1.5, colour),
        );
    }
}

/// Number of plants that become ready in each week of the year of `date`.
fn harvest_weeks(beet: &Beet, date: Date) -> [u32; 53] {
    let mut weeks = [0; 53];
    for plant in beet.plants().values() {
        let days = i32::from(plant.species().info().days_to_maturity);
        let ready_on = time::add_days(plant.planted(), days);
        if ready_on.year() == date.year() {
            let week = ((time::day_of_year(ready_on) - 1) / 7) as usize;
            weeks[week.min(52)] += 1;
        }
    }
    weeks
}

fn draw_months(painter: &Painter, year: &Year, ui: &Ui) {
    let weak = ui.visuals().weak_text_color();
    for (i, name) in MONTH_NAMES.iter().enumerate() {
        let x = year.month_x(i as u8 + 1);
        painter.vline(
            x,
            year.rect.y_range(),
            Stroke::new(0.5, weak.gamma_multiply(0.5)),
        );
        painter.text(
            pos2(x + 3.0, year.rect.top()),
            Align2::LEFT_TOP,
            name,
            FontId::proportional(10.0),
            weak,
        );
    }
}

/// The window of the armed species, or how many species fit each month.
fn draw_sowing(painter: &Painter, year: &Year, brush: Option<Species>) {
    let top = year.rect.top() + LABEL_ROW;
    let total = Species::ALL.len() as f32;
    for month in 1..=12u8 {
        let weight = match brush {
            Some(species) => f32::from(species.info().sow.contains(month)),
            None => {
                let fitting = Species::ALL.iter().filter(|s| s.info().sow.contains(month));
                fitting.count() as f32 / total
            }
        };
        let band = Rect::from_x_y_ranges(
            year.month_x(month)..=year.month_x(month + 1),
            top..=top + SOW_ROW,
        );
        painter.rect_filled(band, 0.0, SOW.gamma_multiply(0.12 + 0.88 * weight));
    }
}

fn draw_harvest(painter: &Painter, year: &Year, weeks: &[u32; 53], date: Date) {
    let top = year.rect.top() + LABEL_ROW + SOW_ROW + 2.0;
    let height = year.rect.bottom() - top;
    let most = weeks.iter().copied().max().unwrap_or(0).max(1) as f32;
    let viewed = time::day_of_year(date);
    for (week, &count) in weeks.iter().enumerate() {
        if count == 0 {
            continue;
        }
        let first = week as f32 * 7.0;
        let x1 = year.x(first + 7.0).min(year.rect.right());
        let bar_top = year.rect.bottom() - height * count as f32 / most;
        let over = (week as i32 + 1) * 7 <= viewed;
        let colour = if over {
            HARVEST.gamma_multiply(0.45)
        } else {
            HARVEST
        };
        let bar =
            Rect::from_x_y_ranges(year.x(first) + 0.5..=x1 - 0.5, bar_top..=year.rect.bottom());
        painter.rect_filled(bar, 1.0, colour);
    }
}

fn draw_playhead(painter: &Painter, year: &Year, date: Date, today: Date, colour: Color32) {
    painter.vline(
        year.x_of(date),
        year.rect.y_range(),
        Stroke::new(1.5, colour),
    );
    if today.year() == date.year() {
        let marker = pos2(year.x_of(today), year.rect.bottom() - 3.0);
        painter.circle_filled(marker, 2.5, colour.gamma_multiply(0.6));
    }
}

impl OpenGarden {
    pub(crate) fn season_strip(&mut self, ui: &mut Ui) {
        let brush = matches!(self.tool, Tool::Plant | Tool::Grid).then_some(self.brush.species);
        let hover = self.hover_span.take();
        ui.horizontal(|ui| {
            if ui
                .small_button("‹")
                .on_hover_text("Previous year")
                .clicked()
            {
                self.set_date(time::add_years(self.date, -1));
            }
            ui.label(self.date.year().to_string());
            if ui.small_button("›").on_hover_text("Next year").clicked() {
                self.set_date(time::add_years(self.date, 1));
            }
            match (hover, brush) {
                (Some(span), _) => ui.weak(format!(
                    "{}: planted {} · ready {} · harvest until {}",
                    span.name, span.planted, span.ready, span.harvest_end
                )),
                (None, Some(species)) => ui.weak(format!(
                    "Sowing window of {} · Plants becoming ready",
                    species.name()
                )),
                (None, None) => ui.weak("Species that can be sown · Plants becoming ready"),
            };
        });

        let (response, painter) = ui.allocate_painter(
            vec2(ui.available_width(), BAR_HEIGHT),
            Sense::click_and_drag(),
        );
        let year = Year::new(response.rect, self.date);
        let weeks = harvest_weeks(&self.beet, self.date);

        painter.rect_filled(response.rect, 2.0, ui.visuals().extreme_bg_color);
        draw_sowing(&painter, &year, brush);
        draw_harvest(&painter, &year, &weeks, self.date);
        if let Some(span) = &hover {
            draw_lifespan(&painter, &year, span);
            ui.ctx().request_repaint();
        }
        draw_months(&painter, &year, ui);
        draw_playhead(
            &painter,
            &year,
            self.date,
            time::today(),
            ui.visuals().text_color(),
        );

        if (response.clicked() || response.dragged())
            && let Some(pointer) = response.interact_pointer_pos()
        {
            self.set_date(year.date_at(pointer.x));
        }
        if let Some(pointer) = response.hover_pos() {
            let date = year.date_at(pointer.x);
            let week = ((time::day_of_year(date) - 1) / 7) as usize;
            let text = format!(
                "{date} · {} ready this week",
                n_plants(weeks[week.min(52)] as usize)
            );
            response.on_hover_text_at_pointer(text);
        }
    }
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, vec2};
    use jiff::civil::date;

    use super::*;

    #[test]
    fn positions_round_trip() {
        let day = date(2026, 3, 15);
        // 730 px for 365 days: two pixels per day.
        let rect = Rect::from_min_size(pos2(10.0, 0.0), vec2(730.0, 50.0));
        let year = Year::new(rect, day);
        assert_eq!(year.date_at(year.x_of(day)), day);
        assert_eq!(year.date_at(0.0), date(2026, 1, 1));
        assert_eq!(year.date_at(10_000.0), date(2026, 12, 31));
        assert!((year.month_x(1) - 10.0).abs() < 1e-3);
        assert!((year.month_x(13) - 740.0).abs() < 1e-3);
    }

    #[test]
    fn harvest_forecast_counts_plants_of_the_year() {
        let today = date(2026, 6, 1);
        let mut beet = Beet::new(Pos2::ZERO, vec2(1200.0, 3000.0));
        beet.generate_demo_plants(today);
        // The demo plants are three quarters grown, so all of them are ready this year.
        let weeks = harvest_weeks(&beet, today);
        assert_eq!(weeks.iter().sum::<u32>() as usize, beet.plants().len());
    }
}
