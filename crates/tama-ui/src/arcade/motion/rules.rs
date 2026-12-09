use super::{Id, Outcome};

pub(super) const KICKS: [i8; 3] = [2, 1, 1];
pub(super) const LOAD: [i8; 5] = [1, 1, -1, -1, 0];
pub(super) const BELT_ROUTE: [i8; 3] = [1, 0, -1];
pub(super) const BUOYS: u8 = (1 << 7) | (1 << 1) | (1 << 3);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Rules {
    Tram {
        x: i8,
        speed: i8,
        drag: i8,
        braked: bool,
    },
    Lift {
        height: i8,
        vent: i8,
        lifted: bool,
        ledge: bool,
    },
    Dolly {
        a: i8,
        b: i8,
        recorded: u8,
        samples: [i8; 3],
        replay: Option<u8>,
    },
    Spring {
        tension: i8,
        cap: i8,
        shots: u8,
        closed: u8,
    },
    Valve {
        ratio: i8,
        coupled: bool,
        streak: u8,
        best: u8,
    },
    Sling {
        cradle: i8,
        flight: Option<(i8, u8)>,
    },
    Arms {
        a: i8,
        b: i8,
        motion: i8,
        attempts: u8,
    },
    Reel {
        slack: i8,
        speed: i8,
        safe_frames: u8,
    },
    Puck {
        x: i8,
        speed: i8,
        bumper: i8,
        shot: Option<u8>,
        used: bool,
        banks: u8,
    },
    Lantern {
        heading: i8,
        setting: i8,
        lit: u8,
    },
    Stone {
        x: i8,
        velocity: i8,
        selected: i8,
        gravity: i8,
        switched: bool,
    },
    Exposure {
        length: i8,
        remaining: u8,
        hits: u8,
    },
    Brush {
        x: i8,
        drift: i8,
        down: bool,
        marks: u8,
    },
    Hinge {
        angle: i8,
        reversed: bool,
        locked: bool,
    },
    Belt {
        command: i8,
        input: Option<i8>,
        output: Option<i8>,
        legs: u8,
    },
    Tow {
        front: i8,
        rear: i8,
        drive: i8,
        power_front: bool,
    },
    Sluice {
        a: i8,
        b: i8,
        current: i8,
        reverse: bool,
        exited: u8,
    },
    Stamp {
        height: i8,
        wedge: i8,
        braked: bool,
    },
    Flywheel {
        sign: i8,
        coupled: bool,
        applied: u8,
        twist: i8,
    },
    Magnet {
        bead: i8,
        field: i8,
        attract: bool,
        crossed: bool,
    },
}

impl Rules {
    pub(super) const fn start(id: Id) -> Self {
        match id {
            Id::BufferStop => Self::Tram {
                x: 0,
                speed: 3,
                drag: 0,
                braked: false,
            },
            Id::UmbrellaLift => Self::Lift {
                height: 0,
                vent: 0,
                lifted: false,
                ledge: false,
            },
            Id::EchoDolly => Self::Dolly {
                a: 0,
                b: 2,
                recorded: 0,
                samples: [0; 3],
                replay: None,
            },
            Id::SpringStitch => Self::Spring {
                tension: 0,
                cap: 1,
                shots: 0,
                closed: 0,
            },
            Id::ValveCoupler => Self::Valve {
                ratio: 1,
                coupled: false,
                streak: 0,
                best: 0,
            },
            Id::SlingReturn => Self::Sling {
                cradle: 0,
                flight: None,
            },
            Id::CrossingArms => Self::Arms {
                a: 0,
                b: 4,
                motion: 0,
                attempts: 0,
            },
            Id::SlacklineReel => Self::Reel {
                slack: 2,
                speed: 0,
                safe_frames: 0,
            },
            Id::AirPuck => Self::Puck {
                x: 0,
                speed: 2,
                bumper: 2,
                shot: None,
                used: false,
                banks: 0,
            },
            Id::LanternSweep => Self::Lantern {
                heading: 0,
                setting: 1,
                lit: 0,
            },
            Id::LandslideLever => Self::Stone {
                x: 0,
                velocity: 0,
                selected: 1,
                gravity: 1,
                switched: false,
            },
            Id::DoubleExposure => Self::Exposure {
                length: 1,
                remaining: 0,
                hits: 0,
            },
            Id::DyeWake => Self::Brush {
                x: 2,
                drift: 0,
                down: false,
                marks: 0,
            },
            Id::RollingHinge => Self::Hinge {
                angle: 0,
                reversed: false,
                locked: false,
            },
            Id::BeltBridge => Self::Belt {
                command: 0,
                input: None,
                output: None,
                legs: 0,
            },
            Id::TowPair => Self::Tow {
                front: 2,
                rear: 0,
                drive: 0,
                power_front: true,
            },
            Id::TidalSluice => Self::Sluice {
                a: 2,
                b: 1,
                current: 1,
                reverse: false,
                exited: 0,
            },
            Id::BrakeStack => Self::Stamp {
                height: 7,
                wedge: 1,
                braked: false,
            },
            Id::FlywheelZero => Self::Flywheel {
                sign: 1,
                coupled: false,
                applied: 0,
                twist: 0,
            },
            Id::MagnetFlip => Self::Magnet {
                bead: 2,
                field: 1,
                attract: false,
                crossed: false,
            },
        }
    }

