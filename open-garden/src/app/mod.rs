mod clipboard;
mod gesture;
mod overlay;
mod panels;
mod properties;
mod robot;

use egui::{
    Align2, Color32, CursorIcon, DragAndDrop, FontId, Key, KeyboardShortcut, Modifiers, Sense,
    Stroke,
};
use egui::{Panel, PointerButton, Pos2, Rect, Vec2};
use planty_protocol::Command;
use planty_protocol::PlantId;

use crate::activity::{ActivityLog, n_plants};
use crate::app::gesture::Gesture;
use crate::app::properties::PropField;
use crate::app::robot::RobotPanel;
use crate::beet::Beet;
use crate::camera::Camera;
use crate::edit::Edit;
use crate::grid::grid_points;
use crate::history::History;
use crate::plant::{Plant, paint_icon};
use crate::species::{Category, Species};
use crate::tool::GridOptions;
use crate::tool::PlantBrush;
use crate::tool::Tool;

const APP_NAME: &str = "Open Garden";
const VERSION_PERSON: &str = "Arthur Fallowfield";

pub const MAX_POINTS: usize = 2000;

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

    fn commit(&mut self, label: impl Into<String>, edit: Edit) {
        self.open_prop = None;
        if let Some(inverse) = self.beet.apply(edit) {
            let label = label.into();
            self.log.push(label.clone());
            self.history.record(label, inverse);
            self.after_edit();
        }
    }

    fn undo(&mut self) {
        self.open_prop = None;
        if let Some(label) = self.history.undo(&mut self.beet) {
            self.log.push(format!("Undo: {label}"));
            self.after_edit();
        }
    }

    fn redo(&mut self) {
        self.open_prop = None;
        if let Some(label) = self.history.redo(&mut self.beet) {
            self.log.push(format!("Redo: {label}"));
            self.after_edit();
        }
    }

    fn grid_input(&mut self, response: &egui::Response) {
        let pointer = response
            .interact_pointer_pos()
            .map(|p| self.camera.screen_to_world(p));
        let press = response
            .ctx
            .input(|i| i.pointer.press_origin())
            .map(|p| self.camera.screen_to_world(p));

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
                    delta: self.clamp_delta(now - anchor),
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

    fn commit_prop(&mut self, field: PropField, label: String, edits: Vec<Edit>) {
        let merge = self.open_prop == Some(field);
        if let Some(inverse) = self.beet.apply(Edit::Batch(edits)) {
            if merge {
                self.history.invalidate_redo();
            } else {
                self.log.push(label.clone());
                self.history.record(label, inverse);
            }
            self.open_prop = Some(field);
            self.after_edit();
        }
    }

    fn after_edit(&mut self) {
        let plants = &self.beet.plants();
        self.selected.retain(|id| plants.contains_key(id));
        self.robot.clear();
    }

    fn delete_selected(&mut self) {
        let edits: Vec<Edit> = self.selected.iter().map(|id| Edit::Remove(*id)).collect();
        if !edits.is_empty() {
            let n = edits.len();
            self.commit(format!("Deleted {}", n_plants(n)), Edit::Batch(edits));
        }
    }

    /// Where plants would go for `area` (clipped to the bed). `None` = too many.
    fn grid_positions(&self, area: Rect) -> Option<Vec<Pos2>> {
        let area = area.intersect(self.beet.bounds());
        let radius = self.brush.radius;
        let mut points = grid_points(area, self.grid.spacing, radius, self.grid.stagger)?;
        if self.grid.skip_occupied {
            points.retain(|p| {
                !self
                    .beet
                    .plants()
                    .values()
                    .any(|o| o.pos().distance(*p) < o.size() + radius)
            });
        }
        Some(points)
    }

    fn commit_grid(&mut self, area: Rect) {
        let Some(points) = self.grid_positions(area) else {
            return;
        };
        if points.is_empty() {
            return;
        }
        let (species, radius) = (self.brush.species, self.brush.radius);
        let mut edits = Vec::with_capacity(points.len());
        let mut ids = Vec::with_capacity(points.len());
        for pos in points {
            let id = self.beet.alloc_id();
            ids.push(id);
            edits.push(Edit::Insert(id, Plant::new(species, pos, radius)));
        }
        let n = edits.len();
        self.commit(format!("Grid: {n} {}", species.name()), Edit::Batch(edits));
        self.selected = ids; // in snake order, so "Generate Path" gives a sensible route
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

    fn commit_move(&mut self, delta: Vec2) {
        if delta == Vec2::ZERO {
            return;
        }
        let edits: Vec<Edit> = self
            .selected
            .iter()
            .filter_map(|id| {
                self.beet
                    .plants()
                    .get(id)
                    .map(|p| Edit::Insert(*id, p.moved_by(delta)))
            })
            .collect();
        if !edits.is_empty() {
            let n = edits.len();
            self.commit(format!("Moved {}", n_plants(n)), Edit::Batch(edits));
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

    fn place_plant(&mut self, species: Species, radius: f32, pos: Pos2) {
        if !self.beet.bounds().contains(pos) {
            return;
        }
        let id = self.beet.alloc_id();
        self.commit(
            format!("Planted {}", species.name()),
            Edit::Insert(id, Plant::new(species, pos, radius)),
        );
        self.selected = vec![id];
    }

    fn plant_input(&mut self, response: &egui::Response) {
        if response.clicked()
            && let Some(screen) = response.interact_pointer_pos()
        {
            let pos = self.camera.screen_to_world(screen);
            self.place_plant(self.brush.species, self.brush.radius, pos);
        }
    }

    fn palette_tile(&mut self, ui: &mut egui::Ui, species: Species) {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(72.0, 84.0), Sense::click_and_drag());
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
        }

        let info = species.info();
        let response = response.on_hover_ui(|ui| {
            ui.strong(info.name);
            ui.label(format!(
                "Spacing {} mm · harvest in ~{} days",
                info.spacing_mm, info.days_to_maturity
            ));
            ui.label(format!("{} · {}", info.sun.label(), info.water.label()));
            if !info.note.is_empty() {
                ui.weak(info.note);
            }
            ui.separator();
            ui.weak("Click to select, drag into the bed");
        });

        if response.drag_started() {
            DragAndDrop::set_payload(ui.ctx(), species);
        } else if response.clicked() {
            self.brush.select(species);
            self.grid.spacing = Vec2::splat(species.spacing());
            if self.tool != Tool::Grid {
                self.tool = Tool::Plant;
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
            let pos = self.camera.screen_to_world(screen);
            self.place_plant(species, species.radius(), pos);
        }
    }

    /// What would be placed right now: a dragged tile, or the Plant tool's brush.
    fn pending_plant(&self, ctx: &egui::Context, primary_pans: bool) -> Option<(Species, f32)> {
        if let Some(species) = DragAndDrop::payload::<Species>(ctx) {
            return Some((*species, species.radius()));
        }
        (self.tool == Tool::Plant && !primary_pans)
            .then_some((self.brush.species, self.brush.radius))
    }

    fn draw_brush_preview(
        &self,
        painter: &egui::Painter,
        response: &egui::Response,
        primary_pans: bool,
    ) {
        let ctx = &response.ctx;
        let Some((species, radius)) = self.pending_plant(ctx, primary_pans) else {
            return;
        };
        let Some(screen) = ctx
            .pointer_latest_pos()
            .filter(|p| response.rect.contains(*p))
        else {
            return;
        };
        let pos = self.camera.screen_to_world(screen);

        Plant::new(species, pos, radius).render(painter, &self.camera, false);
        if !self.beet.bounds().contains(pos) {
            painter.circle_stroke(
                screen,
                radius * self.camera.scale,
                Stroke::new(2.0, Color32::RED),
            );
        }
    }

    fn draw_gesture(&self, painter: &egui::Painter) {
        match self.gesture {
            Gesture::Box { rect, .. } => {
                let screen = Rect::from_two_pos(
                    self.camera.world_to_screen(rect.min),
                    self.camera.world_to_screen(rect.max),
                );
                painter.rect(
                    screen,
                    0.0,
                    Color32::from_rgba_unmultiplied(0, 100, 255, 30),
                    Stroke::new(1.0, Color32::BLUE),
                    egui::StrokeKind::Inside,
                );
            }
            Gesture::Move { delta, copy, .. } => {
                let tint = if copy {
                    Color32::from_rgb(52, 125, 62)
                } else {
                    Color32::BLUE
                };
                for plant in self
                    .selected
                    .iter()
                    .filter_map(|id| self.beet.plants().get(id))
                {
                    let centre = self.camera.world_to_screen(plant.pos() + delta);
                    let radius = plant.size() * self.camera.scale;
                    painter.circle_filled(centre, radius, tint.gamma_multiply(0.25));
                    painter.circle_stroke(centre, radius, Stroke::new(1.0, tint));
                }
            }
            Gesture::Grid { rect, .. } => self.draw_grid_preview(painter, rect),
            Gesture::None => {}
        }
    }

    fn draw_grid_preview(&self, painter: &egui::Painter, rect: Rect) {
        let area = rect.intersect(self.beet.bounds());
        let screen = Rect::from_two_pos(
            self.camera.world_to_screen(area.min),
            self.camera.world_to_screen(area.max),
        );
        let points = self.grid_positions(rect);
        let color = if points.is_some() {
            Color32::from_rgb(52, 125, 62)
        } else {
            Color32::RED
        };

        painter.rect(
            screen,
            0.0,
            color.gamma_multiply(0.12),
            Stroke::new(1.0, color),
            egui::StrokeKind::Inside,
        );

        let label = if let Some(points) = &points {
            let r = self.brush.radius * self.camera.scale;
            for p in points {
                let c = self.camera.world_to_screen(*p);
                painter.circle_filled(c, r, color.gamma_multiply(0.3));
                painter.circle_stroke(c, r, Stroke::new(1.0, color));
            }
            format!("{} x {}", self.brush.species.name(), points.len())
        } else {
            format!("Too many plants (max {MAX_POINTS})")
        };
        painter.text(
            screen.left_top(),
            Align2::LEFT_BOTTOM,
            label,
            FontId::proportional(14.0),
            color,
        );
    }

    fn central_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading(APP_NAME);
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
        self.beet.draw(
            &painter,
            &response,
            &self.camera,
            &self.selected,
            &self.robot.path,
        );
        self.robot.draw(
            &painter,
            &self.camera,
            &self.beet,
            response.ctx.input(|i| i.time),
        );
        self.draw_brush_preview(&painter, &response, primary_pans);
        self.draw_gesture(&painter);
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

    fn selected_plants(&self) -> Vec<Plant> {
        self.selected
            .iter()
            .filter_map(|id| self.beet.plants().get(id).cloned())
            .collect()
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
            edits.push(Edit::Insert(id, plant));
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

    fn clamp_delta(&self, delta: Vec2) -> Vec2 {
        let positions = self
            .selected
            .iter()
            .filter_map(|id| self.beet.plants().get(id))
            .map(Plant::pos);
        clamp_shift(self.beet.bounds(), positions, delta)
    }
}

impl eframe::App for OpenGarden {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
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

        Panel::left("garden_panel").show(ui, |ui| {
            self.garden_panel(ui);
        });

        Panel::right("robot_panel").show(ui, |ui| {
            self.robot_panel(ui);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            self.central_panel(ui);
        });
    }
}

const COORDINATE_LINE: Stroke = Stroke {
    width: 0.5f32,
    color: Color32::BLACK,
};

#[derive(Clone, Copy, Debug)]
struct Playback {
    playing: bool,
    /// Simulated seconds since the start of the job
    time: f32,
    /// Simulated seconds per real second
    rate: f32,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            playing: false,
            time: 0.0,
            rate: 10.0,
        }
    }
}

