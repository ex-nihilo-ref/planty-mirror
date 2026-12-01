use egui::{Pos2, Rect, Vec2};

const MIN_SCALE: f32 = 0.2;
const MAX_SCALE: f32 = 4.0;

const ZOOM_SPEED: f32 = 0.004;
const PAN_SPEED: f32 = 500.0;

#[derive(Debug)]
#[derive(serde::Deserialize, serde::Serialize)]
pub struct Camera {
    pub scale: f32,
    pub position: Pos2,
    #[serde(skip)]
    pub origin: Pos2,
    #[serde(skip)]
    viewport_size: Vec2,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            scale: 1f32,
            position: Pos2::ZERO,
            origin: Pos2::ZERO,
            viewport_size: Vec2::ZERO,
        }
    }
}

impl Camera {
    pub fn reset(&mut self) {
        self.scale = 1f32;
        self.position = Pos2::ZERO;
    }

    pub fn world_to_screen(&self, world: Pos2) -> Pos2 {
        self.origin + (world.to_vec2() + self.position.to_vec2()) * self.scale
    }

    pub fn screen_to_world(&self, screen: Pos2) -> Pos2 {
        ((screen - self.origin) / self.scale - self.position.to_vec2()).to_pos2()
    }

    pub fn zoom_at(&mut self, cursor: Pos2, factor: f32) {
        let old = self.scale;
        let new = (old * factor).clamp(MIN_SCALE, MAX_SCALE);
        self.position += (cursor - self.origin) * (1.0 / new - 1.0 / old);
        self.scale = new;
    }

    pub fn zoom(&mut self, factor: f32) {
        let center = self.origin + self.viewport_size / 2f32;
        self.zoom_at(center, factor);
    }

    pub fn focus(&mut self, world: Pos2, scale: f32) {
        self.scale = scale.clamp(MIN_SCALE, MAX_SCALE);
        self.position = (self.viewport_size / (2.0 * self.scale) - world.to_vec2()).to_pos2();
    }

    pub fn fit(&mut self, rect: Rect) {
        let size = rect.size().max(Vec2::splat(1.0));
        let scale = (self.viewport_size.x / size.x).min(self.viewport_size.y / size.y) * 0.8;
        self.focus(rect.center(), scale);
    }

    pub fn update(&mut self, ui: &egui::Ui, response: &egui::Response, primary_pans: bool) {
        self.origin = response.rect.min;
        self.viewport_size = response.rect.size();

        let keys_enabled = !ui.ctx().egui_wants_keyboard_input()
            && !ui.input(|i| i.modifiers.command || i.modifiers.alt);

        let held =
            |keys: &[egui::Key]| keys_enabled && ui.input(|i| keys.iter().any(|k| i.key_down(*k)));

        let up = held(&[egui::Key::ArrowUp, egui::Key::W]);
        let down = held(&[egui::Key::ArrowDown, egui::Key::S]);
        let left = held(&[egui::Key::ArrowLeft, egui::Key::A]);
        let right = held(&[egui::Key::ArrowRight, egui::Key::D]);

        let axis = |pos: bool, neg: bool| f32::from(pos) - f32::from(neg);
        let dir = Vec2::new(axis(left, right), axis(up, down)).normalized();

        if dir != Vec2::ZERO {
            let dt = ui.input(|i| i.stable_dt).min(0.05);
            self.position += dir * PAN_SPEED / self.scale * dt;
            ui.ctx().request_repaint();
        }

        let pan_drag = response.dragged_by(egui::PointerButton::Middle)
            || (primary_pans && response.dragged_by(egui::PointerButton::Primary));
        if pan_drag {
            self.position += response.drag_delta() / self.scale;
        }

        if let Some(cursor) = response.hover_pos() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            let pinch = ui.input(egui::InputState::zoom_delta);
            let factor = pinch * (scroll * ZOOM_SPEED).exp();
            if (factor - 1.0).abs() > f32::EPSILON {
                self.zoom_at(cursor, factor);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_keeps_cursor_fixed() {
        let mut cam = Camera {
            scale: 2.0,
            position: Pos2::new(30., -10.),
            origin: Pos2::new(5., 7.),
            ..Camera::default()
        };
        let cursor = Pos2::new(200., 150.);
        let before = cam.screen_to_world(cursor);
        cam.zoom_at(cursor, 1.5);
        assert!((cam.screen_to_world(cursor) - before).length() < 1e-3);
    }

    #[test]
    fn focus_centres_the_point() {
        let mut cam = Camera {
            origin: Pos2::new(10., 20.),
            viewport_size: Vec2::new(400., 200.),
            ..Camera::default()
        };
        cam.focus(Pos2::new(1000., 500.), 2.0);
        let centre = cam.world_to_screen(Pos2::new(1000., 500.));
        assert!((centre - Pos2::new(210., 120.)).length() < 1e-3);
    }

    #[test]
    fn fit_keeps_the_rect_in_view() {
        let mut cam = Camera {
            origin: Pos2::ZERO,
            viewport_size: Vec2::new(400., 200.),
            ..Camera::default()
        };
        let rect = Rect::from_center_size(Pos2::new(500., 500.), Vec2::new(100., 100.));
        cam.fit(rect);
        let (a, b) = (cam.world_to_screen(rect.min), cam.world_to_screen(rect.max));
        assert!(a.x >= 0.0 && a.y >= 0.0 && b.x <= 400.0 && b.y <= 200.0);
    }
}
