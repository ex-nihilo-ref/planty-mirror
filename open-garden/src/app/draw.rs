use egui::{Align2, Color32, DragAndDrop, FontId, Pos2, Rect, Stroke};

use crate::{
    OpenGarden,
    app::gesture::Gesture,
    plant::{Marks, Plant, stroke_inside},
    species::Species,
    theme::Theme,
    tool::Tool,
};

pub const MAX_POINTS: usize = 2000;
const COORDINATE_LINE: Stroke = Stroke {
    width: 0.5f32,
    color: Color32::BLACK,
};

impl OpenGarden {
    pub(crate) fn draw_origin(&self, painter: &egui::Painter, response: &egui::Response) {
        painter.hline(
            response.rect.x_range(),
            self.camera.world_to_screen(Pos2::ZERO).y,
            COORDINATE_LINE,
        );
        painter.vline(
            self.camera.world_to_screen(Pos2::ZERO).x,
            response.rect.y_range(),
            COORDINATE_LINE,
        );
    }

    pub(crate) fn draw_cursor(&self, painter: &egui::Painter) {
        if let Some(pos) = self.cursor {
            let pos = self.camera.world_to_screen(pos);
            painter.hline(
                pos.x - 5f32..=pos.x + 5f32,
                pos.y,
                Stroke::new(1f32, Color32::RED),
            );
            painter.vline(
                pos.x,
                pos.y - 5f32..=pos.y + 5f32,
                Stroke::new(1f32, Color32::RED),
            );
        }
    }

    #[allow(clippy::unused_self)]
    pub(crate) fn draw_viewport_border(&self, painter: &egui::Painter, response: &egui::Response) {
        painter.rect(
            response.rect,
            2f32,
            Color32::TRANSPARENT,
            Stroke::new(1f32, Color32::BLACK),
            egui::StrokeKind::Inside,
        );
    }

    fn pending_plant(&self, ctx: &egui::Context, primary_pans: bool) -> Option<(Species, f32)> {
        if let Some(species) = DragAndDrop::payload::<Species>(ctx) {
            return Some((*species, species.radius()));
        }
        (self.tool == Tool::Plant && !primary_pans)
            .then_some((self.brush.species, self.brush.radius))
    }

    pub(crate) fn draw_brush_preview(
        &self,
        painter: &egui::Painter,
        response: &egui::Response,
        primary_pans: bool,
        theme: &Theme,
    ) {
        let ctx = &response.ctx;
        let Some((species, radius)) = self.pending_plant(ctx, primary_pans) else {
            return;
        };
        let Some(screen) = ctx
            .pointer_latest_pos()
            .filter(|p| response.rect.contains(*p))
        else {
            return;
        };
        let pos = self.snapped(self.camera.screen_to_world(screen));

        Plant::new(species, pos, radius, self.date).render(
            painter,
            &self.camera,
            Marks::default(),
            1.0,
            theme,
        );
        if !self.beet.bounds().contains(pos) {
            stroke_inside(
                painter,
                self.camera.world_to_screen(pos),
                radius * self.camera.scale,
                Stroke::new(2.0, Color32::RED),
            );
        }
    }

    pub(crate) fn draw_gesture(&self, painter: &egui::Painter) {
        match self.gesture {
            Gesture::Box { rect, .. } => {
                let screen = Rect::from_two_pos(
                    self.camera.world_to_screen(rect.min),
                    self.camera.world_to_screen(rect.max),
                );
                painter.rect(
                    screen,
                    0.0,
                    Color32::from_rgba_unmultiplied(0, 100, 255, 30),
                    Stroke::new(1.0, Color32::BLUE),
                    egui::StrokeKind::Inside,
                );
            }
            Gesture::Move { delta, copy, .. } => {
                let tint = if copy {
                    Color32::from_rgb(52, 125, 62)
                } else {
                    Color32::BLUE
                };
                for plant in self
                    .selected
                    .iter()
                    .filter_map(|id| self.beet.plants().get(id))
                {
                    let centre = self.camera.world_to_screen(plant.pos() + delta);
                    let radius = plant.size() * self.camera.scale;
                    painter.circle_filled(centre, radius, tint.gamma_multiply(0.25));
                    stroke_inside(painter, centre, radius, Stroke::new(1.0, tint));
                }
            }
            Gesture::Grid { rect, .. } => self.draw_grid_preview(painter, rect),
            Gesture::None => {}
        }
    }

    fn draw_grid_preview(&self, painter: &egui::Painter, rect: Rect) {
        let area = rect.intersect(self.beet.bounds());
        let screen = Rect::from_two_pos(
            self.camera.world_to_screen(area.min),
            self.camera.world_to_screen(area.max),
        );
        let points = self.grid_positions(rect);
        let color = if points.is_some() {
            Color32::from_rgb(52, 125, 62)
        } else {
            Color32::RED
        };

        painter.rect(
            screen,
            0.0,
            color.gamma_multiply(0.12),
            Stroke::new(1.0, color),
            egui::StrokeKind::Inside,
        );

        let label = if let Some(points) = &points {
            let r = self.brush.radius * self.camera.scale;
            for p in points {
                let c = self.camera.world_to_screen(*p);
                painter.circle_filled(c, r, color.gamma_multiply(0.3));
                stroke_inside(painter, c, r, Stroke::new(1.0, color));
            }
            format!("{} x {}", self.brush.species.name(), points.len())
        } else {
            format!("Too many plants (max {MAX_POINTS})")
        };
        painter.text(
            screen.left_top(),
            Align2::LEFT_BOTTOM,
            label,
            FontId::proportional(14.0),
            color,
        );
    }
}
