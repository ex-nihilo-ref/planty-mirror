use egui::Color32;

/// (leaf count, length, width, angle offset, colour mix 0..1), relative to the plant radius
pub type Layer = (usize, f32, f32, f32, f32);

pub struct Look {
    pub outer: Color32,
    pub inner: Color32,
    pub bud: Color32,
    pub layers: [Layer; 3],
    /// Accent dots: fruit or flowers
    pub fruit: Option<Color32>,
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
}

#[derive(Clone, Copy, Debug)]
pub struct Info {
    pub name: &'static str,
    pub category: Category,
    /// Centre-to-centre distance in an intensive bed, in mm. The drawn radius is half of it.
    pub spacing_mm: f32,
    pub days_to_maturity: u16,
    pub sun: Sun,
    pub water: Water,
    pub note: &'static str,
}

fn entry(
    name: &'static str,
    category: Category,
    spacing_mm: f32,
    days_to_maturity: u16,
    sun: Sun,
    water: Water,
    note: &'static str,
) -> Info {
    Info {
        name,
        category,
        spacing_mm,
        days_to_maturity,
        sun,
        water,
        note,
    }
}

/// Leaf arrangements shared by several species; the colours make them look different.
#[derive(Clone, Copy)]
enum Archetype {
    Rosette,  // head lettuce
    Strap,    // long narrow leaves
    Broad,    // wide leaves
    Bushy,    // many mid-sized leaves
    Feathery, // many thin leaves
    Spiky,    // thin upright blades
}

impl Archetype {
    # [rustfmt::skip]
    fn layers(self) -> [Layer; 3] {
        match self {
            Self::Rosette => [(7, 1.0, 0.46, 0.0, 0.0), (6, 0.72, 0.40, 0.52, 0.45), (5, 0.45, 0.32, 0.35, 0.8)],
            Self::Strap => [(9, 1.0, 0.30, 0.0, 0.0), (7, 0.75, 0.28, 0.35, 0.45), (5, 0.45, 0.25, 0.2, 0.8)],
            Self::Broad => [(6, 0.9, 0.60, 0.0, 0.0), (5, 0.65, 0.55, 0.5, 0.4), (4, 0.40, 0.50, 0.2, 0.8)],
            Self::Bushy => [(9, 1.0, 0.38, 0.0, 0.0), (7, 0.70, 0.34, 0.3, 0.5), (5, 0.40, 0.30, 0.2, 0.8)],
            Self::Feathery => [(14, 1.0, 0.12, 0.0, 0.0), (11, 0.75, 0.12, 0.2, 0.4), (8, 0.50, 0.10, 0.1, 0.8)],
            Self::Spiky => [(13, 1.0, 0.07, 0.0, 0.0), (10, 0.70, 0.07, 0.25, 0.4), (7, 0.40, 0.06, 0.1, 0.8)],
        }
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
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
    Tomato,
    Pepper,
    Eggplant,
    Cucumber,
    Zucchini,
    Bean,
    Pea,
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
    Dill,
    Mint,
    Thyme,
    // Flowers
    Marigold,
    Nasturtium,
}

impl Species {
    /// Every species, grouped by category. Keep in sync with the enum
    /// (the two `match`es below are checked by the compiler, this list by a test).
    pub const ALL: [Self; 31] = [
        Self::Lettuce,
        Self::Romaine,
        Self::Spinach,
        Self::Kale,
        Self::Chard,
        Self::Arugula,
        Self::Tomato,
        Self::Pepper,
        Self::Eggplant,
        Self::Cucumber,
        Self::Zucchini,
        Self::Bean,
        Self::Pea,
        Self::Strawberry,
        Self::Carrot,
        Self::Radish,
        Self::Beetroot,
        Self::Onion,
        Self::Garlic,
        Self::Potato,
        Self::Broccoli,
        Self::Cabbage,
        Self::Basil,
        Self::Parsley,
        Self::Chives,
        Self::Cilantro,
        Self::Dill,
        Self::Mint,
        Self::Thyme,
        Self::Marigold,
        Self::Nasturtium,
    ];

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
    pub fn sun(self) -> Sun {
        self.info().sun
    }

    #[must_use]
    pub fn water(self) -> Water {
        self.info().water
    }

