use tama_domain::{InputEvent, PetState};

pub const SAVE_LEN: usize = 36;
pub(crate) const ROOMS: [&str; 3] = ["СПАЛЬНЯ", "КУХНЯ", "ВАННАЯ"];
pub(crate) const PETS: [&str; 4] = ["ТУНГ ТУНГ САХУР", "КОШКА МИМИ", "МИШКА БАС", "ЖЁЛТЫЙ БОБ"];
pub(crate) const GAMES: [&str; 7] = [
    "РЕАКЦИЯ",
    "ЛОВИ ЕДУ",
    "ЗМЕЙКА",
    "СТУЧИ В РИТМ",
    "ТИШЕ, МИШКА",
    "САМОЛЁТИК",
    "ПОВАР САХУР",
];
const FIRST_GAME: u8 = 1;
const WIN: u8 = 2;
const ATTIC: u8 = 8;
const FULL: u8 = 16;
pub(crate) const BATH: usize = 2;
pub(crate) const SNAKE_SIDE: u8 = 10;
const MIN_PLAY_SATIETY: u8 = 20;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Screen {
    Home,
    Actions(u8),
    Care(u8),
    Menu(u8),
    Rooms(u8),
    Guest(u8),
    Reaction {
        clock: u32,
        signal: u32,
    },
    Catch {
        clock: u32,
        lane: u8,
        item: u8,
        score: u8,
    },
    Snake {
        body: [u8; 8],
        len: u8,
        direction: u8,
        queued: u8,
        food: u8,
        remaining: u32,
    },
    Rhythm {
        clock: u32,
        hit: u8,
        score: u8,
    },
    Sneak {
        clock: u32,
        steps: u8,
        last_step: u8,
    },
    Delivery {
        clock: u32,
        lane: u8,
        collisions: u8,
    },
    Recipe {
        clock: u32,
        choice: u8,
        round: u8,
        score: u8,
        order: u8,
    },
    Result {
        won: bool,
        score: u8,
    },
}

pub struct Game {
    pets: [PetState; PETS.len()],
    pub(crate) pet: usize,
    pub(crate) room: usize,
    pub(crate) screen: Screen,
    pub(crate) clock: u32,
    pub(crate) message: u8,
    message_ms: u32,
    stickers: u8,
    room_actions: u8,
    unlocked: u8,
    fed_full: u8,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            pets: [PetState::default(); PETS.len()],
            pet: 0,
            room: 0,
            screen: Screen::Home,
            clock: 0,
            message: 0,
            message_ms: 0,
            stickers: 0,
            room_actions: 0,
            unlocked: 1,
            fed_full: 0,
        }
    }
}

impl Game {
    pub(crate) fn needs(&self) -> PetState {
        self.pets[self.pet]
    }

