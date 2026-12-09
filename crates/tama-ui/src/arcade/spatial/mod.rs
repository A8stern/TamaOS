use super::{Entry, Input, Outcome};
use crate::art::PixelOutput;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Id {
    _private: (),
}

pub(super) static GAMES: &[Entry<Id>] = &[];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Round;

impl Round {
    pub(super) fn start(_id: Id, _seed: u32) -> Self {
        Self
    }

    pub(super) fn step(&mut self, _input: Input) -> Option<Outcome> {
        None
    }

    pub(super) fn visible(self) -> Self {
        self
    }

    pub(super) fn draw<D: PixelOutput>(&self, _out: &mut D) -> Result<(), D::Error> {
        Ok(())
    }
}
