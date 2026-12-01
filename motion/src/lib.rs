#![no_std]
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use libm::{roundf, sqrtf};

/// Static configuration of one axis. All values must be greater than zero.
#[derive(Clone, Copy, Debug)]
pub struct Axis {
    pub steps_per_mm: f32,
    /// mm/s
    pub max_speed: f32,
    /// mm/s²
    pub accel: f32,
    /// Usable travel in mm; valid positions are `0..=length`
    pub length: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    OutOfRange,
}

impl Axis {
    #[must_use]
    pub fn to_steps(&self, mm: f32) -> i32 {
        roundf(mm * self.steps_per_mm) as i32
    }

    #[must_use]
    pub fn to_mm(&self, steps: i32) -> f32 {
        steps as f32 / self.steps_per_mm
    }

    /// Plans a move from the absolute position `from` (in steps) to `to_mm`.
    ///
    /// # Errors
    /// `OutOfRange` if the target lies outside `0..=length`.
    pub fn plan(&self, from: i32, to_mm: f32) -> Result<Move, Error> {
        debug_assert!(
            self.steps_per_mm > 0.0
                && self.max_speed > 0.0
                && self.accel > 0.0
                && self.length > 0.0,
            "axis values must be greater than zero: {self:?}"
        );
        if !(0.0..=self.length).contains(&to_mm) {
            return Err(Error::OutOfRange);
        }
        let target = self.to_steps(to_mm);
        Ok(Move::new(self, target - from, target))
    }
}

/// A planned move. Iterating yields the delay in microseconds before each step.
#[derive(Clone, Debug)]
pub struct Move {
    /// Absolute position in steps once the move is done; store it as the new position.
    pub target: i32,
    /// Direction pin level: `true` = towards larger positions.
    pub forward: bool,
    steps: u32,
    n_acc: u32,
    /// Delay of the first step in seconds: `sqrt(2 / (a * steps_per_mm))`
    k: f32,
    /// Delay of the steps between ramps in seconds
    cruise: f32,
    i: u32,
}

/// Delay before the n-th step (n >= 1) while accelerating from standstill.
fn accel_delay(k: f32, n: u32) -> f32 {
    k / (sqrtf(n as f32) + sqrtf((n - 1) as f32))
}

impl Move {
    fn new(axis: &Axis, delta: i32, target: i32) -> Self {
        let steps = delta.unsigned_abs();
        let spm = axis.steps_per_mm;
        let k = sqrtf(2.0 / (axis.accel * spm));

        // Steps needed to reach full speed: v² / 2a, converted to steps.
        let full = (axis.max_speed * axis.max_speed * spm / (2.0 * axis.accel)) as u32;
        // Short moves never reach full speed: accelerate for half, decelerate for half.
        let n_acc = full.min(steps / 2);
        let cruise = if n_acc == full {
            1.0 / (axis.max_speed * spm)
        } else {
            accel_delay(k, n_acc + 1) // the single middle step of an odd triangle move
        };

        Self {
            target,
            forward: delta >= 0,
            steps,
            n_acc,
            k,
            cruise,
            i: 0,
        }
    }
}

impl Iterator for Move {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.i >= self.steps {
            return None;
        }
        let delay = if self.i < self.n_acc {
            accel_delay(self.k, self.i + 1)
        } else if self.i < self.steps - self.n_acc {
            self.cruise
        } else {
            accel_delay(self.k, self.steps - self.i) // mirror of the acceleration
        };
        self.i += 1;
        Some(roundf(delay * 1e6) as u32)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = (self.steps - self.i) as usize;
        (left, Some(left))
    }
}
impl ExactSizeIterator for Move {}

/// Seconds to travel `distance` mm from standstill to standstill (trapezoid or triangle).
#[must_use]
pub fn travel_time(distance: f32, max_speed: f32, accel: f32) -> f32 {
    let d = distance.abs();
    if d * accel < max_speed * max_speed {
        2.0 * sqrtf(d / accel) // never reaches full speed
    } else {
        d / max_speed + max_speed / accel
    }
}

