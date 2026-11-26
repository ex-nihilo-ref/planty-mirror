use egui::{Pos2, Vec2};

const MIN_SCALE: f32 = 0.2;
const MAX_SCALE: f32 = 4.0;

const ZOOM_SPEED: f32 = 0.004;
const PAN_SPEED: f32 = 500.0;
const PAN_SMOOTHING: f32 = 30.0;

#[derive(serde::Deserialize, serde::Serialize, Debug)]
pub struct Camera {
    pub scale: f32,
    pub position: Pos2,
    #[serde(skip)]
    pub origin: Pos2,
    #[serde(skip)]
    velocity: Vec2,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            scale: 1f32,
            position: Pos2::ZERO,
            origin: Pos2::ZERO,
            velocity: Vec2::ZERO,
        }
    }
}

impl Camera {
    pub fn reset(&mut self) {
        *self = Camera::default();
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

    pub fn update(&mut self, ui: &egui::Ui, response: &egui::Response) {
        self.origin = response.rect.min;

        // TODO: this looks terrible, should be updated when time.
        let (dt, up, down, left, right, scroll, pinch) = ui.input(|input| {
            (
                input.stable_dt.min(0.05),
                input.key_down(egui::Key::ArrowUp) || input.key_down(egui::Key::W),
                input.key_down(egui::Key::ArrowDown) || input.key_down(egui::Key::S),
                input.key_down(egui::Key::ArrowLeft) || input.key_down(egui::Key::A),
                input.key_down(egui::Key::ArrowRight) || input.key_down(egui::Key::D),
                input.smooth_scroll_delta.y,
                input.zoom_delta(),
            )
        });

        let axis = |pos: bool, neg: bool| f32::from(pos) - f32::from(neg);
        let dir = Vec2::new(axis(left, right), axis(up, down)).normalized();
        let target = dir * PAN_SPEED;

        // TODO: Not sure if velocity is really needed. This seams not to be an application where
        // smooth navigation had any benefit.
        self.velocity += (target - self.velocity) * (1.0 - (-PAN_SMOOTHING * dt).exp());
        if dir == Vec2::ZERO && self.velocity.length() < 1.0 {
            self.velocity = Vec2::ZERO;
        }
        self.position += self.velocity / self.scale * dt;

        if self.velocity != Vec2::ZERO {
            ui.ctx().request_repaint();
        }

        if response.dragged() {
            self.position += response.drag_delta() / self.scale;
        }

        if let Some(cursor) = response.hover_pos() {
            let factor = pinch * (scroll * ZOOM_SPEED).exp();
            if (factor - 1.0).abs() > f32::EPSILON {
                self.zoom_at(cursor, factor);
            }
        }
    }
}
