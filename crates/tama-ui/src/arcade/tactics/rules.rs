use super::Id;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Rules {
    Customs {
        guard: u8,
        delivered: u8,
    },
    Echo {
        guard: u8,
        opening: bool,
        touches: u8,
    },
    Lantern {
        taken: u8,
        ours: u8,
        theirs: u8,
    },
    Jury {
        lobbies: u8,
        victories: u8,
        votes: Option<u8>,
    },
    Wake {
        distance: u8,
        wake: u8,
        decoy: bool,
    },
    Pigeon {
        health: [u8; 3],
        target: u8,
    },
    Shield {
        health: u8,
        charge: u8,
        dodges: u8,
        reflected: u8,
    },
    Festival {
        tickets: u8,
        permits: u8,
        rival_bid: Option<u8>,
    },
    Marble {
        bank: u8,
        loose: u8,
        face: Option<u8>,
    },
    Fault {
        samples: u8,
        stress: u8,
        face: Option<u8>,
    },
    Bubble {
        a: u8,
        b: u8,
        blank: bool,
        held: u8,
        last: Option<u8>,
        paired: bool,
    },
    Capstan {
        knot: i8,
        grip: u8,
    },
    Socket {
        charge: [u8; 2],
    },
    Glass {
        distance: [u8; 2],
        cracks: u8,
        patch: bool,
    },
    Courier {
        ours: u8,
        theirs: u8,
        lane: u8,
    },
    LastLantern {
        left: u8,
        rival_took_last: bool,
    },
    Orchard {
        ripe: u8,
        bruises: u8,
        odds: u8,
        face: Option<u8>,
    },
    Border {
        markers: [u8; 3],
        challenged: Option<u8>,
    },
    Treaty {
        tokens: u8,
        demand: u8,
        signed: u8,
    },
    Salvage {
        ours: u8,
        theirs: u8,
        next: u8,
        wins: u8,
    },
}

impl Rules {
    pub(super) const fn new(id: Id) -> Self {
        match id {
            Id::Customs => Self::Customs {
                guard: 0,
                delivered: 0,
            },
            Id::Echo => Self::Echo {
                guard: 0,
                opening: false,
                touches: 0,
            },
            Id::Lantern => Self::Lantern {
                taken: 0,
                ours: 0,
                theirs: 0,
            },
            Id::Jury => Self::Jury {
                lobbies: 0b110,
                victories: 0,
                votes: None,
            },
            Id::Wake => Self::Wake {
                distance: 2,
                wake: 0,
                decoy: true,
            },
            Id::Pigeon => Self::Pigeon {
                health: [2; 3],
                target: 0,
            },
            Id::Shield => Self::Shield {
                health: 2,
                charge: 1,
                dodges: 1,
                reflected: 0,
            },
            Id::Festival => Self::Festival {
                tickets: 6,
                permits: 0,
                rival_bid: None,
            },
            Id::Marble => Self::Marble {
                bank: 0,
                loose: 0,
                face: None,
            },
            Id::Fault => Self::Fault {
                samples: 0,
                stress: 0,
                face: None,
            },
            Id::Bubble => Self::Bubble {
                a: 2,
                b: 2,
                blank: true,
                held: 0,
                last: None,
                paired: false,
            },
            Id::Capstan => Self::Capstan { knot: 0, grip: 1 },
            Id::Socket => Self::Socket { charge: [0; 2] },
            Id::Glass => Self::Glass {
                distance: [2; 2],
                cracks: 0,
                patch: true,
            },
            Id::Courier => Self::Courier {
                ours: 0,
                theirs: 0,
                lane: 0,
            },
            Id::LastLantern => Self::LastLantern {
                left: 9,
                rival_took_last: false,
            },
            Id::Orchard => Self::Orchard {
                ripe: 0,
                bruises: 0,
                odds: 4,
                face: None,
            },
            Id::Border => Self::Border {
                markers: [0; 3],
                challenged: None,
            },
            Id::Treaty => Self::Treaty {
                tokens: 5,
                demand: 2,
                signed: 0,
            },
            Id::Salvage => Self::Salvage {
                ours: 0b111,
                theirs: 0b111,
                next: 1,
                wins: 0,
            },
        }
    }

