use egui::CollapsingHeader;
use egui::{Align2, Color32, FontFamily::Monospace, FontId, Pos2, Rect, Stroke, Vec2};
use std::collections::BTreeMap;
use std::fmt::Write;

use crate::camera::Camera;
use crate::plant::Plant;

const COORDINATE_LINE: Stroke = Stroke {
    width: 0.5f32,
    color: Color32::BLACK,
};

use planty_protocol::PlantId;

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct Beet {
    origin: Pos2,
    size: Vec2,

    plants: BTreeMap<PlantId, Plant>,
    next_id: PlantId,

    selected: Vec<PlantId>,

    #[serde(skip)]
    cursor: Option<Pos2>,

    #[serde(skip)]
    path: Vec<(Pos2, Pos2)>,
}

impl Default for Beet {
    fn default() -> Self {
        let origin = Pos2::new(100f32, 100f32);
        let size = Vec2::new(1200f32, 3000f32);
        Self {
            origin,
            size,

            plants: BTreeMap::default(),
            next_id: PlantId::ZERO,

            selected: vec![],

            cursor: None,
            path: vec![],
        }
    }
}

impl Beet {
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

    pub fn add_plant(&mut self, plant: Plant) {
        self.plants.insert(self.next_id, plant);
        self.next_id.increment();
    }

    pub fn handle_input(&mut self, response: &egui::Response, camera: &Camera) {
        if let Some(pos_real) = response.hover_pos() {
            let pos = camera.screen_to_world(pos_real);
            if response.clicked() {
                self.cursor = Some(pos);
                let shift = response.ctx.input(|input| input.modifiers.shift);
                if shift {
                    for (id, plant) in &self.plants {
                        if plant.touches(pos) {
                            if let Some(index) = self.selected.iter().position(|val| id == val) {
                                self.selected.remove(index);
                            } else {
                                self.selected.push(*id);
                            }
                        }
                    }
                } else {
                    self.selected.clear();
                    for (id, plant) in &self.plants {
                        if plant.touches(pos) {
                            self.selected.push(*id);
                        }
                    }
                }
            }
        }
    }

    pub fn draw(&self, painter: &egui::Painter, response: &egui::Response, camera: &Camera) {
        // Draw origin
        painter.hline(
            response.rect.x_range(),
            camera.world_to_screen(Pos2::ZERO).y,
            COORDINATE_LINE,
        );
        painter.vline(
            camera.world_to_screen(Pos2::ZERO).x,
            response.rect.y_range(),
            COORDINATE_LINE,
        );

        // Draw soil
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

        // Draw plants
        for (id, plant) in &self.plants {
            plant.render(painter, camera, self.selected.contains(id));
        }

        for pair in &self.path {
            painter.arrow(
                camera.world_to_screen(pair.0),
                camera.world_to_screen(pair.1) - camera.world_to_screen(pair.0),
                Stroke::new(1f32, Color32::BLACK),
            );
        }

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

        // Draw cursor cross
        if let Some(pos) = self.cursor {
            let pos = camera.world_to_screen(pos);
            painter.hline(
                pos.x - 5f32..=pos.x + 5f32,
                pos.y,
                Stroke::new(1f32, Color32::RED),
            );
            painter.vline(
                pos.x,
                pos.y - 5f32..=pos.y + 5f32,
                Stroke::new(1f32, Color32::RED),
            );
        }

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

    pub fn tree_ui(&mut self, ui: &mut egui::Ui) {
        CollapsingHeader::new("Beet")
            .default_open(true)
            .show(ui, |ui| {
                ui.add_enabled_ui(self.cursor.is_some(), |ui| {
                    if ui.button("New plant (+)").clicked()
                        && let Some(pos) = self.cursor
                    {
                        self.add_plant(Plant::new("New Plant".to_string(), pos, 50f32));
                    }
                });
                let mut to_delete: Option<PlantId> = None;
                for (id, plant) in &self.plants {
                    CollapsingHeader::new(format!("{} ({})", plant.name(), id.value()))
                        .id_salt(id)
                        .default_open(false)
                        .show(ui, |ui| {
                            let color = if self.selected.contains(id) {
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
                    self.selected.retain(|s| *s != id);
                    self.path.clear();
                }
            });
    }

    pub fn generate_path(&mut self) {
        self.path.clear();

        let mut last_pos = self.origin;
        for id in &self.selected {
            if let Some(plant) = self.plants.get(id) {
                let new_pos = plant.pos();
                self.path.push((last_pos, new_pos));
                last_pos = new_pos;
            }
        }

        self.path.push((last_pos, self.origin));
    }
}
