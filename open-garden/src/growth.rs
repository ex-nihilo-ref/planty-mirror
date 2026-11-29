//! How big a plant is on a given day.
use crate::species::Category;

/// Keyframes `(fraction of the days to maturity, fraction of the mature size)`.
type Curve = &'static [(f32, f32)];

// Rough guesses, tune to taste. All start at 8 % on the day of planting.
const FAST: Curve = &[(0.0, 0.08), (0.3, 0.5), (0.7, 0.9), (1.0, 1.0)]; // leaves first
const STEADY: Curve = &[(0.0, 0.08), (0.5, 0.5), (0.8, 0.9), (1.0, 1.0)];
const SLOW_START: Curve = &[(0.0, 0.08), (0.4, 0.3), (0.7, 0.8), (1.0, 1.0)];

#[must_use]
pub fn curve(category: Category) -> Curve {
    match category {
        Category::Leafy | Category::Herb | Category::Root => FAST,
        Category::Brassica => STEADY,
        Category::Fruiting | Category::Flower => SLOW_START,
    }
}

/// Linear interpolation between keyframes, clamped outside of them.
#[must_use]
pub fn interpolate(points: &[(f32, f32)], x: f32) -> f32 {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return 1.0;
    };
    if x <= first.0 {
        return first.1;
    }
    for pair in points.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        if x <= x1 {
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0);
        }
    }
    last.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolates_and_clamps() {
        let c = [(0.0, 0.0), (0.5, 1.0)];
        assert!((interpolate(&c, 0.25) - 0.5).abs() < 1e-6);
        assert!((interpolate(&c, -1.0)).abs() < 1e-6);
        assert!((interpolate(&c, 9.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn curves_are_well_formed() {
        for category in Category::ALL {
            let c = curve(category);
            assert!(
                c.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 <= w[1].1),
                "{category:?}"
            );
            assert_eq!(c.last(), Some(&(1.0, 1.0)), "{category:?}");
        }
    }
}