    pub fn input(&mut self, event: InputEvent) {
        use InputEvent::*;
        use Screen::*;
        if let Tick(ms) = event {
            for pet in &mut self.pets[..usize::from(self.unlocked)] {
                pet.advance(ms);
            }
            self.clock = self.clock.wrapping_add(ms.get());
            self.message_ms = self.message_ms.saturating_sub(ms.get());
            if self.message_ms == 0 {
                self.message = 0;
            }
        }
        if event == Back {
            self.screen = Home;
            return;
        }
        if event == OpenCare {
            self.screen = Care(0);
            return;
        }
        if event == OpenRooms {
            self.screen = Rooms(self.room as u8);
            return;
        }
        if event == Visit {
            self.visit();
            return;
        }
        self.screen = match (self.screen, event) {
            (Home, RotateLeft | RotateRight | Confirm) => Actions(0),
            (Actions(item), RotateLeft | RotateRight) => Actions(rotate(item, 3, event)),
            (Actions(0), Confirm) => Care(0),
            (Actions(1) | Menu(_), Confirm) if self.needs().satiety() <= MIN_PLAY_SATIETY => {
                self.message = 2;
                self.message_ms = 1_750;
                Home
            }
            (Actions(1), Confirm) => Menu(0),
            (Actions(_), Confirm) => Rooms(self.room as u8),
            (Care(item), RotateLeft | RotateRight) => Care(rotate(item, 3, event)),
            (Care(item), Confirm) => match item {
                0 => {
                    self.message = if self.needs().satiety() == 100 {
                        self.fed_full = self.fed_full.saturating_add(1);
                        if self.fed_full >= 3 {
                            self.stickers |= FULL;
                            2
                        } else {
                            9
                        }
                    } else {
                        self.fed_full = 0;
                        1
                    };
                    self.message_ms = 1_750;
                    self.pets[self.pet].feed();
                    Home
                }
                1 => {
                    self.room = BATH;
                    self.pets[self.pet].wash();
                    self.message = 7;
                    self.message_ms = 1_750;
                    Home
                }
                _ => Home,
            },
            (Rooms(item), RotateLeft | RotateRight) => {
                Rooms(rotate(item, ROOMS.len() as u8, event))
            }
            (Rooms(item), Confirm) => {
                self.room = usize::from(item);
                self.message = 0;
                Home
            }
            (Guest(pet), Confirm) => {
                self.pet = usize::from(pet);
                self.fed_full = 0;
                self.message = 0;
                Home
            }
            (Menu(item), RotateLeft | RotateRight) => Menu(rotate(item, GAMES.len() as u8, event)),
            (Menu(0), Confirm) => Reaction {
                clock: 0,
                signal: 1_150 + self.clock % 1_900,
            },
            (Menu(1), Confirm) => Catch {
                clock: 0,
                lane: 2,
                item: 1,
                score: 0,
            },
            (Menu(2), Confirm) => Snake {
                body: [54, 53, 52, 0, 0, 0, 0, 0],
                len: 3,
                direction: 1,
                queued: 1,
                food: 57,
                remaining: 240,
            },
            (Menu(3), Confirm) => Rhythm {
                clock: 0,
                hit: 0,
                score: 0,
            },
            (Menu(4), Confirm) => Sneak {
                clock: 0,
                steps: 0,
                last_step: u8::MAX,
            },
            (Menu(5), Confirm) => Delivery {
                clock: 0,
                lane: 2,
                collisions: 0,
            },
            (Menu(_), Confirm) => Recipe {
                clock: 0,
                choice: 0,
                round: 0,
                score: 0,
                order: (self.clock % 3) as u8,
            },
            (Reaction { clock, signal }, Tick(ms)) => {
                let clock = clock.saturating_add(ms.get());
                if clock >= signal + 750 {
                    self.finish(false, 0)
                } else {
                    Reaction { clock, signal }
                }
            }
            (Reaction { clock, signal }, Confirm) => {
                self.finish(clock >= signal, u8::from(clock >= signal))
            }
            (
                Catch {
                    clock,
                    lane,
                    item,
                    score,
                },
                RotateLeft | RotateRight,
            ) => Catch {
                clock,
                lane: rotate(lane, 5, event),
                item,
                score,
            },
            (
                Catch {
                    clock,
                    lane,
                    item,
                    score,
                },
                Tick(ms),
            ) => {
                let clock_next = clock.saturating_add(ms.get()).min(6_400);
                let mut score = score;
                let mut item = item;
                for _ in clock / 800..clock_next / 800 {
                    score += u8::from(lane == item);
                    item = (item + 2 + score) % 5;
                }
                if clock_next == 6_400 {
                    self.finish(score >= 3, score)
                } else {
                    Catch {
                        clock: clock_next,
                        lane,
                        item,
                        score,
                    }
                }
            }
            (
                Snake {
                    body,
                    len,
                    direction,
                    queued: _,
                    food,
                    remaining,
                },
                RotateLeft | RotateRight,
            ) => Snake {
                body,
                len,
                direction,
                queued: rotate(direction, 4, event),
                food,
                remaining,
            },
            (
                Snake {
                    mut body,
                    mut len,
                    mut direction,
                    queued,
                    mut food,
                    mut remaining,
                },
                Tick(ms),
            ) => {
                let mut elapsed = ms.get();
                while elapsed >= remaining {
                    elapsed -= remaining;
                    remaining = 240;
                    direction = queued;
                    let Some(head) = snake_next(body[0], direction) else {
                        self.screen = self.finish(false, len - 3);
                        return;
                    };
                    let ate = head == food;
                    let occupied = usize::from(len - u8::from(!ate));
                    if body[..occupied].contains(&head) {
                        self.screen = self.finish(false, len - 3);
                        return;
                    }
                    len += u8::from(ate);
                    body.copy_within(..usize::from(len - 1), 1);
                    body[0] = head;
                    if usize::from(len) == body.len() {
                        self.screen = self.finish(true, len - 3);
                        return;
                    }
                    if ate {
                        food = (0..100)
                            .map(|step| (food + 37 + step) % 100)
                            .find(|cell| !body[..usize::from(len)].contains(cell))
                            .unwrap_or(0);
                    }
                }
                Snake {
                    body,
                    len,
                    direction,
                    queued,
                    food,
                    remaining: remaining - elapsed,
                }
            }
            (Rhythm { clock, hit, score }, Tick(ms)) => {
                let clock = clock.saturating_add(ms.get());
                if clock >= 6_000 {
                    self.finish(score >= 4, score)
                } else {
                    Rhythm { clock, hit, score }
                }
            }
            (Rhythm { clock, hit, score }, Confirm) => {
                let flag = 1 << (clock / 750);
                let on_beat = clock % 750 >= 540 && hit & flag == 0;
                Rhythm {
                    clock,
                    hit: hit | flag,
                    score: score + u8::from(on_beat),
                }
            }
            (
                Sneak {
                    clock,
                    steps,
                    last_step,
                },
                Tick(ms),
            ) => {
                let clock = clock.saturating_add(ms.get());
                if clock >= 8_000 {
                    self.finish(false, steps)
                } else {
                    Sneak {
                        clock,
                        steps,
                        last_step,
                    }
                }
            }
            (
                Sneak {
                    clock,
                    steps,
                    last_step,
                },
                Confirm,
            ) => {
                let turn = (clock / 1_300) as u8;
                if clock % 1_300 >= 750 {
                    self.finish(false, steps)
                } else if turn == last_step {
                    Sneak {
                        clock,
                        steps,
                        last_step,
                    }
                } else if steps == 3 {
                    self.finish(true, 4)
                } else {
                    Sneak {
                        clock,
                        steps: steps + 1,
                        last_step: turn,
                    }
                }
            }
            (
                Delivery {
                    clock,
                    lane,
                    collisions,
                },
                RotateLeft | RotateRight,
            ) => Delivery {
                clock,
                lane: rotate(lane, 5, event),
                collisions,
            },
            (
                Delivery {
                    clock,
                    lane,
                    collisions,
                },
                Tick(ms),
            ) => {
                let clock_next = clock.saturating_add(ms.get()).min(7_200);
                let mut collisions = collisions;
                for turn in clock / 900..clock_next / 900 {
                    collisions += u8::from(lane == delivery_lane(turn));
                }
                if clock_next == 7_200 {
                    self.finish(collisions <= 1, 8 - collisions)
                } else {
                    Delivery {
                        clock: clock_next,
                        lane,
                        collisions,
                    }
                }
            }
            (
                Recipe {
                    clock,
                    choice,
                    round,
                    score,
                    order,
                },
                Tick(ms),
            ) => Recipe {
                clock: clock.saturating_add(ms.get()),
                choice,
                round,
                score,
                order,
            },
            (
                Recipe {
                    clock,
                    choice,
                    round,
                    score,
                    order,
                },
                RotateLeft | RotateRight,
            ) if clock >= 1_600 => Recipe {
                clock,
                choice: rotate(choice, 3, event),
                round,
                score,
                order,
            },
            (
                Recipe {
                    clock,
                    choice,
                    round,
                    score,
                    order,
                },
                Confirm,
            ) if clock >= 1_600 => {
                let score = score + u8::from(choice == recipe_ingredient(order, round));
                if round == 2 {
                    self.finish(score == 3, score)
                } else {
                    Recipe {
                        clock,
                        choice: 0,
                        round: round + 1,
                        score,
                        order,
                    }
                }
            }
            (Result { .. }, Confirm) => Home,
            (current, _) => current,
        };
    }