    pub(super) fn turn(&mut self, delta: i8) {
        match self {
            Self::Tram { drag, .. } => adjust(drag, delta, 0, 2),
            Self::Lift { vent, .. } => adjust(vent, delta, -1, 1),
            Self::Dolly {
                b, replay: Some(_), ..
            } => adjust(b, delta, 0, 4),
            Self::Dolly {
                a,
                recorded: 0..=2,
                replay: None,
                ..
            } => adjust(a, delta, 0, 4),
            Self::Spring { cap, .. } => adjust(cap, delta, 1, 3),
            Self::Valve { ratio, .. } => adjust(ratio, delta, 1, 3),
            Self::Sling { cradle, .. } => *cradle = (*cradle + delta).rem_euclid(6),
            Self::Arms { motion, .. } => adjust(motion, delta, -1, 1),
            Self::Reel { speed, .. } => adjust(speed, delta, -1, 1),
            Self::Puck {
                bumper, shot: None, ..
            } => adjust(bumper, delta, 1, 5),
            Self::Lantern { setting, .. } => adjust(setting, delta, 0, 2),
            Self::Stone {
                selected,
                switched: false,
                ..
            } => adjust(selected, delta, 0, 2),
            Self::Exposure { length, .. } => adjust(length, delta, 1, 2),
            Self::Brush { drift, .. } => adjust(drift, delta, -1, 1),
            Self::Hinge {
                angle,
                locked: false,
                ..
            } => adjust(angle, delta, -1, 1),
            Self::Belt { command, .. } => adjust(command, delta, -1, 1),
            Self::Tow { drive, .. } => adjust(drive, delta, -1, 1),
            Self::Sluice { current, .. } => *current = delta,
            Self::Stamp { wedge, .. } => adjust(wedge, delta, 1, 3),
            Self::Flywheel { sign, .. } => *sign = delta,
            Self::Magnet { field, .. } => adjust(field, delta, 1, 5),
            Self::Dolly { .. } | Self::Hinge { .. } | Self::Puck { .. } | Self::Stone { .. } => {}
        }
    }

    pub(super) fn confirm(&mut self, frame: u8) -> Option<Outcome> {
        match self {
            Self::Tram { braked, .. } | Self::Stamp { braked, .. } => *braked = true,
            Self::Lift { lifted, .. } => *lifted = !*lifted,
            Self::Dolly { replay, .. } if frame >= 3 && replay.is_none() => *replay = Some(0),
            Self::Spring {
                tension,
                shots,
                closed,
                ..
            } => {
                *shots += 1;
                *closed += u8::from(tension.unsigned_abs() == *closed + 2);
                *tension = 0;
                if *closed == 2 || *shots == 3 {
                    let won = *closed == 2;
                    return Some(self.outcome(won));
                }
            }
            Self::Valve {
                coupled, streak, ..
            } => {
                *coupled = !*coupled;
                *streak = 0;
            }
            Self::Sling { cradle, flight } if flight.is_none() => *flight = Some((*cradle, 0)),
            Self::Arms { a, b, attempts, .. } => {
                *attempts += 1;
                if *a == *b && matches!(*a, 2 | 4) {
                    return Some(self.outcome(true));
                }
                if *attempts == 2 {
                    return Some(self.outcome(false));
                }
            }
            Self::Reel { slack, .. } => {
                let won = frame >= 5 && *slack == 2;
                return Some(self.outcome(won));
            }
            Self::Puck { shot, .. } if shot.is_none() => *shot = Some(0),
            Self::Lantern { lit, .. } => {
                let won = *lit == BUOYS;
                return Some(self.outcome(won));
            }
            Self::Stone {
                gravity,
                selected,
                switched,
                ..
            } if !*switched => {
                *gravity = [-2, -1, 1][*selected as usize];
                *switched = true;
            }
            Self::Exposure {
                length, remaining, ..
            } if *remaining == 0 => *remaining = length.unsigned_abs(),
            Self::Brush { down, .. } => *down = !*down,
            Self::Hinge { reversed, .. } => *reversed = !*reversed,
            Self::Belt { command, input, .. } if input.is_none() => *input = Some(*command),
            Self::Tow { power_front, .. } => *power_front = !*power_front,
            Self::Sluice { reverse, .. } => *reverse = !*reverse,
            Self::Flywheel { coupled, .. } => *coupled = !*coupled,
            Self::Magnet { attract, .. } => *attract = !*attract,
            _ => {}
        };
        None
    }