    /// Growing data: (name, category, spacing mm, days to maturity, sun, water, note).
    #[must_use]
    #[rustfmt::skip]
    pub fn info(self) -> Info {
        use Category::{Brassica, Flower, Fruiting, Herb, Leafy, Root};
        use Sun::{Full, Partial};
        use Water::{High, Low, Medium};
        match self {
            Self::Lettuce => entry(
                "Lettuce",
                Leafy,
                200.0,
                55,
                Partial,
                Medium,
                "Bolts in summer heat; sow in succession",
            ),
            Self::Romaine => entry(
                "Romaine",
                Leafy,
                240.0,
                65,
                Partial,
                Medium,
                "Upright heads; sow in succession",
            ),
            Self::Spinach => entry(
                "Spinach",
                Leafy,
                120.0,
                40,
                Partial,
                Medium,
                "Cool season; bolts quickly in heat",
            ),
            Self::Kale => entry(
                "Kale",
                Leafy,
                350.0,
                60,
                Full,
                Medium,
                "Hardy; harvest the outer leaves",
            ),
            Self::Chard => entry(
                "Chard",
                Leafy,
                250.0,
                55,
                Full,
                Medium,
                "Cut and come again; tolerates heat",
            ),
            Self::Arugula => entry(
                "Arugula",
                Leafy,
                120.0,
                35,
                Partial,
                Medium,
                "Fast growing; sow in succession",
            ),
            Self::Tomato => entry(
                "Tomato",
                Fruiting,
                600.0,
                75,
                Full,
                High,
                "Needs a stake or cage; days from transplant",
            ),
            Self::Pepper => entry(
                "Pepper",
                Fruiting,
                400.0,
                75,
                Full,
                Medium,
                "Warm season; days from transplant",
            ),
            Self::Eggplant => entry(
                "Eggplant",
                Fruiting,
                500.0,
                80,
                Full,
                Medium,
                "Needs warmth; days from transplant",
            ),
            Self::Cucumber => entry(
                "Cucumber",
                Fruiting,
                350.0,
                60,
                Full,
                High,
                "Grow on a trellis to save space",
            ),
            Self::Zucchini => entry(
                "Zucchini",
                Fruiting,
                800.0,
                50,
                Full,
                High,
                "Very large plant; one or two per bed",
            ),
            Self::Bean => entry(
                "Bean",
                Fruiting,
                120.0,
                55,
                Full,
                Medium,
                "Bush type; sow after the last frost",
            ),
            Self::Pea => entry(
                "Pea",
                Fruiting,
                80.0,
                65,
                Partial,
                Medium,
                "Needs a trellis; cool season",
            ),
            Self::Strawberry => entry(
                "Strawberry",
                Fruiting,
                300.0,
                90,
                Full,
                Medium,
                "Perennial; spreads by runners",
            ),
            Self::Carrot => entry(
                "Carrot",
                Root,
                80.0,
                75,
                Full,
                Medium,
                "Direct sow; keep soil evenly moist",
            ),
            Self::Radish => entry(
                "Radish",
                Root,
                60.0,
                28,
                Full,
                Medium,
                "Fastest crop; good gap filler",
            ),
            Self::Beetroot => entry(
                "Beetroot",
                Root,
                100.0,
                55,
                Full,
                Medium,
                "The leaves are edible too",
            ),
            Self::Onion => entry(
                "Onion",
                Root,
                100.0,
                100,
                Full,
                Medium,
                "Shallow roots; keep weeded",
            ),
            Self::Garlic => entry(
                "Garlic",
                Root,
                120.0,
                240,
                Full,
                Low,
                "Plant in autumn, harvest next summer",
            ),
            Self::Potato => entry(
                "Potato",
                Root,
                350.0,
                100,
                Full,
                Medium,
                "Needs deep soil; hill up as it grows",
            ),
            Self::Broccoli => entry(
                "Broccoli",
                Brassica,
                450.0,
                70,
                Full,
                Medium,
                "Heavy feeder; days from transplant",
            ),
            Self::Cabbage => entry(
                "Cabbage",
                Brassica,
                450.0,
                80,
                Full,
                Medium,
                "Heavy feeder; days from transplant",
            ),
            Self::Basil => entry(
                "Basil",
                Herb,
                250.0,
                60,
                Full,
                Medium,
                "Frost tender; pinch out flower buds",
            ),
            Self::Parsley => entry(
                "Parsley",
                Herb,
                200.0,
                75,
                Partial,
                Medium,
                "Slow to germinate",
            ),
            Self::Chives => entry(
                "Chives",
                Herb,
                150.0,
                80,
                Full,
                Medium,
                "Perennial; edible flowers",
            ),
            Self::Cilantro => entry(
                "Cilantro",
                Herb,
                120.0,
                45,
                Partial,
                Medium,
                "Bolts fast in heat; sow in succession",
            ),
            Self::Dill => entry(
                "Dill",
                Herb,
                250.0,
                50,
                Full,
                Medium,
                "Tall and feathery; self-seeds",
            ),
            Self::Mint => entry(
                "Mint",
                Herb,
                300.0,
                90,
                Partial,
                High,
                "Spreads aggressively; best in a container",
            ),
            Self::Thyme => entry(
                "Thyme",
                Herb,
                250.0,
                90,
                Full,
                Low,
                "Perennial; needs well-drained soil",
            ),
            Self::Marigold => entry(
                "Marigold",
                Flower,
                200.0,
                55,
                Full,
                Low,
                "Attracts pollinators; popular companion plant",
            ),
            Self::Nasturtium => entry(
                "Nasturtium",
                Flower,
                300.0,
                55,
                Full,
                Low,
                "Edible flowers; spreads",
            ),
        }
    }

