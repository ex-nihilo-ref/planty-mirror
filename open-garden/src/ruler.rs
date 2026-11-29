use egui::{Align2, FontId, Painter, Pos2, Rect, Stroke, pos2};

use crate::{camera::Camera, theme::Theme};

const MIN_GRID_PX: f32 = 50.0;
const MIN_BAR_PX: f32 = 100.0;

/// The smallest 1, 2 or 5 times a power of ten that is at least `min`.
#[must_use]
pub fn nice_step(min: f32) -> f32 {
    let min = min.max(f32::EPSILON);
    let magnitude = 10f32.powf(min.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * magnitude)
        .find(|step| *step >= min)
        .unwrap_or(10.0 * magnitude)
}

#[must_use]
pub fn format_length(mm: f32) -> String {
    if mm >= 1000.0 {
        let m = mm / 1000.0;
        if (m - m.round()).abs() < 1e-3 {
            format!("{m:.0} m")
        } else {
            format!("{m:.1} m")
        }
    } else if mm >= 10.0 {
        format!("{:.0} cm", mm / 10.0)
    } else if mm >= 1.0 {
        format!("{mm:.0} mm")
    } else {
        format!("{mm:.1} mm")
    }
}

#[must_use]
pub fn grid_step(camera: &Camera) -> f32 {
    nice_step(MIN_GRID_PX / camera.scale)
}

/// Rounds `pos` to the nearest grid line, measured from `origin` (the corner of the bed).
#[must_use]
pub fn snap(pos: Pos2, origin: Pos2, step: f32) -> Pos2 {
    let round = |value: f32, from: f32| from + ((value - from) / step).round() * step;
    pos2(round(pos.x, origin.x), round(pos.y, origin.y))
}

/// Grid lines over the visible part of the bed, labeled with the position in the bed.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
pub fn draw_grid(painter: &Painter, camera: &Camera, bed: Rect, theme: &Theme) {
    let clip = painter.clip_rect();
    let visible = Rect::from_two_pos(
        camera.screen_to_world(clip.min),
        camera.screen_to_world(clip.max),
    );
    let area = bed.intersect(visible);
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return;
    }

    let step = grid_step(camera);
    let top_left = camera.world_to_screen(area.min);
    let bottom_right = camera.world_to_screen(area.max);
    let line = Stroke::new(0.5, theme.outline.gamma_multiply(0.4));
    let font = FontId::proportional(10.0);
    let text = theme.outline.gamma_multiply(0.8);

    let first = ((area.min.x - bed.min.x) / step).ceil() as i32;
    let last = ((area.max.x - bed.min.x) / step).floor() as i32;
    for k in first..=last {
        let x = camera
            .world_to_screen(pos2(bed.min.x + k as f32 * step, 0.0))
            .x;
        painter.vline(x, top_left.y..=bottom_right.y, line);
        if k != 0 {
            let label = format_length(k as f32 * step);
            painter.text(
                pos2(x + 2.0, top_left.y + 2.0),
                Align2::LEFT_TOP,
                label,
                font.clone(),
                text,
            );
        }
    }

    let first = ((area.min.y - bed.min.y) / step).ceil() as i32;
    let last = ((area.max.y - bed.min.y) / step).floor() as i32;
    for k in first..=last {
        let y = camera
            .world_to_screen(pos2(0.0, bed.min.y + k as f32 * step))
            .y;
        painter.hline(top_left.x..=bottom_right.x, y, line);
        if k != 0 {
            let label = format_length(k as f32 * step);
            painter.text(
                pos2(top_left.x + 2.0, y + 2.0),
                Align2::LEFT_TOP,
                label,
                font.clone(),
                text,
            );
        }
    }
}

/// A scale bar in the bottom right corner of the canvas.
pub fn draw_scale_bar(painter: &Painter, camera: &Camera, theme: &Theme) {
    let step = nice_step(MIN_BAR_PX / camera.scale);
    let length = step * camera.scale;
    let rect = painter.clip_rect();
    let (right, y) = (rect.right() - 16.0, rect.bottom() - 16.0);
    let left = right - length;

    let plate = Rect::from_min_max(pos2(left - 8.0, y - 24.0), pos2(right + 8.0, y + 6.0));
    painter.rect_filled(plate, 3.0, theme.plate);
    let stroke = Stroke::new(1.5, theme.outline);
    painter.hline(left..=right, y, stroke);
    painter.vline(left, y - 4.0..=y + 4.0, stroke);
    painter.vline(right, y - 4.0..=y + 4.0, stroke);
    painter.text(
        pos2(f32::midpoint(left, right), y - 6.0),
        Align2::CENTER_BOTTOM,
        format_length(step),
        FontId::proportional(12.0),
        theme.outline,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_one_two_or_five() {
        for (min, expected) in [
            (1.0, 1.0),
            (1.1, 2.0),
            (3.0, 5.0),
            (6.0, 10.0),
            (10.0, 10.0),
            (120.0, 200.0),
            (0.3, 0.5),
        ] {
            assert!((nice_step(min) - expected).abs() < 1e-4, "{min}");
        }
    }

    #[test]
    fn lengths_use_sensible_units() {
        for (mm, expected) in [
            (1000.0, "1 m"),
            (1500.0, "1.5 m"),
            (500.0, "50 cm"),
            (20.0, "2 cm"),
            (5.0, "5 mm"),
            (0.5, "0.5 mm"),
        ] {
            assert_eq!(format_length(mm), expected);
        }
    }

    #[test]
    fn snaps_to_the_nearest_grid_line() {
        let origin = pos2(100.0, 50.0);
        assert_eq!(snap(pos2(113.0, 58.0), origin, 20.0), pos2(120.0, 50.0));
        assert_eq!(snap(pos2(89.0, 29.0), origin, 20.0), pos2(80.0, 30.0));
    }
}
