use tama_domain::{InputEvent, PetState};

pub const SAVE_LEN: usize = 31;
pub(crate) const ROOMS: [&str; 6] = ["СПАЛЬНЯ", "КУХНЯ", "САД", "МАСТЕРСКАЯ", "АРКАДА", "ЧЕРДАК"];
pub(crate) const PETS: [&str; 4] = ["ТУНГ ТУНГ САХУР", "КОШКА МИМИ", "МИШКА БАС", "ЖЁЛТЫЙ БОБ"];
pub(crate) const GAMES: [&str; 7] = [
    "РЕАКЦИЯ",
    "ЛОВИ ЕДУ",
    "ВАЙБКОД",
    "СТУЧИ В РИТМ",
    "ТИШЕ, МИШКА",
    "НОЧНАЯ ДОСТАВКА",
    "ПОВАР САХУР",
];
pub(crate) const SHELF: [&str; 5] = [
    "ОНО ЗАПУСТИЛОСЬ",
    "ЧИСТАЯ ПОБЕДА",
    "МОРКОВЬ С ГЛАЗАМИ",
    "КЛЮЧ ОТ ЧЕРДАКА",
    "Я СЫТ!",
];
pub(crate) const ROOM_ACTIONS: [&str; 6] =
    ["НОЧНИК", "РЕЦЕПТ", "ПОЛИТЬ", "ТЕРМИНАЛ", "ИГРАТЬ", "СУНДУК"];
