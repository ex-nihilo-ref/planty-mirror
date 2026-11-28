use egui::{Align2, Color32, FontFamily::Monospace, FontId, Pos2, Rect, Stroke, Vec2};
use egui::{CollapsingHeader, Shape, vec2};
use std::collections::BTreeMap;
use std::fmt::Write;

use crate::camera::Camera;
use crate::edit::Edit;
use crate::plant::Plant;
use crate::species::Species;

use planty_protocol::PlantId;

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct Beet {
    origin: Pos2,
    size: Vec2,

    plants: BTreeMap<PlantId, Plant>,
    next_id: PlantId,
}

pub enum TreeAction {
    Select(PlantId),
    Delete(PlantId),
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

    #[must_use]
    pub fn validated(mut self) -> Self {
        if let Some((&max, _)) = self.plants.last_key_value()
            && self.next_id <= max
        {
            self.next_id = max.next().expect("PlantId space exhausted");
        }
        self
    }

    fn add_grid(
        &mut self,
        species: Species,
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
                self.add_plant(Plant::new(species, pos, radius));
            }
        }
    }

    # [rustfmt::skip]
    pub fn generate_demo_plants(&mut self) {
        self.plants.clear();
        self.add_grid(Species::Lettuce, 5, 8, vec2(50., 100.), vec2(25., 50.), 15.);
        self.add_grid(Species::Romaine, 4, 10, vec2(100., 50.), vec2(800., 50.), 20.);
        self.add_grid(Species::Tomato, 3, 3, vec2(250., 300.), vec2(100., 1100.), 80.);
        self.add_grid(Species::Carrot, 8, 4, vec2(40., 40.), vec2(800., 1100.), 12.);
        self.add_grid(Species::Basil, 4, 2, vec2(120., 120.), vec2(100., 2200.), 40.);
    }

    #[must_use]
    pub fn apply(&mut self, edit: Edit) -> Option<Edit> {
        match edit {
            Edit::Insert(id, plant) => {
                let pre = self.plants.insert(id, plant);
                if self.next_id <= id {
                    self.next_id = id.next().expect("PlantId space exhausted");
                }
                Some(match pre {
                    Some(old) => Edit::Insert(id, old),
                    None => Edit::Remove(id),
                })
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

    pub fn bounds(&self) -> Rect {
        Rect::from_min_size(self.origin, self.size)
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
        path: &[(Pos2, Pos2)],
    ) {
        self.draw_soil(painter, camera);
        self.draw_plants(painter, camera, selected);
        Self::draw_path(painter, camera, path);
        self.draw_size_hint(painter, camera);
        self.draw_hover_info(painter, response, camera);
    }

    fn draw_plants(&self, painter: &egui::Painter, camera: &Camera, selected: &[PlantId]) {
        for (id, plant) in &self.plants {
            plant.render(painter, camera, selected.contains(id));
        }
    }

    fn draw_path(painter: &egui::Painter, camera: &Camera, path: &[(Pos2, Pos2)]) {
        for pair in path {
            Self::arrow(
                painter,
                camera.world_to_screen(pair.0),
                camera.world_to_screen(pair.1),
                Stroke::new(1f32, Color32::BLACK),
            );
        }
    }
    fn arrow(painter: &egui::Painter, from: Pos2, to: Pos2, stroke: Stroke) {
        let v = to - from;
        if v.length() < 1.0 {
            return;
        }
        let dir = v.normalized();
        let n = vec2(-dir.y, dir.x) * 4.0;
        painter.line_segment([from, to], stroke);
        painter.add(Shape::convex_polygon(
            vec![to, to - dir * 8.0 + n, to - dir * 8.0 - n],
            stroke.color,
            Stroke::NONE,
        ));
    }

    fn draw_hover_info(&self, painter: &egui::Painter, response: &egui::Response, camera: &Camera) {
        let Some(pos_real) = response.hover_pos() else {
            return;
        };
        let pos = camera.screen_to_world(pos_real);

        let info_text = self.build_hover_text(pos);
        Self::draw_hover_text(painter, pos_real, &info_text);
        self.draw_hover_axes(painter, camera, pos, pos_real);
    }

    fn build_hover_text(&self, pos: Pos2) -> String {
        let mut info_text = format!("x={:.0}mm y={:.0}mm", pos.x, pos.y);

        for (id, plant) in &self.plants {
            if plant.touches(pos) {
                let _ = write!(
                    info_text,
                    "\n{} ({})\nx={:.0}mm, y={:.0}mm r={:.0}",
                    plant.name(),
                    id.value(),
                    plant.pos().x,
                    plant.pos().y,
                    plant.size()
                );
            }
        }
        info_text
    }

    fn draw_hover_text(painter: &egui::Painter, pos_real: Pos2, text: &str) {
        painter.text(
            pos_real,
            Align2::LEFT_TOP,
            text,
            FontId::new(16f32, Monospace),
            Color32::BLUE,
        );
    }

    fn draw_hover_axes(&self, painter: &egui::Painter, camera: &Camera, pos: Pos2, pos_real: Pos2) {
        if !Rect::from_min_size(self.origin, self.size).contains(pos) {
            return;
        }

        let origin_screen = camera.world_to_screen(self.origin);
        let end_screen = camera.world_to_screen(self.origin + self.size);

        painter.hline(
            origin_screen.x..=end_screen.x,
            pos_real.y,
            Stroke::new(0.5f32, Color32::GREEN),
        );

        painter.vline(
            pos_real.x,
            origin_screen.y..=end_screen.y,
            Stroke::new(0.5f32, Color32::RED),
        );
    }

    pub fn alloc_id(&mut self) -> PlantId {
        let id = self.next_id;
        self.next_id = id.next().expect("PlantId space exhausted");
        id
    }

    pub fn tree_ui(&self, ui: &mut egui::Ui, selected: &[PlantId]) -> Option<TreeAction> {
        let mut action = None;
        CollapsingHeader::new("Beet")
            .default_open(true)
            .show(ui, |ui| {
                for (id, plant) in &self.plants {
                    Self::plant_tree_ui(ui, *id, plant, selected, &mut action);
                }
            });
        action
    }

    fn plant_tree_ui(
        ui: &mut egui::Ui,
        id: PlantId,
        plant: &Plant,
        selected: &[PlantId],
        action: &mut Option<TreeAction>,
    ) {
        let mut title = egui::RichText::new(format!("{} ({})", plant.name(), id.value()));
        if selected.contains(&id) {
            title = title.color(Color32::BLUE).strong();
        }
        let out = CollapsingHeader::new(title)
            .id_salt(id)
            .default_open(false)
            .show(ui, |ui| {
                ui.label(format!(
                    "x={:.0} y={:.0} mm, r={:.0} mm",
                    plant.pos().x,
                    plant.pos().y,
                    plant.size()
                ));
                if ui.button("Delete").clicked() {
                    *action = Some(TreeAction::Delete(id));
                }
            });
        if out.header_response.clicked() {
            *action = Some(TreeAction::Select(id));
        }
    }

    pub fn plants(&self) -> &BTreeMap<PlantId, Plant> {
        &self.plants
    }

    pub fn origin(&self) -> Pos2 {
        self.origin
    }
}
