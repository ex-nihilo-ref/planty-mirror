use egui::{Pos2, Rect, pos2};
use planty_motion::{travel_position, travel_time};
use planty_protocol::Command;

const MAX_PASSES: usize = 30;
pub const HOME_Z: f32 = 1000.0;

#[derive(Clone, Copy, Debug)]
struct Leg {
    from: f32,
    to: f32,
    secs: f32,
    speed: f32,
    accel: f32,
}

impl Leg {
    fn new(from: f32, to: f32, speed: f32, accel: f32) -> Self {
        let (speed, accel) = (speed.max(1.0), accel.max(1.0));
        Self {
            from,
            to,
            speed,
            accel,
            secs: travel_time(to - from, speed, accel),
        }
    }

    /// Axis position after `*left` seconds of the step. Consumes this leg's time from `left`.
    fn at(&self, left: &mut f32) -> f32 {
        let d = self.to - self.from;
        let done = travel_position(*left, d, self.speed, self.accel);
        *left -= self.secs;
        self.from + d.signum() * done
    }
}

/// Tool position: XY on the bed plus height above it, all in mm.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub pos: Pos2,
    pub z: f32,
}

#[derive(Clone, Debug, Copy, PartialEq)]
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct RouteOptions {
    pub optimise: bool,
    /// Axis travel speed in mm/s
    pub x_speed: f32,
    pub y_speed: f32,
    pub z_speed: f32,

    pub accel: f32,
    /// Pump run time per plant in ms
    pub water_ms: u32,

    pub clearance_mm: f32,
}

impl Default for RouteOptions {
    fn default() -> Self {
        Self {
            optimise: true,
            x_speed: 50.0,
            y_speed: 25.0,
            z_speed: 50.0,
            water_ms: 2000,
            clearance_mm: 100.0,
            accel: 100.0,
        }
    }
}

impl RouteOptions {
    #[must_use]
    pub fn legs(self, a: Pos2, b: Pos2) -> (f32, f32) {
        let d = b - a;
        let accel = self.accel.max(1.0);
        (
            travel_time(d.x, self.x_speed.max(1.0), accel),
            travel_time(d.y, self.y_speed.max(1.0), accel),
        )
    }

    #[must_use]
    pub fn cost(self, a: Pos2, b: Pos2) -> f32 {
        let (x, y) = self.legs(a, b);
        x + y
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RouteStats {
    pub stops: usize,
    /// Real distance driven
    pub travel_mm: f32,
    /// Weighted cost of the generated route
    pub cost_s: f32,
    /// Weighted cost of the same stops in selection order
    pub baseline_cost_s: f32,
}

/// Cost of the closed tour `start -> points[order[..]] -> start`.
#[must_use]
pub fn tour_cost(opts: RouteOptions, start: Pos2, points: &[Pos2], order: &[usize]) -> f32 {
    let mut at = start;
    let mut total = 0.0;
    for &i in order {
        total += opts.cost(at, points[i]);
        at = points[i];
    }
    total + opts.cost(at, start)
}

/// Visiting order (indices into `points`) of a cheap tour starting and ending at `start`.
#[must_use]
pub fn optimise(opts: RouteOptions, start: Pos2, points: &[Pos2]) -> Vec<usize> {
    let mut order = nearest_neighbour(opts, start, points);
    two_opt(opts, start, points, &mut order);
    order
}

fn nearest_neighbour(opts: RouteOptions, start: Pos2, points: &[Pos2]) -> Vec<usize> {
    let mut left: Vec<usize> = (0..points.len()).collect();
    let mut order = Vec::with_capacity(points.len());
    let mut at = start;
    while let Some(k) = left
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            opts.cost(at, points[**a])
                .total_cmp(&opts.cost(at, points[**b]))
        })
        .map(|(k, _)| k)
    {
        let i = left.swap_remove(k);
        at = points[i];
        order.push(i);
    }
    order
}

