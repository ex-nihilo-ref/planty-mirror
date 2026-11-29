#![no_std]
mod limits;

pub use limits::{Limits, MACHINE, ValidationError, Validator, Violation};

extern crate alloc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct PlantId(u32);

impl core::fmt::Display for PlantId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl PlantId {
    pub const ZERO: Self = Self(0);

    #[must_use]
    pub fn next(self) -> Option<Self> {
        self.0.checked_add(1).map(Self)
    }

    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Watering {
    /// Only for logging and status feedback
    pub plant: PlantId,
    pub duration_ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Command {
    /// Drive to the home position (the bed origin).
    Home,
    /// Drive to a position on the bed.
    MoveTo(Point),
    /// Move the tool to a height in mm above the bed (0 = soil).
    MoveZ(i32),
    /// Run the pump at the current position.
    Water(Watering),
}

/// Messages are one JSON object each, terminated by this byte.
pub const DELIMITER: u8 = b'\n';

/// Longest possible encoded command (`Water` with maximal numbers is 55 bytes).
pub const MAX_MESSAGE: usize = 64;

/// Writes `command` as JSON into `buf` and returns the number of bytes used.
///
/// # Errors
/// Fails if `buf` is too small; `MAX_MESSAGE` bytes always suffice.
pub fn encode(command: &Command, buf: &mut [u8]) -> Result<usize, serde_json_core::ser::Error> {
    serde_json_core::to_slice(command, buf)
}

/// Parses one JSON message (without the delimiter).
///
/// # Errors
/// Fails on malformed JSON or unknown commands.
pub fn decode(bytes: &[u8]) -> Result<Command, serde_json_core::de::Error> {
    serde_json_core::from_slice(bytes).map(|(command, _used)| command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_wire_format() {
        let mut buf = [0u8; MAX_MESSAGE];
        let commands = [
            Command::Home,
            Command::MoveTo(Point { x: 250, y: -3 }),
            Command::Water(Watering {
                plant: PlantId::ZERO.next().unwrap(),
                duration_ms: 2000,
            }),
            Command::MoveZ(350),
        ];
        for command in commands {
            let n = encode(&command, &mut buf).unwrap();
            assert_eq!(decode(&buf[..n]).unwrap(), command);
        }
        let n = encode(&commands[1], &mut buf).unwrap();
        assert_eq!(&buf[..n], br#"{"MoveTo":{"x":250,"y":-3}}"#);
        let n = encode(&commands[3], &mut buf).unwrap();
        assert_eq!(&buf[..n], br#"{"MoveZ":350}"#);
    }
}