    pub(crate) fn hat(&self) -> bool {
        self.room_actions & (0x10 << self.pet) != 0
    }

    pub fn visit(&mut self) {
        let visitor = if usize::from(self.unlocked) < PETS.len() {
            let visitor = self.unlocked;
            self.unlocked += 1;
            visitor
        } else {
            (self.pet as u8 + 1) % self.unlocked
        };
        self.screen = Screen::Guest(visitor);
    }

    pub(crate) fn scene_event(&self) -> bool {
        self.clock >= 60_000 && self.clock % 60_000 < 2_400
    }

    fn finish(&mut self, won: bool, score: u8) -> Screen {
        if won {
            self.pets[self.pet].reward(15);
        } else if score != 0 {
            self.pets[self.pet].reward(5);
        }
        Screen::Result { won, score }
    }

    pub fn snapshot(&self) -> [u8; SAVE_LEN] {
        let mut bytes = [0; SAVE_LEN];
        bytes[0] = 3;
        for (i, pet) in self.pets.iter().enumerate() {
            bytes[1 + i * 7..8 + i * 7].copy_from_slice(&pet.snapshot());
        }
        bytes[29..34].copy_from_slice(&self.save_metadata());
        let crc = crc16(&bytes[..34]);
        bytes[34..].copy_from_slice(&crc.to_le_bytes());
        bytes
    }

