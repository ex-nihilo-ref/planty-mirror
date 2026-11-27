use crate::{beet::Beet, camera::Camera};
use egui::{Align, Color32, Event, Layout, Panel, Pos2, ScrollArea, Sense, Stroke, Vec2};
use planty_protocol::PlantId;

const APP_NAME: &str = "Open Garden";

const VERSION_PERSON: &str = "Arthur Fallowfield";

const COORDINATE_LINE: Stroke = Stroke {
    width: 0.5f32,
    color: Color32::BLACK,
};

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct OpenGarden {
    camera: Camera,
    #[serde(skip)]
    beet: Beet,
    #[serde(skip)]
    cursor: Option<Pos2>,
    selected: Vec<PlantId>,
    #[serde(skip)]
    path: Vec<(Pos2, Pos2)>,
}

impl Default for OpenGarden {
    fn default() -> Self {
        let mut beet = Beet::new(Pos2::new(100f32, 100f32), Vec2::new(1200f32, 3000f32));
        beet.generate_demo_plants();
        Self {
            camera: Camera::default(),
            beet,
            cursor: None,
            selected: vec![],
            path: vec![],
        }
    }
}

impl OpenGarden {
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            OpenGarden::default()
        }
    }

    pub fn generate_path(&mut self) {
        self.path.clear();

        let mut last_pos = self.beet.origin;
        for id in &self.selected {
            if let Some(plant) = self.beet.plants.get(id) {
                let new_pos = plant.pos();
                self.path.push((last_pos, new_pos));
                last_pos = new_pos;
            }
        }

        self.path.push((last_pos, self.beet.origin));
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            let is_web = cfg!(target_arch = "wasm32");
            ui.menu_button("File", |ui| {
                if !is_web && ui.button("Quit").clicked() {
                    ui.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if ui.button("Copy garden to clipboard").clicked() {
                    ui.ctx().copy_text(
                        serde_json::to_string(&self.beet).expect("Failed to serialise beet"),
                    );
                }
                // TODO: this looks like it is not possible:
                //if ui.button("Past garden from clipboard").clicked() { }
            });
            ui.menu_button("View", |ui| {
                if ui.button("Reset").clicked() {
                    self.camera.reset();
                }
                if ui.button("Zoom in").clicked() {
                    self.camera.zoom(1.25f32);
                }
                if ui.button("Zoom out").clicked() {
                    self.camera.zoom(0.80f32);
                }
            });
            ui.add_space(16.0);

            ui.with_layout(Layout::bottom_up(Align::RIGHT), |ui| {
                egui::widgets::global_theme_preference_buttons(ui);
            });
        });
    }

    fn footer(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.label(format!(
                "Open Garden version {} ({}) | part of ",
                env!("CARGO_PKG_VERSION"),
                VERSION_PERSON,
            ));
            ui.hyperlink_to("Planty", "https://gitlab.com/ex_nihilo/planty");
            ui.label("!");

            ui.with_layout(Layout::bottom_up(Align::RIGHT), |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                if let Some(pos) = self.cursor {
                    ui.label(format!("x={:.0}mm y={:.0}mm", pos.x, pos.y));
                }
                egui::warn_if_debug_build(ui);
            });
        });
    }

    pub fn handle_input(&mut self, response: &egui::Response) {
        if let Some(pos_real) = response.hover_pos() {
            let pos = self.camera.screen_to_world(pos_real);
            if response.clicked() {
                self.cursor = Some(pos);
                let shift = response.ctx.input(|input| input.modifiers.shift);
                if shift {
                    for (id, plant) in &self.beet.plants {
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
                    for (id, plant) in &self.beet.plants {
                        if plant.touches(pos) {
                            self.selected.push(*id);
                        }
                    }
                }
            }
        }
    }

    fn draw_origine(&self, painter: &egui::Painter, response: &egui::Response) {
        painter.hline(
            response.rect.x_range(),
            self.camera.world_to_screen(Pos2::ZERO).y,
            COORDINATE_LINE,
        );
        painter.vline(
            self.camera.world_to_screen(Pos2::ZERO).x,
            response.rect.y_range(),
            COORDINATE_LINE,
        );
    }

    fn draw_cursor(&self, painter: &egui::Painter) {
        if let Some(pos) = self.cursor {
            let pos = self.camera.world_to_screen(pos);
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
    }

    fn draw_viewport_border(&self, painter: &egui::Painter, response: &egui::Response) {
        painter.rect(
            response.rect,
            2f32,
            Color32::TRANSPARENT,
            Stroke::new(1f32, Color32::BLACK),
            egui::StrokeKind::Inside,
        );
    }
}

impl eframe::App for OpenGarden {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        Panel::top("top_panel").show(ui, |ui| {
            self.header(ui);
        });
        Panel::bottom("bottom_panel").show(ui, |ui| {
            ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                self.footer(ui);
            });
        });
        Panel::left("left_panel").show(ui, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                self.beet
                    .tree_ui(ui, &mut self.cursor, &mut self.selected, &mut self.path);
                ui.take_available_space();
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(APP_NAME);
            if ui.button("Generate Path").clicked() {
                self.generate_path();
            }

            let (response, painter) =
                ui.allocate_painter(ui.available_size_before_wrap(), Sense::click_and_drag());

            self.camera.update(ui, &response);
            self.draw_origine(&painter, &response);
            self.handle_input(&response);
            self.beet.draw(
                &painter,
                &response,
                &self.camera,
                &self.selected,
                &self.path,
            );
            self.draw_cursor(&painter);
            self.draw_viewport_border(&painter, &response);
        });

        let clip_text = ui.input(|r| {
            r.events.iter().find_map(|e| match e {
                Event::Paste(text) => Some(text.clone()),
                _ => None,
            })
        });

        if let Some(text) = clip_text {
            match serde_json::from_str(&text) {
                Ok(beet) => {
                    self.beet = beet;
                    // TODO: Check if putting it higher makes repaint unnecessary
                    ui.ctx().request_repaint();
                }
                Err(_e) => {}
            }
        }
    }
}
