use egui::CollapsingHeader;
use egui::{Align2, Color32, FontFamily::Monospace, FontId, Pos2, Rect, Stroke, Vec2};
use std::collections::BTreeMap;
use std::fmt::Write;

use crate::camera::Camera;
use crate::plant::Plant;

use planty_protocol::PlantId;

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct Beet {
    pub origin: Pos2,
    size: Vec2,

    pub plants: BTreeMap<PlantId, Plant>,
    next_id: PlantId,
}

impl Beet {
    pub fn new(origin: Pos2, size: Vec2) -> Self {
        Self {
            origin,
            size,

            plants: BTreeMap::default(),
            next_id: PlantId::ZERO,
        }
    }
    pub fn generate_demo_plants(&mut self) {
        for x in 0..5 {
            for y in 0..8 {
                #[allow(clippy::cast_precision_loss)]
                self.add_plant(Plant::new(
                    "Lettuce".to_string(),
                    Pos2::new(
                        (50 * x + 25) as f32 + self.origin.x,
                        (100 * y + 50) as f32 + self.origin.y,
                    ),
                    15f32,
                ));
            }
        }

        for x in 0..4 {
            for y in 0..10 {
                #[allow(clippy::cast_precision_loss)]
                self.add_plant(Plant::new(
                    "Romaine".to_string(),
                    Pos2::new(
                        (100 * x + 800) as f32 + self.origin.x,
                        (50 * y + 50) as f32 + self.origin.y,
                    ),
                    20f32,
                ));
            }
        }
    }

    /// Inserts a new plant into the beet, assigning it the next available `PlantId`
    /// and incrementing the ID counter.
    pub fn add_plant(&mut self, plant: Plant) {
        self.plants.insert(self.next_id, plant);
        self.next_id.increment();
    }

    fn draw_soil(&self, painter: &egui::Painter, camera: &Camera) {
        painter.rect(
            Rect::from_min_size(
                camera.world_to_screen(self.origin),
                self.size * camera.scale,
            ),
            2f32,
            Color32::from_rgb(160, 120, 80).gamma_multiply(0.5),
            Stroke::new(1f32, Color32::from_rgb(140, 115, 90).gamma_multiply(1.5)),
            egui::StrokeKind::Outside,
        );
    }

    fn draw_size_hint(&self, painter: &egui::Painter, camera: &Camera) {
        // Draw size info
        painter.text(
            camera.world_to_screen(self.origin),
            Align2::LEFT_BOTTOM,
            format!(
                "At: x={:.2}m y={:.2}m \nSize: {:.2}mx{:.2}m",
                self.origin.x / 1000f32,
                self.origin.y / 1000f32,
                self.size.x / 1000f32,
                self.size.y / 1000f32
            ),
            FontId::new(20f32, Monospace),
            Color32::BLACK,
        );
    }

    pub fn draw(
        &self,
        painter: &egui::Painter,
        response: &egui::Response,
        camera: &Camera,
        selected: &[PlantId],
        path: &Vec<(Pos2, Pos2)>,
    ) {
        self.draw_soil(painter, camera);

        // Draw plants
        for (id, plant) in &self.plants {
            plant.render(painter, camera, selected.contains(id));
        }

        for pair in path {
            painter.arrow(
                camera.world_to_screen(pair.0),
                camera.world_to_screen(pair.1) - camera.world_to_screen(pair.0),
                Stroke::new(1f32, Color32::BLACK),
            );
        }

        self.draw_size_hint(painter, camera);

        if let Some(pos_real) = response.hover_pos() {
            let pos = camera.screen_to_world(pos_real);

            let mut info_text = format!("x={:.0}mm y={:.0}mm", pos.x, pos.y);

            for (id, plant) in &self.plants {
                if plant.touches(pos) {
                    write!(
                        info_text,
                        "\n{} ({})\nx={:0}mm, y={:0}mm r={:0}",
                        plant.name(),
                        id.value(),
                        plant.pos().x,
                        plant.pos().y,
                        plant.size()
                    )
                    .unwrap();
                }
            }
            // Draw hover text
            painter.text(
                pos_real,
                Align2::LEFT_TOP,
                info_text,
                FontId::new(16f32, Monospace),
                Color32::BLUE,
            );

            // Draw axis
            if Rect::from_min_size(self.origin, self.size).contains(pos) {
                painter.hline(
                    camera.world_to_screen(self.origin).x
                        ..=camera.world_to_screen(self.origin + self.size).x,
                    pos_real.y,
                    Stroke::new(0.5f32, Color32::GREEN),
                );

                painter.vline(
                    pos_real.x,
                    camera.world_to_screen(self.origin).y
                        ..=camera.world_to_screen(self.origin + self.size).y,
                    Stroke::new(0.5f32, Color32::RED),
                );
            }
        }

        // Viewport Border
        painter.rect(
            response.rect,
            2f32,
            Color32::TRANSPARENT,
            Stroke::new(1f32, Color32::BLACK),
            egui::StrokeKind::Inside,
        );
    }

    pub fn tree_ui(
        &mut self,
        ui: &mut egui::Ui,
        cursor: &mut Option<Pos2>,
        selected: &mut Vec<PlantId>,
        path: &mut Vec<(Pos2, Pos2)>,
    ) {
        CollapsingHeader::new("Beet")
            .default_open(true)
            .show(ui, |ui| {
                ui.add_enabled_ui(cursor.is_some(), |ui| {
                    if ui.button("New plant (+)").clicked()
                        && let Some(pos) = cursor
                    {
                        self.add_plant(Plant::new("New Plant".to_string(), *pos, 50f32));
                    }
                });
                let mut to_delete: Option<PlantId> = None;
                for (id, plant) in &self.plants {
                    CollapsingHeader::new(format!("{} ({})", plant.name(), id.value()))
                        .id_salt(id)
                        .default_open(false)
                        .show(ui, |ui| {
                            let color = if selected.contains(id) {
                                Color32::BLUE
                            } else {
                                ui.visuals().text_color()
                            };
                            ui.colored_label(
                                color,
                                format!("Pos: {},{}", plant.pos().x, plant.pos().y),
                            );
                            if ui.button("Delete").clicked() {
                                to_delete = Some(*id);
                            }
                        });
                }
                if let Some(id) = to_delete {
                    self.plants.remove(&id);
                    selected.retain(|s| *s != id);
                    path.clear();
                }
            });
    }
}
