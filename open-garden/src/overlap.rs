//! Finds plants whose footprints overlap.
use std::collections::{HashMap, HashSet};

use egui::Pos2;

/// Indices of all circles `(centre, radius)` that overlap another circle.
/// Circles that merely touch do not count.
#[allow(clippy::cast_possible_truncation)]
#[must_use]
pub fn overlapping(circles: &[(Pos2, f32)]) -> HashSet<usize> {
    // Overlapping circles have centres closer than two of the largest radii,
    // so looking at the neighbouring grid cells is enough.
    let cell = (circles.iter().map(|c| c.1).fold(1.0, f32::max) * 2.0).max(1.0);
    let key = |p: Pos2| ((p.x / cell).floor() as i32, (p.y / cell).floor() as i32);

    let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, &(pos, _)) in circles.iter().enumerate() {
        grid.entry(key(pos)).or_default().push(i);
    }

    let mut hits = HashSet::new();
    for (i, &(pos, radius)) in circles.iter().enumerate() {
        let (cx, cy) = key(pos);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for &j in grid.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                    let (other, other_radius) = circles[j];
                    if j > i && pos.distance(other) < radius + other_radius - 0.5 {
                        hits.insert(i);
                        hits.insert(j);
                    }
                }
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_overlaps_but_not_touching_circles() {
        let circles = [
            (Pos2::new(0.0, 0.0), 10.0),
            (Pos2::new(15.0, 0.0), 10.0), // overlaps the first
            (Pos2::new(35.0, 0.0), 10.0), // only touches the second
            (Pos2::new(500.0, 500.0), 10.0),
        ];
        assert_eq!(overlapping(&circles), HashSet::from([0, 1]));
    }
}
