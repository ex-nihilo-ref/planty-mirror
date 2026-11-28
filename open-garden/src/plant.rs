use egui::{Color32, Painter, Pos2, Shape, Stroke, Vec2, vec2};

use crate::{
    camera::Camera,
    species::{Look, Species},
    sprites,
};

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

        let look = self.species.look();
        painter.circle_stroke(pos, size, Stroke::new(1f32, color));
        if size < 5f32 {
            painter.circle_filled(pos, size.max(1.5), look.outer);
        } else if !sprites::paint(painter, pos, size, self.species) {
            draw_plant(painter, pos, size, &look);
        }
    }

    pub fn touches(&self, pos: Pos2) -> bool {
        pos.distance(self.pos) <= self.size
    }
}

pub fn paint_icon(painter: &Painter, pos: Pos2, radius: f32, species: Species) {
    if !sprites::paint(painter, pos, radius, species) {
        draw_plant(painter, pos, radius, &species.look());
    }
}

/// Draws a small plant
#[allow(clippy::cast_precision_loss)]
fn draw_plant(painter: &Painter, pos: Pos2, radius: f32, look: &Look) {
    painter.circle_filled(pos, radius, Color32::from_black_alpha(35));

    for (layer_idx, &(count, length, width, offset, mix)) in look.layers.iter().enumerate() {
        let color = look.outer.lerp_to_gamma(look.inner, mix);

        for i in 0..count {
            // Deterministic slight variation so it doesn't look mechanical
            let jitter = ((i * 7 + layer_idx * 13) as f32).sin();
            let angle = offset + std::f32::consts::TAU * i as f32 / count as f32 + 0.12 * jitter;
            let len = length * (1.0 + 0.08 * jitter) * radius;
            let dir = vec2(angle.cos(), angle.sin());

            let base = pos + dir * (0.04 * radius);
            let tip = pos + dir * len;
            draw_leaf(painter, base, tip, width * radius, color);
        }
    }

    if let Some(fruit) = look.fruit {
        for i in 0..5 {
            let angle = std::f32::consts::TAU * i as f32 / 5.0 + 0.4;
            let p = pos + vec2(angle.cos(), angle.sin()) * (0.5 * radius);
            painter.circle_filled(p, 0.08 * radius, fruit);
            painter.circle_stroke(
                p,
                0.08 * radius,
                Stroke::new(0.01 * radius, Color32::from_black_alpha(60)),
            );
        }
    }

    // Center bud
    painter.circle_filled(pos, 0.09 * radius, look.bud);
    painter.circle_stroke(
        pos,
        0.09 * radius,
        Stroke::new(0.015 * radius, Color32::from_black_alpha(70)),
    );
}

#[allow(clippy::cast_precision_loss)]
fn draw_leaf(painter: &Painter, base: Pos2, tip: Pos2, width: f32, color: Color32) {
    let axis = tip - base;
    let normal = vec2(-axis.y, axis.x).normalized() * (width * 0.5);
    let n = 12;

    let mut pts = Vec::with_capacity(2 * n);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        pts.push(base + axis * t + normal * (std::f32::consts::PI * t).sin());
    }
    for i in (1..n).rev() {
        let t = i as f32 / n as f32;
        pts.push(base + axis * t - normal * (std::f32::consts::PI * t).sin());
    }

    painter.add(Shape::convex_polygon(
        pts,
        color,
        Stroke::new(0.02 * width, Color32::from_black_alpha(50)),
    ));

    painter.line_segment(
        [base, base + axis * 0.92],
        Stroke::new((0.03 * width).max(1.0), Color32::from_white_alpha(60)),
    );
}
