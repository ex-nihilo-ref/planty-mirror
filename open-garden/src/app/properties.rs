use egui::{DragValue, Ui};
use planty_protocol::PlantId;

use crate::{OpenGarden, activity::n_plants, edit::Edit, plant::Plant, species::Species};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PropField {
    Radius,
    X,
    Y,
}

impl OpenGarden {
    pub(crate) fn properties_ui(&mut self, ui: &mut Ui) {
        // Snapshot, so no borrow of `self` is held while we commit edits below.
        let selected: Vec<(PlantId, Plant)> = self
            .selected
            .iter()
            .filter_map(|id| self.beet.plants().get(id).map(|p| (*id, *p)))
            .collect();
        if selected.is_empty() {
            ui.label("Nothing selected.");
            return;
        }
        ui.label(format!("{} selected", selected.len()));
        ui.separator();

        self.species_row(ui, &selected);
        self.radius_row(ui, &selected);
        self.planted_row(ui, &selected);
        if let [(id, plant)] = selected.as_slice() {
            self.position_rows(ui, *id, plant);
        }
        self.watering_rows(ui, &selected);

        ui.separator();
        if ui.button("Delete").clicked() {
            self.delete_selected();
        }
    }

    /// Species: a discrete change, one undo step each.
    fn species_row(&mut self, ui: &mut Ui, selected: &[(PlantId, Plant)]) {
        let first = &selected[0].1; // the caller guarantees a non-empty selection
        let mixed = selected.iter().any(|(_, p)| p.species() != first.species());
        let mut chosen = None;
        egui::ComboBox::from_label("Species")
            .selected_text(if mixed {
                "Mixed"
            } else {
                first.species().name()
            })
            .show_ui(ui, |ui| {
                for species in Species::ALL {
                    let checked = !mixed && first.species() == species;
                    if ui.selectable_label(checked, species.name()).clicked() {
                        chosen = Some(species);
                    }
                }
            });
        if let Some(species) = chosen {
            let verb = format!("Set species to {} for", species.name());
            self.commit_selected(&verb, move |p| p.with_species(species));
        }

        if !mixed {
            let info = first.species().info();
            ui.weak(format!(
                "{} · {} · harvest in ~{} days",
                info.sun.label(),
                info.water.label(),
                info.days_to_maturity
            ));
            if !info.note.is_empty() {
                ui.weak(info.note);
            }
        }
    }

    /// Radius: live preview, merged into one undo step per drag.
    fn radius_row(&mut self, ui: &mut Ui, selected: &[(PlantId, Plant)]) {
        let first = &selected[0].1;
        let mixed = selected
            .iter()
            .any(|(_, p)| (p.size() - first.size()).abs() > 0.01);
        let mut radius = first.size();
        let mut response = ui.add(
            DragValue::new(&mut radius)
                .prefix("Radius ")
                .suffix(" mm")
                .range(5.0..=500.0),
        );
        if mixed {
            response =
                response.on_hover_text("Mixed radii: editing sets them all to the same value");
        }
        if response.changed() {
            let edits = self.changes(&self.selected, |p| p.with_size(radius));
            let label = format!("Resized {}", n_plants(selected.len()));
            self.commit_prop(PropField::Radius, label, edits);
        }
        if response.drag_stopped() || response.lost_focus() {
            self.open_prop = None;
        }
    }

    /// Planting date for the whole selection. Shows the first plant's date if they differ.
    fn planted_row(&mut self, ui: &mut Ui, selected: &[(PlantId, Plant)]) {
        let mut planted = selected[0].1.planted();
        let changed = ui
            .horizontal(|ui| {
                ui.label("Planted");
                ui.add(
                    egui_extras::DatePickerButton::new(&mut planted)
                        .id_salt("planted")
                        .calendar_week(false),
                )
                .changed()
            })
            .inner;
        if changed {
            self.commit_selected("Changed planting date of", move |p| p.with_planted(planted));
        }
        if let [(_, plant)] = selected {
            ui.weak(format!(
                "Growth {:.0} % on {}",
                100.0 * plant.growth(self.date),
                self.date
            ));
        }
    }

    /// Position: only meaningful for a single plant.
    fn position_rows(&mut self, ui: &mut Ui, id: PlantId, plant: &Plant) {
        let bed = self.beet.bounds();
        let mut pos = plant.pos();
        let rx = ui.add(
            DragValue::new(&mut pos.x)
                .prefix("X ")
                .suffix(" mm")
                .range(bed.min.x..=bed.max.x),
        );
        let ry = ui.add(
            DragValue::new(&mut pos.y)
                .prefix("Y ")
                .suffix(" mm")
                .range(bed.min.y..=bed.max.y),
        );
        if rx.changed() || ry.changed() {
            let field = if rx.changed() {
                PropField::X
            } else {
                PropField::Y
            };
            self.commit_prop(
                field,
                format!("Moved {} #{id}", plant.name()),
                vec![Edit::Insert(id, plant.with_pos(pos))],
            );
        }
        if rx.drag_stopped() || rx.lost_focus() || ry.drag_stopped() || ry.lost_focus() {
            self.open_prop = None;
        }
    }

    fn watering_rows(&mut self, ui: &mut Ui, selected: &[(PlantId, Plant)]) {
        let hint = "Sets the last watered date to the viewed date";
        if ui.button("Watered today").on_hover_text(hint).clicked() {
            let ids: Vec<PlantId> = selected.iter().map(|(id, _)| *id).collect();
            self.mark_watered(&ids);
        }
        if let [(_, plant)] = selected {
            ui.weak(format!("Last watered {}", plant.watered()));
        }
    }
}
