use egui::{Align2, Color32, FontId, Pos2, ScrollArea, Shape, Stroke, Vec2};
use planty_protocol::{Command, MACHINE, PlantId, Point, Watering};

use crate::app::profile::Profile;
use crate::beet::Beet;
use crate::camera::Camera;
use crate::plant::stroke_inside;
use crate::route::{
    HOME_Z, RouteOptions, RouteStats, Timeline, optimise, tallest_along, tour_cost,
};
use crate::theme::{Theme, WATER};
use crate::time::Date;

const HEAD_RADIUS: f32 = 9.0;

#[derive(Clone, Copy, Debug)]
struct Playback {
    playing: bool,
    /// Simulated seconds since the start of the job
    time: f32,
    /// Simulated seconds per real second
    rate: f32,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            playing: false,
            time: 0.0,
            rate: 10.0,
        }
    }
}

#[derive(Default)]
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct RobotPanel {
    pub opts: RouteOptions,
    #[serde(skip)]
    pub path: Vec<(Pos2, Pos2)>,
    #[serde(skip)]
    job: Vec<Command>,
    #[serde(skip)]
    timeline: Timeline,
    #[serde(skip)]
    stats: Option<RouteStats>,
    #[serde(skip)]
    generated_with: Option<RouteOptions>,
    #[serde(skip)]
    playback: Playback,
    #[serde(skip)]
    profile: Profile,
}

impl RobotPanel {
    pub(crate) fn clear(&mut self) {
        self.path.clear();
        self.job.clear();
        self.profile = Profile::default();
        self.timeline = Timeline::default();
        self.stats = None;
        self.generated_with = None;
        self.playback.playing = false;
        self.playback.time = 0.0;
    }

    pub(crate) fn generate(
        &mut self,
        beet: &Beet,
        selected: &[PlantId],
        date: Date,
    ) -> Option<String> {
        self.clear();
        let origin = beet.origin();
        let opts = self.opts;

        let mut stops: Vec<(PlantId, Pos2)> = selected
            .iter()
            .filter_map(|id| {
                beet.plants()
                    .get(id)
                    .filter(|p| p.is_planted(date))
                    .map(|p| (*id, p.pos()))
            })
            .collect();
        if stops.is_empty() {
            return None;
        }

        let points: Vec<Pos2> = stops.iter().map(|s| s.1).collect();
        let identity: Vec<usize> = (0..points.len()).collect();
        let baseline_cost_s = tour_cost(opts, origin, &points, &identity);

        if opts.optimise {
            let order = optimise(opts, origin, &points);
            stops = order.into_iter().map(|i| stops[i]).collect();
        }

        let ordered: Vec<Pos2> = stops.iter().map(|s| s.1).collect();
        let cost_s = tour_cost(opts, origin, &ordered, &identity);

        // X first, then Y, for every stop and for the way back home.
        let mut last = origin;
        let mut travel_mm = 0.0;
        for pos in ordered.iter().copied().chain([origin]) {
            let corner = Pos2::new(pos.x, last.y);
            self.path.push((last, corner));
            self.path.push((corner, pos));
            travel_mm += (pos.x - last.x).abs() + (pos.y - last.y).abs();
            last = pos;
        }

        self.job = self.build_job(beet, &stops, date);
        if let Err(err) = MACHINE.validate(&self.job) {
            self.clear();
            return Some(format!("Route rejected: {err}"));
        }
        self.timeline = Timeline::build(&self.job, opts);
        self.profile = Profile::build(&self.timeline, &self.job, beet, date);
        self.stats = Some(RouteStats {
            stops: stops.len(),
            travel_mm,
            cost_s,
            baseline_cost_s,
        });
        self.generated_with = Some(opts);
        Some(format!(
            "Route: {} stops, {:.1} m, about {}",
            stops.len(),
            travel_mm / 1000.0,
            format_duration(self.timeline.total())
        ))
    }

    fn step_command(&mut self, delta: isize) {
        let current = self.timeline.at(self.playback.time).map_or(0, |(i, _)| i);
        let last = self.job.len().saturating_sub(1);
        let start = self.timeline.start_of(current);
        let target = if delta < 0 && self.playback.time > start + 1e-3 {
            current
        } else {
            current.saturating_add_signed(delta).min(last)
        };
        self.playback.time = self.timeline.start_of(target);
        self.playback.playing = false;
    }

    pub(crate) fn advance(&mut self, ctx: &egui::Context) {
        if !self.playback.playing {
            return;
        }
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        self.playback.time += dt * self.playback.rate;
        let total = self.timeline.total();
        if self.playback.time >= total {
            self.playback.time = total;
            self.playback.playing = false;
        }
        ctx.request_repaint();
    }

