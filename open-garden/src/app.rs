use crate::camera::Camera;
use crate::edit::Edit;
use crate::history::History;
use crate::{beet::Beet, plant::Plant};

use egui::{
    Align, Color32, Event, Key, KeyboardShortcut, Layout, Modifiers, Panel, Pos2, ScrollArea,
    Sense, Stroke, Vec2,
};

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
    beet: Beet,
    #[serde(skip)]
    cursor: Option<Pos2>,
    #[serde(skip)]
    selected: Vec<PlantId>,
    #[serde(skip)]
    path: Vec<(Pos2, Pos2)>,
    #[serde(skip)]
    history: History,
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
            history: History::default(),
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

    fn commit(&mut self, edit: Edit) {
        if let Some(inverse) = self.beet.apply(edit) {
            self.history.record(inverse);
            self.after_edit();
        }
    }

    fn undo(&mut self) {
        if self.history.undo(&mut self.beet) {
            self.after_edit();
        }
    }

    fn redo(&mut self) {
        if self.history.redo(&mut self.beet) {
            self.after_edit();
        }
    }

    fn after_edit(&mut self) {
        let plants = &self.beet.plants;
        self.selected.retain(|id| plants.contains_key(id));
        self.path.clear();
    }

    fn delete_selected(&mut self) {
        let edits: Vec<Edit> = self.selected.iter().map(|id| Edit::Remove(*id)).collect();
        if !edits.is_empty() {
            self.commit(Edit::Batch(edits));
        }
    }

    fn generate_path(&mut self) {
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
                if ui
                    .add_enabled(self.history.can_undo(), egui::Button::new("Undo"))
                    .clicked()
                {
                    self.undo();
                }
                if ui
                    .add_enabled(self.history.can_redo(), egui::Button::new("Redo"))
                    .clicked()
                {
                    self.redo();
                }
                if ui
                    .add_enabled(
                        self.history.can_undo() || self.history.can_redo(),
                        egui::Button::new("Clear history"),
                    )
                    .clicked()
                {
                    self.history.clear();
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

    fn handle_input(&mut self, response: &egui::Response) {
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

    fn draw_origin(&self, painter: &egui::Painter, response: &egui::Response) {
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

    #[allow(clippy::unused_self)]
    fn draw_viewport_border(&self, painter: &egui::Painter, response: &egui::Response) {
        painter.rect(
            response.rect,
            2f32,
            Color32::TRANSPARENT,
            Stroke::new(1f32, Color32::BLACK),
            egui::StrokeKind::Inside,
        );
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }

        let undo = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
        let redo_a = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
        let redo_b = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);

        let delete = KeyboardShortcut::new(Modifiers::NONE, Key::Delete);

        let delete = ctx.input_mut(|i| i.consume_shortcut(&delete));
        if delete {
            self.delete_selected();
        }

        let (do_redo, do_undo) = ctx.input_mut(|i| {
            let r = i.consume_shortcut(&redo_a) || i.consume_shortcut(&redo_b);
            let u = !r && i.consume_shortcut(&undo);
            (r, u)
        });
        if do_redo {
            self.redo();
        } else if do_undo {
            self.undo();
        }
    }
}

impl eframe::App for OpenGarden {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let clip_text = ui.input(|r| {
            r.events.iter().find_map(|e| match e {
                Event::Paste(text) => Some(text.clone()),
                _ => None,
            })
        });

        if let Some(text) = clip_text
            && let Ok(beet) = serde_json::from_str(&text)
        {
            self.commit(Edit::Replace(Box::new(beet)));
        }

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
                let to_delete = self.beet.tree_ui(ui, &mut self.selected);

                if let Some(id) = to_delete {
                    self.commit(Edit::Remove(id));
                }
                ui.take_available_space();
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(APP_NAME);
            if ui.button("Generate Path").clicked() {
                self.generate_path();
            }
            ui.add_enabled_ui(self.cursor.is_some(), |ui| {
                if ui.button("New plant (+)").clicked()
                    && let Some(pos) = self.cursor
                {
                    let id = self.beet.alloc_id();
                    self.commit(Edit::Insert(id, Plant::new("New Plant".into(), pos, 50.0)));
                }
            });
            self.handle_shortcuts(ui.ctx());

            let (response, painter) =
                ui.allocate_painter(ui.available_size_before_wrap(), Sense::click_and_drag());

            self.camera.update(ui, &response);
            self.draw_origin(&painter, &response);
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
    }
}

#[test]
fn undo_redo_roundtrip() {
    let mut beet = Beet::new(Pos2::ZERO, Vec2::new(1000., 1000.));
    let mut hist = History::default();

    let id = beet.alloc_id();
    let inverse = beet
        .apply(Edit::Insert(
            id,
            Plant::new("A".into(), Pos2::new(10., 10.), 5.),
        ))
        .unwrap();
    hist.record(inverse);
    assert_eq!(beet.plants.len(), 1);

    assert!(hist.undo(&mut beet));
    assert!(beet.plants.is_empty());

    assert!(hist.redo(&mut beet));
    assert!(beet.plants.contains_key(&id)); // same id comes back
}
