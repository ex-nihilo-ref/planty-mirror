use egui::{CursorIcon, Key};

use crate::species::Species;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Select,
    Pan,
    Plant,
}

impl Tool {
    pub const ALL: [Self; 3] = [Self::Select, Self::Pan, Self::Plant];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Select => "Select (V)",
            Self::Pan => "Pan (H)",
            Self::Plant => "Plant (P)",
        }
    }

    #[must_use]
    pub fn key(self) -> Key {
        match self {
            Self::Select => Key::V,
            Self::Pan => Key::H,
            Self::Plant => Key::P,
        }
    }

    #[must_use]
    pub fn cursor(self) -> CursorIcon {
        match self {
            Self::Select => CursorIcon::Default,
            Self::Pan => CursorIcon::Grab,
            Self::Plant => CursorIcon::Crosshair,
        }
    }
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct PlantBrush {
    pub species: Species,
    /// Radius in mm
    pub radius: f32,
}

impl Default for PlantBrush {
    fn default() -> Self {
        Self {
            species: Species::default(),
            radius: Species::default().radius(),
        }
    }
}

impl PlantBrush {
    pub fn select(&mut self, species: Species) {
        self.species = species;
        self.radius = species.radius();
    }
}
