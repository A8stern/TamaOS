#![no_std]
#![forbid(unsafe_code)]

mod art;
mod game;

pub use art::{draw, PixelOutput, Region, VisualFrame, HEIGHT, WIDTH};
pub use game::{Game, SAVE_LEN};
