mod action;
mod actions;
mod clipboard;
mod context_menu;
mod draw;
mod gesture;
mod input;
mod overlay;
mod panels;
mod plant_list;
mod profile;
mod properties;
mod robot;
mod season_strip;
mod settings;
mod summary;
mod todo;

use egui::{CursorIcon, Key, Sense};
use egui::{Panel, Pos2, Rect, Vec2};
use planty_protocol::{MACHINE, PlantId};

use crate::activity::ActivityLog;
use crate::app::plant_list::PlantList;
use crate::app::settings::Dialog;
use crate::app::{gesture::Gesture, properties::PropField, robot::RobotPanel};
use crate::beet::Beet;
use crate::camera::Camera;
use crate::history::History;
use crate::ruler;
use crate::season::Lifespan;
use crate::species::Category;
use crate::theme::Theme;
use crate::time::{Date, today};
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
    #[serde(skip)]
    context_pos: Pos2,

    #[serde(skip)]
    dialog: Option<Dialog>,
    timelapse_speed: f32,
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
            context_pos: Pos2::ZERO,
            dialog: None,
            timelapse_speed: 10.0,
        }
    }
}

impl OpenGarden {
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let mut app: Self = cc
            .storage
            .and_then(|storage| eframe::get_value(storage, eframe::APP_KEY))
            .unwrap_or_default();
        app.beet = app.beet.validated();
        app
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
        match self.plant_at(pos) {
            Some(id) => self.select_plant(id, extend),
            None if !extend => self.selected.clear(),
            None => {}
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
        self.canvas_context_menu(&response);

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
            self.timelapse_days += ui.ctx().input(|i| i.stable_dt) * self.timelapse_speed;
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

        self.dialogs(ui.ctx());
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