    pub(super) fn advance(&mut self, frame: u8) -> Option<Outcome> {
        let won = match self {
            Self::Tram {
                x,
                speed,
                drag,
                braked,
            } => {
                *x += *speed;
                if *braked {
                    *speed = (*speed - *drag).max(0);
                }
                if *x > 9 || *speed == 0 {
                    Some(*x == 9 && *speed == 0)
                } else {
                    None
                }
            }
            Self::Lift {
                height,
                vent,
                lifted,
                ledge,
            } => {
                if !*lifted {
                    *height = (*height - 1).max(0);
                    return None;
                }
                *height += 1;
                match *height {
                    2 if !*ledge && *vent != -1 => Some(false),
                    2 => {
                        *ledge = true;
                        None
                    }
                    4 => Some(*vent == 1),
                    _ => None,
                }
            }
            Self::Dolly {
                a,
                b,
                recorded,
                samples,
                replay,
            } => {
                let Some(index) = replay else {
                    if let Some(sample) = samples.get_mut(usize::from(frame - 1)) {
                        *sample = *a;
                        *recorded += 1;
                    }
                    return None;
                };
                *a = samples[usize::from(*index)];
                *index += 1;
                if *a == 1 && *b == 3 {
                    Some(true)
                } else {
                    (*index == 3).then_some(false)
                }
            }
            Self::Spring { tension, cap, .. } => {
                *tension += (*cap - *tension).signum();
                None
            }
            Self::Valve {
                ratio,
                coupled,
                streak,
                best,
            } => {
                if !*coupled {
                    return None;
                }
                if *ratio * valve_input(frame) != 2 {
                    *coupled = false;
                    *streak = 0;
                    return None;
                }
                *streak += 1;
                *best = (*best).max(*streak);
                (*streak == 3).then_some(true)
            }
            Self::Sling {
                cradle,
                flight: Some((launch, age)),
            } => {
                *age += 1;
                (*age == 3).then_some(*cradle == (*launch + 1) % 6)
            }
            Self::Arms { a, b, motion, .. } => {
                *a = (*a + 1).rem_euclid(5);
                *b = (*b + *motion).rem_euclid(5);
                None
            }
            Self::Reel {
                slack,
                speed,
                safe_frames,
            } => {
                let load = LOAD.get(usize::from(frame - 1))?;
                *slack += *load + *speed;
                if !(1..=3).contains(slack) {
                    return Some(self.outcome(false));
                }
                *safe_frames += 1;
                None
            }
            Self::Puck {
                x,
                speed,
                bumper,
                shot: Some(age),
                used,
                banks,
            } => {
                *age += 1;
                *x += *speed;
                if matches!(*x, 0 | 6) {
                    *banks += 1;
                    *speed = -*speed;
                }
                if !*used && *x == *bumper {
                    *used = true;
                    *speed = -*speed;
                }
                (*age == 3).then_some(*banks == 1 && *x == 2)
            }
            Self::Lantern {
                heading,
                setting,
                lit,
            } => {
                *heading = (*heading + lantern_step(*setting)).rem_euclid(8);
                *lit |= BUOYS & (1 << *heading);
                None
            }
            Self::Stone {
                x,
                velocity,
                gravity,
                ..
            } => {
                *velocity += *gravity;
                *x += *velocity;
                if !(0..=7).contains(x) {
                    Some(false)
                } else {
                    (frame == 3).then_some(*x == 3 && *velocity == 0)
                }
            }
            Self::Exposure {
                remaining, hits, ..
            } => {
                if *remaining != 0 {
                    *remaining -= 1;
                    if !subject(frame) || *hits == 2 {
                        return Some(self.outcome(false));
                    }
                    *hits += 1;
                }
                (frame == 6).then_some(*hits == 2)
            }
            Self::Brush {
                x,
                drift,
                down,
                marks,
            } => {
                *x = (*x + *drift).clamp(0, 4);
                if !*down {
                    return None;
                }
                let bit = 1 << *x;
                if matches!(*x, 0 | 4) || *marks & bit != 0 {
                    return Some(self.outcome(false));
                }
                *marks |= bit;
                (*marks == 0b1110).then_some(true)
            }
            Self::Hinge {
                angle,
                reversed,
                locked,
            } => {
                let effective = if *reversed { -*angle } else { *angle };
                match frame {
                    2 if effective == 1 => {
                        *locked = true;
                        None
                    }
                    2 => Some(false),
                    4 => Some(effective == -1),
                    _ => None,
                }
            }
            Self::Belt {
                input,
                output,
                legs,
                ..
            } => {
                let next = core::mem::replace(output, input.take());
                if let Some(next) = next {
                    if next != BELT_ROUTE[usize::from(*legs)] {
                        return Some(self.outcome(false));
                    }
                    *legs += 1;
                }
                (*legs == 3).then_some(true)
            }
            Self::Tow {
                front,
                rear,
                drive,
                power_front,
            } => {
                if *power_front {
                    *front += *drive;
                } else {
                    *rear += *drive;
                }
                if !(1..=3).contains(&(*front - *rear))
                    || !(0..=5).contains(front)
                    || !(0..=5).contains(rear)
                {
                    Some(false)
                } else {
                    (*front == 4 && *rear == 3).then_some(true)
                }
            }
            Self::Sluice {
                a,
                b,
                current,
                reverse,
                exited,
            } => {
                if *exited & 1 == 0 {
                    *a += *current;
                }
                if *exited & 2 == 0 {
                    *b += if *reverse { -*current } else { *current };
                }
                *exited |= u8::from(*a == 4);
                *exited |= u8::from(*b == 0) << 1;
                if *a == 0 || *b == 4 {
                    Some(false)
                } else {
                    (*exited == 3).then_some(true)
                }
            }
            Self::Stamp {
                height,
                wedge,
                braked,
            } => {
                *height -= if *braked { 1 } else { 2 };
                (*height <= *wedge).then_some(*height == *wedge && *braked)
            }
            Self::Flywheel {
                sign,
                coupled,
                applied,
                twist,
            } => {
                if *coupled {
                    *applied += 1;
                    *twist += *sign * KICKS[usize::from(frame - 1)];
                }
                (frame == 3).then_some(*applied == 2 && *twist == 0)
            }
            Self::Magnet {
                bead,
                field,
                attract,
                crossed,
            } => {
                let direction = (*field - *bead).signum();
                let motion = if *attract {
                    direction
                } else if direction == 0 {
                    1
                } else {
                    -direction
                };
                *bead += motion;
                *crossed |= *bead == 4;
                if matches!(*bead, 0 | 6) {
                    Some(false)
                } else {
                    (*crossed && *bead == 5 && motion == 0).then_some(true)
                }
            }
            Self::Sling { flight: None, .. } | Self::Puck { shot: None, .. } => None,
        };
        won.map(|won| self.outcome(won))
    }

