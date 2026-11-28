use crate::activity::ActivityLog;
use crate::activity::n_plants;
use crate::beet::Beet;
use crate::beet::TreeAction;
use crate::camera::Camera;
use crate::edit::Edit;
use crate::grid::MAX_POINTS;
use crate::grid::grid_points;
use crate::history::History;
use crate::plant::Plant;
use crate::plant::paint_icon;
use crate::route;
use crate::route::RouteOptions;
use crate::route::RouteStats;
use crate::route::Timeline;
use crate::species::Species;
use crate::tool::GridOptions;
use crate::tool::PlantBrush;
use crate::tool::Tool;

use egui::{
    Align, Align2, Color32, CursorIcon, DragAndDrop, Event, FontId, Key, KeyboardShortcut, Layout,
    Modifiers, Panel, PointerButton, Pos2, Rect, ScrollArea, Sense, Stroke, Vec2, vec2,
};

use planty_protocol::Command;
use planty_protocol::PlantId;
use planty_protocol::Point;
use planty_protocol::Watering;

const APP_NAME: &str = "Open Garden";
const VERSION_PERSON: &str = "Arthur Fallowfield";

const COORDINATE_LINE: Stroke = Stroke {
    width: 0.5f32,
    color: Color32::BLACK,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum PropField {
    Radius,
    X,
    Y,
}

#[derive(Clone, Copy, Debug, Default)]
enum Gesture {
    #[default]
    None,
    Box {
        anchor: Pos2,
        rect: Rect,
    },
    Move {
        anchor: Pos2,
        delta: Vec2,
        copy: bool,
    },
    Grid {
        anchor: Pos2,
        rect: Rect,
    },
}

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

    route_opts: RouteOptions,
    #[serde(skip)]
    job: Vec<Command>,
    #[serde(skip)]
    timeline: Timeline,
    #[serde(skip)]
    route_stats: Option<RouteStats>,
    #[serde(skip)]
    generated_with: Option<RouteOptions>,
    #[serde(skip)]
    playback: Playback,

    #[serde(skip)]
    log: ActivityLog,
    show_log: bool,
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
            brush: PlantBrush::default(),
            tool: Tool::default(),
            gesture: Gesture::default(),
            grid: GridOptions::default(),
            open_prop: None,
            hover: None,
            route_opts: RouteOptions::default(),
            job: vec![],
            timeline: Timeline::default(),
            route_stats: None,
            generated_with: None,
            playback: Playback::default(),
            log: ActivityLog::default(),
            show_log: true,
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

    /// Merged property edits: one undo step and one log line per drag.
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
        let plants = &self.beet.plants;
        self.selected.retain(|id| plants.contains_key(id));
        self.clear_route();
    }

    fn clear_route(&mut self) {
        self.path.clear();
        self.job.clear();
        self.timeline = Timeline::default();
        self.route_stats = None;
        self.generated_with = None;
        self.playback.playing = false;
        self.playback.time = 0.0;
    }

    fn delete_selected(&mut self) {
        let edits: Vec<Edit> = self.selected.iter().map(|id| Edit::Remove(*id)).collect();
        if !edits.is_empty() {
            let n = edits.len();
            self.commit(format!("Deleted {}", n_plants(n)), Edit::Batch(edits));
        }
    }

    fn advance_playback(&mut self, ctx: &egui::Context) {
        if !self.playback.playing {
            return;
        }
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        self.playback.time += dt * self.playback.rate;
        let total = self.timeline.total();
        if self.playback.time >= total {
            self.playback.time = total;
            self.playback.playing = false;
        }
        ctx.request_repaint();
    }

    #[allow(clippy::cast_possible_truncation)]
    fn draw_playback(&self, painter: &egui::Painter, response: &egui::Response) {
        let Some((index, rel)) = self.timeline.at(self.playback.time) else {
            return;
        };
        let scale = self.camera.scale;
        let head = self
            .camera
            .world_to_screen(self.beet.origin + rel.to_vec2());

        // Plants that have been watered already get a blue ring.
        for command in self.job.iter().take(index) {
            if let Command::Water(w) = command
                && let Some(plant) = self.beet.plants.get(&w.plant)
            {
                painter.circle_stroke(
                    self.camera.world_to_screen(plant.pos()),
                    plant.size() * scale + 2.0,
                    Stroke::new(2.0, Color32::from_rgb(40, 120, 220)),
                );
            }
        }

        // Gantry beams across the bed.
        let bed = self.beet.bounds();
        let (a, b) = (
            self.camera.world_to_screen(bed.min),
            self.camera.world_to_screen(bed.max),
        );
        let beam = Stroke::new(1.0, Color32::from_gray(140));
        painter.hline(a.x..=b.x, head.y, beam);
        painter.vline(head.x, a.y..=b.y, beam);

        // Carriage, with a pulsing splash while the pump runs.
        if matches!(self.job.get(index), Some(Command::Water(_))) {
            let pulse = ((response.ctx.input(|i| i.time) * 6.0).sin() * 0.5 + 0.5) as f32;
            painter.circle_filled(
                head,
                10.0 + 8.0 * pulse,
                Color32::from_rgba_unmultiplied(40, 120, 220, 90),
            );
        }
        painter.circle_filled(head, 6.0, Color32::from_rgb(240, 140, 20));
        painter.circle_stroke(head, 6.0, Stroke::new(1.5, Color32::BLACK));
    }

    /// Positions become bed-relative whole millimeters.
    #[allow(clippy::cast_possible_truncation)]
    fn build_job(&self, stops: &[(PlantId, Pos2)]) -> Vec<Command> {
        let mut job = Vec::with_capacity(stops.len() * 2 + 2);
        job.push(Command::Home);
        for (id, pos) in stops {
            let rel = *pos - self.beet.origin;
            job.push(Command::MoveTo(Point {
                x: rel.x.round() as i32,
                y: rel.y.round() as i32,
            }));
            job.push(Command::Water(Watering {
                plant: *id,
                duration_ms: self.route_opts.water_ms,
            }));
        }
        job.push(Command::Home);
        job
    }

    /// One JSON message per line, exactly as the robot would receive it.
    fn job_as_text(&self) -> String {
        let mut buf = [0u8; planty_protocol::MAX_MESSAGE];
        let mut out = String::new();
        for command in &self.job {
            match planty_protocol::encode(command, &mut buf) {
                Ok(n) => {
                    if let Ok(line) = std::str::from_utf8(&buf[..n]) {
                        out.push_str(line);
                        out.push('\n');
                    }
                }
                Err(err) => log::warn!("Cannot encode {command:?}: {err:?}"),
            }
        }
        out
    }
    fn generate_path(&mut self) {
        self.clear_route();
        let origin = self.beet.origin;
        let metric = self.route_opts.metric();

        let mut stops: Vec<(PlantId, Pos2)> = self
            .selected
            .iter()
            .filter_map(|id| self.beet.plants.get(id).map(|p| (*id, p.pos())))
            .collect();
        if stops.is_empty() {
            return;
        }

        let points: Vec<Pos2> = stops.iter().map(|s| s.1).collect();
        let identity: Vec<usize> = (0..points.len()).collect();
        let baseline_cost_mm = route::tour_cost(metric, origin, &points, &identity);

        if self.route_opts.optimise {
            let order = route::optimise(metric, origin, &points);
            stops = order.into_iter().map(|i| stops[i]).collect();
        }

        let mut last = origin;
        let (mut travel_mm, mut cost_mm) = (0.0, 0.0);
        for (_, pos) in &stops {
            self.path.push((last, *pos));
            travel_mm += last.distance(*pos);
            cost_mm += metric.cost(last, *pos);
            last = *pos;
        }
        self.path.push((last, origin));
        travel_mm += last.distance(origin);
        cost_mm += metric.cost(last, origin);

        self.job = self.build_job(&stops);
        self.timeline = Timeline::build(&self.job, metric, self.route_opts.speed);
        self.route_stats = Some(RouteStats {
            stops: stops.len(),
            travel_mm,
            cost_mm,
            baseline_cost_mm,
        });
        self.generated_with = Some(self.route_opts.clone());
        self.log.push(format!(
            "Route: {} stops, {:.1} m, about {}",
            stops.len(),
            travel_mm / 1000.0,
            format_duration(self.timeline.total())
        ));
    }

    fn header(&mut self, ui: &mut egui::Ui) {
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

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                egui::warn_if_debug_build(ui);
                if let Some(pos) = self.cursor {
                    ui.label(format!("x={:.0}mm y={:.0}mm", pos.x, pos.y));
                }
            });
        });
    }

    fn handle_input(&mut self, response: &egui::Response, primary_pans: bool) {
        if response.clicked()
            && let Some(screen) = response.interact_pointer_pos()
        {
            self.cursor = Some(self.camera.screen_to_world(screen));
        }
        let stale = primary_pans
            || match self.gesture {
                Gesture::None => false,
                Gesture::Box { .. } | Gesture::Move { .. } => self.tool != Tool::Select,
                Gesture::Grid { .. } => self.tool != Tool::Grid,
            };
        if stale {
            self.gesture = Gesture::None;
        }
        if primary_pans {
            return;
        }
        match self.tool {
            Tool::Select => self.select_input(response),
            Tool::Plant => self.plant_input(response),
            Tool::Grid => self.grid_input(response),
            Tool::Pan => {}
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

    /// Where plants would go for `area` (clipped to the bed). `None` = too many.
    fn grid_positions(&self, area: Rect) -> Option<Vec<Pos2>> {
        let area = area.intersect(self.beet.bounds());
        let radius = self.brush.radius;
        let mut points = grid_points(area, self.grid.spacing, radius, self.grid.stagger)?;
        if self.grid.skip_occupied {
            points.retain(|p| {
                !self
                    .beet
                    .plants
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
            .plants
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

    fn properties_ui(&mut self, ui: &mut egui::Ui) {
        // Snapshot, so no borrow of `self` is held while we commit edits below.
        let selected: Vec<(PlantId, Plant)> = self
            .selected
            .iter()
            .filter_map(|id| self.beet.plants.get(id).map(|p| (*id, p.clone())))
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
                    .plants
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
        for (id, plant) in &self.beet.plants {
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

    fn palette(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::horizontal().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for species in Species::ALL {
                    self.palette_tile(ui, species);
                }
            });
        });
    }

    fn palette_tile(&mut self, ui: &mut egui::Ui, species: Species) {
        let (rect, response) = ui.allocate_exact_size(vec2(72.0, 84.0), Sense::click_and_drag());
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
            paint_icon(painter, rect.center_top() + vec2(0.0, 32.0), 24.0, species);
            painter.text(
                rect.center_bottom() - Vec2 { x: 0.0, y: 6.0 },
                Align2::CENTER_BOTTOM,
                species.name(),
                FontId::proportional(12.0),
                visuals.text_color(),
            );
        }

        let response = response.on_hover_text(format!(
            "{}, radius {} mm\nClick to select, drag into the bed",
            species.name(),
            species.radius()
        ));

        if response.drag_started() {
            DragAndDrop::set_payload(ui.ctx(), species);
        } else if response.clicked() {
            self.brush.select(species);
            self.grid.spacing = Vec2::splat(species.radius() * 2.0);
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
    fn garden_panel(&mut self, ui: &mut egui::Ui) {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::CollapsingHeader::new("Properties")
                    .default_open(true)
                    .show(ui, |ui| self.properties_ui(ui));
                ui.separator();

                match self.beet.tree_ui(ui, &self.selected) {
                    Some(TreeAction::Select(id)) => {
                        if ui.input(|i| i.modifiers.shift) {
                            if let Some(i) = self.selected.iter().position(|s| *s == id) {
                                self.selected.remove(i);
                            } else {
                                self.selected.push(id);
                            }
                        } else {
                            self.selected = vec![id];
                        }
                    }
                    Some(TreeAction::Delete(id)) => {
                        let label = self.beet.plants.get(&id).map_or_else(
                            || "Deleted plant".to_owned(),
                            |p| format!("Deleted {} #{id}", p.name()),
                        );
                        self.commit(label, Edit::Remove(id));
                    }
                    None => {}
                }
            });
    }

    fn robot_panel(&mut self, ui: &mut egui::Ui) {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.heading("Robot");
                self.route_ui(ui);
            });
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for tool in Tool::ALL {
                ui.selectable_value(&mut self.tool, tool, tool.label());
            }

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
                let mut demo = Beet::new(self.beet.origin, self.beet.bounds().size());
                demo.generate_demo_plants();
                self.commit("Restored demo garden", Edit::Replace(Box::new(demo)));
            }
            ui.separator();
            ui.toggle_value(&mut self.show_log, "Log");
        });
    }

    fn route_ui(&mut self, ui: &mut egui::Ui) {
        egui::CollapsingHeader::new("Route")
            .default_open(true)
            .show(ui, |ui| {
                ui.checkbox(&mut self.route_opts.optimise, "Optimise order")
                    .on_hover_text("Cheapest tour from the bed origin. Off: selection order.");
                ui.add(
                    egui::DragValue::new(&mut self.route_opts.speed)
                        .prefix("X speed ")
                        .suffix(" mm/s")
                        .range(1.0..=1000.0),
                );
                ui.add(
                    egui::DragValue::new(&mut self.route_opts.y_cost)
                        .prefix("Y cost x")
                        .range(0.1..=10.0)
                        .speed(0.05),
                )
                .on_hover_text("How much more expensive (slower) Y movement is than X");
                ui.add(
                    egui::DragValue::new(&mut self.route_opts.water_ms)
                        .prefix("Water ")
                        .suffix(" ms")
                        .range(0..=60_000),
                );

                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(!self.selected.is_empty(), egui::Button::new("Generate"))
                        .clicked()
                    {
                        self.generate_path();
                    }
                    if ui
                        .add_enabled(!self.job.is_empty(), egui::Button::new("Copy commands"))
                        .on_hover_text("One JSON message per line, as the robot receives them")
                        .clicked()
                    {
                        ui.ctx().copy_text(self.job_as_text());
                        self.log.push(format!("Copied {} commands", self.job.len()));
                    }
                });

                if self
                    .generated_with
                    .as_ref()
                    .is_some_and(|g| *g != self.route_opts)
                {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        "Settings changed, press Generate",
                    );
                }

                if let Some(stats) = self.route_stats {
                    ui.label(format!(
                        "{} stops, {:.2} m travel, about {}",
                        stats.stops,
                        stats.travel_mm / 1000.0,
                        format_duration(self.timeline.total()),
                    ));
                    if stats.baseline_cost_mm > 0.0 {
                        let saved = 100.0 * (1.0 - stats.cost_mm / stats.baseline_cost_mm);
                        if saved.abs() >= 0.5 {
                            ui.label(format!("{saved:.0} % cheaper than selection order"));
                        }
                    }
                }

                if !self.job.is_empty() {
                    let total = self.timeline.total();
                    ui.horizontal(|ui| {
                        let label = if self.playback.playing {
                            "Pause"
                        } else {
                            "Play"
                        };
                        if ui.button(label).clicked() {
                            if !self.playback.playing && self.playback.time >= total {
                                self.playback.time = 0.0;
                            }
                            self.playback.playing = !self.playback.playing;
                        }
                        if ui.button("Stop").clicked() {
                            self.playback.playing = false;
                            self.playback.time = 0.0;
                        }
                        ui.add(
                            egui::DragValue::new(&mut self.playback.rate)
                                .prefix("Playback x")
                                .range(1.0..=200.0)
                                .speed(0.5),
                        );
                    });
                    let slider = ui.add(
                        egui::Slider::new(&mut self.playback.time, 0.0..=total.max(0.1))
                            .show_value(false),
                    );
                    if slider.changed() {
                        self.playback.playing = false;
                    }
                    ui.label(format!(
                        "{} / {}",
                        format_duration(self.playback.time),
                        format_duration(total)
                    ));
                }
            });

        if !self.job.is_empty() {
            egui::CollapsingHeader::new(format!("Commands ({})", self.job.len()))
                .id_salt("commands")
                .default_open(true)
                .show(ui, |ui| self.commands_ui(ui));
        }
        ui.separator();
    }

    fn draw_log_overlay(&mut self, ctx: &egui::Context, canvas: Rect) {
        if !self.show_log {
            return;
        }
        let mut clear = false;
        egui::Area::new(egui::Id::unique("activity_log"))
            .order(egui::Order::Foreground)
            .pivot(Align2::LEFT_BOTTOM)
            .fixed_pos(canvas.left_bottom() + vec2(8.0, -8.0))
            .show(ctx, |ui| {
                ui.set_opacity(0.92);
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(260.0);
                    ui.horizontal(|ui| {
                        ui.strong("Activity");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("Clear").clicked() {
                                clear = true;
                            }
                        });
                    });
                    ui.separator();

                    if self.log.is_empty() {
                        ui.weak("Nothing yet");
                        return;
                    }
                    let last = self.log.len() - 1;
                    ScrollArea::vertical()
                        .max_height(150.0)
                        .stick_to_bottom(true)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for (i, entry) in self.log.iter().enumerate() {
                                let text = egui::RichText::new(format!(
                                    "{:>3}  {}",
                                    entry.seq, entry.text
                                ))
                                .monospace();
                                ui.label(if i == last { text } else { text.weak() });
                            }
                        });
                });
            });
        if clear {
            self.log.clear();
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn commands_ui(&mut self, ui: &mut egui::Ui) {
        let current = self.timeline.at(self.playback.time).map(|(i, _)| i);
        let row_height = ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y;

        let mut area = ScrollArea::vertical()
            .max_height(320.0)
            .auto_shrink([false, true]);
        if self.playback.playing
            && let Some(i) = current
        {
            area = area.vertical_scroll_offset((i as f32 * row_height - 100.0).max(0.0));
        }

        let mut seek = None;
        area.show_rows(ui, row_height, self.job.len(), |ui, range| {
            for i in range {
                let text = egui::RichText::new(format!("{:>4}  {}", i + 1, describe(&self.job[i])))
                    .monospace();
                if ui.selectable_label(current == Some(i), text).clicked() {
                    seek = Some(i);
                }
            }
        });
        if let Some(i) = seek {
            self.playback.time = self.timeline.start_of(i);
            self.playback.playing = false;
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
                    .filter_map(|id| self.beet.plants.get(id))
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
        self.advance_playback(ui.ctx());
        self.hover = response.hover_pos().map(|p| self.camera.screen_to_world(p));
        self.draw_origin(&painter, &response);
        self.handle_input(&response, primary_pans);
        self.handle_drop(&response);
        self.beet.draw(
            &painter,
            &response,
            &self.camera,
            &self.selected,
            &self.path,
        );
        self.draw_playback(&painter, &response);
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

    fn handle_clipboard(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }

        let copy = ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Copy)));
        let cut = ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Cut)));
        if copy || cut {
            let plants = self.selected_plants();
            if !plants.is_empty()
                && let Ok(json) = serde_json::to_string(&PlantClip {
                    planty_plants: plants,
                })
            {
                ctx.copy_text(json);
            }
            if cut {
                self.delete_selected();
            }
        }

        let pasted = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::Paste(text) => Some(text.clone()),
                _ => None,
            })
        });
        if let Some(text) = pasted {
            if let Ok(clip) = serde_json::from_str::<PlantClip>(&text) {
                self.paste_plants(clip.planty_plants);
            } else {
                match serde_json::from_str::<Beet>(&text) {
                    Ok(beet) => {
                        self.commit("Pasted garden", Edit::Replace(Box::new(beet.validated())));
                    }
                    Err(err) => log::warn!("Clipboard is neither plants nor a garden: {err}"),
                }
            }
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn paste_plants(&mut self, plants: Vec<Plant>) {
        let plants: Vec<Plant> = plants
            .into_iter()
            .filter(|p| {
                p.size().is_finite()
                    && p.size() > 0.0
                    && p.pos().x.is_finite()
                    && p.pos().y.is_finite()
            })
            .collect();
        if plants.is_empty() {
            return;
        }

        let sum = plants.iter().fold(Vec2::ZERO, |a, p| a + p.pos().to_vec2());
        let centroid = (sum / plants.len() as f32).to_pos2();
        let target = self
            .hover
            .or(self.cursor)
            .unwrap_or(centroid + vec2(100.0, 100.0));
        let delta = clamp_shift(
            self.beet.bounds(),
            plants.iter().map(Plant::pos),
            target - centroid,
        );
        self.insert_copies(
            "Pasted",
            plants.into_iter().map(|p| p.moved_by(delta)).collect(),
        );
    }

    fn selected_plants(&self) -> Vec<Plant> {
        self.selected
            .iter()
            .filter_map(|id| self.beet.plants.get(id).cloned())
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
        self.selected = self.beet.plants.keys().copied().collect();
    }

    fn clamp_delta(&self, delta: Vec2) -> Vec2 {
        let positions = self
            .selected
            .iter()
            .filter_map(|id| self.beet.plants.get(id))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_shift_keeps_plants_in_bed() {
        let bed = Rect::from_min_size(Pos2::ZERO, vec2(100., 100.));
        let positions = [Pos2::new(90., 10.), Pos2::new(50., 50.)];
        let d = clamp_shift(bed, positions.into_iter(), vec2(50., -50.));
        assert_eq!(d, vec2(10., -10.));
    }
}

fn describe(command: &Command) -> String {
    match command {
        Command::Home => "Home".to_owned(),
        Command::MoveTo(p) => format!("Move to x={} y={}", p.x, p.y),
        Command::Water(w) => format!("Water plant {} for {} ms", w.plant, w.duration_ms),
    }
}
