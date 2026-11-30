use egui::{Color32, Painter, Pos2, Stroke, Vec2};

use crate::{
    camera::Camera,
    growth,
    icons::{self, draw_drop},
    season::Lifespan,
    species::Species,
    sprites,
    time::{self, Date},
};

const FALLBACK: Color32 = Color32::from_rgb(90, 150, 80);

use crate::theme::Theme;

/// What the canvas should point out about a plant besides its growth.
#[derive(Clone, Copy, Debug, Default)]
pub struct Marks {
    pub selected: bool,
    pub crowded: bool,
    pub thirsty: bool,
}

#[derive(Debug, Clone)]
#[derive(serde::Deserialize, serde::Serialize)]
pub struct Plant {
    #[serde(default)]
    species: Species,
    /// Position of the Plant in mm
    pos: Pos2,
    /// Radius of the Plant in mm
    size: f32,
    planted: Date,
    watered: Date,
}

impl Plant {
    pub fn new(species: Species, pos: Pos2, size: f32, planted: Date) -> Self {
        Self {
            species,
            pos,
            size,
            planted,
            watered: planted,
        }
    }

    #[must_use]
    pub fn lifespan(&self) -> Lifespan {
        Lifespan::new(self.species, self.planted)
    }

    /// Mature, but the harvest window is over.
    #[must_use]
    pub fn is_overdue(&self, date: Date) -> bool {
        date > self.lifespan().harvest_end
    }

    pub fn planted(&self) -> Date {
        self.planted
    }

    #[must_use]
    pub fn with_planted(&self, planted: Date) -> Self {
        Self {
            planted,
            watered: planted,
            ..self.clone()
        }
    }
    #[must_use]
    pub fn age_days(&self, date: Date) -> i32 {
        time::days_between(self.planted, date)
    }

    pub fn watered(&self) -> Date {
        self.watered
    }

    #[must_use]
    pub fn with_watered(&self, watered: Date) -> Self {
        Self {
            watered,
            ..self.clone()
        }
    }

    #[must_use]
    pub fn needs_water(&self, date: Date) -> bool {
        self.age_days(date) >= 0
            && time::days_between(self.watered, date) >= self.species.water().interval_days()
    }

    #[allow(clippy::cast_precision_loss)]
    #[must_use]
    pub fn progress(&self, date: Date) -> f32 {
        let maturity = f32::from(self.species.info().days_to_maturity.max(1));
        (self.age_days(date) as f32 / maturity).clamp(0.0, 1.0)
    }

    #[must_use]
    pub fn is_mature(&self, date: Date) -> bool {
        self.age_days(date) >= i32::from(self.species.info().days_to_maturity)
    }

    #[allow(clippy::cast_precision_loss)]
    #[must_use]
    pub fn growth(&self, date: Date) -> f32 {
        let age = time::days_between(self.planted, date);
        if age < 0 {
            return 0.0;
        }
        let maturity = f32::from(self.species.info().days_to_maturity.max(1));
        growth::interpolate(
            growth::curve(self.species.category()),
            age as f32 / maturity,
        )
    }

    #[must_use]
    pub fn radius_at(&self, date: Date) -> f32 {
        self.size * self.growth(date)
    }

    #[must_use]
    pub fn height_at(&self, date: Date) -> f32 {
        self.species.info().height_mm * self.growth(date)
    }

    pub fn species(&self) -> Species {
        self.species
    }

    pub fn name(&self) -> &'static str {
        self.species.name()
    }

    pub fn pos(&self) -> Pos2 {
        self.pos
    }

    pub fn size(&self) -> f32 {
        self.size
    }

    #[must_use]
    pub fn with_species(&self, species: Species) -> Self {
        Self {
            species,
            ..self.clone()
        }
    }

    #[must_use]
    pub fn with_size(&self, size: f32) -> Self {
        Self {
            size,
            ..self.clone()
        }
    }

    #[must_use]
    pub fn with_pos(&self, pos: Pos2) -> Self {
        Self {
            pos,
            ..self.clone()
        }
    }

    #[must_use]
    pub fn moved_by(&self, delta: Vec2) -> Self {
        Self {
            pos: self.pos + delta,
            ..self.clone()
        }
    }

    pub fn render(
        &self,
        painter: &egui::Painter,
        camera: &Camera,
        marks: Marks,
        growth: f32,
        theme: &Theme,
    ) {
        let size = self.size * camera.scale;
        let pos = camera.world_to_screen(self.pos);
        if !painter.clip_rect().expand(size).contains(pos) {
            return;
        }

        if marks.crowded {
            painter.circle_filled(pos, size, theme.crowded.gamma_multiply(0.2));
        }
        let color = if marks.selected {
            theme.selected
        } else if marks.crowded {
            theme.crowded
        } else {
            theme.outline
        };
        let width = if marks.crowded { 2.0 } else { 1.0 };

        if growth <= 0.0 {
            // Not planted yet: a faint footprint only.
            stroke_inside(
                painter,
                pos,
                size,
                Stroke::new(width, color.gamma_multiply(0.3)),
            );
            return;
        }
        stroke_inside(painter, pos, size, Stroke::new(width, color)); // footprint
        let grown = (size - width) * growth;
        if grown < 5.0 || !sprites::paint(painter, pos, grown, self.species) {
            painter.circle_filled(pos, grown.max(1.5), FALLBACK);
        }
        if marks.thirsty && size >= 8.0 {
            let height = (size * 0.8).clamp(10.0, 18.0);
            draw_drop(painter, pos + Vec2::new(-size, -size) * 0.7, height);
        }
    }

    pub fn touches(&self, pos: Pos2) -> bool {
        pos.distance(self.pos) <= self.size
    }
}

pub fn paint_icon(painter: &Painter, pos: Pos2, radius: f32, species: Species) {
    if !sprites::paint(painter, pos, radius, species) {
        painter.circle_filled(pos, radius, FALLBACK);
    }
}

pub fn stroke_inside(painter: &egui::Painter, centre: Pos2, radius: f32, stroke: Stroke) {
    painter.circle_stroke(centre, (radius - stroke.width / 2.0).max(0.5), stroke);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plants_get_thirsty() {
        use jiff::civil::date;
        let planted = date(2026, 4, 1);
        let plant = Plant::new(Species::Lettuce, Pos2::ZERO, 100.0, planted); // medium water: 4 days
        assert!(!plant.needs_water(date(2026, 3, 31))); // not planted yet
        assert!(!plant.needs_water(time::add_days(planted, 3)));
        assert!(plant.needs_water(time::add_days(planted, 4)));
        let watered = plant.with_watered(time::add_days(planted, 4));
        assert!(!watered.needs_water(time::add_days(planted, 5)));
    }
}
