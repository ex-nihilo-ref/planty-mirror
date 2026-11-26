use crate::{beet::Beet, camera::Camera};
use egui::{Align, Event, Layout, Panel, ScrollArea, Sense};

const APP_NAME: &str = "Open Garden";

const VERSION_PERSON: &str = "Arthur Fallowfield";

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct OpenGarden {
    camera: Camera,
    #[serde(skip)]
    beet: Beet,
}

#[allow(clippy::derivable_impls)]
impl Default for OpenGarden {
    fn default() -> Self {
        let mut beet = Beet::default();
        beet.generate_demo_plants();
        Self {
            camera: Camera::default(),
            beet,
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

    fn footer(ui: &mut egui::Ui) {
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
                egui::warn_if_debug_build(ui);
            });
        });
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
                Self::footer(ui);
            });
        });
        Panel::left("left_panel").show(ui, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                self.beet.tree_ui(ui);
                ui.take_available_space();
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(APP_NAME);
            if ui.button("Generate Path").clicked() {
                self.beet.generate_path();
            }

            let (response, painter) =
                ui.allocate_painter(ui.available_size_before_wrap(), Sense::click_and_drag());

            self.camera.update(ui, &response);
            self.beet.handle_input(&response, &self.camera);
            self.beet.draw(&painter, &response, &self.camera);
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
