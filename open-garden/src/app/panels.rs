use egui::{Align, Layout, ScrollArea, Vec2};

use crate::app::plant_list::ListAction;
use crate::app::summary::Summary;
use crate::app::todo::Todo;
use crate::app::{OpenGarden, VERSION_PERSON};
use crate::beet::Beet;
use crate::edit::Edit;
use crate::species::{Category, Species};
use crate::time;
use crate::tool::Tool;

impl OpenGarden {
    pub(crate) fn header(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            let is_web = cfg!(target_arch = "wasm32");
            ui.menu_button("File", |ui| {
                if !is_web && ui.button("Quit").clicked() {
                    ui.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                let undo_text = self
                    .history
                    .undo_label()
                    .map_or_else(|| "Undo".to_owned(), |l| format!("Undo {l}"));
                let redo_text = self
                    .history
                    .redo_label()
                    .map_or_else(|| "Redo".to_owned(), |l| format!("Redo {l}"));

                if ui
                    .add_enabled(self.history.can_undo(), egui::Button::new(undo_text))
                    .clicked()
                {
                    self.undo();
                }
                if ui
                    .add_enabled(self.history.can_redo(), egui::Button::new(redo_text))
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
            });
            ui.menu_button("Edit", |ui| {
                let has_selection = !self.selected.is_empty();
                if ui
                    .add_enabled(has_selection, egui::Button::new("Duplicate (Ctrl+D)"))
                    .clicked()
                {
                    self.duplicate_selected();
                }
                if ui
                    .add_enabled(has_selection, egui::Button::new("Delete"))
                    .clicked()
                {
                    self.delete_selected();
                }
                if ui.button("Select all (Ctrl+A)").clicked() {
                    self.select_all();
                }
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
                ui.separator();
                ui.checkbox(&mut self.show_garden_panel, "Garden panel");
                ui.checkbox(&mut self.show_robot_panel, "Robot panel");
                ui.checkbox(&mut self.show_grid, "Grid");
                ui.checkbox(&mut self.show_season_strip, "Season strip");
            });
            ui.add_space(16.0);

            ui.with_layout(Layout::bottom_up(Align::RIGHT), |ui| {
                egui::widgets::global_theme_preference_buttons(ui);
            });
        });
    }

    pub(crate) fn footer(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.label(format!(
                "Open Garden version {} ({}) | part of ",
                env!("CARGO_PKG_VERSION"),
                VERSION_PERSON,
            ));
            ui.hyperlink_to("Planty", "https://gitlab.com/ex_nihilo/planty");
            ui.label("!");

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                egui::warn_if_debug_build(ui);
                if let Some(pos) = self.cursor {
                    ui.label(format!("x={:.0}mm y={:.0}mm", pos.x, pos.y));
                }
            });
        });
    }

    pub(crate) fn robot_panel(&mut self, ui: &mut egui::Ui) {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.heading("Robot");
                if let Some(line) = self.robot.ui(ui, &self.beet, &self.selected, self.date) {
                    self.log.push(line);
                }
                let ids = self.robot.watered_plants();
                if !ids.is_empty()
                    && ui
                        .button("Mark route as watered")
                        .on_hover_text(
                            "Sets the last watered date of these plants to the viewed date",
                        )
                        .clicked()
                {
                    self.mark_watered(&ids);
                }
            });
    }

    pub(crate) fn garden_panel(&mut self, ui: &mut egui::Ui) {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut action = None;
                egui::CollapsingHeader::new("Properties")
                    .default_open(true)
                    .show(ui, |ui| self.properties_ui(ui));
                egui::CollapsingHeader::new("To do")
                    .default_open(true)
                    .show(ui, |ui| {
                        let armed = matches!(self.tool, Tool::Plant | Tool::Grid)
                            .then_some(self.brush.species);
                        action = Todo::new(&self.beet, self.date).ui(ui, self.date, armed);
                    });
                egui::CollapsingHeader::new("Summary")
                    .default_open(true)
                    .show(ui, |ui| {
                        Summary::new(&self.beet, self.date).ui(ui, self.date)
                    });
                ui.separator();

                egui::CollapsingHeader::new(format!("Plants ({})", self.beet.plants().len()))
                    .id_salt("plants")
                    .default_open(true)
                    .show(ui, |ui| {
                        let from_list =
                            self.plant_list
                                .ui(ui, &self.beet, &self.selected, self.date);
                        action = action.take().or(from_list);
                    });
                if let Some(action) = action {
                    if matches!(action, ListAction::Hover(_)) {
                        ui.ctx().request_repaint(); // the strip shows it on the next frame
                    }
                    let shift = ui.input(|i| i.modifiers.shift);
                    self.apply_list_action(action, shift);
                }
            });
    }

    pub(crate) fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for tool in Tool::ALL {
                ui.selectable_value(&mut self.tool, tool, tool.label());
            }
            ui.separator();
            ui.checkbox(&mut self.snap, "Snap")
                .on_hover_text("Snap placing and moving to the grid lines");

            ui.separator();
            if matches!(self.tool, Tool::Plant | Tool::Grid) {
                ui.label(self.brush.species.name());
                ui.add(
                    egui::DragValue::new(&mut self.brush.radius)
                        .prefix("Radius ")
                        .range(5.0..=500.0)
                        .suffix(" mm"),
                );
                ui.separator();
            }

            if self.tool == Tool::Grid {
                ui.add(
                    egui::DragValue::new(&mut self.grid.spacing.x)
                        .prefix("Spacing ")
                        .range(10.0..=2000.0)
                        .suffix(" mm"),
                );
                if ui
                    .small_button("= 2r")
                    .on_hover_text("Set spacing to the plant diameter")
                    .clicked()
                {
                    self.grid.spacing = Vec2::splat(2.0 * self.brush.radius);
                }
                ui.add(
                    egui::DragValue::new(&mut self.grid.spacing.y)
                        .prefix("x ")
                        .range(10.0..=2000.0)
                        .suffix(" mm"),
                );
                ui.checkbox(&mut self.grid.stagger, "Stagger");
                ui.checkbox(&mut self.grid.skip_occupied, "Skip occupied");
                if ui
                    .button("Fill bed")
                    .on_hover_text("Fill the whole bed")
                    .clicked()
                {
                    self.commit_grid(self.beet.bounds());
                }
                ui.separator();
            }

            if ui.button("Restore Demo plants").clicked() {
                let mut demo = Beet::new(self.beet.origin(), self.beet.bounds().size());
                demo.generate_demo_plants(self.date);
                self.commit("Restored demo garden", Edit::Replace(Box::new(demo)));
            }
            ui.separator();
            ui.toggle_value(&mut self.show_log, "Log");
        });
    }

    pub(crate) fn palette(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let month = time::month(self.date);
            ui.checkbox(&mut self.season_only, "In season")
                .on_hover_text("Only what can be sown or planted out in the selected month");

            let current = self.palette_filter.map_or("All", Category::label);
            egui::ComboBox::from_id_salt("palette_filter")
                .selected_text(current)
                .width(110.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.palette_filter, None, "All");
                    for category in Category::ALL {
                        ui.selectable_value(
                            &mut self.palette_filter,
                            Some(category),
                            category.label(),
                        );
                    }
                });
            ui.separator();

            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    for species in Species::ALL {
                        if self.palette_filter.is_none_or(|c| c == species.category())
                            && (!self.season_only || species.info().sow.contains(month))
                        {
                            self.palette_tile(ui, species);
                        }
                    }
                });
            });
        });
    }

    pub(crate) fn date_bar(&mut self, ui: &mut egui::Ui) {
        let before = self.date;
        if ui
            .small_button("◀")
            .on_hover_text("One week back")
            .clicked()
        {
            self.shift_date(-7);
        }
        ui.add(
            egui_extras::DatePickerButton::new(&mut self.date)
                .id_salt("garden_date")
                .calendar_week(false)
                .start_end_years(2020..=2040),
        );
        if ui
            .small_button("▶")
            .on_hover_text("One week ahead")
            .clicked()
        {
            self.shift_date(7);
        }
        if ui.small_button("Today").clicked() {
            self.date = time::today();
        }
        ui.toggle_value(&mut self.timelapse, "Time-lapse");
        if self.date != before {
            self.robot.clear(); // the route depends on how tall the plants are. Make `clear` pub(crate).
        }
    }
}
