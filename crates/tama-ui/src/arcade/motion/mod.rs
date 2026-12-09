use super::{Entry, Input, Outcome};

mod draw;
mod rules;
#[cfg(test)]
mod tests;

use rules::Rules;

const READY_MS: u16 = 1_800;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Id {
    BufferStop,
    UmbrellaLift,
    EchoDolly,
    SpringStitch,
    ValveCoupler,
    SlingReturn,
    CrossingArms,
    SlacklineReel,
    AirPuck,
    LanternSweep,
    LandslideLever,
    DoubleExposure,
    DyeWake,
    RollingHinge,
    BeltBridge,
    TowPair,
    TidalSluice,
    BrakeStack,
    FlywheelZero,
    MagnetFlip,
}

use Id::*;

pub(super) static GAMES: &[Entry<Id>] = &[
    entry(BufferStop, "Buffer Stop", &["Park the tram", "at marker 9"]),
    entry(
        UmbrellaLift,
        "Umbrella Lift",
        &["Match both vents", "to pass ledges"],
    ),
    entry(
        EchoDolly,
        "Echo Dolly",
        &["Replay both cams", "at marks 1 and 3"],
    ),
    entry(
        SpringStitch,
        "Spring Stitch",
        &["Close both", "spring latches"],
    ),
    entry(
        ValveCoupler,
        "Valve Coupler",
        &["Transfer 3 teeth", "without a slip"],
    ),
    entry(
        SlingReturn,
        "Sling Return",
        &["Launch and meet", "the parcel"],
    ),
    entry(
        CrossingArms,
        "Crossing Arms",
        &["Join both tips", "at a side bay"],
    ),
    entry(
        SlacklineReel,
        "Slackline Reel",
        &["Keep slack safe.", "Tie at center"],
    ),
    entry(AirPuck, "Air Puck", &["Bank one wall.", "Finish on 2"]),
    entry(
        LanternSweep,
        "Lantern Sweep",
        &["Light 3 buoys.", "Send all-clear"],
    ),
    entry(
        LandslideLever,
        "Landslide Lever",
        &["Stop the stone", "in the pocket"],
    ),
    entry(
        DoubleExposure,
        "Double Exposure",
        &["Take 2 portraits", "with zero blanks"],
    ),
    entry(DyeWake, "Dye Wake", &["Paint 3 marks", "with no smears"]),
    entry(
        RollingHinge,
        "Rolling Hinge",
        &["Fit both arches", "without a scrape"],
    ),
    entry(
        BeltBridge,
        "Belt Bridge",
        &["Queue +1, 0, -1", "to reach dock"],
    ),
    entry(
        TowPair,
        "Tow Pair",
        &["Dock both carts", "with rope intact"],
    ),
    entry(TidalSluice, "Tidal Sluice", &["Send A right", "and B left"]),
    entry(BrakeStack, "Brake Stack", &["Meet the wedge", "at speed 1"]),
    entry(
        FlywheelZero,
        "Flywheel Zero",
        &["Apply 2 kicks", "with zero twist"],
    ),
    entry(
        MagnetFlip,
        "Magnet Flip",
        &["Cross the line.", "Trap at cell 5"],
    ),
];

const fn entry(id: Id, title: &'static str, objective: &'static [&'static str]) -> Entry<Id> {
    Entry {
        id,
        title,
        objective,
    }
}

impl Id {
    const fn timing(self) -> (u32, u8) {
        match self {
            BufferStop => (1_400, 6),
            ValveCoupler => (1_400, 8),
            AirPuck => (1_400, 7),
            LanternSweep | TidalSluice => (1_400, 5),
            LandslideLever | FlywheelZero => (1_400, 3),
            UmbrellaLift => (1_800, 8),
            EchoDolly => (1_500, 8),
            SpringStitch => (1_200, 12),
            SlingReturn | DyeWake => (1_700, 7),
            CrossingArms | TowPair => (1_200, 8),
            SlacklineReel => (1_500, 7),
            BeltBridge | BrakeStack => (1_800, 7),
            DoubleExposure => (1_500, 6),
            RollingHinge => (1_300, 4),
            MagnetFlip => (2_200, 6),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Round {
    id: Id,
    rules: Rules,
    frame: u8,
    remainder_ms: u16,
    ready_ms: u16,
    finished: bool,
}

impl Round {
    pub(super) const fn start(id: Id, _seed: u32) -> Self {
        Self {
            id,
            rules: Rules::start(id),
            frame: 0,
            remainder_ms: 0,
            ready_ms: READY_MS,
            finished: false,
        }
    }

    pub(super) fn step(&mut self, input: Input) -> Option<Outcome> {
        if self.finished {
            return None;
        }
        let result = match input {
            Input::Left => {
                self.rules.turn(-1);
                None
            }
            Input::Right => {
                self.rules.turn(1);
                None
            }
            Input::Confirm => self.rules.confirm(self.frame),
            Input::Tick(ms) => self.tick(ms),
        };
        self.finished = result.is_some();
        result
    }

    fn tick(&mut self, ms: u32) -> Option<Outcome> {
        let (frame_ms, limit) = self.id.timing();
        let ready = ms.min(u32::from(self.ready_ms));
        self.ready_ms -= ready as u16;
        let elapsed = u32::from(self.remainder_ms).saturating_add(ms - ready);
        let pending = (elapsed / frame_ms).min(u32::from(limit - self.frame));
        self.remainder_ms = (elapsed % frame_ms) as u16;
        for _ in 0..pending {
            self.frame += 1;
            if let Some(outcome) = self.rules.advance(self.frame) {
                return Some(outcome);
            }
        }
        (self.frame == limit).then(|| self.rules.outcome(false))
    }

    fn quarter_ms(self) -> u16 {
        (self.id.timing().0 / 4) as u16
    }

    pub(super) fn visible(self) -> Self {
        Self {
            remainder_ms: self.remainder_ms / self.quarter_ms() * self.quarter_ms(),
            ready_ms: u16::from(self.ready_ms != 0),
            rules: self.rules.visible(),
            finished: false,
            ..self
        }
    }
}