    #[allow(clippy::cast_possible_truncation, reason = "head radius is small")]
    pub fn draw(
        &self,
        painter: &egui::Painter,
        camera: &Camera,
        beet: &Beet,
        time: f64,
        theme: &Theme,
    ) {
        self.draw_path(painter, camera, theme);
        let Some((index, pose)) = self.timeline.at(self.playback.time) else {
            return;
        };
        self.draw_stops(painter, camera, beet, index);

        let head = camera.world_to_screen(beet.origin() + pose.pos.to_vec2());
        let lift = (pose.z / HOME_Z).clamp(0.0, 1.0); // 0 = at the soil, 1 = fully raised
        let radius = (HEAD_RADIUS * camera.scale).max(6.0); // never smaller than a visible dot

        // Gantry beams across the bed.
        let bed = beet.bounds();
        let (a, b) = (
            camera.world_to_screen(bed.min),
            camera.world_to_screen(bed.max),
        );
        let beam = Stroke::new(1.0, Color32::from_gray(140));
        painter.hline(a.x..=b.x, head.y, beam);
        painter.vline(head.x, a.y..=b.y, beam);

        // The drop shadow detaches as the tool rises.
        painter.circle_filled(
            head + Vec2::new(12.0, 12.0) * lift,
            radius,
            Color32::from_black_alpha(80),
        );

        // Pulsing splash while the pump runs.
        if matches!(self.job.get(index), Some(Command::Water(_))) {
            let pulse = ((time * 6.0).sin() * 0.5 + 0.5) as f32;
            painter.circle_filled(
                head,
                radius + 6.0 + 10.0 * pulse,
                WATER.gamma_multiply(0.45),
            );
        }

        // White halo and black outline keep it visible on any background.
        painter.circle_filled(head, radius + 2.5, Color32::WHITE);
        painter.circle_filled(head, radius, Color32::from_rgb(240, 120, 0));
        painter.circle_stroke(head, radius, Stroke::new(1.5, Color32::BLACK));
    }

    /// The route as arrows on the bed.
    fn draw_path(&self, painter: &egui::Painter, camera: &Camera, theme: &Theme) {
        let stroke = Stroke::new(1.0, theme.outline);
        for &(from, to) in &self.path {
            arrow(
                painter,
                camera.world_to_screen(from),
                camera.world_to_screen(to),
                stroke,
            );
        }
    }

    fn draw_stops(&self, painter: &egui::Painter, camera: &Camera, beet: &Beet, index: usize) {
        let mut number = 0;
        for (i, command) in self.job.iter().enumerate() {
            let Command::Water(w) = command else {
                continue;
            };
            number += 1;
            let Some(plant) = beet.plants().get(&w.plant) else {
                continue;
            };
            let pos = camera.world_to_screen(plant.pos());
            let radius = plant.size() * camera.scale;

            if i < index {
                stroke_inside(painter, pos, radius, Stroke::new(2.0, WATER));
            }
            if radius >= 5.0 {
                let badge = pos + Vec2::new(radius, -radius) * 0.7;
                painter.circle_filled(badge, 8.0, WATER);
                painter.text(
                    badge,
                    Align2::CENTER_CENTER,
                    number.to_string(),
                    FontId::proportional(10.0),
                    Color32::WHITE,
                );
            }
        }
    }

    pub(crate) fn ui(
        &mut self,
        ui: &mut egui::Ui,
        beet: &Beet,
        selected: &[PlantId],
        date: Date,
    ) -> Option<String> {
        let mut string = None;
        egui::CollapsingHeader::new("Route")
            .default_open(true)
            .show(ui, |ui| {
                ui.checkbox(&mut self.opts.optimise, "Optimise")
                    .on_hover_text("Try to minimize movement. Off: selection order.");
                let o = &mut self.opts;
                for (name, speed) in [
                    ("X", &mut o.x_speed),
                    ("Y", &mut o.y_speed),
                    ("Z", &mut o.z_speed),
                ] {
                    ui.add(
                        egui::DragValue::new(speed)
                            .prefix(format!("{name} speed "))
                            .suffix(" mm/s")
                            .range(1.0..=1000.0),
                    );
                }
                ui.add(
                    egui::DragValue::new(&mut self.opts.accel)
                        .prefix("Accel ")
                        .suffix(" mm/s²")
                        .range(10.0..=5000.0)
                        .speed(10.0),
                );

                ui.add(
                    egui::DragValue::new(&mut self.opts.clearance_mm)
                    .prefix("Z clearance ") 
                    .suffix(" mm") 
                    .range(0.0..=500.0))
                .on_hover_text("Nozzle height above the plant top; also the travel margin above the tallest plant");

                ui.add(
                    egui::DragValue::new(&mut self.opts.water_ms)
                        .prefix("Daily water (medium) ")
                        .suffix(" ms")
                        .range(0..=60_000),
                )
                .on_hover_text("Per plant and day. Low and high water plants get half and 1.5 times.");

                                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(!selected.is_empty(), egui::Button::new("Generate"))
                        .on_hover_text("Route over the selected plants")
                        .clicked()
                    {
                        string = self.generate(beet, selected, date);
                    }
                    if ui
                        .button("Water everything")
                        .on_hover_text("Route over all plants planted by the viewed date")
                        .clicked()
                    {
                        let ids: Vec<PlantId> = beet
                            .plants()
                            .iter()
                            .filter(|(_, p)| p.is_planted(date))
                            .map(|(id, _)| *id)
                            .collect();
                        string = self.generate(beet, &ids, date);
                    }
                    if ui
                        .add_enabled(!self.job.is_empty(), egui::Button::new("Copy commands"))
                        .on_hover_text("One JSON message per line, as the robot receives them")
                        .clicked()
                    {
                        ui.ctx().copy_text(self.job_as_text());
                        string = Some(format!("Copied {} commands", self.job.len()));
                    }
                });

                if self
                    .generated_with
                    .as_ref()
                    .is_some_and(|g| *g != self.opts)
                {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        "Settings changed, press Generate",
                    );
                }

