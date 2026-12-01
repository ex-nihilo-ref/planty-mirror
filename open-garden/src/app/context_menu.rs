//! The right click menu of the canvas.
use egui::{Response, Ui};

use super::action::Action;
use crate::OpenGarden;

impl OpenGarden {
    pub(crate) fn canvas_context_menu(&mut self, response: &Response) {
        if response.secondary_clicked()
            && let Some(screen) = response.interact_pointer_pos()
        {
            let pos = self.camera.screen_to_world(screen);
            self.context_pos = pos;
            match self.plant_at(pos) {
                Some(id) if !self.selected.contains(&id) => self.selected = vec![id],
                Some(_) => {}
                None => self.selected.clear(),
            }
        }
        response.context_menu(|ui| {
            if self.selected.is_empty() {
                self.bed_menu(ui);
            } else {
                self.plant_menu(ui);
            }
        });
    }

    /// Menu for the selected plants.
    fn plant_menu(&mut self, ui: &mut Ui) {
        self.menu_item(ui, Action::ZoomToSelection);
        ui.separator();
        for action in [Action::Copy, Action::Cut, Action::Duplicate, Action::Delete] {
            self.menu_item(ui, action);
        }
        ui.separator();
        for action in [Action::WaterToday, Action::PlantedToday] {
            self.menu_item(ui, action);
        }
    }

    /// Menu for empty ground.
    fn bed_menu(&mut self, ui: &mut Ui) {
        let species = self.brush.species;
        if ui
            .button(format!("Plant {} here", species.name()))
            .clicked()
        {
            let pos = self.snapped(self.context_pos);
            self.place_plant(species, self.brush.radius, pos);
        }
        self.menu_item(ui, Action::SelectAll);
        ui.separator();
        for action in [Action::ResetView, Action::ZoomIn, Action::ZoomOut] {
            self.menu_item(ui, action);
        }
    }
}