const FIRST_GAME: u8 = 1;
const WIN: u8 = 2;
const CARROT: u8 = 4;
const ATTIC: u8 = 8;
const FULL: u8 = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Screen {
    Home,
    Menu(u8),
    Rooms(u8),
    Collection,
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
    Code {
        choice: u8,
        round: u8,
        score: u8,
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
    pub(crate) selection: u8,
    pub(crate) screen: Screen,
    pub(crate) clock: u32,
    pub(crate) message: u8,
    message_ms: u32,
    pub(crate) stickers: u8,
    pub(crate) room_actions: u8,
    fed_full: u8,
    secret: u8,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            pets: [PetState::default(); PETS.len()],
            pet: 0,
            room: 0,
            selection: 0,
            screen: Screen::Home,
            clock: 0,
            message: 0,
            message_ms: 0,
            stickers: 0,
            room_actions: 0,
            fed_full: 0,
            secret: 0,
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
            for pet in &mut self.pets {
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
        self.screen = match (self.screen, event) {
            (Home, RotateLeft | RotateRight) => {
                self.selection = rotate(self.selection, 6, event);
                Home
            }
            (Home, Confirm) => match self.selection {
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
                1 => Menu(0),
                2 => {
                    self.secret = 0;
                    Rooms(self.room as u8)
                }
                3 => {
                    self.pet = (self.pet + 1) % PETS.len();
                    self.fed_full = 0;
                    self.message = 0;
                    Home
                }
                4 => Collection,
                _ => self.interact(),
            },
            (Rooms(item), RotateLeft | RotateRight) => {
                let pattern = [RotateLeft, RotateLeft, RotateRight, RotateRight];
                self.secret = if event == pattern[usize::from(self.secret)] {
                    self.secret + 1
                } else {
                    u8::from(event == RotateLeft)
                };
                if self.secret == 4 {
                    self.secret = 0;
                    self.stickers |= ATTIC;
                }
                Rooms(rotate(item, self.room_count(), event))
            }
            (Rooms(item), Confirm) => {
                self.room = usize::from(item);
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
            (Menu(2), Confirm) => Code {
                choice: 0,
                round: 0,
                score: 0,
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
                Code {
                    choice,
                    round,
                    score,
                },
                RotateLeft | RotateRight,
            ) => Code {
                choice: rotate(choice, 3, event),
                round,
                score,
            },
            (
                Code {
                    choice,
                    round,
                    score,
                },
                Confirm,
            ) => {
                let score = score + u8::from(choice == [1, 2, 0][usize::from(round)]);
                if round == 2 {
                    self.finish(score >= 2, score)
                } else {
                    Code {
                        choice: 0,
                        round: round + 1,
                        score,
                    }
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
            (Collection, Confirm) => {
                if self.stickers & WIN != 0 {
                    self.room_actions ^= 0x10 << self.pet;
                }
                Collection
            }
            (Result { .. }, Confirm) => Home,
            (current, _) => current,
        };
    }

    pub(crate) fn room_count(&self) -> u8 {
        if self.stickers & ATTIC == 0 {
            5
        } else {
            ROOMS.len() as u8
        }
    }

    pub(crate) fn hat(&self) -> bool {
        self.room_actions & (0x10 << self.pet) != 0
    }

    pub(crate) fn hat_unlocked(&self) -> bool {
        self.stickers & WIN != 0
    }

    fn interact(&mut self) -> Screen {
        use Screen::*;
        match self.room {
            0 => self.room_actions ^= 1,
            1 => {
                return Recipe {
                    clock: 0,
                    choice: 0,
                    round: 0,
                    score: 0,
                    order: (self.clock % 3) as u8,
                }
            }
            2 => {
                self.room_actions |= 4;
                self.stickers |= CARROT;
                self.message = 5;
                self.message_ms = 2_500;
            }
            3 => {
                return Code {
                    choice: 0,
                    round: 0,
                    score: 0,
                }
            }
            4 => return Menu(0),
            _ => {
                self.message = 6;
                self.message_ms = 2_500;
            }
        }
        Home
    }

    fn finish(&mut self, won: bool, score: u8) -> Screen {
        self.stickers |= FIRST_GAME;
        if won {
            self.stickers |= WIN;
            self.pets[self.pet].reward(15);
        }
        Screen::Result { won, score }
    }

    pub fn snapshot(&self) -> [u8; SAVE_LEN] {
        let mut bytes = [0; SAVE_LEN];
        bytes[0] = 2;
        for (i, pet) in self.pets.iter().enumerate() {
            bytes[1 + i * 6..7 + i * 6].copy_from_slice(&pet.snapshot());
        }
        bytes[25] = self.pet as u8;
        bytes[26] = self.room as u8;
        bytes[27] = self.stickers;
        bytes[28] = self.room_actions;
        let crc = crc16(&bytes[..29]);
        bytes[29..].copy_from_slice(&crc.to_le_bytes());
        bytes
    }

    /// Persistent progress excluding the continuously changing timer remainder.
    pub fn save_checkpoint(&self) -> [u8; 12] {
        let mut checkpoint = [0; 12];
        for (needs, pet) in checkpoint[..8]
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(&self.pets)
        {
            *needs = [pet.satiety(), pet.mood()];
        }
        checkpoint[8..].copy_from_slice(&[
            self.pet as u8,
            self.room as u8,
            self.stickers,
            self.room_actions,
        ]);
        checkpoint
    }

    pub fn restore(bytes: &[u8]) -> Option<Self> {
        let (snapshots, active, room, stickers, room_actions) = match bytes {
            [1, snapshots @ .., active, room, stickers, a, b]
                if snapshots.len() == 18
                    && *active < 3
                    && *room < 4
                    && *stickers <= FIRST_GAME
                    && crc16(&bytes[..22]) == u16::from_le_bytes([*a, *b]) =>
            {
                (snapshots, *active, *room, *stickers, 0)
            }
            [2, snapshots @ .., active, room, stickers, room_actions, a, b]
                if snapshots.len() == 24
                    && usize::from(*active) < PETS.len()
                    && usize::from(*room) < ROOMS.len()
                    && *stickers <= 31
                    && room_actions & !0xf5 == 0
                    && (room_actions & 0xf0 == 0 || stickers & WIN != 0)
                    && (*room < 5 || stickers & ATTIC != 0)
                    && crc16(&bytes[..29]) == u16::from_le_bytes([*a, *b]) =>
            {
                (snapshots, *active, *room, *stickers, *room_actions)
            }
            _ => return None,
        };
        let mut game = Self::default();
        for (pet, snapshot) in game.pets.iter_mut().zip(snapshots.as_chunks::<6>().0) {
            *pet = PetState::from_snapshot(*snapshot)?;
        }
        game.pet = usize::from(active);
        game.room = usize::from(room);
        game.stickers = stickers;
        game.room_actions = room_actions;
        Some(game)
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
        game.input(Confirm);
        for _ in 0..3 {
            game.input(RotateRight);
        }
        game.input(Confirm);
        assert_eq!(game.needs().satiety(), 80);
        let mut saved = game.snapshot();
        let loaded = Game::restore(&saved).unwrap();
        assert_eq!((loaded.pet, loaded.pets[0].satiety()), (1, 100));
        saved[2] ^= 1;
        assert!(Game::restore(&saved).is_none());
    }

    #[test]
    fn mini_game_rewards_only_on_completion() {
        let mut game = Game::default();
        game.input(RotateRight);
        game.input(Confirm);
        game.input(Confirm);
        game.input(Tick(ElapsedMillis::new(1_200)));
        game.input(Confirm);
        assert_eq!(game.needs().mood(), 95);
        assert_eq!(game.stickers, FIRST_GAME | WIN);
        game.input(Confirm);
        assert_eq!(game.needs().mood(), 95);
        assert!(game.screen == Screen::Home);
    }

    #[test]
    fn room_secret_and_stickers_are_persistent() {
        let mut game = Game {
            selection: 2,
            ..Game::default()
        };
        game.input(Confirm);
        assert_eq!(game.room_count(), 5);
        for event in [RotateLeft, RotateLeft, RotateRight, RotateRight] {
            game.input(event);
        }
        assert_eq!(game.room_count(), 6);
        game.screen = Screen::Rooms(5);
        game.input(Confirm);
        let loaded = Game::restore(&game.snapshot()).unwrap();
        assert_eq!(loaded.room, 5);
        assert_eq!(loaded.stickers, ATTIC);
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
            (2, 3, FIRST_GAME)
        );
        assert_eq!(loaded.pets[0].satiety(), 100);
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
        for event in [RotateRight, Confirm, RotateLeft, Confirm, Confirm] {
            game.input(event);
        }
        assert!(matches!(
            game.screen,
            Screen::Result {
                won: true,
                score: 3
            }
        ));

        game.screen = Screen::Menu(3);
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