    pub(super) fn visible(mut self) -> Self {
        match &mut self {
            Self::Lift {
                lifted: false,
                ledge,
                ..
            } => *ledge = false,
            Self::Dolly {
                replay: Some(index),
                ..
            } => *index = 0,
            Self::Valve { best, .. } => *best = 0,
            Self::Reel { safe_frames, .. } => *safe_frames = 0,
            Self::Puck {
                shot: Some(age), ..
            } => *age = 0,
            Self::Stone {
                switched: true,
                selected,
                ..
            } => *selected = 0,
            Self::Exposure { remaining, .. } => *remaining = u8::from(*remaining != 0),
            Self::Hinge {
                angle, reversed, ..
            } if *reversed => {
                *angle = -*angle;
                *reversed = false;
            }
            Self::Sluice { exited, .. } => *exited = 0,
            _ => {}
        }
        self
    }

    pub(super) fn outcome(self, won: bool) -> Outcome {
        let score = match self {
            Self::Lift { ledge, .. } => u8::from(ledge) + u8::from(won),
            Self::Spring { closed, .. } => closed,
            Self::Valve { best, .. } => best,
            Self::Reel { safe_frames, .. } => safe_frames,
            Self::Lantern { lit, .. } => count(lit),
            Self::Exposure { hits, .. } => hits,
            Self::Brush { marks, .. } => count(marks),
            Self::Belt { legs, .. } => legs,
            Self::Sluice { exited, .. } => count(exited),
            _ => u8::from(won),
        };
        Outcome { won, score }
    }
}

fn adjust(value: &mut i8, delta: i8, min: i8, max: i8) {
    *value = (*value + delta).clamp(min, max);
}

fn count(mask: u8) -> u8 {
    mask.count_ones() as u8
}

pub(super) const fn valve_input(frame: u8) -> i8 {
    if frame.is_multiple_of(2) {
        2
    } else {
        1
    }
}

pub(super) const fn lantern_step(setting: i8) -> i8 {
    [-1, 1, 2][setting as usize]
}

pub(super) const fn subject(frame: u8) -> bool {
    matches!(frame, 2 | 3 | 5)
}
