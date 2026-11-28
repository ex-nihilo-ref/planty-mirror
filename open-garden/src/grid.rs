use egui::{Pos2, Rect, Vec2, pos2};

pub const MAX_POINTS: usize = 2000;

/// Plant centres filling `area`, centred inside it. Rows alternate direction
/// (snake order) so the selection order makes an efficient route.
/// Returns `None` if the grid would exceed `MAX_POINTS`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "counts are small and non-negative by construction"
)]
#[must_use]
pub fn grid_points(area: Rect, spacing: Vec2, margin: f32, stagger: bool) -> Option<Vec<Pos2>> {
    if spacing.x < 1.0 || spacing.y < 1.0 {
        return Some(Vec::new());
    }
    // Centres may lie anywhere in `area` shrunk by `margin`.
    let span_x = area.width() - 2.0 * margin;
    let span_y = area.height() - 2.0 * margin;
    if span_x < 0.0 || span_y < 0.0 {
        return Some(Vec::new()); // rect smaller than one plant
    }

    let cols = (span_x / spacing.x + 1e-4).floor() as usize + 1;
    let rows = (span_y / spacing.y + 1e-4).floor() as usize + 1;
    if cols.saturating_mul(rows) > MAX_POINTS {
        return None;
    }

    // Centre the grid in the free span.
    let x0 = area.min.x + margin + (span_x - (cols - 1) as f32 * spacing.x) / 2.0;
    let y0 = area.min.y + margin + (span_y - (rows - 1) as f32 * spacing.y) / 2.0;
    let x_limit = area.max.x - margin + 1e-3;

    let mut pts = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        let start = pts.len();
        let shift = if stagger && r % 2 == 1 {
            spacing.x / 2.0
        } else {
            0.0
        };
        for c in 0..cols {
            let x = x0 + c as f32 * spacing.x + shift;
            if x > x_limit {
                continue; // a shifted row loses its last plant if it doesn't fit
            }
            pts.push(pos2(x, y0 + r as f32 * spacing.y));
        }
        if r % 2 == 1 {
            pts[start..].reverse();
        }
    }
    Some(pts)
}

#[cfg(test)]
mod tests {
    use egui::vec2;

    use super::*;

    #[test]
    fn fills_centres_and_snakes() {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(1000., 500.));
        let pts = grid_points(area, vec2(300., 200.), 100.0, false).unwrap();
        assert_eq!(pts.len(), 6);
        assert_eq!(pts[0], pos2(200., 150.));
        assert_eq!(pts[3], pos2(800., 350.));
    }

    #[test]
    fn refuses_huge_grids() {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(10_000., 10_000.));
        assert!(grid_points(area, vec2(10., 10.), 5.0, false).is_none());
    }

    #[test]
    fn whole_plants_stay_inside_the_rect() {
        let area = Rect::from_min_size(pos2(50., 50.), vec2(333., 271.));
        let r = 40.0;
        for p in grid_points(area, vec2(70., 70.), r, true).unwrap() {
            assert!(area.shrink(r - 1e-2).contains(p));
        }
    }
}
