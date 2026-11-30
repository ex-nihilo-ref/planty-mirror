mod actions;
mod clipboard;
mod draw;
mod gesture;
mod overlay;
mod panels;
mod plant_list;
mod profile;
mod properties;
mod robot;
mod season_strip;
mod summary;
mod todo;

use egui::{
    Align2, Color32, CursorIcon, DragAndDrop, FontId, Key, KeyboardShortcut, Modifiers, Sense,
};
use egui::{Panel, PointerButton, Pos2, Rect, Vec2};
use planty_protocol::{MACHINE, PlantId};

use crate::activity::{ActivityLog, n_plants};
use crate::app::plant_list::PlantList;
use crate::app::{gesture::Gesture, properties::PropField, robot::RobotPanel};
use crate::beet::Beet;
use crate::camera::Camera;
use crate::edit::Edit;
use crate::history::History;
use crate::plant::{Plant, paint_icon};
use crate::ruler;
use crate::season::Lifespan;
use crate::species::{Category, Species};
use crate::theme::Theme;
use crate::time::{self, Date, today};
use crate::tool::{GridOptions, PlantBrush, Tool};

const APP_NAME: &str = "Open Garden";
const VERSION_PERSON: &str = "Arthur Fallowfield";

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)]
pub struct OpenGarden {
    camera: Camera,
    beet: Beet,
    #[serde(skip)]
    cursor: Option<Pos2>,
    #[serde(skip)]
    selected: Vec<PlantId>,
    #[serde(skip)]
    history: History,

    brush: PlantBrush,
    #[serde(skip)]
    tool: Tool,
    #[serde(skip)]
    gesture: Gesture,
    grid: GridOptions,
    #[serde(skip)]
    open_prop: Option<PropField>,
    #[serde(skip)]
    hover: Option<Pos2>,

    #[serde(skip)]
    log: ActivityLog,
    show_log: bool,

    robot: RobotPanel,
    #[serde(skip)]
    palette_filter: Option<Category>,

    #[serde(skip)]
    date: Date,
    season_only: bool,
    #[serde(skip)]
    timelapse: bool,
    #[serde(skip)]
    timelapse_days: f32,

    show_garden_panel: bool,
    show_robot_panel: bool,
    show_grid: bool,
    snap: bool,
    show_season_strip: bool,

    #[serde(skip)]
    plant_list: plant_list::PlantList,
    #[serde(skip)]
    hover_span: Option<Lifespan>,
}

impl Default for OpenGarden {
    fn default() -> Self {
        #[allow(clippy::cast_precision_loss)]
        let mut beet = Beet::new(
            Pos2::new(100f32, 100f32),
            Vec2::new(MACHINE.x_max as f32, MACHINE.y_max as f32),
        );
        let date = today();
        beet.generate_demo_plants(date);
        Self {
            camera: Camera::default(),
            beet,
            cursor: None,
            selected: vec![],
            history: History::default(),
            brush: PlantBrush::default(),
            tool: Tool::default(),
            gesture: Gesture::default(),
            grid: GridOptions::default(),
            open_prop: None,
            hover: None,
            log: ActivityLog::default(),
            show_log: true,
            robot: RobotPanel::default(),
            palette_filter: None,
            date,
            season_only: false,
            timelapse: false,
            timelapse_days: 0.0,
            show_garden_panel: true,
            show_robot_panel: true,
            show_grid: true,
            snap: false,
            plant_list: PlantList::default(),
            show_season_strip: true,
            hover_span: None,
        }
    }
}