    #[must_use]
    pub fn look(self) -> Look {
        use Archetype::{Broad, Bushy, Feathery, Rosette, Spiky, Strap};
        // (leaf shape, outer colour, inner colour, centre colour, accent dots)
        # [rustfmt::skip]
        let (archetype, outer, inner, bud, fruit) = match self {
            Self::Lettuce => (Rosette, rgb(52, 125, 62), rgb(120, 190, 90), rgb(190, 225, 120), None),
            Self::Romaine => (Strap, rgb(40, 110, 55), rgb(150, 200, 100), rgb(210, 235, 140), None),
            Self::Spinach => (Broad, rgb(35, 100, 50), rgb(70, 140, 70), rgb(120, 175, 95), None),
            Self::Kale => (Broad, rgb(50, 95, 85), rgb(80, 140, 110), rgb(150, 190, 150), None),
            Self::Chard => (Broad, rgb(50, 115, 60), rgb(110, 170, 90), rgb(200, 60, 70), None),
            Self::Arugula => (Strap, rgb(60, 125, 55), rgb(130, 190, 90), rgb(190, 220, 120), None),
            Self::Tomato => (Bushy, rgb(46, 110, 50), rgb(90, 160, 70), rgb(150, 200, 90), Some(rgb(205, 45, 40))),
            Self::Pepper => (Broad, rgb(38, 100, 48), rgb(80, 150, 70), rgb(150, 200, 90), Some(rgb(225, 120, 30))),
            Self::Eggplant => (Broad, rgb(60, 105, 60), rgb(100, 150, 90), rgb(150, 200, 110), Some(rgb(95, 40, 110))),
            Self::Cucumber => (Broad, rgb(45, 115, 55), rgb(95, 165, 80), rgb(230, 210, 70), None),
            Self::Zucchini => (Broad, rgb(45, 105, 55), rgb(90, 150, 80), rgb(245, 190, 40), None),
            Self::Bean => (Bushy, rgb(55, 125, 50), rgb(110, 175, 80), rgb(230, 235, 200), None),
            Self::Pea => (Bushy, rgb(70, 140, 75), rgb(130, 190, 110), rgb(235, 240, 225), None),
            Self::Strawberry => (Broad, rgb(50, 115, 55), rgb(100, 170, 80), rgb(240, 240, 200), Some(rgb(215, 40, 65))),
            Self::Carrot => (Feathery, rgb(70, 140, 60), rgb(140, 200, 90), rgb(230, 140, 40), None),
            Self::Radish => (Broad, rgb(60, 120, 50), rgb(110, 170, 80), rgb(205, 60, 100), None),
            Self::Beetroot => (Broad, rgb(55, 110, 55), rgb(110, 160, 85), rgb(150, 30, 70), None),
            Self::Onion => (Spiky, rgb(70, 135, 60), rgb(130, 185, 95), rgb(220, 190, 120), None),
            Self::Garlic => (Spiky, rgb(80, 140, 70), rgb(140, 190, 100), rgb(235, 230, 215), None),
            Self::Potato => (Bushy, rgb(50, 110, 50), rgb(95, 155, 75), rgb(235, 235, 245), None),
            Self::Broccoli => (Broad, rgb(45, 100, 80), rgb(85, 145, 115), rgb(100, 150, 70), None),
            Self::Cabbage => (Broad, rgb(70, 125, 85), rgb(150, 200, 140), rgb(200, 230, 180), None),
            Self::Basil => (Broad, rgb(30, 120, 60), rgb(110, 200, 110), rgb(200, 235, 150), None),
            Self::Parsley => (Feathery, rgb(40, 115, 45), rgb(90, 170, 75), rgb(140, 200, 100), None),
            Self::Chives => (Spiky, rgb(60, 130, 70), rgb(120, 185, 100), rgb(190, 110, 200), None),
            Self::Cilantro => (Feathery, rgb(70, 140, 70), rgb(130, 195, 100), rgb(235, 235, 225), None),
            Self::Dill => (Feathery, rgb(95, 150, 80), rgb(150, 200, 110), rgb(230, 215, 80), None),
            Self::Mint => (Broad, rgb(45, 120, 70), rgb(100, 175, 110), rgb(175, 160, 205), None),
            Self::Thyme => (Feathery, rgb(85, 120, 80), rgb(130, 165, 115), rgb(200, 150, 200), None),
            Self::Marigold => (Feathery, rgb(60, 120, 50), rgb(110, 170, 70), rgb(240, 150, 20), Some(rgb(240, 150, 20))),
            Self::Nasturtium => (Broad, rgb(60, 130, 60), rgb(110, 180, 90), rgb(250, 120, 40), Some(rgb(245, 130, 30))),
        };
        Look {
            outer,
            inner,
            bud,
            layers: archetype.layers(),
            fruit,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_species_is_listed_once() {
        let unique: HashSet<_> = Species::ALL.iter().collect();
        assert_eq!(unique.len(), Species::ALL.len());
    }

    #[test]
    fn data_is_sane() {
        let mut names = HashSet::new();
        for species in Species::ALL {
            let info = species.info();
            assert!(names.insert(info.name), "duplicate name {}", info.name);
            assert!((40.0..=1000.0).contains(&info.spacing_mm), "{}", info.name);
            assert!(info.days_to_maturity > 0, "{}", info.name);
            assert!((species.radius() * 2.0 - info.spacing_mm).abs() < 1e-3);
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
}
