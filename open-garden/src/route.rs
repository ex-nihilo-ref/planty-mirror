use egui::{Pos2, pos2};
use planty_protocol::Command;

const MAX_PASSES: usize = 30;

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct RouteOptions {
    /// Reorder the stops for a cheaper tour (otherwise: selection order)
    pub optimise: bool,
    /// X-axis travel speed in mm/s
    pub speed: f32,
    /// How much more expensive (slower) Y movement is than X movement
    pub y_cost: f32,
    /// Pump run time per plant in ms
    pub water_ms: u32,
}

impl Default for RouteOptions {
    fn default() -> Self {
        Self {
            optimise: true,
            speed: 50.0,
            y_cost: 2.0,
            water_ms: 2000,
        }
    }
}

impl RouteOptions {
    #[must_use]
    pub fn metric(&self) -> Metric {
        Metric {
            y_cost: self.y_cost,
        }
    }
}

/// Cost of driving between two points, in "mm at X speed".
/// This is the only place that knows how the machine moves.
#[derive(Clone, Copy, Debug)]
pub struct Metric {
    pub y_cost: f32,
}

impl Metric {
    #[must_use]
    pub fn cost(self, a: Pos2, b: Pos2) -> f32 {
        let d = b - a;
        d.x.hypot(d.y * self.y_cost) // straight line, Y axis slower
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RouteStats {
    pub stops: usize,
    /// Real distance driven
    pub travel_mm: f32,
    /// Weighted cost of the generated route
    pub cost_mm: f32,
    /// Weighted cost of the same stops in selection order
    pub baseline_cost_mm: f32,
}

/// Cost of the closed tour `start -> points[order[..]] -> start`.
#[must_use]
pub fn tour_cost(metric: Metric, start: Pos2, points: &[Pos2], order: &[usize]) -> f32 {
    let mut at = start;
    let mut total = 0.0;
    for &i in order {
        total += metric.cost(at, points[i]);
        at = points[i];
    }
    total + metric.cost(at, start)
}

/// Visiting order (indices into `points`) of a cheap tour starting and ending at `start`.
#[must_use]
pub fn optimise(metric: Metric, start: Pos2, points: &[Pos2]) -> Vec<usize> {
    let mut order = nearest_neighbour(metric, start, points);
    two_opt(metric, start, points, &mut order);
    order
}

fn nearest_neighbour(metric: Metric, start: Pos2, points: &[Pos2]) -> Vec<usize> {
    let mut left: Vec<usize> = (0..points.len()).collect();
    let mut order = Vec::with_capacity(points.len());
    let mut at = start;
    while let Some(k) = left
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            metric
                .cost(at, points[**a])
                .total_cmp(&metric.cost(at, points[**b]))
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
fn two_opt(metric: Metric, start: Pos2, points: &[Pos2], order: &mut [usize]) {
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
                let before = metric.cost(prev, a) + metric.cost(b, next);
                let after = metric.cost(prev, b) + metric.cost(a, next);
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
    from: Pos2,
    to: Pos2,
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
    pub fn build(commands: &[Command], metric: Metric, speed: f32) -> Self {
        let speed = speed.max(1.0);
        let mut steps = Vec::with_capacity(commands.len());
        let (mut at, mut t) = (Pos2::ZERO, 0.0_f32); // the robot starts at home
        for command in commands {
            let (to, duration) = match command {
                Command::Home => (Pos2::ZERO, metric.cost(at, Pos2::ZERO) / speed),
                Command::MoveTo(p) => {
                    let to = pos2(p.x as f32, p.y as f32);
                    (to, metric.cost(at, to) / speed)
                }
                Command::Water(w) => (at, w.duration_ms as f32 / 1000.0),
            };
            steps.push(Step {
                start: t,
                duration,
                from: at,
                to,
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
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Time at which command `index` starts.
    #[must_use]
    pub fn start_of(&self, index: usize) -> f32 {
        self.steps.get(index).map_or(self.total, |s| s.start)
    }

    /// Active command and robot position (bed-relative mm) at time `t` seconds.
    #[must_use]
    pub fn at(&self, t: f32) -> Option<(usize, Pos2)> {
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
        Some((index, step.from + (step.to - step.from) * progress))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use planty_protocol::{PlantId, Point, Watering};

    const FLAT: Metric = Metric { y_cost: 1.0 };

    #[test]
    fn visits_every_point_once() {
        let pts: Vec<Pos2> = (0..20)
            .map(|i| pos2((i * 37 % 101) as f32, (i * 53 % 97) as f32))
            .collect();
        let mut order = optimise(FLAT, pos2(0., 0.), &pts);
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
        let better = optimise(FLAT, start, &pts);
        assert!(tour_cost(FLAT, start, &pts, &better) < tour_cost(FLAT, start, &pts, &given));
        assert!(tour_cost(FLAT, start, &pts, &better) < 401.0); // the perimeter
    }

    #[test]
    fn handles_tiny_inputs() {
        assert!(optimise(FLAT, Pos2::ZERO, &[]).is_empty());
        assert_eq!(optimise(FLAT, Pos2::ZERO, &[pos2(5., 5.)]), vec![0]);
    }

    #[test]
    fn y_moves_cost_more() {
        let m = Metric { y_cost: 2.0 };
        assert!((m.cost(Pos2::ZERO, pos2(0., 10.)) - 20.0).abs() < 1e-4);
        assert!((m.cost(Pos2::ZERO, pos2(10., 0.)) - 10.0).abs() < 1e-4);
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
        let timeline = Timeline::build(&commands, FLAT, 50.0);
        assert!((timeline.total() - 6.0).abs() < 1e-3); // 2 s there, 2 s water, 2 s back

        let (index, pos) = timeline.at(1.0).unwrap();
        assert_eq!(index, 1);
        assert!((pos.x - 50.0).abs() < 1e-3);
        assert_eq!(timeline.at(3.0).unwrap().0, 2);
    }
}