impl OpenGarden {
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            OpenGarden::default()
        }
    }

    fn grid_input(&mut self, response: &egui::Response) {
        let pointer = response
            .interact_pointer_pos()
            .map(|p| self.snapped(self.camera.screen_to_world(p)));
        let press = response
            .ctx
            .input(|i| i.pointer.press_origin())
            .map(|p| self.snapped(self.camera.screen_to_world(p)));

        if response.drag_started_by(PointerButton::Primary)
            && let Some(anchor) = press
        {
            self.gesture = Gesture::Grid {
                anchor,
                rect: Rect::from_two_pos(anchor, anchor),
            };
        }
        if response.dragged_by(PointerButton::Primary)
            && let Some(now) = pointer
            && let Gesture::Grid { anchor, .. } = self.gesture
        {
            self.gesture = Gesture::Grid {
                anchor,
                rect: Rect::from_two_pos(anchor, now),
            };
        }
        if response.drag_stopped_by(PointerButton::Primary)
            && let Gesture::Grid { rect, .. } = std::mem::take(&mut self.gesture)
        {
            self.commit_grid(rect);
        }
    }

    fn select_input(&mut self, response: &egui::Response) {
        let extend = response.ctx.input(|i| i.modifiers.shift);
        let copy = response.ctx.input(|i| i.modifiers.alt);

        let pointer = response
            .interact_pointer_pos()
            .map(|p| self.camera.screen_to_world(p));
        let press = response
            .ctx
            .input(|i| i.pointer.press_origin())
            .map(|p| self.camera.screen_to_world(p));

        if response.clicked()
            && let Some(pos) = pointer
        {
            self.select_at(pos, extend);
        }

        if response.drag_started_by(PointerButton::Primary)
            && let Some(anchor) = press
        {
            self.gesture = if let Some(id) = self.plant_at(anchor) {
                // Dragging an unselected plant selects it first.
                if !self.selected.contains(&id) {
                    if !extend {
                        self.selected.clear();
                    }
                    self.selected.push(id);
                }
                Gesture::Move {
                    anchor,
                    delta: Vec2::ZERO,
                    copy,
                }
            } else {
                Gesture::Box {
                    anchor,
                    rect: Rect::from_two_pos(anchor, anchor),
                }
            };
        }

        if response.dragged_by(PointerButton::Primary)
            && let Some(now) = pointer
        {
            self.gesture = match self.gesture {
                Gesture::Box { anchor, .. } => Gesture::Box {
                    anchor,
                    rect: Rect::from_two_pos(anchor, now),
                },
                Gesture::Move { anchor, .. } => Gesture::Move {
                    anchor,
                    delta: self.clamp_delta(self.snapped_delta(anchor, now - anchor)),
                    copy,
                },
                other @ (Gesture::Grid { .. } | Gesture::None) => other,
            };
        }

        if response.drag_stopped_by(PointerButton::Primary) {
            match std::mem::take(&mut self.gesture) {
                Gesture::Box { rect, .. } => self.select_in_rect(rect, extend),
                Gesture::Move { delta, copy, .. } => {
                    if copy {
                        self.commit_duplicate(delta);
                    } else {
                        self.commit_move(delta);
                    }
                }
                Gesture::Grid { .. } | Gesture::None => {}
            }
        }
    }

    fn plant_at(&self, pos: Pos2) -> Option<PlantId> {
        self.beet
            .plants()
            .iter()
            .filter(|(_, p)| p.touches(pos))
            .min_by(|(_, a), (_, b)| a.pos().distance(pos).total_cmp(&b.pos().distance(pos)))
            .map(|(id, _)| *id)
    }

    fn select_at(&mut self, pos: Pos2, extend: bool) {
        let hit = self.plant_at(pos);
        if !extend {
            self.selected.clear();
        }
        if let Some(id) = hit {
            if let Some(i) = self.selected.iter().position(|s| *s == id) {
                self.selected.remove(i);
            } else {
                self.selected.push(id);
            }
        }
    }

    fn select_in_rect(&mut self, rect: Rect, extend: bool) {
        if !extend {
            self.selected.clear();
        }
        for (id, plant) in self.beet.plants() {
            if rect.contains(plant.pos()) && !self.selected.contains(id) {
                self.selected.push(*id);
            }
        }
    }

    fn plant_input(&mut self, response: &egui::Response) {
        if response.clicked()
            && let Some(screen) = response.interact_pointer_pos()
        {
            let pos = self.snapped(self.camera.screen_to_world(screen));
            self.place_plant(self.brush.species, self.brush.radius, pos);
        }
    }

    fn palette_tile(&mut self, ui: &mut egui::Ui, species: Species) {
        let month = time::month(self.date);
        let in_season = species.info().sow.contains(month);
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(72.0, 84.0), Sense::click_and_drag());
        if response.hovered() {
            self.hover_span = Some(Lifespan::new(species, self.date));
        }
        let selected =
            matches!(self.tool, Tool::Plant | Tool::Grid) && self.brush.species == species;

        if ui.is_rect_visible(rect) {
            let visuals = ui.visuals();
            let fill = if selected {
                visuals.selection.bg_fill
            } else if response.hovered() {
                visuals.widgets.hovered.bg_fill
            } else {
                visuals.widgets.inactive.weak_bg_fill
            };
            let painter = ui.painter();
            painter.rect_filled(rect, 6.0, fill);
            paint_icon(
                painter,
                rect.center_top() + Vec2::new(0.0, 32.0),
                24.0,
                species,
            );
            painter.text(
                rect.center_bottom() - Vec2 { x: 0.0, y: 6.0 },
                Align2::CENTER_BOTTOM,
                species.name(),
                FontId::proportional(12.0),
                visuals.text_color(),
            );
            if in_season {
                painter.circle_filled(
                    rect.right_top() + Vec2::new(-9.0, 9.0),
                    4.0,
                    Color32::from_rgb(60, 160, 70),
                );
            } else {
                painter.rect_filled(rect, 6.0, visuals.panel_fill.gamma_multiply(0.6)); // dim
            }
        }

        let info = species.info();
        let response = response.on_hover_ui(|ui| {
            ui.strong(info.name);
            ui.label(format!(
                "Spacing {} mm · harvest in ~{} days",
                info.spacing_mm, info.days_to_maturity
            ));
            ui.label(format!("{} · {}", info.sun.label(), info.water.label()));
            info.sow.show(ui, month);
            if !info.note.is_empty() {
                ui.weak(info.note);
            }
            ui.separator();
            ui.weak("Click to select, drag into the bed");
        });

        if response.drag_started() {
            DragAndDrop::set_payload(ui.ctx(), species);
        } else if response.clicked() {
            self.arm_brush(species);
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        for tool in Tool::ALL {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, tool.key())) {
                self.tool = tool;
            }
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if !matches!(self.gesture, Gesture::None) {
                self.gesture = Gesture::None;
            } else if self.tool == Tool::Select {
                self.selected.clear();
            } else {
                self.tool = Tool::Select;
            }
        }

        let undo = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
        let redo_a = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
        let redo_b = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
        let delete = KeyboardShortcut::new(Modifiers::NONE, Key::Delete);
        let duplicate = KeyboardShortcut::new(Modifiers::COMMAND, Key::D);
        let select_all = KeyboardShortcut::new(Modifiers::COMMAND, Key::A);

        if ctx.input_mut(|i| i.consume_shortcut(&duplicate)) {
            self.duplicate_selected();
        }
        if ctx.input_mut(|i| i.consume_shortcut(&select_all)) {
            self.select_all();
        }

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

    fn handle_drop(&mut self, response: &egui::Response) {
        let ctx = &response.ctx;
        let Some(species) = DragAndDrop::payload::<Species>(ctx).map(|s| *s) else {
            return;
        };
        if !ctx.input(|i| i.pointer.any_released()) || !response.contains_pointer() {
            return;
        }
        if let Some(screen) = ctx.pointer_latest_pos() {
            let pos = self.snapped(self.camera.screen_to_world(screen));
            self.place_plant(species, species.radius(), pos);
        }
    }

    fn central_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading(APP_NAME);
            ui.add_space(16.0);
            self.date_bar(ui);
        });

        self.toolbar(ui);
        self.handle_shortcuts(ui.ctx());

        let (response, painter) =
            ui.allocate_painter(ui.available_size_before_wrap(), Sense::click_and_drag());

        let space_held =
            !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_down(Key::Space));
        let primary_pans = self.tool == Tool::Pan || space_held;

        self.camera.update(ui, &response, primary_pans);
        self.robot.advance(ui.ctx());
        self.hover = response.hover_pos().map(|p| self.camera.screen_to_world(p));
        self.draw_origin(&painter, &response);
        self.handle_input(&response, primary_pans);
        self.handle_drop(&response);

        let theme = Theme::new(ui.visuals());
        self.beet.draw_soil(&painter, &self.camera);
        if self.show_grid {
            ruler::draw_grid(&painter, &self.camera, self.beet.bounds(), &theme);
        }
        self.beet.draw(
            &painter,
            &response,
            &self.camera,
            &self.selected,
            self.date,
            &theme,
        );
        self.robot.draw(
            &painter,
            &self.camera,
            &self.beet,
            response.ctx.input(|i| i.time),
            &theme,
        );
        self.draw_brush_preview(&painter, &response, primary_pans, &theme);
        self.draw_gesture(&painter);
        ruler::draw_scale_bar(&painter, &self.camera, &theme);
        self.draw_cursor(&painter);
        self.draw_viewport_border(&painter, &response);
        self.draw_log_overlay(ui.ctx(), response.rect);

        if response.hovered() {
            let icon = match (primary_pans, response.dragged()) {
                (true, true) => CursorIcon::Grabbing,
                (true, false) => CursorIcon::Grab,
                (false, _) => self.tool.cursor(),
            };
            ui.ctx().set_cursor_icon(icon);
        }
    }

    fn insert_copies(&mut self, verb: &str, plants: Vec<Plant>) {
        if plants.is_empty() {
            return;
        }
        let label = format!("{verb} {}", n_plants(plants.len()));
        let mut ids = Vec::with_capacity(plants.len());
        let mut edits = Vec::with_capacity(plants.len());
        for plant in plants {
            let id = self.beet.alloc_id();
            ids.push(id);
            edits.push(Edit::Insert(id, plant.with_planted(self.date)));
        }
        self.commit(label, Edit::Batch(edits));
        self.selected = ids;
    }

    fn commit_duplicate(&mut self, delta: Vec2) {
        if delta == Vec2::ZERO {
            return;
        }
        let copies = self
            .selected_plants()
            .into_iter()
            .map(|p| p.moved_by(delta))
            .collect();
        self.insert_copies("Duplicated", copies);
    }

    fn duplicate_selected(&mut self) {
        const OFFSET: Vec2 = Vec2::new(100.0, 100.0);
        let mut delta = self.clamp_delta(OFFSET);
        if delta == Vec2::ZERO {
            delta = self.clamp_delta(-OFFSET); // selection is at the bottom-right edge
        }
        // If both are zero the copy lands exactly on top, which is acceptable.
        let copies = self
            .selected_plants()
            .into_iter()
            .map(|p| p.moved_by(delta))
            .collect();
        self.insert_copies("Duplicated", copies);
    }

    fn select_all(&mut self) {
        self.selected = self.beet.plants().keys().copied().collect();
    }
}

