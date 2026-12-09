mod draw;
mod play;
mod rules;

use super::{Entry, Input, Outcome};
use crate::art::PixelOutput;
use play::Play;

pub(super) use play::Id;
pub(super) static GAMES: &[Entry<Id>] = play::ENTRIES;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Round(Play);

impl Round {
    pub(super) fn start(id: Id, _seed: u32) -> Self {
        Self(Play::start(id))
    }

    pub(super) fn step(&mut self, input: Input) -> Option<Outcome> {
        match input {
            Input::Left => self.0.rotate(false),
            Input::Right => self.0.rotate(true),
            Input::Confirm => {
                return self.0.confirm().map(|won| Outcome {
                    won,
                    score: u8::from(won),
                });
            }
            Input::Tick(_) => {}
        }
        None
    }

    pub(super) fn visible(self) -> Self {
        self
    }

    pub(super) fn draw<D: PixelOutput>(&self, out: &mut D) -> Result<(), D::Error> {
        draw::playfield(self.0, out)
    }
}
