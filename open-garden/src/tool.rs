use egui::{CursorIcon, Key};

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

/// Parameters for the Plant tool.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct PlantBrush {
    pub name: String,
    /// Radius in mm
    pub radius: f32,
}

impl Default for PlantBrush {
    fn default() -> Self {
        Self {
            name: "Lettuce".into(),
            radius: 25.0,
        }
    }
}
