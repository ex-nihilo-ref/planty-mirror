use egui::{DragAndDrop, Key, Modifiers, PointerButton, Rect, Sense, Vec2};

use crate::app::OpenGarden;
use crate::app::gesture::Gesture;
use crate::plant::paint_icon;
use crate::species::Species;
use crate::theme::GROWTH;
use crate::time::{self};
use crate::tool::Tool;

impl OpenGarden {
    pub(crate) fn grid_input(&mut self, response: &egui::Response) {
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

    pub(crate) fn select_input(&mut self, response: &egui::Response) {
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

    pub(crate) fn plant_input(&mut self, response: &egui::Response) {
        if response.clicked()
            && let Some(screen) = response.interact_pointer_pos()
        {
            let pos = self.snapped(self.camera.screen_to_world(screen));
            self.place_plant(self.brush.species, self.brush.radius, pos);
        }
    }

    pub(crate) fn handle_drop(&mut self, response: &egui::Response) {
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

    pub(crate) fn palette_tile(&mut self, ui: &mut egui::Ui, species: Species) {
        let month = time::month(self.date);
        let in_season = species.info().sow.contains(month);
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(72.0, 84.0), Sense::click_and_drag());
        if response.hovered() {
            self.hover_span = Some(crate::season::Lifespan::new(species, self.date));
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
                egui::Align2::CENTER_BOTTOM,
                species.name(),
                egui::FontId::proportional(12.0),
                visuals.text_color(),
            );
            if in_season {
                painter.circle_filled(rect.right_top() + Vec2::new(-9.0, 9.0), 4.0, GROWTH);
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

    pub(crate) fn handle_shortcuts(&mut self, ctx: &egui::Context) {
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
        self.run_shortcuts(ctx);
    }

    pub(crate) fn handle_input(&mut self, response: &egui::Response, primary_pans: bool) {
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
        self.handle_drop(response);
    }
}