fn clamp_shift(bed: Rect, positions: impl Iterator<Item = Pos2>, delta: Vec2) -> Vec2 {
    let (mut lo, mut hi) = (Vec2::splat(f32::NEG_INFINITY), Vec2::splat(f32::INFINITY));
    for pos in positions {
        lo = lo.max(bed.min - pos);
        hi = hi.min(bed.max - pos);
    }
    delta.max(lo).min(hi)
}

#[derive(serde::Deserialize, serde::Serialize)]
struct PlantClip {
    planty_plants: Vec<Plant>,
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn format_duration(secs: f32) -> String {
    let total = secs.max(0.0).round() as u32;
    format!("{} min {:02} s", total / 60, total % 60)
}

fn describe(command: &Command) -> String {
    match command {
        Command::Home => "Home".to_owned(),
        Command::MoveTo(p) => format!("Move to x={} y={}", p.x, p.y),
        Command::Water(w) => format!("Water plant {} for {} ms", w.plant, w.duration_ms),
    }
}

#[cfg(test)]
mod tests {
    use egui::vec2;

    use super::*;

    #[test]
    fn clamp_shift_keeps_plants_in_bed() {
        let bed = Rect::from_min_size(Pos2::ZERO, vec2(100., 100.));
        let positions = [Pos2::new(90., 10.), Pos2::new(50., 50.)];
        let d = clamp_shift(bed, positions.into_iter(), vec2(50., -50.));
        assert_eq!(d, vec2(10., -10.));
    }
}