#[must_use]
pub fn travel_position(t: f32, distance: f32, max_speed: f32, accel: f32) -> f32 {
    let d = distance.abs();
    let peak = max_speed.min(sqrtf(accel * d)); // speed actually reached
    if peak <= 0.0 {
        return d;
    }
    let t_acc = peak / accel;
    let d_acc = 0.5 * peak * t_acc;
    let t_cruise = ((d - 2.0 * d_acc) / peak).max(0.0);
    let total = 2.0 * t_acc + t_cruise;

    let t = t.clamp(0.0, total);
    if t < t_acc {
        0.5 * accel * t * t
    } else if t < t_acc + t_cruise {
        d_acc + peak * (t - t_acc)
    } else {
        let remaining = total - t;
        d - 0.5 * accel * remaining * remaining
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use std::vec::Vec;

    use super::*;

    fn axis() -> Axis {
        Axis {
            steps_per_mm: 80.0,
            max_speed: 100.0,
            accel: 100.0,
            length: 1000.0,
        }
    }

    #[test]
    fn mm_and_steps_round_trip() {
        let a = axis();
        assert_eq!(a.to_steps(12.5), 1000);
        assert!((a.to_mm(1000) - 12.5).abs() < 1e-4);
    }

    #[test]
    fn rejects_targets_outside_the_axis() {
        assert_eq!(axis().plan(0, -0.1).unwrap_err(), Error::OutOfRange);
        assert_eq!(axis().plan(0, 1000.1).unwrap_err(), Error::OutOfRange);
    }

    #[test]
    fn emits_one_delay_per_step_and_tracks_direction() {
        let a = axis();
        let mv = a.plan(800, 5.0).unwrap(); // 800 -> 400 steps
        assert!(!mv.forward);
        assert_eq!(mv.target, 400);
        assert_eq!(mv.count(), 400);
        assert_eq!(a.plan(400, 5.0).unwrap().count(), 0);
    }

    #[test]
    fn delays_add_up_to_the_travel_time() {
        let a = axis();
        for mm in [500.0, 10.0, 0.5] {
            let total: f32 = a.plan(0, mm).unwrap().map(|d| d as f32).sum::<f32>() / 1e6;
            let expected = travel_time(mm, a.max_speed, a.accel);
            assert!(
                (total - expected).abs() < expected * 0.01,
                "{mm} mm: {total} vs {expected}"
            );
        }
    }

    #[test]
    fn profile_is_symmetric_and_respects_max_speed() {
        let a = axis();
        let min_delay = 1e6 / (a.max_speed * a.steps_per_mm) - 1.0; // 1 µs rounding
        for mm in [500.0, 10.0, 0.5, 0.0125 * 3.0] {
            let delays: Vec<u32> = a.plan(0, mm).unwrap().collect();
            let mut reversed = delays.clone();
            reversed.reverse();
            assert_eq!(delays, reversed, "{mm} mm");
            assert!(delays.iter().all(|&d| d as f32 >= min_delay), "{mm} mm");
        }
    }

    #[test]
    fn position_follows_the_profile() {
        let (v, a) = (100.0, 500.0);
        for d in [500.0, 10.0] {
            let total = travel_time(d, v, a);
            assert!(travel_position(0.0, d, v, a).abs() < 1e-4);
            assert!((travel_position(total, d, v, a) - d).abs() < 1e-3);
            assert!((travel_position(total / 2.0, d, v, a) - d / 2.0).abs() < 1e-2);
            let mut last = 0.0;
            for i in 0..=100 {
                let p = travel_position(total * i as f32 / 100.0, d, v, a);
                assert!(p >= last - 1e-4, "not monotonic at {i}");
                last = p;
            }
        }
    }
}
