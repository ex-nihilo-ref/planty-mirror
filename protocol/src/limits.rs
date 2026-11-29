//! Safety checks for jobs. The app runs them before sending, the firmware before executing.

pub const MACHINE: Limits = Limits {
    x_max: 1200,
    y_max: 3000,
    z_max: 1000,
    water_max_ms: 60_000,
};

const _: () = assert!(
    MACHINE.x_max > 0 && MACHINE.y_max > 0 && MACHINE.z_max > 0 && MACHINE.water_max_ms > 0
);

use crate::Command;

/// Physical limits of the machine in mm, bed-relative like the commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub x_max: i32,
    pub y_max: i32,
    /// Gantry height, the highest position of the tool
    pub z_max: i32,
    pub water_max_ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Violation {
    NotHomed,
    XOutOfRange,
    YOutOfRange,
    ZOutOfRange,
    WaterDuration,
}

impl core::fmt::Display for Violation {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::NotHomed => "the machine has to be homed first",
            Self::XOutOfRange => "X is outside the bed",
            Self::YOutOfRange => "Y is outside the bed",
            Self::ZOutOfRange => "height is outside the allowed range",
            Self::WaterDuration => "watering time is zero or too long",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValidationError {
    /// Position of the offending command in the job (0-based)
    pub index: usize,
    pub violation: Violation,
}

impl core::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "command {}: {}", self.index + 1, self.violation)
    }
}

/// Checks commands one at a time and remembers whether the machine has been homed.
#[derive(Clone, Copy, Debug)]
pub struct Validator {
    limits: Limits,
    homed: bool,
}

impl Validator {
    #[must_use]
    pub const fn new(limits: Limits) -> Self {
        Self {
            limits,
            homed: false,
        }
    }

    /// Forget the position, e.g. after an emergency stop. The next job has to start with `Home`.
    pub fn reset(&mut self) {
        self.homed = false;
    }

    /// # Errors
    /// The rule the command breaks. A rejected command changes nothing.
    pub fn check(&mut self, command: &Command) -> Result<(), Violation> {
        let l = self.limits;
        match command {
            Command::Home => self.homed = true,
            _ if !self.homed => return Err(Violation::NotHomed),
            Command::MoveTo(p) if !(0..=l.x_max).contains(&p.x) => {
                return Err(Violation::XOutOfRange);
            }
            Command::MoveTo(p) if !(0..=l.y_max).contains(&p.y) => {
                return Err(Violation::YOutOfRange);
            }
            Command::MoveZ(z) if !(0..=l.z_max).contains(z) => {
                return Err(Violation::ZOutOfRange);
            }
            Command::Water(w) if !(1..=l.water_max_ms).contains(&w.duration_ms) => {
                return Err(Violation::WaterDuration);
            }
            _ => {}
        }
        Ok(())
    }
}

impl Limits {
    /// Checks a whole job. It has to start with `Home`.
    ///
    /// # Errors
    /// The first violation, with the index of the command that caused it.
    pub fn validate(self, job: &[Command]) -> Result<(), ValidationError> {
        let mut validator = Validator::new(self);
        for (index, command) in job.iter().enumerate() {
            validator
                .check(command)
                .map_err(|violation| ValidationError { index, violation })?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PlantId, Point, Watering};

    const LIMITS: Limits = Limits {
        x_max: 1200,
        y_max: 3000,
        z_max: 1000,
        water_max_ms: 10_000,
    };

    fn water(ms: u32) -> Command {
        Command::Water(Watering {
            plant: PlantId::ZERO,
            duration_ms: ms,
        })
    }

    #[test]
    fn accepts_a_sane_job() {
        let job = [
            Command::Home,
            Command::MoveTo(Point { x: 100, y: 200 }),
            Command::MoveZ(300),
            water(2000),
            Command::MoveZ(900),
            Command::Home,
        ];
        assert_eq!(LIMITS.validate(&job), Ok(()));
    }

    #[test]
    fn requires_homing_first() {
        let err = ValidationError {
            index: 0,
            violation: Violation::NotHomed,
        };
        assert_eq!(LIMITS.validate(&[Command::MoveZ(10)]), Err(err));
    }

    #[test]
    fn reset_forgets_the_homing() {
        let mut v = Validator::new(LIMITS);
        assert_eq!(v.check(&Command::Home), Ok(()));
        assert_eq!(v.check(&Command::MoveZ(10)), Ok(()));
        v.reset();
        assert_eq!(v.check(&Command::MoveZ(10)), Err(Violation::NotHomed));
    }

    #[test]
    fn rejects_out_of_range_values() {
        for (command, violation) in [
            (
                Command::MoveTo(Point { x: 1201, y: 0 }),
                Violation::XOutOfRange,
            ),
            (
                Command::MoveTo(Point { x: 0, y: -1 }),
                Violation::YOutOfRange,
            ),
            (Command::MoveZ(1001), Violation::ZOutOfRange),
            (Command::MoveZ(-5), Violation::ZOutOfRange),
            (water(0), Violation::WaterDuration),
            (water(10_001), Violation::WaterDuration),
        ] {
            let job = [Command::Home, command];
            assert_eq!(
                LIMITS.validate(&job),
                Err(ValidationError {
                    index: 1,
                    violation
                })
            );
        }
    }
}
