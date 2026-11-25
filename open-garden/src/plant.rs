use egui::{Color32, Painter, Pos2, Shape, Stroke, epaint::CircleShape, vec2};

use crate::camera::Camera;

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct Plant {
    /// Position of the Plant in mm
    pos: Pos2,
    /// Radius of the Plant in mm
    size: f32,

    #[serde(skip)]
    selected: bool,
}

impl Plant {
    pub fn new(pos: Pos2, size: f32) -> Self {
        Self {
            pos,
            size,
            selected: false,
        }
    }

    pub fn get_pos(&self) -> Pos2 {
        self.pos
    }

    pub fn render(&self, painter: &egui::Painter, camera: &Camera) {
        painter.add(CircleShape {
            center: camera.world_to_screen(self.pos),
            radius: self.size * camera.scale,
            fill: Color32::TRANSPARENT,
            stroke: Stroke::new(
                1f32,
                if self.selected {
                    Color32::BLUE
                } else {
                    Color32::BLACK
                },
            ),
        });
        draw_plant(
            painter,
            camera.world_to_screen(self.pos),
            self.size * camera.scale,
        );
    }

    pub fn tree_ui(&self, ui: &mut egui::Ui) -> bool {
        let color = if self.selected {
            Color32::BLUE
        } else {
            Color32::WHITE
        };
        ui.colored_label(color, format!("pos: {},{}", self.pos.x, self.pos.y));
        ui.button("Delete!").clicked()
    }

    pub fn select(&mut self, select: bool) {
        self.selected = select;
    }

    pub fn selected(&self) -> bool {
        self.selected
    }

    pub fn touches(&mut self, pos: Pos2) -> bool {
        pos.distance(self.pos) <= self.size
    }
}

/// Draws a small plant
#[allow(clippy::cast_precision_loss)]
fn draw_plant(painter: &Painter, pos: Pos2, radius: f32) {
    let outer_col = Color32::from_rgb(52, 125, 62);
    let inner_col = Color32::from_rgb(120, 190, 90);

    // Soft ground shadow
    painter.circle_filled(pos, radius, Color32::from_black_alpha(35));

    // (leaf count, leaf length, leaf width, angle offset, color mix 0..1)
    let layers = [
        (7, 1.00, 0.46, 0.0, 0.0),
        (6, 0.72, 0.40, std::f32::consts::PI / 6.0, 0.45),
        (5, 0.45, 0.32, std::f32::consts::PI / 9.0, 0.8),
    ];

    for (layer_idx, &(count, length, width, offset, mix)) in layers.iter().enumerate() {
        let color = outer_col.lerp_to_gamma(inner_col, mix);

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

    // Center bud
    painter.circle_filled(pos, 0.09 * radius, Color32::from_rgb(190, 225, 120));
    painter.circle_stroke(
        pos,
        0.09 * radius,
        Stroke::new(0.015 * radius, Color32::from_rgb(90, 150, 70)),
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
