mod catalog;
mod investigation;
mod motion;
mod resources;
mod spatial;
mod tactics;

use crate::art::PixelOutput;

pub(crate) use catalog::{entry, move_focus, window, CatalogId, Legacy, COUNT};

#[derive(Clone, Copy)]
struct Entry<Id> {
    id: Id,
    title: &'static str,
    objective: &'static [&'static str],
}

#[derive(Clone, Copy)]
pub(crate) enum Input {
    Left,
    Right,
    Confirm,
    // The foundation's empty packs ignore elapsed time until a timed pack arrives.
    Tick(#[allow(dead_code)] u32),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Outcome {
    pub(crate) won: bool,
    pub(crate) score: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PackRound {
    Tactics(u8, tactics::Round),
    Investigation(u8, investigation::Round),
    Motion(u8, motion::Round),
    Spatial(u8, spatial::Round),
    Resources(u8, resources::Round),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct ActiveRound(PackRound);

impl ActiveRound {
    pub(crate) fn start(index: u8, id: PackId, seed: u32) -> Self {
        let round = match id.0 {
            catalog::PackKind::Tactics(id) => {
                PackRound::Tactics(index, tactics::Round::start(id, seed))
            }
            catalog::PackKind::Investigation(id) => {
                PackRound::Investigation(index, investigation::Round::start(id, seed))
            }
            catalog::PackKind::Motion(id) => {
                PackRound::Motion(index, motion::Round::start(id, seed))
            }
            catalog::PackKind::Spatial(id) => {
                PackRound::Spatial(index, spatial::Round::start(id, seed))
            }
            catalog::PackKind::Resources(id) => {
                PackRound::Resources(index, resources::Round::start(id, seed))
            }
        };
        Self(round)
    }

    pub(crate) fn step(&mut self, input: Input) -> Option<Outcome> {
        match &mut self.0 {
            PackRound::Tactics(_, round) => round.step(input),
            PackRound::Investigation(_, round) => round.step(input),
            PackRound::Motion(_, round) => round.step(input),
            PackRound::Spatial(_, round) => round.step(input),
            PackRound::Resources(_, round) => round.step(input),
        }
    }

    pub(crate) fn visible(self) -> Self {
        let round = match self.0 {
            PackRound::Tactics(index, round) => PackRound::Tactics(index, round.visible()),
            PackRound::Investigation(index, round) => {
                PackRound::Investigation(index, round.visible())
            }
            PackRound::Motion(index, round) => PackRound::Motion(index, round.visible()),
            PackRound::Spatial(index, round) => PackRound::Spatial(index, round.visible()),
            PackRound::Resources(index, round) => PackRound::Resources(index, round.visible()),
        };
        Self(round)
    }

    pub(crate) fn heading(&self) -> (&'static str, &'static [&'static str]) {
        let index = match self.0 {
            PackRound::Tactics(index, _)
            | PackRound::Investigation(index, _)
            | PackRound::Motion(index, _)
            | PackRound::Spatial(index, _)
            | PackRound::Resources(index, _) => index,
        };
        entry(index).map_or(("", &[]), |entry| (entry.title, entry.objective))
    }

    pub(crate) fn draw<D: PixelOutput>(&self, out: &mut D) -> Result<(), D::Error> {
        match self.0 {
            PackRound::Tactics(_, round) => round.draw(out),
            PackRound::Investigation(_, round) => round.draw(out),
            PackRound::Motion(_, round) => round.draw(out),
            PackRound::Spatial(_, round) => round.draw(out),
            PackRound::Resources(_, round) => round.draw(out),
        }
    }
}

pub(crate) use catalog::PackId;
