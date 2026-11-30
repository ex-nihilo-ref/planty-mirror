use planty_protocol::PlantId;

use crate::activity::n_plants;
use crate::app::OpenGarden;
use crate::edit::Edit;
use crate::plant::Plant;
use crate::species::Species;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PropField {
    Radius,
    X,
    Y,
}

impl OpenGarden {
    pub(crate) fn properties_ui(&mut self, ui: &mut egui::Ui) {
        // Snapshot, so no borrow of `self` is held while we commit edits below.
        let selected: Vec<(PlantId, Plant)> = self
            .selected
            .iter()
            .filter_map(|id| self.beet.plants().get(id).map(|p| (*id, p.clone())))
            .collect();
        let Some((_, first)) = selected.first() else {
            ui.label("Nothing selected.");
            return;
        };
        ui.label(format!("{} selected", selected.len()));
        ui.separator();

        // Species: a discrete change, one undo step each.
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
            let edits: Vec<Edit> = selected
                .iter()
                .map(|(id, p)| Edit::Insert(*id, p.with_species(species)))
                .collect();
            self.commit(
                format!("Changed {} to {}", n_plants(selected.len()), species.name()),
                Edit::Batch(edits),
            );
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

        // Radius: live preview, merged into one undo step per drag.
        let mixed_radius = selected
            .iter()
            .any(|(_, p)| (p.size() - first.size()).abs() > 0.01);
        let mut radius = first.size();
        let mut response = ui.add(
            egui::DragValue::new(&mut radius)
                .prefix("Radius ")
                .suffix(" mm")
                .range(5.0..=500.0),
        );
        if mixed_radius {
            response =
                response.on_hover_text("Mixed radii: editing sets them all to the same value");
        }
        if response.changed() {
            let edits: Vec<Edit> = selected
                .iter()
                .map(|(id, p)| Edit::Insert(*id, p.with_size(radius)))
                .collect();
            self.commit_prop(
                PropField::Radius,
                format!("Resized {}", n_plants(selected.len())),
                edits,
            );
        }
        if response.drag_stopped() || response.lost_focus() {
            self.open_prop = None;
        }

        // Position: only meaningful for a single plant.
        if let [(id, plant)] = selected.as_slice() {
            let mut planted = plant.planted();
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
                self.commit(
                    "Changed planting date",
                    Edit::Insert(*id, plant.with_planted(planted)),
                );
            }
            ui.weak(format!(
                "Growth {:.0} % on {}",
                100.0 * plant.growth(self.date),
                self.date
            ));

            let bed = self.beet.bounds();
            let mut pos = plant.pos();
            let rx = ui.add(
                egui::DragValue::new(&mut pos.x)
                    .prefix("X ")
                    .suffix(" mm")
                    .range(bed.min.x..=bed.max.x),
            );
            let ry = ui.add(
                egui::DragValue::new(&mut pos.y)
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
                    vec![Edit::Insert(*id, plant.with_pos(pos))],
                );
            }
            if rx.drag_stopped() || rx.lost_focus() || ry.drag_stopped() || ry.lost_focus() {
                self.open_prop = None;
            }
        }

        ui.separator();
        if ui.button("Delete").clicked() {
            self.delete_selected();
        }
        ui.separator();
        let ids: Vec<PlantId> = selected.iter().map(|(id, _)| *id).collect();
        if ui
            .button("Watered today")
            .on_hover_text("Sets the last watered date to the viewed date")
            .clicked()
        {
            self.mark_watered(&ids);
        }
        if let [(_, plant)] = selected.as_slice() {
            ui.weak(format!("Last watered {}", plant.watered()));
        }
    }
}
