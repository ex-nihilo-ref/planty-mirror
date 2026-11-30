mod data;
use data::TABLE;

use crate::season::Months;

#[derive(Clone, Copy, Debug)]
pub struct Info {
    pub species: Species,
    pub name: &'static str,
    pub category: Category,
    pub spacing_mm: f32,
    pub height_mm: f32,
    pub days_to_maturity: u16,
    pub harvest_days: u16,
    pub sun: Sun,
    pub water: Water,
    pub note: &'static str,
    pub sow: Months,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Leafy,
    Fruiting,
    Root,
    Brassica,
    Herb,
    Flower,
}

impl Category {
    pub const ALL: [Self; 6] = [
        Self::Leafy,
        Self::Fruiting,
        Self::Root,
        Self::Brassica,
        Self::Herb,
        Self::Flower,
    ];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Leafy => "Leafy greens",
            Self::Fruiting => "Fruiting",
            Self::Root => "Roots & bulbs",
            Self::Brassica => "Brassicas",
            Self::Herb => "Herbs",
            Self::Flower => "Flowers",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sun {
    Full,
    Partial,
}

impl Sun {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "Full sun",
            Self::Partial => "Partial shade",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Water {
    Low,
    Medium,
    High,
}

impl Water {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low water",
            Self::Medium => "Medium water",
            Self::High => "High water",
        }
    }

    /// Multiplier for the watering time of the robot.
    #[must_use]
    pub fn factor(self) -> f32 {
        match self {
            Self::Low => 0.5,
            Self::Medium => 1.0,
            Self::High => 1.5,
        }
    }

    #[must_use]
    pub fn interval_days(self) -> i32 {
        match self {
            Self::Low => 7,
            Self::Medium => 4,
            Self::High => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[derive(serde::Deserialize, serde::Serialize)]
pub enum Species {
    // Leafy greens
    #[default]
    Lettuce,
    Romaine,
    Spinach,
    Kale,
    Chard,
    Arugula,
    // Fruiting
    Pepper,
    Eggplant,
    Zucchini,
    Bean,
    Strawberry,
    // Roots & bulbs
    Carrot,
    Radish,
    Beetroot,
    Onion,
    Garlic,
    Potato,
    // Brassicas
    Broccoli,
    Cabbage,
    // Herbs
    Basil,
    Parsley,
    Chives,
    Cilantro,
    Mint,
    Thyme,
    // Flowers
    Marigold,
    Nasturtium,
}

impl Species {
    pub const ALL: [Self; TABLE.len()] = {
        let mut all = [Self::Lettuce; TABLE.len()];
        let mut i = 0;
        while i < all.len() {
            all[i] = TABLE[i].species;
            i += 1;
        }
        all
    };

    #[must_use]
    pub fn info(self) -> Info {
        TABLE[self as usize]
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        self.info().name
    }

    #[must_use]
    pub fn category(self) -> Category {
        self.info().category
    }

    /// Recommended centre-to-centre distance in mm.
    #[must_use]
    pub fn spacing(self) -> f32 {
        self.info().spacing_mm
    }

    /// Default drawn radius in mm: half the spacing, so neighbours just touch.
    #[must_use]
    pub fn radius(self) -> f32 {
        self.spacing() / 2.0
    }

    #[must_use]
    pub fn water(self) -> Water {
        self.info().water
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn table_matches_enum_order() {
        for (i, info) in TABLE.iter().enumerate() {
            assert_eq!(info.species as usize, i, "{} is out of order", info.name);
        }
    }

    const MAX_HEIGHT_MM: f32 = 1000.0;
    #[test]
    fn data_is_sane() {
        let mut names = HashSet::new();
        for species in Species::ALL {
            let info = species.info();
            assert!(names.insert(info.name), "duplicate name {}", info.name);
            assert!((40.0..=1000.0).contains(&info.spacing_mm), "{}", info.name);
            assert!(info.days_to_maturity > 0, "{}", info.name);
            assert!((species.radius() * 2.0 - info.spacing_mm).abs() < 1e-3);
            assert!(info.height_mm <= MAX_HEIGHT_MM, "{} is too tall", info.name);
        }
    }

    #[test]
    fn every_category_has_species() {
        for category in Category::ALL {
            assert!(
                Species::ALL.iter().any(|s| s.category() == category),
                "{category:?}"
            );
        }
    }

    #[test]
    fn thirstier_plants_need_water_more_often() {
        assert!(Water::High.interval_days() < Water::Medium.interval_days());
        assert!(Water::Medium.interval_days() < Water::Low.interval_days());
    }
}