                if let Some(stats) = self.stats {
                    ui.label(format!(
                        "{} stops, {:.2} m travel, about {}",
                        stats.stops,
                        stats.travel_mm / 1000.0,
                        format_duration(self.timeline.total()),
                    ));
                    if stats.baseline_cost_s > 0.0 {
                        let saved = 100.0 * (1.0 - stats.cost_s / stats.baseline_cost_s);
                        if saved.abs() >= 0.5 {
                            ui.label(format!(
                                "{saved:.0} % less travel time than selection order"
                            ));
                        }
                    }
                }

                if !self.job.is_empty() {
                    let total = self.timeline.total();
                    ui.horizontal(|ui| {
                        let label = if self.playback.playing {
                            "Pause"
                        } else {
                            "Play"
                        };
                        if ui.button(label).clicked() {
                            if !self.playback.playing && self.playback.time >= total {
                                self.playback.time = 0.0;
                            }
                            self.playback.playing = !self.playback.playing;
                        }
                        if ui.button("Stop").clicked() {
                            self.playback.playing = false;
                            self.playback.time = 0.0;
                        }
                        if ui.button("|◀").on_hover_text("Previous command").clicked() {
                            self.step_command(-1);
                        }
                        if ui.button("▶|").on_hover_text("Next command").clicked() {
                            self.step_command(1);
                        }
                        ui.add(
                            egui::DragValue::new(&mut self.playback.rate)
                                .prefix("Playback x")
                                .range(1.0..=200.0)
                                .speed(0.5),
                        );
                        let z = self
                            .timeline
                            .at(self.playback.time)
                            .map_or(0.0, |(_, p)| p.z);
                        ui.label(format!(
                            "Z {z:.0} mm",
                        ));
                    });
                    let slider = ui.add(
                        egui::Slider::new(&mut self.playback.time, 0.0..=total.max(0.1))
                            .show_value(false),
                    );
                    if slider.changed() {
                        self.playback.playing = false;
                    }
                    ui.label(format!(
                        "{} / {}",
                        format_duration(self.playback.time),
                        format_duration(total)
                    ));
                    if let Some(t) = self.profile.show(ui, self.playback.time) {
                        self.playback.time = t;
                        self.playback.playing = false;
                    }
                    match self.profile.min_clearance() {
                        Some(c) if c < 0.0 => {
                            ui.colored_label(Color32::RED, format!("Head hits a plant ({:.0} mm too low)", -c));
                        }
                        Some(c) => {
                            ui.small(format!("Minimum clearance {c:.0} mm"));
                        }
                        None => {}
                    }
                }
            });

        if !self.job.is_empty() {
            egui::CollapsingHeader::new(format!("Commands ({})", self.job.len()))
                .id_salt("commands")
                .default_open(true)
                .show(ui, |ui| {
                    let current = self.timeline.at(self.playback.time).map(|(i, _)| i);
                    let row_height = ui.spacing().interact_size.y.max(
                        ui.text_style_height(&egui::TextStyle::Body)
                            + 2.0 * ui.spacing().button_padding.y,
                    );
                    let step = row_height + ui.spacing().item_spacing.y;

                    let mut area = ScrollArea::vertical()
                        .max_height(320.0)
                        .auto_shrink([false, true]);
                    #[allow(clippy::cast_precision_loss)]
                    if self.playback.playing
                        && let Some(i) = current
                    {
                        area = area.vertical_scroll_offset((i as f32 * step - 100.0).max(0.0));
                    }

                    let mut seek = None;
                    area.show_rows(ui, row_height, self.job.len(), |ui, range| {
                        for i in range {
                            let text = egui::RichText::new(format!(
                                "{:>4}  {}",
                                i + 1,
                                describe(&self.job[i])
                            ))
                            .monospace();
                            if ui.selectable_label(current == Some(i), text).clicked() {
                                seek = Some(i);
                            }
                        }
                    });
                    if let Some(i) = seek {
                        self.playback.time = self.timeline.start_of(i);
                        self.playback.playing = false;
                    }
                });
        }
        ui.separator();

        string
    }

    /// Positions become bed-relative whole millimeters.
    #[allow(clippy::cast_possible_truncation)]
    fn build_job(&self, beet: &Beet, stops: &[(PlantId, Pos2)], date: Date) -> Vec<Command> {
        let clearance = self.opts.clearance_mm;
        let plants = beet.silhouettes(date);
        // Height for a hop: tallest plant along the path plus clearance, never above the gantry.
        let travel_z = |from: Pos2, to: Pos2| {
            let tallest = tallest_along(plants.iter().copied(), from, to, clearance);
            (tallest + clearance).min(HOME_Z).round() as i32
        };

        let origin = beet.origin();
        let mut job = vec![Command::Home]; // the head starts fully raised
        let mut here: Option<Pos2> = None;
        for (id, pos) in stops {
            if let Some(from) = here {
                job.push(Command::MoveZ(travel_z(from, *pos)));
            }
            let rel = *pos - origin;
            job.push(Command::MoveTo(Point {
                x: rel.x.round() as i32,
                y: rel.y.round() as i32,
            }));

            let factor = beet
                .plants()
                .get(id)
                .map_or(1.0, |p| p.species().water().factor());
            let height = tallest_along(plants.iter().copied(), *pos, *pos, 0.0);
            job.push(Command::MoveZ((height + clearance).round() as i32));

            #[allow(clippy::cast_precision_loss, clippy::cast_sign_loss)]
            let duration_ms = (self.opts.water_ms as f32 * factor).round() as u32;
            job.push(Command::Water(Watering {
                plant: *id,
                duration_ms,
            }));
            here = Some(*pos);
        }
        if let Some(from) = here {
            job.push(Command::MoveZ(travel_z(from, origin)));
        }
        job.push(Command::Home);
        job
    }

    /// One JSON message per line, exactly as the robot would receive it.
    fn job_as_text(&self) -> String {
        let mut buf = [0u8; planty_protocol::MAX_MESSAGE];
        let mut out = String::new();
        for command in &self.job {
            match planty_protocol::encode(command, &mut buf) {
                Ok(n) => {
                    if let Ok(line) = std::str::from_utf8(&buf[..n]) {
                        out.push_str(line);
                        out.push('\n');
                    }
                }
                Err(err) => log::warn!("Cannot encode {command:?}: {err:?}"),
            }
        }
        out
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn format_duration(secs: f32) -> String {
    let total = secs.max(0.0).round() as u32;
    format!("{} min {:02} s", total / 60, total % 60)
}

fn describe(command: &Command) -> String {
    match command {
        Command::Home => "Home".to_owned(),
        Command::MoveTo(p) => format!("Move to x={} y={}", p.x, p.y),
        Command::Water(w) => format!("Water plant {} for {} ms", w.plant, w.duration_ms),
        Command::MoveZ(z) => format!("Move Z to {z} mm"),
    }
}

fn arrow(painter: &egui::Painter, from: Pos2, to: Pos2, stroke: Stroke) {
    let v = to - from;
    if v.length() < 1.0 {
        return;
    }
    let dir = v.normalized();
    let n = Vec2::new(-dir.y, dir.x) * 4.0;
    painter.line_segment([from, to], stroke);
    painter.add(Shape::convex_polygon(
        vec![to, to - dir * 8.0 + n, to - dir * 8.0 - n],
        stroke.color,
        Stroke::NONE,
    ));
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Vec2};
    use planty_protocol::PlantId;

    use crate::{app::robot::RobotPanel, beet::Beet, time::today};
    #[test]
    fn demo_route_never_collides() {
        let mut beet = Beet::new(Pos2::new(100.0, 100.0), Vec2::new(1200.0, 3000.0));
        beet.generate_demo_plants(today());
        let ids: Vec<PlantId> = beet.plants().keys().copied().collect();
        let mut robot = RobotPanel::default();
        let message = robot.generate(&beet, &ids, today()).unwrap();
        assert!(!message.starts_with("Route rejected"), "{message}");
        assert!(robot.profile.min_clearance().unwrap() >= 0.0);
    }
}
