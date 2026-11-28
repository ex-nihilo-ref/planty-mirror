use egui::{Pos2, Rect, Vec2};

use crate::app::OpenGarden;
use crate::tool::Tool;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) enum Gesture {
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

impl OpenGarden {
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
    }
}
