use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, pos2, vec2};
use planty_protocol::Command;

use crate::beet::Beet;
use crate::route::{HOME_Z, Timeline, tallest_along};

const SAMPLES: usize = 240;
const HEIGHT: f32 = 90.0;

/// The job seen from the side: head height and the plants below the head over time.
#[derive(Clone, Debug, Default)]
pub struct Profile {
    total: f32,
    /// Head height and tallest plant below the head in mm, evenly spaced over `total`
    samples: Vec<(f32, f32)>,
    /// Start and end in seconds of every watering
    watering: Vec<(f32, f32)>,
}

impl Profile {
    #[allow(clippy::cast_precision_loss)]
    #[must_use]
    pub fn build(timeline: &Timeline, job: &[Command], beet: &Beet) -> Self {
        let total = timeline.total();
        if total <= 0.0 {
            return Self::default();
        }
        let plants: Vec<(Pos2, f32, f32)> = beet
            .plants()
            .values()
            .map(|p| (p.pos(), p.size(), p.species().info().height_mm))
            .collect();
        let samples = (0..=SAMPLES)
            .filter_map(|i| {
                let t = (total * i as f32 / SAMPLES as f32)
                    .min(total - 1e-3)
                    .max(0.0);
                let (_, pose) = timeline.at(t)?;
                let here = beet.origin() + pose.pos.to_vec2();
                Some((
                    pose.z,
                    tallest_along(plants.iter().copied(), here, here, 0.0),
                ))
            })
            .collect();
        let watering = job
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c, Command::Water(_)))
            .filter_map(|(i, _)| timeline.span(i))
            .collect();
        Self {
            total,
            samples,
            watering,
        }
    }

    /// Smallest distance in mm between the head and the plant below it. Negative = collision.
    /// Sampled, so a very short dip between two samples can be missed.
    #[must_use]
    pub fn min_clearance(&self) -> Option<f32> {
        self.samples
            .iter()
            .map(|&(z, below)| z - below)
            .reduce(f32::min)
    }

    /// Draws the profile. Returns the time the user clicked or dragged to, if any.
    #[allow(clippy::cast_precision_loss)]
    pub fn show(&self, ui: &mut egui::Ui, now: f32) -> Option<f32> {
        if self.samples.len() < 2 {
            return None;
        }
        let (response, painter) =
            ui.allocate_painter(vec2(ui.available_width(), HEIGHT), Sense::click_and_drag());
        let rect = response.rect;
        painter.rect_filled(rect, 2.0, ui.visuals().extreme_bg_color);

        let n = (self.samples.len() - 1) as f32;
        let point = |i: f32, z: f32| {
            pos2(
                rect.left() + rect.width() * i / n,
                rect.bottom() - rect.height() * (z / HOME_Z).clamp(0.0, 1.0),
            )
        };
        let x_at = |t: f32| rect.left() + rect.width() * (t / self.total).clamp(0.0, 1.0);

        // Plants below the head, red where the head is lower than the plant.
        for (i, &(z, below)) in self.samples.iter().enumerate().take(self.samples.len() - 1) {
            let colour = if z + 0.5 < below {
                Color32::from_rgb(220, 50, 50)
            } else {
                Color32::from_gray(110)
            };
            let i = i as f32;
            let bar = Rect::from_min_max(point(i, below), point(i + 1.0, 0.0));
            painter.rect_filled(bar, 0.0, colour);
        }

        // Head height.
        let head: Vec<Pos2> = self
            .samples
            .iter()
            .enumerate()
            .map(|(i, &(z, _))| point(i as f32, z))
            .collect();
        painter.add(Shape::line(
            head,
            Stroke::new(2.0, Color32::from_rgb(240, 120, 0)),
        ));

        // Pump running.
        for &(a, b) in &self.watering {
            let (xa, xb) = (x_at(a), x_at(b).max(x_at(a) + 2.0));
            let bar = Rect::from_x_y_ranges(xa..=xb, rect.top()..=rect.top() + 6.0);
            painter.rect_filled(bar, 0.0, Color32::from_rgb(40, 120, 220));
        }

        painter.vline(
            x_at(now),
            rect.y_range(),
            Stroke::new(1.5, ui.visuals().text_color()),
        );
        painter.text(
            rect.left_top() + vec2(4.0, 8.0),
            Align2::LEFT_TOP,
            format!("{HOME_Z:.0} mm"),
            FontId::proportional(10.0),
            ui.visuals().weak_text_color(),
        );

        if (response.clicked() || response.dragged())
            && let Some(p) = response.interact_pointer_pos()
        {
            return Some(((p.x - rect.left()) / rect.width()).clamp(0.0, 1.0) * self.total);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_clearance_is_negative_below_a_plant() {
        let p = Profile {
            total: 1.0,
            samples: vec![(500.0, 300.0), (100.0, 300.0)],
            watering: vec![],
        };
        assert!((p.min_clearance().unwrap() + 200.0).abs() < 1e-3);
        assert!(Profile::default().min_clearance().is_none());
    }
}
