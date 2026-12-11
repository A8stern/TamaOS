#![no_std]
#![forbid(unsafe_code)]

mod cooking;
mod garden;
mod pet;

pub use cooking::{cook, CookingResult, Ingredient, Meal, STOVE_BURNS_MS, STOVE_READY_MS};
pub use garden::{Garden, Growth, Plant};
pub use pet::PetState;

/// Elapsed monotonic time supplied by the application loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElapsedMillis(u32);

impl ElapsedMillis {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

/// Hardware-independent input consumed by application and domain logic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputEvent {
    RotateLeft,
    RotateRight,
    Confirm,
    Back,
    OpenCare,
    OpenRooms,
    Visit,
    Tick(ElapsedMillis),
}
