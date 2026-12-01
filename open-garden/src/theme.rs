//! Colors that depend on the light/dark theme.
use egui::{Color32, Visuals};

pub const GROWTH: Color32 = Color32::from_rgb(60, 160, 70);
pub const HARVEST: Color32 = Color32::from_rgb(230, 170, 30);
pub const WATER: Color32 = Color32::from_rgb(50, 140, 235);
pub const OVERDUE: Color32 = Color32::from_rgb(160, 140, 110);

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub outline: Color32,
    pub selected: Color32,
    pub crowded: Color32,
    pub label: Color32,
    pub plate: Color32,
    pub text: Color32,
}

impl Theme {
    #[must_use]
    pub fn new(visuals: &Visuals) -> Self {
        let text = visuals.weak_text_color();
        if visuals.dark_mode {
            Self {
                outline: Color32::from_gray(10),
                selected: Color32::from_rgb(110, 170, 255),
                crowded: Color32::from_rgb(255, 90, 90),
                label: Color32::from_rgb(140, 190, 255),
                plate: Color32::from_black_alpha(140),
                text,
            }
        } else {
            Self {
                outline: Color32::BLACK,
                selected: Color32::BLUE,
                crowded: Color32::from_rgb(200, 30, 30),
                label: Color32::BLUE,
                plate: Color32::from_white_alpha(190),
                text,
            }
        }
    }
}