    /// Persistent progress excluding the continuously changing timer remainder.
    pub fn save_checkpoint(&self) -> [u8; 17] {
        let mut checkpoint = [0; 17];
        for (needs, pet) in checkpoint[..12]
            .as_chunks_mut::<3>()
            .0
            .iter_mut()
            .zip(&self.pets)
        {
            *needs = [pet.satiety(), pet.mood(), pet.cleanliness()];
        }
        checkpoint[12..].copy_from_slice(&self.save_metadata());
        checkpoint
    }

    fn save_metadata(&self) -> [u8; 5] {
        [
            self.pet as u8,
            self.room as u8,
            self.stickers,
            self.room_actions,
            self.unlocked,
        ]
    }

    pub fn restore(bytes: &[u8]) -> Option<Self> {
        if !matches!(bytes.len(), 24 | 31 | SAVE_LEN) {
            return None;
        }
        let [payload @ .., a, b] = bytes else {
            return None;
        };
        if crc16(payload) != u16::from_le_bytes([*a, *b]) {
            return None;
        }
        let (snapshots, active, room, stickers, room_actions, unlocked) = match payload {
            [1, snapshots @ .., active, room, stickers]
                if snapshots.len() == 18 && *active < 3 && *room < 4 && *stickers <= FIRST_GAME =>
            {
                (snapshots, *active, *room, *stickers, 0, 3)
            }
            [2, snapshots @ .., active, room, stickers, room_actions]
                if snapshots.len() == 24
                    && usize::from(*active) < PETS.len()
                    && *room < 6
                    && *stickers <= 31
                    && room_actions & !0xf5 == 0
                    && (room_actions & 0xf0 == 0 || stickers & WIN != 0)
                    && (*room < 5 || stickers & ATTIC != 0) =>
            {
                (
                    snapshots,
                    *active,
                    *room,
                    *stickers,
                    *room_actions,
                    PETS.len() as u8,
                )
            }
            [3, snapshots @ .., active, room, stickers, room_actions, unlocked]
                if snapshots.len() == 28
                    && *active < *unlocked
                    && usize::from(*unlocked) <= PETS.len()
                    && usize::from(*room) < ROOMS.len()
                    && *stickers <= 31
                    && room_actions & !0xf5 == 0
                    && (room_actions & 0xf0 == 0 || stickers & WIN != 0) =>
            {
                (
                    snapshots,
                    *active,
                    *room,
                    *stickers,
                    *room_actions,
                    *unlocked,
                )
            }
            _ => return None,
        };
        let mut game = Self::default();
        if payload[0] == 3 {
            for (pet, snapshot) in game.pets.iter_mut().zip(snapshots.as_chunks::<7>().0) {
                *pet = PetState::from_snapshot(*snapshot)?;
            }
        } else {
            for (pet, snapshot) in game.pets.iter_mut().zip(snapshots.as_chunks::<6>().0) {
                *pet = PetState::from_legacy_snapshot(*snapshot)?;
            }
        }
        game.pet = usize::from(active);
        game.room = if payload[0] < 3 && room >= 2 {
            0
        } else {
            usize::from(room)
        };
        game.stickers = stickers;
        game.room_actions = room_actions;
        game.unlocked = unlocked;
        Some(game)
    }
}

