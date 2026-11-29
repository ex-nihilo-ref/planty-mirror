use egui::{Color32, Visuals};

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// Plant footprints, route arrows and text on the canvas
    pub outline: Color32,
    pub selected: Color32,
    pub crowded: Color32,
    pub label: Color32,
}

impl Theme {
    #[must_use]
    pub fn new(visuals: &Visuals) -> Self {
        if visuals.dark_mode {
            Self {
                outline: Color32::from_gray(215),
                selected: Color32::from_rgb(110, 170, 255),
                crowded: Color32::from_rgb(255, 90, 90),
                label: Color32::from_rgb(140, 190, 255),
            }
        } else {
            Self {
                outline: Color32::BLACK,
                selected: Color32::BLUE,
                crowded: Color32::from_rgb(200, 30, 30),
                label: Color32::BLUE,
            }
        }
    }
}
