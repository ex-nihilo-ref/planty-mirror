use egui::{Align2, Color32, FontFamily::Monospace, FontId, Pos2, Rect, Stroke, Vec2};
use egui::{CollapsingHeader, vec2};
use std::collections::BTreeMap;
use std::fmt::Write;

use crate::camera::Camera;
use crate::edit::Edit;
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

    fn add_grid(
        &mut self,
        name: &str,
        cols: u8,
        rows: u8,
        spacing: Vec2,
        offset: Vec2,
        radius: f32,
    ) {
        for c in 0..cols {
            for r in 0..rows {
                let pos =
                    self.origin + offset + vec2(f32::from(c) * spacing.x, f32::from(r) * spacing.y);
                self.add_plant(Plant::new(name.to_owned(), pos, radius));
            }
        }
    }

    pub fn generate_demo_plants(&mut self) {
        self.add_grid("Lettuce", 5, 8, vec2(50., 100.), vec2(25., 50.), 15.);
        self.add_grid("Romaine", 4, 10, vec2(100., 50.), vec2(800., 50.), 20.);
    }

    pub fn apply(&mut self, edit: Edit) -> Option<Edit> {
        match edit {
            Edit::Insert(id, plant) => {
                self.plants.insert(id, plant);
                if self.next_id <= id {
                    self.next_id = id.next().expect("PlantId space exhausted");
                }
                Some(Edit::Remove(id))
            }
            Edit::Remove(id) => self.plants.remove(&id).map(|p| Edit::Insert(id, p)),
            Edit::Batch(edits) => {
                let mut inverses: Vec<Edit> =
                    edits.into_iter().filter_map(|e| self.apply(e)).collect();
                inverses.reverse();
                (!inverses.is_empty()).then_some(Edit::Batch(inverses))
            }
            Edit::Replace(new) => Some(Edit::Replace(Box::new(std::mem::replace(self, *new)))),
        }
    }

    pub fn add_plant(&mut self, plant: Plant) -> PlantId {
        let id = self.next_id;
        self.plants.insert(id, plant);
        self.next_id = id.next().expect("PlantId space exhausted");
        id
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
                        "\n{} ({})\nx={:.0}mm, y={:.0}mm r={:.0}",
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
    }

    pub fn alloc_id(&mut self) -> PlantId {
        let id = self.next_id;
        self.next_id = id.next().expect("PlantId space exhausted");
        id
    }

    pub fn tree_ui(&mut self, ui: &mut egui::Ui, selected: &mut [PlantId]) -> Option<PlantId> {
        let mut to_delete: Option<PlantId> = None;
        CollapsingHeader::new("Beet")
            .default_open(true)
            .show(ui, |ui| {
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
            });
        to_delete
    }
}
