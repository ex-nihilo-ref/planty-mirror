use egui::CollapsingHeader;
use egui::{Align2, Color32, FontFamily::Monospace, FontId, Pos2, Rect, Stroke, Vec2};

use crate::camera::Camera;
use crate::plant::Plant;

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct Beet {
    pos: Pos2,
    size: Vec2,
    plants: Vec<Plant>,
}

impl Default for Beet {
    fn default() -> Self {
        let pos = Pos2::new(100f32, 100f32);
        let size = Vec2::new(1200f32, 3000f32);
        let mut plants = vec![];
        for x in 0..5 {
            for y in 0..8 {
                #[allow(clippy::cast_precision_loss)]
                plants.push(Plant::new(
                    Pos2::new((50 * x + 25) as f32 + pos.x, (100 * y + 50) as f32 + pos.y),
                    15f32,
                ));
            }
        }

        // for x in 0..10 {
        //     for y in 0..10 {
        //         #[allow(clippy::cast_precision_loss)]
        //         plants.push(Plant::new(
        //             Pos2::new((50 * x + 275) as f32 + pos.x, (50 * y + 50) as f32 + pos.y),
        //             10f32,
        //         ));
        //     }
        // }

        for x in 0..4 {
            for y in 0..10 {
                #[allow(clippy::cast_precision_loss)]
                plants.push(Plant::new(
                    Pos2::new((100 * x + 800) as f32 + pos.x, (50 * y + 50) as f32 + pos.y),
                    20f32,
                ));
            }
        }
        Self { pos, size, plants }
    }
}

impl Beet {
    pub fn draw(&self, painter: &egui::Painter, response: &egui::Response, camera: &Camera) {
        // Origin
        painter.hline(
            response.rect.left()..=response.rect.right(),
            camera.world_to_screen(Pos2::ZERO).y,
            Stroke::new(0.5f32, Color32::BLACK),
        );
        painter.vline(
            camera.world_to_screen(Pos2::ZERO).x,
            response.rect.top()..=response.rect.height(),
            Stroke::new(0.5f32, Color32::BLACK),
        );

        // Draw soil
        painter.rect(
            Rect::from_min_size(camera.world_to_screen(self.pos), self.size * camera.scale),
            2f32,
            Color32::from_rgb(160, 120, 80).gamma_multiply(0.5),
            Stroke::new(1f32, Color32::from_rgb(140, 115, 90).gamma_multiply(1.5)),
            egui::StrokeKind::Outside,
        );

        for plant in &self.plants {
            plant.render(painter, camera);
        }

        // Viewport Border
        painter.rect(
            response.rect,
            2f32,
            Color32::TRANSPARENT,
            Stroke::new(1f32, Color32::BLACK),
            egui::StrokeKind::Inside,
        );

        painter.text(
            camera.world_to_screen(self.pos),
            Align2::LEFT_BOTTOM,
            format!(
                "At: x={:.02}m y={:.02}m \nSize: {:.02}x{:.02}m²",
                self.pos.x / 1000f32,
                self.pos.y / 1000f32,
                self.size.x / 1000f32,
                self.size.y / 1000f32
            ),
            FontId::new(20f32, Monospace),
            Color32::BLACK,
        );

        if let Some(pos_real) = response.hover_pos() {
            let pos = camera.screen_to_world(pos_real);
            painter.text(
                pos_real,
                Align2::LEFT_TOP,
                format!("x={:.0}mm y={:.0}mm", pos.x, pos.y),
                FontId::new(16f32, Monospace),
                Color32::BLUE,
            );
            // Draw axis
            if Rect::from_min_size(self.pos, self.size).contains(pos) {
                painter.hline(
                    camera.world_to_screen(self.pos).x
                        ..=camera.world_to_screen(self.pos + self.size).x,
                    pos_real.y,
                    Stroke::new(0.5f32, Color32::GREEN),
                );

                painter.vline(
                    pos_real.x,
                    camera.world_to_screen(self.pos).y
                        ..=camera.world_to_screen(self.pos + self.size).y,
                    Stroke::new(0.5f32, Color32::RED),
                );
            }
        }
    }

    pub fn tree_ui(&mut self, ui: &mut egui::Ui) {
        let mut selected: Option<usize> = None;
        CollapsingHeader::new("Beet")
            .default_open(false)
            .show(ui, |ui| {
                if ui.button("add plant +").clicked() {
                    self.plants.push(Plant::new(Pos2::new(0f32, 0f32), 50f32));
                }
                for (i, plant) in self.plants.iter().enumerate() {
                    CollapsingHeader::new(format!("Plant #{i}"))
                        .default_open(false)
                        .show(ui, |ui| {
                            if plant.tree_ui(ui) {
                                selected = Some(i);
                            }
                        });
                }
            });
        if let Some(index) = selected {
            self.plants.remove(index);
        }
    }
}
