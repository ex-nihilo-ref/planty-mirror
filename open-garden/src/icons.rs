//! Small symbols drawn directly with the painter.
use egui::{Color32, Painter, Pos2, Shape, Stroke, vec2};

const WATER: Color32 = Color32::from_rgb(50, 140, 235);

/// A water drop, `height` pixels tall, centred on `centre`, with a white outline.
pub fn draw_drop(painter: &Painter, centre: Pos2, height: f32) {
    drop_shape(painter, centre, height + 3.0, Color32::WHITE);
    drop_shape(painter, centre, height, WATER);
}

fn drop_shape(painter: &Painter, centre: Pos2, height: f32, fill: Color32) {
    let radius = height * 0.3;
    let tip = centre - vec2(0.0, height / 2.0);
    let ball = tip + vec2(0.0, height - radius);
    // Where the straight sides touch the circle.
    let distance = height - radius;
    let k = radius / distance;
    let side = vec2(radius * (1.0 - k * k).sqrt(), -radius * k);
    painter.add(Shape::convex_polygon(
        vec![
            tip,
            ball + vec2(-side.x, side.y),
            ball + vec2(side.x, side.y),
        ],
        fill,
        Stroke::NONE,
    ));
    painter.circle_filled(ball, radius, fill);
}