impl eframe::App for OpenGarden {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.show_season_strip {
            self.hover_span = None;
        }
        if self.timelapse {
            self.timelapse_days += ui.ctx().input(|i| i.stable_dt) * 10.0; // 10 days per second
            let whole = self.timelapse_days.floor();
            self.timelapse_days -= whole;
            #[allow(clippy::cast_possible_truncation)]
            self.shift_date(whole as i32);
            ui.ctx().request_repaint();
        }

        self.handle_clipboard(ui.ctx());
        Panel::top("top_panel").show(ui, |ui| {
            self.header(ui);
        });

        Panel::bottom("bottom_panel").show(ui, |ui| {
            self.footer(ui);
        });

        Panel::bottom("palette").show(ui, |ui| {
            self.palette(ui);
        });

        if self.show_season_strip {
            Panel::bottom("season_strip")
                .resizable(false)
                .show(ui, |ui| self.season_strip(ui));
        }

        if self.show_garden_panel {
            Panel::left("garden_panel")
                .resizable(true)
                .default_size(280.0)
                .size_range(220.0..=500.0)
                .show(ui, |ui| {
                    self.garden_panel(ui);
                });
        }

        if self.show_robot_panel {
            Panel::right("robot_panel")
                .resizable(true)
                .default_size(320.0)
                .size_range(260.0..=560.0)
                .show(ui, |ui| {
                    self.robot_panel(ui);
                });
        }

        egui::CentralPanel::default().show(ui, |ui| {
            self.central_panel(ui);
        });
    }
}

#[cfg(test)]
mod tests {
    use egui::vec2;

    use super::*;
    use crate::app::actions::clamp_shift;

    #[test]
    fn clamp_shift_keeps_plants_in_bed() {
        let bed = Rect::from_min_size(Pos2::ZERO, vec2(100., 100.));
        let positions = [Pos2::new(90., 10.), Pos2::new(50., 50.)];
        let d = clamp_shift(bed, positions.into_iter(), vec2(50., -50.));
        assert_eq!(d, vec2(10., -10.));
    }
}
