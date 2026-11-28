use egui::Color32;

/// (leaf count, length, width, angle offset, colour mix 0..1), relative to the plant radius
pub type Layer = (usize, f32, f32, f32, f32);

pub struct Look {
    pub outer: Color32,
    pub inner: Color32,
    pub bud: Color32,
    pub layers: [Layer; 3],
    pub fruit: Option<Color32>,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize,
)]
pub enum Species {
    #[default]
    Lettuce,
    Romaine,
    Tomato,
    Pepper,
    Basil,
    Carrot,
    Radish,
    Strawberry,
}

impl Species {
    pub const ALL: [Self; 8] = [
        Self::Lettuce,
        Self::Romaine,
        Self::Tomato,
        Self::Pepper,
        Self::Basil,
        Self::Carrot,
        Self::Radish,
        Self::Strawberry,
    ];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Lettuce => "Lettuce",
            Self::Romaine => "Romaine",
            Self::Tomato => "Tomato",
            Self::Pepper => "Pepper",
            Self::Basil => "Basil",
            Self::Carrot => "Carrot",
            Self::Radish => "Radish",
            Self::Strawberry => "Strawberry",
        }
    }

    /// Default radius in mm (roughly half the recommended spacing).
    #[must_use]
    pub fn radius(self) -> f32 {
        #[allow(clippy::match_same_arms)]
        match self {
            Self::Lettuce => 100.0,
            Self::Romaine => 120.0,
            Self::Tomato => 300.0,
            Self::Pepper => 200.0,
            Self::Basil => 100.0,
            Self::Carrot => 40.0,
            Self::Radish => 40.0,
            Self::Strawberry => 150.0,
        }
    }

    #[must_use]
    pub fn look(self) -> Look {
        let rgb = Color32::from_rgb;
        match self {
            Self::Lettuce => Look {
                outer: rgb(52, 125, 62),
                inner: rgb(120, 190, 90),
                bud: rgb(190, 225, 120),
                layers: [
                    (7, 1.0, 0.46, 0.0, 0.0),
                    (6, 0.72, 0.40, 0.52, 0.45),
                    (5, 0.45, 0.32, 0.35, 0.8),
                ],
                fruit: None,
            },
            Self::Romaine => Look {
                outer: rgb(40, 110, 55),
                inner: rgb(150, 200, 100),
                bud: rgb(210, 235, 140),
                layers: [
                    (9, 1.0, 0.30, 0.0, 0.0),
                    (7, 0.75, 0.28, 0.35, 0.45),
                    (5, 0.45, 0.25, 0.2, 0.8),
                ],
                fruit: None,
            },
            Self::Tomato => Look {
                outer: rgb(46, 110, 50),
                inner: rgb(90, 160, 70),
                bud: rgb(150, 200, 90),
                layers: [
                    (9, 1.0, 0.38, 0.0, 0.0),
                    (7, 0.70, 0.34, 0.3, 0.5),
                    (5, 0.40, 0.30, 0.2, 0.8),
                ],
                fruit: Some(rgb(205, 45, 40)),
            },
            Self::Pepper => Look {
                outer: rgb(38, 100, 48),
                inner: rgb(80, 150, 70),
                bud: rgb(150, 200, 90),
                layers: [
                    (6, 1.0, 0.50, 0.0, 0.0),
                    (5, 0.65, 0.45, 0.5, 0.5),
                    (4, 0.35, 0.40, 0.2, 0.8),
                ],
                fruit: Some(rgb(225, 120, 30)),
            },
            Self::Basil => Look {
                outer: rgb(30, 120, 60),
                inner: rgb(110, 200, 110),
                bud: rgb(200, 235, 150),
                layers: [
                    (6, 0.9, 0.60, 0.0, 0.0),
                    (5, 0.65, 0.55, 0.5, 0.4),
                    (4, 0.40, 0.50, 0.2, 0.8),
                ],
                fruit: None,
            },
            Self::Carrot => Look {
                outer: rgb(70, 140, 60),
                inner: rgb(140, 200, 90),
                bud: rgb(230, 140, 40),
                layers: [
                    (14, 1.0, 0.12, 0.0, 0.0),
                    (11, 0.75, 0.12, 0.2, 0.4),
                    (8, 0.50, 0.10, 0.1, 0.8),
                ],
                fruit: None,
            },
            Self::Radish => Look {
                outer: rgb(60, 120, 50),
                inner: rgb(110, 170, 80),
                bud: rgb(205, 60, 100),
                layers: [
                    (7, 1.0, 0.50, 0.0, 0.0),
                    (5, 0.60, 0.40, 0.4, 0.5),
                    (3, 0.30, 0.30, 0.2, 0.8),
                ],
                fruit: None,
            },
            Self::Strawberry => Look {
                outer: rgb(50, 115, 55),
                inner: rgb(100, 170, 80),
                bud: rgb(240, 240, 200),
                layers: [
                    (6, 0.9, 0.60, 0.0, 0.0),
                    (5, 0.60, 0.50, 0.5, 0.5),
                    (3, 0.35, 0.40, 0.2, 0.8),
                ],
                fruit: Some(rgb(215, 40, 65)),
            },
        }
    }
}