/// Repeatedly reverses sub-sequences while that makes the tour cheaper.
/// Valid for any symmetric metric.
fn two_opt(opts: RouteOptions, start: Pos2, points: &[Pos2], order: &mut [usize]) {
    let n = order.len();
    if n < 3 {
        return;
    }
    for _ in 0..MAX_PASSES {
        let mut improved = false;
        for i in 0..n - 1 {
            for j in i + 1..n {
                let prev = if i == 0 { start } else { points[order[i - 1]] };
                let next = if j == n - 1 {
                    start
                } else {
                    points[order[j + 1]]
                };
                let (a, b) = (points[order[i]], points[order[j]]);
                let before = opts.cost(prev, a) + opts.cost(b, next);
                let after = opts.cost(prev, b) + opts.cost(a, next);
                if after + 1e-3 < before {
                    order[i..=j].reverse();
                    improved = true;
                }
            }
        }
        if !improved {
            break;
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Step {
    start: f32,
    duration: f32,
    from: Pose,
    to: Pose,
    legs: [Leg; 3],
}

impl Step {
    fn pose(&self, progress: f32) -> Pose {
        let mut left = progress * self.duration;
        let [x, y, z] = self.legs.map(|leg| leg.at(&mut left));
        Pose { pos: pos2(x, y), z }
    }
}

fn sweep(left: &mut f32, secs: f32, from: f32, to: f32) -> f32 {
    let k = if secs > 0.0 {
        (*left / secs).clamp(0.0, 1.0)
    } else {
        1.0
    };
    *left -= secs;
    from + (to - from) * k
}

/// When the robot is where while executing a command list.
/// Steps map 1:1 to commands; positions are bed-relative mm.
#[derive(Clone, Debug, Default)]
pub struct Timeline {
    steps: Vec<Step>,
    total: f32,
}

impl Timeline {
    #[allow(clippy::cast_precision_loss)]
    #[must_use]
    pub fn build(commands: &[Command], opts: RouteOptions) -> Self {
        let home = Pose {
            pos: Pos2::ZERO,
            z: HOME_Z,
        };
        let mut steps = Vec::with_capacity(commands.len());
        let (mut at, mut t) = (home, 0.0_f32); // the robot starts at home
        for command in commands {
            let mut to = at;
            match command {
                Command::Home => to = home,
                Command::MoveTo(p) => to.pos = pos2(p.x as f32, p.y as f32),
                Command::MoveZ(z) => to.z = *z as f32,
                Command::Water(_) => {}
            }

            let legs = [
                Leg::new(at.pos.x, to.pos.x, opts.x_speed, opts.accel),
                Leg::new(at.pos.y, to.pos.y, opts.y_speed, opts.accel),
                Leg::new(at.z, to.z, opts.z_speed, opts.accel),
            ];
            let duration = match command {
                Command::Water(w) => w.duration_ms as f32 / 1000.0,
                _ => legs.iter().map(|leg| leg.secs).sum(),
            };

            steps.push(Step {
                start: t,
                duration,
                from: at,
                to,
                legs,
            });
            t += duration;
            at = to;
        }
        Self { steps, total: t }
    }

    #[must_use]
    pub fn total(&self) -> f32 {
        self.total
    }

    #[must_use]
    pub fn start_of(&self, index: usize) -> f32 {
        self.steps.get(index).map_or(self.total, |s| s.start)
    }

    #[must_use]
    pub fn at(&self, t: f32) -> Option<(usize, Pose)> {
        let last = self.steps.len().checked_sub(1)?;
        let t = t.clamp(0.0, self.total);
        let index = self
            .steps
            .partition_point(|s| s.start <= t)
            .saturating_sub(1)
            .min(last);
        let step = self.steps[index];
        let progress = if step.duration > 0.0 {
            ((t - step.start) / step.duration).clamp(0.0, 1.0)
        } else {
            1.0
        };
        Some((index, step.pose(progress)))
    }
}

#[must_use]
pub fn tallest_along(
    plants: impl IntoIterator<Item = (Pos2, f32, f32)>,
    a: Pos2,
    b: Pos2,
    margin: f32,
) -> f32 {
    let corner = pos2(b.x, a.y);
    let (leg_x, leg_y) = (Rect::from_two_pos(a, corner), Rect::from_two_pos(corner, b));
    plants
        .into_iter()
        .filter(|&(p, radius, _)| {
            leg_x.distance_to_pos(p).min(leg_y.distance_to_pos(p)) <= radius + margin
        })
        .map(|(_, _, height)| height)
        .fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use planty_protocol::{PlantId, Point, Watering};

    use super::*;

    fn flat() -> RouteOptions {
        RouteOptions {
            x_speed: 50.0,
            y_speed: 50.0,
            accel: 1e9,
            ..RouteOptions::default()
        }
    }

    #[test]
    fn visits_every_point_once() {
        let pts: Vec<Pos2> = (0..20)
            .map(|i| pos2((i * 37 % 101) as f32, (i * 53 % 97) as f32))
            .collect();
        let mut order = optimise(flat(), pos2(0., 0.), &pts);
        order.sort_unstable();
        assert_eq!(order, (0..20).collect::<Vec<_>>());
    }

    #[test]
    fn untangles_a_crossed_square() {
        let pts = [
            pos2(0., 0.),
            pos2(100., 100.),
            pos2(100., 0.),
            pos2(0., 100.),
        ];
        let start = pos2(0., 0.);
        let given: Vec<usize> = (0..pts.len()).collect();
        let better = optimise(flat(), start, &pts);
        assert!(tour_cost(flat(), start, &pts, &better) < tour_cost(flat(), start, &pts, &given));
        assert!(tour_cost(flat(), start, &pts, &better) < 8.01);
    }

    #[test]
    fn handles_tiny_inputs() {
        assert!(optimise(flat(), Pos2::ZERO, &[]).is_empty());
        assert_eq!(optimise(flat(), Pos2::ZERO, &[pos2(5., 5.)]), vec![0]);
    }

    #[test]
    fn slower_axis_costs_more() {
        let o = RouteOptions {
            x_speed: 10.0,
            y_speed: 5.0,
            accel: 1e9,
            ..RouteOptions::default()
        };
        assert!((o.cost(Pos2::ZERO, pos2(0., 10.)) - 2.0).abs() < 1e-4);
        assert!((o.cost(Pos2::ZERO, pos2(10., 0.)) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn timeline_follows_commands() {
        let commands = [
            Command::Home,
            Command::MoveTo(Point { x: 100, y: 0 }),
            Command::Water(Watering {
                plant: PlantId::ZERO,
                duration_ms: 2000,
            }),
            Command::Home,
        ];
        let timeline = Timeline::build(&commands, flat());
        assert!((timeline.total() - 6.0).abs() < 1e-3); // 2 s there, 2 s water, 2 s back

        let (index, pose) = timeline.at(1.0).unwrap();
        assert_eq!(index, 1);
        assert!((pose.pos.x - 50.0).abs() < 1e-3);
        assert_eq!(timeline.at(3.0).unwrap().0, 2);
    }

    #[test]
    fn timeline_moves_x_then_y() {
        let commands = [Command::MoveTo(Point { x: 100, y: 100 })];
        let timeline = Timeline::build(&commands, flat()); // 200 mm / 50 = 4 s, 2 s per leg

        let (_, p) = timeline.at(1.0).unwrap(); // halfway along X
        assert!((p.x - 50.0).abs() < 1e-3 && p.y.abs() < 1e-3);

        let (_, p) = timeline.at(2.0).unwrap(); // at the corner
        assert!((p.x - 100.0).abs() < 1e-3 && p.y.abs() < 1e-3);

        let (_, p) = timeline.at(3.0).unwrap(); // halfway along Y
        assert!((p.x - 100.0).abs() < 1e-3 && (p.y - 50.0).abs() < 1e-3);
    }

    #[test]
    fn timeline_lowers_the_tool() {
        let top = HOME_Z as i32;
        let commands = [Command::MoveZ(top - 100), Command::MoveZ(top)];
        let timeline = Timeline::build(&commands, flat()); // 100 mm at 50 mm/s = 2 s each
        assert!((timeline.total() - 4.0).abs() < 1e-3);
        let (index, pose) = timeline.at(1.0).unwrap();
        assert_eq!(index, 0);
        assert!((pose.z - (HOME_Z - 50.0)).abs() < 1e-3);
    }

    #[test]
    fn short_hops_never_reach_full_speed() {
        let o = RouteOptions {
            x_speed: 100.0,
            accel: 500.0,
            ..RouteOptions::default()
        };
        // 10 mm: 2 * sqrt(10 / 500) = 0.283 s, where constant speed would give 0.1 s
        let t = o.cost(Pos2::ZERO, pos2(10.0, 0.0));
        assert!((t - 0.2828).abs() < 1e-3);
    }

    #[test]
    fn timeline_eases_in_and_out() {
        let o = RouteOptions {
            x_speed: 100.0,
            accel: 500.0,
            ..RouteOptions::default()
        };
        let commands = [Command::MoveTo(Point { x: 500, y: 0 })];
        let timeline = Timeline::build(&commands, o);
        // Full speed is reached after 0.2 s, having covered 10 mm. Linear motion would give about 19 mm.
        let (_, pose) = timeline.at(0.2).unwrap();
        assert!((pose.pos.x - 10.0).abs() < 0.1);
    }

    #[test]
    fn only_plants_near_the_path_count() {
        let plants = [
            (pos2(50.0, 0.0), 10.0, 300.0),   // on the X leg
            (pos2(100.0, 50.0), 10.0, 700.0), // on the Y leg
            (pos2(0.0, 100.0), 10.0, 900.0),  // 100 mm away from both legs
        ];
        let (a, b) = (Pos2::ZERO, pos2(100.0, 100.0));
        assert!((tallest_along(plants, a, b, 20.0) - 700.0).abs() < 1e-3);
        assert!((tallest_along(plants, a, b, 200.0) - 900.0).abs() < 1e-3);
        assert!(tallest_along(std::iter::empty(), a, b, 20.0).abs() < 1e-3);
    }
}
