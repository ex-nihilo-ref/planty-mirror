#![no_std]
extern crate alloc;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(transparent)]
pub struct PlantId(u32);

impl PlantId {
    pub fn increment(&mut self) {
        self.0 += 1;
    }
    #[must_use]
    pub fn value(&self) -> u32 {
        self.0
    }
    pub const ZERO: Self = Self(0);
}
