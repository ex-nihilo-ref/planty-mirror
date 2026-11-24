const APP_NAME: &str = "Open Garden";
const VERSION_PERSON: &str = "Arthur Fallowfield";

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct OpenGarden {}

impl Default for OpenGarden {
    fn default() -> Self {
        Self {}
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
}

impl eframe::App for OpenGarden {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("top_panel").show(ui, |ui| {
            header(ui);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(APP_NAME);
            ui.separator();

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                footer(ui);
                egui::warn_if_debug_build(ui);
            });
        });
    }
}

fn header(ui: &mut egui::Ui) {
    egui::MenuBar::new().ui(ui, |ui| {
        let is_web = cfg!(target_arch = "wasm32");
        if !is_web {
            ui.menu_button("File", |ui| {
                if ui.button("Quit").clicked() {
                    ui.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.add_space(16.0);
        }

        egui::widgets::global_theme_preference_buttons(ui);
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
        ui.hyperlink_to("planty", "https://gitlab.com/ex_nihilo/planty");
        ui.label("!");
    });
}
