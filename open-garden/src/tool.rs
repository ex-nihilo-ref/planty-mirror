use egui::{CursorIcon, Key, Vec2};

use crate::species::Species;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Select,
    Pan,
    Plant,
    Grid,
}

impl Tool {
    pub const ALL: [Self; 4] = [Self::Select, Self::Pan, Self::Plant, Self::Grid];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Select => "Select (V)",
            Self::Pan => "Pan (H)",
            Self::Plant => "Plant (P)",
            Self::Grid => "Grid (G)",
        }
    }

    #[must_use]
    pub fn key(self) -> Key {
        match self {
            Self::Select => Key::V,
            Self::Pan => Key::H,
            Self::Plant => Key::P,
            Self::Grid => Key::G,
        }
    }

    #[must_use]
    pub fn cursor(self) -> CursorIcon {
        match self {
            Self::Select => CursorIcon::Default,
            Self::Pan => CursorIcon::Grab,
            Self::Plant => CursorIcon::Crosshair,
            Self::Grid => CursorIcon::Crosshair,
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

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct GridOptions {
    /// Centre-to-centre distance in mm
    pub spacing: Vec2,
    /// Shift every other row by half a column
    pub stagger: bool,
    /// Skip positions that would overlap an existing plant
    pub skip_occupied: bool,
}

impl Default for GridOptions {
    fn default() -> Self {
        Self {
            spacing: Vec2::splat(2.0 * Species::default().radius()),
            stagger: false,
            skip_occupied: true,
        }
    }
}
