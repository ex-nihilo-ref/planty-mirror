use egui::{Color32, Painter, Pos2, Stroke, Vec2};

use crate::{camera::Camera, species::Species, sprites};

const FALLBACK: Color32 = Color32::from_rgb(90, 150, 80);

#[derive(Debug, Clone)]
#[derive(serde::Deserialize, serde::Serialize)]
pub struct Plant {
    #[serde(default)]
    species: Species,
    /// Position of the Plant in mm
    pos: Pos2,
    /// Radius of the Plant in mm
    size: f32,
}

impl Plant {
    pub fn new(species: Species, pos: Pos2, size: f32) -> Self {
        Self { species, pos, size }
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

    pub fn render(&self, painter: &egui::Painter, camera: &Camera, selected: bool) {
        let color = if selected {
            Color32::BLUE
        } else {
            Color32::BLACK
        };
        let size = self.size * camera.scale;
        let pos = camera.world_to_screen(self.pos);

        if !painter.clip_rect().expand(size).contains(pos) {
            return;
        }

        painter.circle_stroke(pos, size, Stroke::new(1f32, color));
        if size < 5f32 || !sprites::paint(painter, pos, size, self.species) {
            painter.circle_filled(pos, size.max(1.5), FALLBACK);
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