    pub(super) const fn limit(self) -> u8 {
        match self {
            Self::Lantern { .. } => 2,
            Self::Wake { .. }
            | Self::Festival { .. }
            | Self::Jury { .. }
            | Self::Salvage { .. } => 3,
            Self::Marble { .. }
            | Self::Bubble { .. }
            | Self::Glass { .. }
            | Self::LastLantern { .. }
            | Self::Orchard { .. }
            | Self::Treaty { .. } => 5,
            _ => 4,
        }
    }

    pub(super) const fn actions(self) -> &'static [&'static str] {
        match self {
            Self::Customs { .. } => &["НЕСИ А", "НЕСИ Б", "НЕСИ В"],
            Self::Echo { .. } => &["НИЗ", "ВЕРХ", "ОБМАН"],
            Self::Lantern { .. } => &["ЗАЖГИ А", "ЗАЖГИ Б", "ЗАЖГИ В", "ЗАЖГИ Г"],
            Self::Jury { .. } => &["ЖДАТЬ", "УГОВ. 1", "УГОВ. 2"],
            Self::Wake { .. } => &["ГРЕСТИ", "ДРЕЙФ", "ОБМАНКА"],
            Self::Pigeon { .. } => &["ЩИТ А", "ЩИТ Б", "ЩИТ В", "ВОДА А", "ВОДА Б", "ВОДА В"],
            Self::Shield { .. } => &["ОТРАЗИ", "ПРИНЯТЬ", "УКЛОН"],
            Self::Festival { .. } => &[
                "ТОРГ 0",
                "ТОРГ 1",
                "ТОРГ 2",
                "ТОРГ 3",
                "ТОРГ 4",
                "ТОРГ 5",
                "ТОРГ 6",
            ],
            Self::Marble { .. } => &["В БАНК", "СИНИЙ", "КРАСНЫЙ"],
            Self::Fault { .. } => &["ПРОБА", "НАЗАД"],
            Self::Bubble { .. } => &["ВЗЯТЬ", "СДАЙ А", "СДАЙ Б"],
            Self::Capstan { .. } => &["ТЯНИ", "УПОР", "ОТПУСТИ"],
            Self::Socket { .. } => &["ЗАРЯД А", "ЗАРЯД Б", "СДВИГ А", "СДВИГ Б"],
            Self::Glass { .. } => &["СИНИЙ", "ЖЁЛТЫЙ", "ЛАТКА"],
            Self::Courier { .. } => &["РЫВОК", "СЛЕДОМ", "ПЕРЕХОД"],
            Self::LastLantern { .. } => &["ВЗЯТЬ 1", "ВЗЯТЬ 2", "ВЗЯТЬ 3"],
            Self::Orchard { .. } => &["СОБРАТЬ", "ОТБОР", "КОМПОСТ"],
            Self::Border { .. } => &["МЕТКА А", "МЕТКА Б", "МЕТКА В", "ЩИТ А", "ЩИТ Б", "ЩИТ В"],
            Self::Treaty { .. } => &["ПРОПУСК", "ДАТЬ 1", "ДАТЬ 2", "ДАТЬ 3"],
            Self::Salvage { .. } => &["СИЛА 2", "СИЛА 4", "СИЛА 6"],
        }
    }

    pub(super) fn legal(self, action: u8, turn: u8) -> bool {
        if usize::from(action) >= self.actions().len() {
            return false;
        }
        let bit = 1 << action;
        match self {
            Self::Customs { delivered, .. } => delivered & bit == 0,
            Self::Lantern { taken, .. } => taken & bit == 0,
            Self::Wake {
                distance, decoy, ..
            } => action != 2 || (decoy && distance == 1),
            Self::Pigeon { health, .. } => health[usize::from(action % 3)] > 0,
            Self::Festival { tickets, .. } => action <= tickets,
            Self::Jury { lobbies, .. } => action == 0 || lobbies & bit != 0,
            Self::Shield { charge, dodges, .. } => match action {
                0 => charge > 0,
                2 => dodges > 0,
                _ => true,
            },
            Self::Fault { .. } => action != 0 || turn < 3,
            Self::Bubble { held, .. } => action == 0 || held & (bit >> 1) != 0,
            Self::Glass {
                distance, patch, ..
            } => match action {
                2 => patch,
                _ => distance[usize::from(action)] > 0,
            },
            Self::LastLantern { left, .. } => action < left,
            Self::Orchard { ripe, bruises, .. } => match action {
                1 => ripe > 0,
                2 => bruises > 0,
                _ => true,
            },
            Self::Border { markers, .. } => action < 3 || markers[usize::from(action % 3)] > 0,
            Self::Treaty { tokens, .. } => action <= tokens,
            Self::Salvage { ours, .. } => ours & bit != 0,
            _ => true,
        }
    }

    pub(super) fn score(self) -> u8 {
        match self {
            Self::Customs { delivered, .. } => delivered.count_ones() as u8,
            Self::Echo { touches, .. } => touches.min(3),
            Self::Lantern { ours, .. } | Self::Courier { ours, .. } => ours,
            Self::Jury { victories, .. } => victories,
            Self::Wake { distance, .. } => 2_u8.saturating_sub(distance),
            Self::Pigeon { health, .. } => {
                health.into_iter().filter(|&value| value > 0).count() as u8
            }
            Self::Shield { reflected, .. } => reflected,
            Self::Festival { permits, .. } => permits,
            Self::Marble { bank, .. } => bank,
            Self::Fault { samples, .. } => samples,
            Self::Bubble { held, paired, .. } => {
                if paired {
                    2
                } else {
                    held.count_ones() as u8
                }
            }
            Self::Capstan { knot, .. } => knot.max(0) as u8,
            Self::Socket { charge } => charge[0] + charge[1],
            Self::Glass { distance, .. } => {
                distance.into_iter().filter(|&value| value == 0).count() as u8
            }
            Self::LastLantern {
                rival_took_last, ..
            } => u8::from(rival_took_last),
            Self::Orchard { ripe, .. } => ripe,
            Self::Border { markers, .. } => {
                markers.into_iter().filter(|&value| value > 0).count() as u8
            }
            Self::Treaty { signed, .. } => signed,
            Self::Salvage { wins, .. } => wins,
        }
    }

    // The caller supplies only an enabled action from a live round.
    pub(super) fn apply(&mut self, action: u8, turn: u8, random: &mut u32) -> Option<bool> {
        let bit = 1 << action;
        match self {
            Self::Customs { guard, delivered } => {
                if action != *guard {
                    *delivered |= bit;
                    *guard = (*guard + 1) % 3;
                }
                (delivered.count_ones() == 3).then_some(true)
            }
            Self::Echo {
                guard,
                opening,
                touches,
            } => {
                if action == 2 {
                    *guard ^= 1;
                    *opening = true;
                } else {
                    if action != *guard {
                        *touches += if *opening { 2 } else { 1 };
                    }
                    *guard = action;
                    *opening = false;
                }
                (*touches >= 3).then_some(true)
            }
            Self::Lantern {
                taken,
                ours,
                theirs,
            } => {
                const VALUES: [u8; 4] = [5, 4, 3, 1];
                *ours += VALUES[usize::from(action)];
                *taken |= bit;
                if let Some(reply) = (1..=3)
                    .map(|offset| (action + offset) % 4)
                    .find(|reply| *taken & (1 << reply) == 0)
                {
                    *theirs += VALUES[usize::from(reply)];
                    *taken |= 1 << reply;
                }
                (*taken == 0b1111).then_some(*ours > *theirs)
            }
            Self::Jury {
                lobbies,
                victories,
                votes,
            } => {
                *lobbies &= !bit;
                let yes = [2, 3, 4]
                    .into_iter()
                    .enumerate()
                    .fold(0, |total, (juror, base)| {
                        let threshold = if usize::from(action) == juror + 1 {
                            base + 3
                        } else {
                            base
                        };
                        total + u8::from(draw(random, 6) < threshold)
                    });
                *votes = Some(yes);
                *victories += u8::from(yes >= 2);
                (*victories >= 2).then_some(true)
            }
            Self::Wake {
                distance,
                wake,
                decoy,
            } => {
                if action == 1 {
                    *wake = 0;
                } else {
                    *distance = distance.saturating_sub(1);
                    *wake += 2;
                    if action == 2 {
                        *decoy = false;
                    }
                    if *wake >= 3 {
                        *wake = 0;
                        if action == 0 {
                            *distance += 1;
                        }
                    }
                }
                (*distance == 0).then_some(true)
            }
            Self::Pigeon { health, target } => {
                let plant = usize::from(action % 3);
                if action >= 3 {
                    health[plant] = (health[plant] + 1).min(2);
                }
                let pecked = usize::from(*target);
                let covered = action == *target;
                if !covered {
                    health[pecked] -= 1;
                }
                if covered || health[pecked] == 0 {
                    if let Some(next) = (1..=3)
                        .map(|offset| (*target + offset) % 3)
                        .find(|&next| health[usize::from(next)] > 0)
                    {
                        *target = next;
                    }
                }
                (turn == 3).then_some(health.iter().filter(|&&value| value > 0).count() >= 2)
            }
            Self::Shield {
                health,
                charge,
                dodges,
                reflected,
            } => {
                let pulse = shield_pulse(turn);
                match action {
                    0 => {
                        *charge -= 1;
                        *reflected += pulse;
                    }
                    1 => {
                        *charge = (*charge + 1).min(2);
                        *health = health.saturating_sub(pulse - 1);
                    }
                    _ => *dodges -= 1,
                }
                if *health == 0 {
                    Some(false)
                } else {
                    (*reflected >= 6).then_some(true)
                }
            }
            Self::Festival {
                tickets,
                permits,
                rival_bid,
            } => {
                *tickets -= action;
                let bid = festival_minimum(turn) + draw(random, 2);
                *rival_bid = Some(bid);
                *permits += u8::from(action > bid);
                (*permits >= 2).then_some(true)
            }
            Self::Marble { bank, loose, face } => {
                if action == 0 {
                    *bank += *loose;
                    *loose = 0;
                    *face = None;
                } else {
                    let roll = draw(random, 6);
                    *face = Some(roll);
                    if roll < 5 - action {
                        *loose += action * 2;
                    } else {
                        *loose = 0;
                    }
                }
                (*bank >= 6).then_some(true)
            }
            Self::Fault {
                samples,
                stress,
                face,
            } => {
                if action == 1 {
                    return Some(*samples >= 4);
                }
                let roll = draw(random, 6);
                *face = Some(roll);
                if roll <= *stress {
                    *samples = 0;
                    return Some(false);
                }
                *samples += 2;
                *stress += 2;
                None
            }
            Self::Bubble {
                a,
                b,
                blank,
                held,
                last,
                paired,
            } => {
                if action != 0 {
                    *held &= !(1 << (action - 1));
                    if action == 1 {
                        *a += 1;
                    } else {
                        *b += 1;
                    }
                    *last = None;
                    return None;
                }
                let index = draw(random, *a + *b + u8::from(*blank));
                let stamp = if index < *a {
                    *a -= 1;
                    1
                } else if index < *a + *b {
                    *b -= 1;
                    2
                } else {
                    *blank = false;
                    0
                };
                *last = Some(stamp);
                if stamp == 0 {
                    *held = 0;
                } else {
                    *paired = *held & stamp != 0;
                    *held |= stamp;
                }
                (*paired).then_some(true)
            }
            Self::Capstan { knot, grip } => {
                match action {
                    0 => {
                        *knot += 2 - *grip as i8;
                        *grip = (*grip + 1).min(3);
                    }
                    1 => *grip = grip.saturating_sub(1),
                    _ => {
                        *knot -= 1;
                        *grip = 0;
                    }
                }
                (knot.unsigned_abs() >= 2).then_some(*knot > 0)
            }
            Self::Socket { charge } => {
                let socket = usize::from(action % 2);
                let other = socket ^ 1;
                let shunt = action >= 2;
                let amount = socket_change(*charge, action);
                charge[socket] += amount;
                if shunt {
                    charge[other] -= amount;
                }
                let rival = usize::from(charge[1] > charge[0]);
                if !shunt || rival != socket {
                    charge[rival] = charge[rival].saturating_sub(1);
                }
                (charge[0] + charge[1] >= 4).then_some(true)
            }
            Self::Glass {
                distance,
                cracks,
                patch,
            } => {
                if action == 2 {
                    *cracks = cracks.saturating_sub(2);
                    *patch = false;
                } else {
                    distance[usize::from(action)] -= 1;
                    *cracks += 1;
                }
                let arrived = *distance == [0, 0];
                (arrived || *cracks >= 3).then_some(arrived)
            }
            Self::Courier { ours, theirs, lane } => {
                let rival = turn % 2;
                if action == 2 {
                    *lane ^= 1;
                    *ours += 2;
                } else {
                    *ours += if (*lane == rival) == (action == 1) {
                        3
                    } else {
                        1
                    };
                }
                *theirs += 2;
                (*theirs >= 7 || *ours >= 7 || turn == 3).then_some(*ours > *theirs)
            }
            Self::LastLantern {
                left,
                rival_took_last,
            } => {
                *left -= action + 1;
                if *left == 0 {
                    return Some(false);
                }
                *left -= if *left >= 3 { 2 } else { 1 };
                *rival_took_last = *left == 0;
                (*rival_took_last).then_some(true)
            }
            Self::Orchard {
                ripe,
                bruises,
                odds,
                face,
            } => {
                *face = None;
                match action {
                    0 => {
                        let roll = draw(random, 6);
                        *face = Some(roll);
                        if roll < *odds {
                            *ripe += 2;
                            *odds = odds.saturating_sub(2).max(1);
                        } else {
                            *bruises += 1;
                        }
                    }
                    1 => {
                        *ripe -= 1;
                        *odds = (*odds + 2).min(5);
                    }
                    _ => {
                        *bruises -= 1;
                        *odds = (*odds + 1).min(5);
                    }
                }
                if *bruises == 2 {
                    Some(false)
                } else {
                    (*ripe >= 4).then_some(true)
                }
            }
            Self::Border {
                markers,
                challenged,
            } => {
                let post = usize::from(action % 3);
                if action < 3 {
                    markers[post] = (markers[post] + 1).min(2);
                }
                *challenged = None;
                if turn.is_multiple_of(2) {
                    let rival = (1..=2)
                        .map(|offset| (post + offset) % 3)
                        .find(|&candidate| markers[candidate] == 1)
                        .unwrap_or(post);
                    *challenged = Some(rival as u8);
                    if rival != post || action < 3 {
                        markers[rival] = markers[rival].saturating_sub(1);
                    }
                }
                (turn == 3).then_some(markers.iter().filter(|&&value| value > 0).count() >= 2)
            }
            Self::Treaty {
                tokens,
                demand,
                signed,
            } => {
                if action >= *demand {
                    *tokens -= action;
                    *signed += 1;
                }
                *demand = treaty_demand(*demand, action);
                (*signed >= 3).then_some(true)
            }
            Self::Salvage {
                ours,
                theirs,
                next,
                wins,
            } => {
                *ours &= !bit;
                *theirs &= !(1 << *next);
                let won = action >= *next;
                *wins += u8::from(won);
                if *wins >= 2 {
                    return Some(true);
                }
                if *theirs != 0 {
                    *next = if won {
                        theirs.trailing_zeros() as u8
                    } else {
                        (u8::BITS - theirs.leading_zeros() - 1) as u8
                    };
                }
                None
            }
        }
    }
}

pub(super) fn socket_change(charge: [u8; 2], action: u8) -> u8 {
    let target = usize::from(action % 2);
    let capacity = 4 - charge[target];
    if action < 2 {
        capacity.min(2)
    } else {
        capacity.min(charge[target ^ 1]).min(1)
    }
}

pub(super) fn treaty_demand(demand: u8, offer: u8) -> u8 {
    if offer >= demand {
        (demand + 1).min(3)
    } else {
        (demand - 1).max(1)
    }
}

pub(super) fn shield_pulse(turn: u8) -> u8 {
    [1, 3, 2, 3][usize::from(turn)]
}

pub(super) fn festival_minimum(turn: u8) -> u8 {
    [1, 2, 0][usize::from(turn)]
}

fn draw(state: &mut u32, bound: u8) -> u8 {
    let bound = u32::from(bound);
    let cutoff = u32::MAX - u32::MAX % bound;
    loop {
        *state ^= *state << 13;
        *state ^= *state >> 17;
        *state ^= *state << 5;
        if *state <= cutoff {
            return (*state % bound) as u8;
        }
    }
}
