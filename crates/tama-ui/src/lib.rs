#![no_std]
#![forbid(unsafe_code)]

mod arcade;
mod art;
mod doorstep;
mod furniture;
mod game;
mod menu;

pub use art::{
    draw, draw_menu, draw_save_warning, resident_name, PixelOutput, Region, VisualFrame, HEIGHT,
    WIDTH,
};
pub use game::{Game, ALBUM_CAPACITY, CHECKPOINT_LEN, SAVE_LEN};
pub use menu::{
    slot_label, slot_title, MenuAction, MenuContext, MenuScreen, MenuState, SlotStatus, SLOT_COUNT,
};
