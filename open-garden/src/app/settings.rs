//! The Settings and About windows.
use egui::{Context, Slider, Ui, Window};

use crate::app::{APP_NAME, OpenGarden, VERSION_PERSON};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dialog {
    Settings,
    About,
}

impl OpenGarden {
    pub(crate) fn dialogs(&mut self, ctx: &Context) {
        let Some(dialog) = self.dialog else {
            return;
        };
        let mut open = true;
        match dialog {
            Dialog::Settings => Window::new("Settings")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| self.settings_ui(ui)),
            Dialog::About => Window::new(format!("About {APP_NAME}"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| about_ui(ui)),
        };
        if !open {
            self.dialog = None;
        }
    }

    fn settings_ui(&mut self, ui: &mut Ui) {
        ui.strong("Appearance");
        egui::widgets::global_theme_preference_buttons(ui);

        ui.add_space(8.0);
        ui.strong("Panels");
        ui.checkbox(&mut self.show_garden_panel, "Garden panel");
        ui.checkbox(&mut self.show_robot_panel, "Robot panel");
        ui.checkbox(&mut self.show_season_strip, "Season strip");
        ui.checkbox(&mut self.show_grid, "Grid");
        ui.checkbox(&mut self.show_log, "Activity log");

        ui.add_space(8.0);
        ui.strong("Editing");
        ui.checkbox(&mut self.snap, "Snap to grid");

        ui.add_space(8.0);
        ui.strong("Time-lapse");
        ui.add(Slider::new(&mut self.timelapse_speed, 1.0..=60.0).suffix(" days/s"));
    }
}

fn about_ui(ui: &mut Ui) {
    ui.heading(APP_NAME);
    ui.label(format!(
        "Version {} ({VERSION_PERSON})",
        env!("CARGO_PKG_VERSION")
    ));
    ui.label("The control app of Planty, a low-cost automatic plant robot.");
    ui.add_space(6.0);
    ui.hyperlink_to("Source code", "https://gitlab.com/ex_nihilo/planty");
    ui.hyperlink_to("Development blog", "https://keyi.dev/planty");
    ui.add_space(6.0);
    ui.weak("Sowing times, growth and water amounts are rough estimates for Central Europe.");
}