fn snake_next(cell: u8, direction: u8) -> Option<u8> {
    let x = cell % SNAKE_SIDE;
    let y = cell / SNAKE_SIDE;
    match direction {
        0 if y > 0 => Some(cell - SNAKE_SIDE),
        1 if x < SNAKE_SIDE - 1 => Some(cell + 1),
        2 if y < SNAKE_SIDE - 1 => Some(cell + SNAKE_SIDE),
        3 if x > 0 => Some(cell - 1),
        _ => None,
    }
}

pub(crate) fn delivery_lane(turn: u32) -> u8 {
    ((turn * 3 + turn / 2 + 2) % 5) as u8
}

pub(crate) fn recipe_ingredient(order: u8, round: u8) -> u8 {
    (order + round * 2) % 3
}

fn rotate(value: u8, count: u8, event: InputEvent) -> u8 {
    (value
        + if event == InputEvent::RotateLeft {
            count - 1
        } else {
            1
        })
        % count
}

fn crc16(bytes: &[u8]) -> u16 {
    let mut crc = 0xffffu16;
    for byte in bytes {
        crc ^= u16::from(*byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 == 0 {
                crc << 1
            } else {
                (crc << 1) ^ 0x1021
            };
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;
    use tama_domain::ElapsedMillis;
    use InputEvent::*;

    #[test]
    fn care_and_neighbor_state_survive_reload() {
        let mut game = Game::default();
        game.input(Tick(ElapsedMillis::new(15 * 60_000)));
        game.input(OpenCare);
        game.input(Confirm);
        game.input(Visit);
        game.input(Confirm);
        assert_eq!(game.needs().satiety(), 80);
        assert_eq!(game.needs().cleanliness(), 80);
        let mut saved = game.snapshot();
        let loaded = Game::restore(&saved).unwrap();
        assert_eq!(
            (loaded.pet, loaded.pets[0].satiety(), loaded.unlocked),
            (1, 98, 2)
        );
        saved[2] ^= 1;
        assert!(Game::restore(&saved).is_none());
    }

    #[test]
    fn mini_game_rewards_only_on_completion() {
        let mut game = Game::default();
        game.input(RotateRight);
        assert!(matches!(game.screen, Screen::Actions(0)));
        game.input(RotateRight);
        game.input(Confirm);
        game.input(Confirm);
        game.input(Tick(ElapsedMillis::new(1_200)));
        game.input(Confirm);
        assert_eq!(game.needs().mood(), 95);
        assert_eq!(game.stickers, 0);
        game.input(Confirm);
        assert_eq!(game.needs().mood(), 95);
        assert!(game.screen == Screen::Home);
    }

    #[test]
    fn washing_and_room_selection_survive_reloading() {
        let mut game = Game::default();
        game.input(OpenRooms);
        game.input(RotateLeft);
        game.input(Confirm);
        assert_eq!(game.room, BATH);
        assert_eq!(game.needs().cleanliness(), 80);
        game.input(OpenCare);
        game.input(RotateRight);
        game.input(Confirm);
        let loaded = Game::restore(&game.snapshot()).unwrap();
        assert_eq!(loaded.room, BATH);
        assert_eq!(loaded.needs().cleanliness(), 100);
    }

    #[test]
    fn older_save_loads_with_fresh_fourth_pet() {
        let mut old = [0; 24];
        old[0] = 1;
        old[1] = 100;
        old[19..22].copy_from_slice(&[2, 3, FIRST_GAME]);
        let crc = crc16(&old[..22]);
        old[22..].copy_from_slice(&crc.to_le_bytes());
        let loaded = Game::restore(&old).unwrap();
        assert_eq!(
            (loaded.pet, loaded.room, loaded.stickers),
            (2, 0, FIRST_GAME)
        );
        assert_eq!(loaded.pets[0].satiety(), 100);
        assert_eq!(loaded.pets[0].cleanliness(), 80);
        assert_eq!(loaded.pets[3].snapshot(), PetState::default().snapshot());
    }

    #[test]
    fn all_games_can_finish_and_return_home() {
        let mut game = Game {
            screen: Screen::Menu(1),
            ..Game::default()
        };
        game.input(Confirm);
        game.input(Tick(ElapsedMillis::new(6_400)));
        assert!(matches!(game.screen, Screen::Result { .. }));
        game.input(Back);
        assert!(game.screen == Screen::Home);

        game.screen = Screen::Menu(2);
        game.input(Confirm);
        game.input(Tick(ElapsedMillis::new(720)));
        assert!(matches!(game.screen, Screen::Snake { len: 4, .. }));
        game.input(RotateLeft);
        game.input(Tick(ElapsedMillis::new(u32::MAX)));
        assert!(matches!(game.screen, Screen::Result { score: 1, .. }));

        let mut game = Game {
            screen: Screen::Menu(3),
            ..Game::default()
        };
        game.input(Confirm);
        game.input(Tick(ElapsedMillis::new(600)));
        for _ in 0..8 {
            game.input(Confirm);
            game.input(Confirm);
            game.input(Tick(ElapsedMillis::new(750)));
        }
        assert!(matches!(
            game.screen,
            Screen::Result {
                won: true,
                score: 8
            }
        ));
    }

    #[test]
    fn hunger_blocks_games_but_never_blocks_feeding() {
        let mut game = Game::default();
        game.input(Tick(ElapsedMillis::new(29 * 15 * 60_000)));
        for event in [RotateRight, RotateRight, Confirm] {
            game.input(event);
        }
        assert!(matches!(game.screen, Screen::Menu(0)));
        game.input(Tick(ElapsedMillis::new(15 * 60_000)));
        game.input(Confirm);
        assert!(game.screen == Screen::Home && game.message == 2);
        for event in [RotateRight, RotateRight, Confirm] {
            game.input(event);
        }
        assert!(game.screen == Screen::Home);
        game.input(OpenCare);
        game.input(Confirm);
        for event in [RotateRight, RotateRight, Confirm] {
            game.input(event);
        }
        assert!(matches!(game.screen, Screen::Menu(0)));
    }

    #[test]
    fn legacy_attic_save_preserves_pets_and_decorations() {
        let mut old = [0; 31];
        old[0] = 2;
        old[19..21].copy_from_slice(&[73, 92]);
        old[25..29].copy_from_slice(&[3, 5, ATTIC | WIN, 0x80]);
        let crc = crc16(&old[..29]);
        old[29..].copy_from_slice(&crc.to_le_bytes());
        let game = Game::restore(&old).unwrap();
        assert_eq!((game.pet, game.room, game.unlocked), (3, 0, 4));
        assert_eq!(
            (
                game.needs().satiety(),
                game.needs().mood(),
                game.needs().cleanliness()
            ),
            (73, 92, 80)
        );
        assert!(game.hat());
        assert_eq!(
            Game::restore(&game.snapshot()).unwrap().snapshot(),
            game.snapshot()
        );
    }

    #[test]
    fn room_games_accept_inputs_and_reach_results() {
        let mut game = Game {
            screen: Screen::Menu(4),
            ..Game::default()
        };
        game.input(Confirm);
        for _ in 0..4 {
            game.input(Confirm);
            game.input(Tick(ElapsedMillis::new(1_300)));
        }
        assert!(matches!(
            game.screen,
            Screen::Result {
                won: true,
                score: 4
            }
        ));

        game.screen = Screen::Menu(5);
        game.input(Confirm);
        game.input(RotateLeft);
        game.input(Tick(ElapsedMillis::new(900)));
        assert!(matches!(
            game.screen,
            Screen::Delivery {
                lane: 1,
                collisions: 0,
                ..
            }
        ));
        game.input(Tick(ElapsedMillis::new(7_200)));
        assert!(matches!(game.screen, Screen::Result { .. }));

        game.screen = Screen::Recipe {
            clock: 0,
            choice: 0,
            round: 0,
            score: 0,
            order: 0,
        };
        game.input(Confirm);
        assert!(matches!(game.screen, Screen::Recipe { round: 0, .. }));
        game.input(Tick(ElapsedMillis::new(1_600)));
        for event in [Confirm, RotateLeft, Confirm, RotateRight, Confirm] {
            game.input(event);
        }
        assert!(matches!(
            game.screen,
            Screen::Result {
                won: true,
                score: 3
            }
        ));
    }
}
