use egui::{Pos2, Rect, Vec2};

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
