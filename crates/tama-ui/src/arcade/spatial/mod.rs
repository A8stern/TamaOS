use crate::art::PixelOutput;

use super::{Entry, Input, Outcome};

mod geometry;
mod rules;
#[cfg(test)]
mod tests;
mod view;

use rules::Board;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Id {
    Quilt,
    Survey,
    Roads,
    Prism,
    Belts,
    Biscuits,
    Towers,
    Fold,
    Lanes,
    Trolleys,
    Paint,
    Echo,
    Rain,
    Luggage,
    Tripod,
    Spores,
    Parcels,
    Gears,
    Xray,
    Patch,
}

pub(super) static GAMES: &[Entry<Id>] = &[
    Entry {
        id: Id::Quilt,
        title: "QUILT PARITY",
        objective: &["FLIP FOUR TILES", "MATCH THE QUILT"],
    },
    Entry {
        id: Id::Survey,
        title: "BLOCK SURVEY",
        objective: &["CUT THREE AREAS", "MATCH THEIR SUMS"],
    },
    Entry {
        id: Id::Roads,
        title: "CUL-DE-SAC",
        objective: &["LINK EVERY HOME", "MARKED LEAVES"],
    },
    Entry {
        id: Id::Prism,
        title: "PRISM RELAY",
        objective: &["FLIP THE MIRRORS", "HIT BOTH TARGETS"],
    },
    Entry {
        id: Id::Belts,
        title: "BELT EXCHANGE",
        objective: &["SHIFT THE BELTS", "MATCH THE TILES"],
    },
    Entry {
        id: Id::Biscuits,
        title: "BISCUIT TILT",
        objective: &["TILT THE TRAY", "PARK EACH BISCUIT"],
    },
    Entry {
        id: Id::Towers,
        title: "WINDOW TOWERS",
        objective: &["USE 1-4 PER LINE", "MATCH EACH VIEW"],
    },
    Entry {
        id: Id::Fold,
        title: "CARBON FOLD",
        objective: &["FOLD BOTH CREASES", "MATCH THE PRINT"],
    },
    Entry {
        id: Id::Lanes,
        title: "ONE PASS",
        objective: &["USE EACH LANE", "END AT THE DEPOT"],
    },
    Entry {
        id: Id::Trolleys,
        title: "TWIN TROLLEY",
        objective: &["MOVE OPPOSITE", "PARK BOTH"],
    },
    Entry {
        id: Id::Paint,
        title: "LAST COAT",
        objective: &["LAYER THE STRIPS", "MATCH THE PAINT"],
    },
    Entry {
        id: Id::Echo,
        title: "COURTYARD ECHO",
        objective: &["MOVE TWO BEACONS", "MATCH FIVE RANGES"],
    },
    Entry {
        id: Id::Rain,
        title: "RAIN DIVIDE",
        objective: &["ADJUST 2 SADDLES", "DRAIN 6 AND 10"],
    },
    Entry {
        id: Id::Luggage,
        title: "LUGGAGE SIDING",
        objective: &["STACK AND SEND", "MATCH THE ORDER"],
    },
    Entry {
        id: Id::Tripod,
        title: "TRIPOD DOCK",
        objective: &["MOVE AND PIVOT", "FILL THE SOCKETS"],
    },
    Entry {
        id: Id::Spores,
        title: "SPORE CENSUS",
        objective: &["EDIT ONE SPORE", "MATCH AFTER TWO"],
    },
    Entry {
        id: Id::Parcels,
        title: "PARCEL CHAIN",
        objective: &["REINSERT TAGS", "FOLLOW ALL CLUES"],
    },
    Entry {
        id: Id::Gears,
        title: "COUNTERTURN",
        objective: &["TURN LINKED GEARS", "ALIGN ALL THREE"],
    },
    Entry {
        id: Id::Xray,
        title: "CRATE X-RAY",
        objective: &["PLACE CUBES", "MATCH THREE VIEWS"],
    },
    Entry {
        id: Id::Patch,
        title: "PATCH REGISTER",
        objective: &["SWAP THE TILES", "MATCH EVERY SEAM"],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Round {
    id: Id,
    board: Board,
    focus: u8,
    operand: Option<u8>,
    left: Option<u8>,
    blocked: bool,
    ended: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Select,
    Progress,
    Blocked,
    Win,
    Loss,
}

impl Round {
    pub(super) fn start(id: Id, _seed: u32) -> Self {
        let left = match id {
            Id::Belts | Id::Gears => Some(6),
            Id::Biscuits | Id::Tripod => Some(8),
            Id::Trolleys => Some(9),
            _ => None,
        };
        Self {
            id,
            board: Board::start(id),
            focus: 0,
            operand: None,
            left,
            blocked: false,
            ended: false,
        }
    }

    fn has_reset_leave(&self) -> bool {
        matches!(
            self.id,
            Id::Quilt
                | Id::Survey
                | Id::Roads
                | Id::Prism
                | Id::Towers
                | Id::Lanes
                | Id::Echo
                | Id::Rain
                | Id::Parcels
                | Id::Xray
                | Id::Patch
        )
    }

    fn count(&self) -> u8 {
        self.board.choices(self.operand)
            + if self.operand.is_some() {
                1
            } else if self.has_reset_leave() {
                2
            } else {
                0
            }
    }

    pub(super) fn step(&mut self, event: Input) -> Option<Outcome> {
        if self.ended {
            return None;
        }
        let count = self.count();
        match event {
            Input::Tick(_) => return None,
            Input::Left if count > 0 => {
                self.focus = if self.focus == 0 {
                    count - 1
                } else {
                    self.focus - 1
                };
                self.blocked = false;
                return None;
            }
            Input::Right if count > 0 => {
                self.focus = (self.focus + 1) % count;
                self.blocked = false;
                return None;
            }
            Input::Confirm if count > 0 => {}
            _ => return None,
        }

        let choices = self.board.choices(self.operand);
        if self.focus >= choices {
            if let Some(first) = self.operand.take() {
                self.focus = first;
            } else if self.focus == choices {
                *self = Self::start(self.id, 0);
            } else {
                return self.finish(false);
            }
            self.blocked = false;
            return None;
        }

        self.blocked = false;
        match self.board.apply(self.focus, self.operand) {
            Change::Select => {
                self.operand = Some(self.focus);
                self.focus = 0;
            }
            Change::Blocked => self.blocked = true,
            Change::Loss => return self.finish(false),
            Change::Win => return self.finish(true),
            Change::Progress => {
                if let Some(left) = &mut self.left {
                    *left -= 1;
                    if *left == 0 {
                        return self.finish(false);
                    }
                }
                if let Some(first) = self.operand.take() {
                    self.focus = first;
                }
                self.focus = self.focus.min(self.count().saturating_sub(1));
            }
        }
        None
    }

    fn finish(&mut self, won: bool) -> Option<Outcome> {
        self.ended = true;
        Some(Outcome {
            won,
            score: u8::from(won),
        })
    }

    pub(super) fn draw<D: PixelOutput>(&self, out: &mut D) -> Result<(), D::Error> {
        self.draw_playfield(out)
    }

    pub(super) fn visible(self) -> Self {
        self
    }
}
