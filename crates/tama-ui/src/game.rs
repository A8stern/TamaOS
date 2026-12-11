use crate::arcade::{self, ActiveRound, CatalogId, Input as ArcadeInput, Legacy};
use crate::doorstep::Doorstep;
use crate::furniture::{self, Activity, Axis, Editor, Layout, ITEMS};
use tama_domain::{
    cook, CookingResult, ElapsedMillis, Garden, Ingredient, InputEvent, PetState, Plant,
    STOVE_BURNS_MS,
};

const LEGACY_PETS: u8 = 4;
const PET_SAVE_BYTES: usize = 7;
const METADATA_START: usize = 1 + PETS.len() * PET_SAVE_BYTES;
const FURNITURE_START: usize = METADATA_START + 5;
const V4_SAVE_LEN: usize = FURNITURE_START + 2;
const FURNITURE_ROOMS: usize = 3;
const FURNITURE_BYTES: usize = FURNITURE_ROOMS * ITEMS.len();
const GARDEN_START: usize = FURNITURE_START + FURNITURE_BYTES;
const CRC_START: usize = GARDEN_START + Garden::SAVE_LEN;
const SAVE_VERSION: u8 = 5;
pub const ALBUM_CAPACITY: u8 = 3;
pub const SAVE_LEN: usize = CRC_START + 2;
const FURNITURE_CHECKPOINT_START: usize = PETS.len() * 3 + 5;
const GARDEN_CHECKPOINT_START: usize = FURNITURE_CHECKPOINT_START + FURNITURE_BYTES;
pub const CHECKPOINT_LEN: usize = GARDEN_CHECKPOINT_START + Plant::ALL.len();
pub(crate) const ROOMS: [&str; 4] = ["СПАЛЬНЯ", "КУХНЯ", "ВАННАЯ", "САД"];
const ACTION_ROOMS: u8 = 4;
const ACTION_GUESTS: u8 = 5;
const ACTION_DOOR: u8 = 6;
pub(crate) const PETS: [&str; 6] = [
    "ТУНГ ТУНГ САХУР",
    "ХЕЛЛОУ КИТТИ",
    "МИШКА ФРЕДДИ",
    "МИНЬОН",
    "КАРТМАН",
    "БАТТЕРС",
];
const FIRST_GAME: u8 = 1;
const WIN: u8 = 2;
const ATTIC: u8 = 8;
const FULL: u8 = 16;
pub(crate) const BATH: usize = 2;
pub(crate) const GARDEN: usize = 3;
const KITCHEN: usize = 1;
pub(crate) const SNAKE_SIDE: u8 = 10;
const MIN_PLAY_SATIETY: u8 = 20;
pub(crate) const RESULT_MS: u32 = 3_000;
pub(crate) const PUFFED_CHEEKS: u8 = 9;
pub(crate) const HIDE_FOOD: u8 = 10;
const REACTION_MS: u32 = 1_750;
pub(crate) const CARE_ARRIVAL_MS: u32 = 300;
const HUNGER_REMINDER_MS: u32 = 30_000;
const VISITOR_COOLDOWN_MS: u32 = 600_000;
const VISITOR_DURATION_MS: u32 = 8_000;
const VISITOR_COUNT: u8 = 11;
const SCENE_INTERVAL_MS: u32 = 60_000;
const SCENE_DURATION_MS: u32 = 2_400;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Screen {
    Home,
    Actions(u8, bool),
    Care(u8),
    Ingredients {
        first: Option<Ingredient>,
        choice: u8,
    },
    Stove {
        first: Ingredient,
        second: Ingredient,
        clock: u32,
    },
    Cooked(CookingResult),
    Menu(u8),
    Arcade(ActiveRound),
    Rooms(u8),
    Garden(u8),
    PhotoMenu(u8),
    Camera,
    Album(u8),
    Furniture(Editor),
    Guest(u8),
    Invite(u8),
    Visitor {
        guest: u8,
        remaining: u32,
    },
    Doorstep {
        visitor: u8,
        later: bool,
        wave_ms: u32,
    },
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
        remaining: u32,
        first_sticker: bool,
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
    hunger_reminder_ms: u32,
    scene_interrupted: bool,
    stickers: u8,
    room_actions: u8,
    furniture: [Layout; FURNITURE_ROOMS],
    unlocked: u8,
    fed_full: u8,
    doorstep: Doorstep,
    visitor_cooldown: u32,
    next_visitor: u8,
    save_warning: bool,
    album_count: u8,
    pub(crate) garden: Garden,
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
            hunger_reminder_ms: 0,
            scene_interrupted: false,
            stickers: 0,
            room_actions: 0,
            furniture: [[0; ITEMS.len()]; FURNITURE_ROOMS],
            unlocked: 1,
            fed_full: 0,
            doorstep: Doorstep::default(),
            visitor_cooldown: VISITOR_COOLDOWN_MS,
            next_visitor: 0,
            save_warning: false,
            album_count: 0,
            garden: Garden::default(),
        }
    }
}

impl Game {
    pub fn new_with_resident(resident: usize) -> Option<Self> {
        let mut game = Self::default();
        game.select_resident(resident).then_some(game)
    }

    pub fn at_home(&self) -> bool {
        self.screen == Screen::Home
    }

    /// Whether Confirm acts as the live camera shutter.
    pub fn in_camera(&self) -> bool {
        self.screen == Screen::Camera
    }

    /// Browsing position in newest-first order.
    pub fn album_index(&self) -> Option<usize> {
        match self.screen {
            Screen::Album(index) => Some(usize::from(index)),
            _ => None,
        }
    }

    /// The active slot adapter supplies the length of its recovered album.
    pub fn set_album_count(&mut self, count: u8) {
        self.album_count = count.min(ALBUM_CAPACITY);
        if let Screen::Album(index) = self.screen {
            self.screen = Screen::Album(index.min(self.album_count.saturating_sub(1)));
        }
    }

    /// Back stays in the bedroom while its invitation is visible.
    pub fn back_returns_to_title(&self) -> bool {
        self.at_home() && !self.show_door_envelope()
    }

    pub fn active_resident(&self) -> usize {
        self.pet
    }

    pub fn resident_count(&self) -> usize {
        usize::from(self.unlocked)
    }

    pub fn select_resident(&mut self, resident: usize) -> bool {
        if resident >= PETS.len() {
            return false;
        }
        self.unlocked = self.unlocked.max(resident as u8 + 1);
        self.pet = resident;
        self.fed_full = 0;
        self.screen = Screen::Home;
        true
    }

    pub fn unsupported_save_version(bytes: &[u8]) -> bool {
        let [version, .., a, b] = bytes else {
            return false;
        };
        let payload = &bytes[..bytes.len() - 2];
        *version > SAVE_VERSION && crc16(payload) == u16::from_le_bytes([*a, *b])
    }

    /// Current needs of the active resident.
    pub fn needs(&self) -> PetState {
        self.pets[self.pet]
    }

    /// Stable screen name for host diagnostics.
    pub fn screen_name(&self) -> &'static str {
        match self.screen {
            Screen::Home => "home",
            Screen::Actions(..) => "actions",
            Screen::Invite(_) => "invite",
            Screen::Visitor { .. } => "visitor",
            Screen::Care(_) => "care",
            Screen::Ingredients { .. } => "ingredients",
            Screen::Stove { .. } => "stove",
            Screen::Cooked(_) => "cooked",
            Screen::Menu(_) => "games",
            Screen::Arcade(_) => "arcade",
            Screen::Rooms(_) => "rooms",
            Screen::Garden(_) => "garden",
            Screen::PhotoMenu(_) => "photo menu",
            Screen::Camera => "camera",
            Screen::Album(_) => "album",
            Screen::Furniture(_) => "furniture",
            Screen::Guest(_) => "guest",
            Screen::Doorstep { .. } => "doorstep",
            Screen::Reaction { .. } => "reaction",
            Screen::Catch { .. } => "catch",
            Screen::Snake { .. } => "snake",
            Screen::Rhythm { .. } => "rhythm",
            Screen::Sneak { .. } => "sneak",
            Screen::Delivery { .. } => "delivery",
            Screen::Recipe { .. } => "recipe",
            Screen::Result { .. } => "result",
        }
    }

    /// Index of the active room.
    pub fn active_room(&self) -> usize {
        self.room
    }

    pub fn input(&mut self, event: InputEvent) {
        use InputEvent::*;
        use Screen::*;
        let door_action = self.screen == Home && self.door_ready();
        let back_at_envelope = event == Back && self.at_home() && self.show_door_envelope();
        if let Album(index) = self.screen {
            if matches!(event, RotateLeft | RotateRight) && self.album_count > 1 {
                self.screen = Album(rotate(index, self.album_count, event));
                return;
            }
        }
        if matches!(self.screen, Camera | Album(_)) && !matches!(event, Tick(_) | Back) {
            return;
        }
        if let Tick(ms) = event {
            self.doorstep.advance(ms.get());
            self.visitor_cooldown = self.visitor_cooldown.saturating_sub(ms.get());
            for pet in &mut self.pets[..usize::from(self.unlocked)] {
                pet.advance(ms);
            }
            self.garden.advance(ms);
            if ms.get() >= SCENE_INTERVAL_MS - self.clock % SCENE_INTERVAL_MS {
                self.scene_interrupted = false;
            }
            self.clock = self.clock.wrapping_add(ms.get());
            self.message_ms = self.message_ms.saturating_sub(ms.get());
            self.hunger_reminder_ms = self.hunger_reminder_ms.saturating_sub(ms.get());
            if self.message_ms == 0 {
                self.message = 0;
            }
            if matches!(self.screen, Home | Camera)
                && self.message == 0
                && self.hunger_reminder_ms == 0
                && self.needs().satiety() <= MIN_PLAY_SATIETY
            {
                self.hunger_reaction();
            }
        } else {
            self.interrupt_scene();
            self.message = 0;
            self.message_ms = 0;
        }
        if matches!(self.screen, Visitor { .. }) && !matches!(event, Tick(_)) {
            self.visitor_cooldown = VISITOR_COOLDOWN_MS;
            self.screen = Home;
        }
        if matches!(event, Tick(ms) if ms.get() != 0)
            && self.screen == Home
            && self.message == 0
            && self.visitor_cooldown == 0
            && !self.save_warning
            && !self.door_ready()
            && !self.scene_event()
        {
            let guest = self.next_visitor;
            self.next_visitor = (guest + 1) % VISITOR_COUNT;
            self.screen = Visitor {
                guest,
                remaining: VISITOR_DURATION_MS,
            };
            return;
        }
        if event == Back {
            if back_at_envelope
                || matches!(self.screen, Doorstep { .. } | Actions(ACTION_DOOR, true))
            {
                self.doorstep.dismiss();
            }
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
            (Home, RotateLeft | RotateRight | Confirm) => Actions(0, door_action),
            (Actions(item, door), RotateLeft | RotateRight) => {
                Actions(rotate(item, ACTION_DOOR + u8::from(door), event), door)
            }
            (Actions(0, _), Confirm) => Care(0),
            (Actions(1, _) | Menu(_), Confirm) if self.needs().satiety() <= MIN_PLAY_SATIETY => {
                self.hunger_reaction();
                Home
            }
            (Actions(1, _), Confirm) => Menu(0),
            (Actions(ACTION_DOOR, true), Confirm) => Doorstep {
                visitor: self
                    .doorstep
                    .visitor(self.unlocked, PETS.len() as u8, self.pet as u8),
                later: false,
                wave_ms: 450,
            },
            (Actions(2, _), Confirm) => PhotoMenu(0),
            (Actions(3, _), Confirm) if self.room == GARDEN => Garden(0),
            (Actions(3, _), Confirm) => Furniture(Editor::Catalog(0)),
            (Actions(ACTION_ROOMS, _), Confirm) => Rooms(self.room as u8),
            (Actions(ACTION_GUESTS, _), Confirm) => Invite(0),
            (Invite(guest), RotateLeft | RotateRight) => {
                Invite(rotate(guest, VISITOR_COUNT, event))
            }
            (Invite(guest), Confirm) => Visitor {
                guest,
                remaining: VISITOR_DURATION_MS,
            },
            (Visitor { guest, remaining }, Tick(ms)) if ms.get() < remaining => Visitor {
                guest,
                remaining: remaining - ms.get(),
            },
            (Visitor { .. }, Tick(_)) => {
                self.visitor_cooldown = VISITOR_COOLDOWN_MS;
                Home
            }
            (Furniture(editor), RotateLeft | RotateRight | Confirm) => {
                self.edit_furniture(editor, event)
            }
            (PhotoMenu(item), RotateLeft | RotateRight) => PhotoMenu(rotate(item, 2, event)),
            (PhotoMenu(0), Confirm) => Camera,
            (PhotoMenu(_), Confirm) => Album(0),
            (
                Doorstep {
                    visitor,
                    later,
                    wave_ms,
                },
                RotateLeft | RotateRight,
            ) => Doorstep {
                visitor,
                later: !later,
                wave_ms,
            },
            (
                Doorstep {
                    visitor,
                    later,
                    wave_ms,
                },
                Tick(ms),
            ) => Doorstep {
                visitor,
                later,
                wave_ms: wave_ms.saturating_sub(ms.get()),
            },
            (
                Doorstep {
                    visitor,
                    later: false,
                    ..
                },
                Confirm,
            ) => {
                self.doorstep.greet(visitor, &mut self.unlocked);
                Home
            }
            (Doorstep { later: true, .. }, Confirm) => {
                self.doorstep.dismiss();
                Home
            }
            (Care(item), RotateLeft | RotateRight) => Care(rotate(item, 4, event)),
            (Care(item), Confirm) => match item {
                0 => {
                    self.message_ms = care_duration(self.room != KITCHEN);
                    self.room = KITCHEN;
                    self.message = if self.needs().satiety() == 100 {
                        self.fed_full = self.fed_full.saturating_add(1);
                        if self.fed_full >= 3 {
                            self.stickers |= FULL;
                            if self.pet == 0 {
                                HIDE_FOOD
                            } else {
                                2
                            }
                        } else {
                            PUFFED_CHEEKS
                        }
                    } else {
                        self.fed_full = 0;
                        1
                    };
                    self.pets[self.pet].feed();
                    Home
                }
                1 => {
                    self.message_ms = care_duration(self.room != BATH);
                    self.room = BATH;
                    self.pets[self.pet].wash();
                    self.doorstep.wash(self.message_ms);
                    self.message = 7;
                    Home
                }
                2 => Ingredients {
                    first: None,
                    choice: 0,
                },
                _ => Home,
            },
            (Ingredients { first, choice }, RotateLeft | RotateRight) => Ingredients {
                first,
                choice: rotate(choice, Ingredient::ALL.len() as u8, event),
            },
            (Ingredients { first, choice }, Confirm) => {
                let selected = Ingredient::ALL[usize::from(choice)];
                match first {
                    None => Ingredients {
                        first: Some(selected),
                        choice,
                    },
                    Some(first) if first != selected => Stove {
                        first,
                        second: selected,
                        clock: 0,
                    },
                    Some(_) => self.screen,
                }
            }
            (
                Stove {
                    first,
                    second,
                    clock,
                },
                Tick(ms),
            ) => {
                let clock = clock.saturating_add(ms.get());
                if clock >= STOVE_BURNS_MS {
                    Cooked(CookingResult::Burnt)
                } else {
                    Stove {
                        first,
                        second,
                        clock,
                    }
                }
            }
            (
                Stove {
                    first,
                    second,
                    clock,
                },
                Confirm,
            ) => {
                let result = cook(first, second, ElapsedMillis::new(clock));
                if matches!(result, CookingResult::Meal(_)) {
                    if self.needs().satiety() < 100 {
                        self.fed_full = 0;
                    }
                    self.pets[self.pet].feed_meal();
                    self.room = KITCHEN;
                }
                Cooked(result)
            }
            (Cooked(_), Confirm) => Ingredients {
                first: None,
                choice: 0,
            },
            (Rooms(item), RotateLeft | RotateRight) => {
                Rooms(rotate(item, ROOMS.len() as u8, event))
            }
            (Rooms(item), Confirm) => {
                self.room = usize::from(item);
                Home
            }
            (Garden(item), RotateLeft | RotateRight) => Garden(rotate(item, 3, event)),
            (Garden(item @ (0 | 1)), Confirm) => {
                self.garden.tend(Plant::ALL[usize::from(item)]);
                Garden(item)
            }
            (Garden(_), Confirm) => Home,
            (Guest(pet), RotateLeft | RotateRight) => {
                let next = rotate(pet, self.unlocked, event);
                Guest(if usize::from(next) == self.pet {
                    rotate(next, self.unlocked, event)
                } else {
                    next
                })
            }
            (Guest(pet), Confirm) => {
                self.select_resident(usize::from(pet));
                Home
            }
            (Menu(item), RotateLeft | RotateRight) => {
                Menu(arcade::move_focus(item, arcade::COUNT, event == RotateLeft))
            }
            (Menu(item), Confirm) => self.start_game(item),
            (Arcade(round), RotateLeft) => self.step_arcade(round, ArcadeInput::Left),
            (Arcade(round), RotateRight) => self.step_arcade(round, ArcadeInput::Right),
            (Arcade(round), Confirm) => self.step_arcade(round, ArcadeInput::Confirm),
            (Arcade(round), Tick(ms)) => self.step_arcade(round, ArcadeInput::Tick(ms.get())),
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
            (
                Result {
                    won,
                    score,
                    remaining,
                    first_sticker,
                },
                Tick(ms),
            ) if ms.get() < remaining => Result {
                won,
                score,
                remaining: remaining - ms.get(),
                first_sticker,
            },
            (Result { .. }, Confirm | Tick(_)) => Home,
            (current, _) => current,
        };
        if self.message != 0 || !matches!(self.screen, Home | Camera) {
            self.interrupt_scene();
        }
    }

    fn door_ready(&self) -> bool {
        self.room == 0 && self.message == 0 && !self.save_warning && self.doorstep.ready()
    }

    pub(crate) fn show_door_envelope(&self) -> bool {
        match self.screen {
            Screen::Home => self.door_ready() && !self.scene_event(),
            Screen::Actions(_, door) => door,
            _ => false,
        }
    }

    /// Keep the pending invitation quiet while the platform presents a save warning.
    pub fn set_save_warning(&mut self, warning: bool) {
        self.save_warning = warning;
        if warning {
            self.screen = match self.screen {
                Screen::Actions(ACTION_DOOR, true) => Screen::Actions(ACTION_ROOMS, false),
                Screen::Actions(item, true) => Screen::Actions(item, false),
                Screen::Doorstep { .. } => Screen::Home,
                screen => screen,
            };
        }
    }

    pub(crate) fn furniture(&self) -> Layout {
        self.furniture[self.room]
    }

    fn edit_furniture(&mut self, editor: Editor, event: InputEvent) -> Screen {
        use Editor::{Catalog, Moving, Options};
        use InputEvent::Confirm;

        Screen::Furniture(match (editor, event) {
            (Catalog(item), Confirm) => Options {
                item,
                cell: furniture::initial_cell(self.furniture(), item),
                option: 0,
            },
            (Catalog(item), _) => Catalog(rotate(item, ITEMS.len() as u8, event)),
            (Options { item, cell, option }, Confirm) => match option {
                0 | 1 => Moving {
                    item,
                    cell,
                    axis: if option == 0 {
                        Axis::Horizontal
                    } else {
                        Axis::Vertical
                    },
                },
                2 if furniture::available(self.furniture(), item, cell) => {
                    self.furniture[self.room][usize::from(item)] = cell;
                    return Screen::Home;
                }
                3 => {
                    self.furniture[self.room][usize::from(item)] = 0;
                    return Screen::Home;
                }
                _ => editor,
            },
            (Options { item, cell, option }, _) => Options {
                item,
                cell,
                option: rotate(option, 4, event),
            },
            (Moving { item, cell, axis }, Confirm) => Options {
                item,
                cell,
                option: match axis {
                    Axis::Horizontal => 1,
                    Axis::Vertical => 2,
                },
            },
            (Moving { item, cell, axis }, _) => Moving {
                item,
                cell: axis.move_cell(cell, event),
                axis,
            },
        })
    }

    pub(crate) fn hat(&self) -> bool {
        self.pet < usize::from(LEGACY_PETS) && self.room_actions & (0x10 << self.pet) != 0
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
        !self.scene_interrupted && self.scene_window()
    }

    pub(crate) fn furniture_activity(&self) -> Option<Activity> {
        if self.room == GARDEN
            || self.message != 0
            || !matches!(self.screen, Screen::Home | Screen::Camera)
            || !self.scene_event()
        {
            return None;
        }
        let turn = self.clock / SCENE_INTERVAL_MS - 1;
        let phase = (self.clock % SCENE_INTERVAL_MS / 400) as u8;
        furniture::activity(self.furniture(), turn, phase)
    }

    pub(crate) fn idle_thought(&self) -> bool {
        self.pet == 0 && (self.clock / SCENE_INTERVAL_MS).is_multiple_of(3)
    }

    pub(crate) fn room_message(&self) -> u8 {
        if self.message_ms > REACTION_MS {
            0
        } else {
            self.message
        }
    }

    pub(crate) fn reaction_elapsed(&self) -> u32 {
        REACTION_MS.saturating_sub(self.message_ms)
    }

    fn scene_window(&self) -> bool {
        self.clock >= SCENE_INTERVAL_MS && self.clock % SCENE_INTERVAL_MS < SCENE_DURATION_MS
    }

    fn interrupt_scene(&mut self) {
        self.scene_interrupted |= self.scene_window();
    }

    fn hunger_reaction(&mut self) {
        self.message = 2;
        self.message_ms = REACTION_MS;
        self.hunger_reminder_ms = HUNGER_REMINDER_MS;
    }

    fn start_game(&self, index: u8) -> Screen {
        use Screen::*;
        let Some(entry) = arcade::entry(index) else {
            return Menu(0);
        };
        match entry.id {
            CatalogId::Legacy(Legacy::Reaction) => Reaction {
                clock: 0,
                signal: 1_150 + self.clock % 1_900,
            },
            CatalogId::Legacy(Legacy::Catch) => Catch {
                clock: 0,
                lane: 2,
                item: 1,
                score: 0,
            },
            CatalogId::Legacy(Legacy::Snake) => Snake {
                body: [54, 53, 52, 0, 0, 0, 0, 0],
                len: 3,
                direction: 1,
                queued: 1,
                food: 57,
                remaining: 240,
            },
            CatalogId::Legacy(Legacy::Rhythm) => Rhythm {
                clock: 0,
                hit: 0,
                score: 0,
            },
            CatalogId::Legacy(Legacy::Sneak) => Sneak {
                clock: 0,
                steps: 0,
                last_step: u8::MAX,
            },
            CatalogId::Legacy(Legacy::Delivery) => Delivery {
                clock: 0,
                lane: 2,
                collisions: 0,
            },
            CatalogId::Legacy(Legacy::Recipe) => Recipe {
                clock: 0,
                choice: 0,
                round: 0,
                score: 0,
                order: (self.clock % 3) as u8,
            },
            CatalogId::Pack(id) => Arcade(ActiveRound::start(index, id, self.clock)),
        }
    }

    fn step_arcade(&mut self, mut round: ActiveRound, input: ArcadeInput) -> Screen {
        match round.step(input) {
            Some(outcome) => self.finish(outcome.won, outcome.score),
            None => Screen::Arcade(round),
        }
    }

    fn finish(&mut self, won: bool, score: u8) -> Screen {
        if won {
            self.pets[self.pet].reward(15);
        } else if score != 0 {
            self.pets[self.pet].reward(5);
        }
        let first_sticker = self.stickers & FIRST_GAME == 0;
        self.stickers |= FIRST_GAME;
        Screen::Result {
            won,
            score,
            remaining: RESULT_MS,
            first_sticker,
        }
    }

    pub fn snapshot(&self) -> [u8; SAVE_LEN] {
        let mut bytes = [0; SAVE_LEN];
        bytes[0] = SAVE_VERSION;
        for (encoded, pet) in bytes[1..METADATA_START]
            .as_chunks_mut::<PET_SAVE_BYTES>()
            .0
            .iter_mut()
            .zip(&self.pets)
        {
            *encoded = pet.snapshot();
        }
        bytes[METADATA_START..FURNITURE_START].copy_from_slice(&self.save_metadata());
        bytes[FURNITURE_START..GARDEN_START].copy_from_slice(self.furniture.as_flattened());
        bytes[GARDEN_START..CRC_START].copy_from_slice(&self.garden.snapshot());
        let crc = crc16(&bytes[..CRC_START]);
        bytes[CRC_START..].copy_from_slice(&crc.to_le_bytes());
        bytes
    }

    /// Persistent progress excluding the continuously changing timer remainder.
    pub fn save_checkpoint(&self) -> [u8; CHECKPOINT_LEN] {
        let mut checkpoint = [0; CHECKPOINT_LEN];
        for (needs, pet) in checkpoint[..PETS.len() * 3]
            .as_chunks_mut::<3>()
            .0
            .iter_mut()
            .zip(&self.pets)
        {
            *needs = [pet.satiety(), pet.mood(), pet.cleanliness()];
        }
        checkpoint[PETS.len() * 3..FURNITURE_CHECKPOINT_START]
            .copy_from_slice(&self.save_metadata());
        checkpoint[FURNITURE_CHECKPOINT_START..GARDEN_CHECKPOINT_START]
            .copy_from_slice(self.furniture.as_flattened());
        checkpoint[GARDEN_CHECKPOINT_START..]
            .copy_from_slice(&self.garden.growth().map(|stage| stage as u8));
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
        if !matches!(bytes.len(), 24 | 31 | 36 | V4_SAVE_LEN | SAVE_LEN) {
            return None;
        }
        let [payload @ .., a, b] = bytes else {
            return None;
        };
        if crc16(payload) != u16::from_le_bytes([*a, *b]) {
            return None;
        }
        let resident_payload = if bytes.len() == SAVE_LEN {
            if payload[0] != SAVE_VERSION {
                return None;
            }
            &payload[..FURNITURE_START]
        } else {
            payload
        };
        let (snapshots, active, room, stickers, room_actions, unlocked) = match resident_payload {
            [1, snapshots @ .., active, room, stickers]
                if snapshots.len() == 18 && *active < 3 && *room < 4 && *stickers <= FIRST_GAME =>
            {
                (snapshots, *active, *room, *stickers, 0, 3)
            }
            [2, snapshots @ .., active, room, stickers, room_actions]
                if snapshots.len() == 24
                    && *active < LEGACY_PETS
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
                    LEGACY_PETS,
                )
            }
            [version @ (3 | 4 | SAVE_VERSION), snapshots @ .., active, room, stickers, room_actions, unlocked]
                if ((*version == 3
                    && snapshots.len() == usize::from(LEGACY_PETS) * PET_SAVE_BYTES
                    && *unlocked <= LEGACY_PETS)
                    || (*version >= 4
                        && snapshots.len() == PETS.len() * PET_SAVE_BYTES
                        && usize::from(*unlocked) <= PETS.len()
                        && (*version != SAVE_VERSION || bytes.len() == SAVE_LEN)))
                    && *active < *unlocked
                    && (usize::from(*room) < GARDEN
                        || (*version == SAVE_VERSION && usize::from(*room) == GARDEN))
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
        if payload[0] == SAVE_VERSION {
            game.garden = Garden::restore(payload[GARDEN_START..CRC_START].try_into().ok()?)?;
        }
        if payload[0] >= 3 {
            for (pet, snapshot) in game
                .pets
                .iter_mut()
                .zip(snapshots.as_chunks::<PET_SAVE_BYTES>().0)
            {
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
        if bytes.len() == SAVE_LEN {
            for (layout, &encoded) in game.furniture.iter_mut().zip(
                payload[FURNITURE_START..GARDEN_START]
                    .as_chunks::<{ ITEMS.len() }>()
                    .0,
            ) {
                if !furniture::valid(encoded) {
                    return None;
                }
                *layout = encoded;
            }
        }
        Some(game)
    }
}

fn care_duration(changing_rooms: bool) -> u32 {
    REACTION_MS + if changing_rooms { CARE_ARRIVAL_MS } else { 0 }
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
    use tama_domain::Growth;
    use InputEvent::*;

    fn inputs(game: &mut Game, events: &[InputEvent]) {
        for &event in events {
            game.input(event);
        }
    }

    #[test]
    fn furniture_activities_follow_moved_items_and_skip_removed_ones() {
        let mut game = Game::default();
        game.furniture[0] = [1, 5, 0];
        let saved = game.snapshot();
        game.input(Tick(ElapsedMillis::new(SCENE_INTERVAL_MS + 800)));
        assert_eq!(
            game.furniture_activity(),
            Some(Activity {
                item: furniture::POUF,
                cell: 1,
                phase: 2
            })
        );
        assert_eq!(
            game.snapshot()[FURNITURE_START..GARDEN_START],
            saved[FURNITURE_START..GARDEN_START]
        );

        game.input(Confirm);
        assert!(game.furniture_activity().is_none());
        inputs(
            &mut game,
            &[
                RotateRight,
                RotateRight,
                RotateRight,
                Confirm,
                Confirm,
                Confirm,
                RotateRight,
                RotateRight,
                Confirm,
                RotateRight,
                Confirm,
            ],
        );
        assert_eq!(game.furniture(), [3, 5, 0]);
        assert!(game.furniture_activity().is_none());

        game.input(Tick(ElapsedMillis::new(SCENE_INTERVAL_MS - 800)));
        assert_eq!(
            game.furniture_activity(),
            Some(Activity {
                item: furniture::LAMP,
                cell: 5,
                phase: 0
            })
        );
        game.input(Tick(ElapsedMillis::new(SCENE_INTERVAL_MS)));
        assert_eq!(
            game.furniture_activity(),
            Some(Activity {
                item: furniture::POUF,
                cell: 3,
                phase: 0
            })
        );
        inputs(
            &mut game,
            &[
                Confirm,
                RotateRight,
                RotateRight,
                RotateRight,
                Confirm,
                Confirm,
                RotateLeft,
                Confirm,
            ],
        );
        assert_eq!(game.furniture(), [0, 5, 0]);
        game.input(Tick(ElapsedMillis::new(SCENE_INTERVAL_MS)));
        assert_eq!(
            game.furniture_activity(),
            Some(Activity {
                item: furniture::LAMP,
                cell: 5,
                phase: 0
            })
        );
        inputs(
            &mut game,
            &[
                Confirm,
                RotateRight,
                RotateRight,
                RotateRight,
                Confirm,
                RotateRight,
                Confirm,
                RotateLeft,
                Confirm,
            ],
        );
        game.input(Tick(ElapsedMillis::new(SCENE_INTERVAL_MS)));
        assert!(game.furniture_activity().is_none());
        assert!(game.scene_event());
    }

    #[test]
    fn garden_idle_window_does_not_use_indoor_furniture() {
        let mut game = Game::default();
        game.furniture[0] = [1, 0, 0];
        inputs(&mut game, &[OpenRooms, RotateLeft, Confirm]);
        assert_eq!(game.active_room(), GARDEN);
        game.input(Tick(ElapsedMillis::new(SCENE_INTERVAL_MS)));
        assert!(game.scene_event());
        assert!(game.furniture_activity().is_none());
    }

    #[test]
    fn camera_keeps_furniture_activity_live_and_hunger_interrupts_it() {
        let mut game = Game::default();
        game.furniture[0] = [0, 0, 9];
        inputs(
            &mut game,
            &[Confirm, RotateRight, RotateRight, Confirm, Confirm],
        );
        assert!(game.in_camera());
        game.input(Tick(ElapsedMillis::new(SCENE_INTERVAL_MS + 400)));
        assert_eq!(
            game.furniture_activity(),
            Some(Activity {
                item: 2,
                cell: 9,
                phase: 1
            })
        );

        game.pets[0] = PetState::from_snapshot([20, 80, 80, 0, 0, 0, 0]).unwrap();
        game.input(Tick(ElapsedMillis::new(1)));
        assert_eq!(game.room_message(), 2);
        assert!(game.furniture_activity().is_none());
        game.input(Back);
        assert!(game.at_home());
        assert!(game.furniture_activity().is_none());
    }

    #[test]
    fn invited_guest_preserves_snapshot_and_legacy_visit() {
        let mut game = Game::default();
        let before = game.snapshot();
        for event in [Confirm, RotateLeft, Confirm, RotateLeft, Confirm] {
            game.input(event);
        }
        assert!(matches!(game.screen, Screen::Visitor { guest: 10, .. }));
        game.input(Back);
        assert!(game.at_home());
        assert_eq!(game.snapshot(), before);
        game.input(Visit);
        assert!(matches!(game.screen, Screen::Guest(1)));
        assert_eq!(game.resident_count(), 2);
    }

    #[test]
    fn spontaneous_guest_does_not_replace_an_open_menu_or_repeat_after_a_long_tick() {
        let mut game = Game::default();
        game.input(OpenRooms);
        game.input(Tick(ElapsedMillis::new(VISITOR_COOLDOWN_MS + 2_400)));
        assert!(matches!(game.screen, Screen::Rooms(_)));
        game.input(Back);
        game.input(Tick(ElapsedMillis::new(1)));
        assert!(matches!(game.screen, Screen::Visitor { guest: 0, .. }));
        game.input(Tick(ElapsedMillis::new(VISITOR_COOLDOWN_MS)));
        assert!(game.at_home());
        game.input(Tick(ElapsedMillis::new(1)));
        assert!(game.at_home());
    }

    #[test]
    fn furniture_editor_moves_both_axes_and_commits_only_confirmed_edits() {
        let mut game = Game::default();
        let initial_checkpoint = game.save_checkpoint();
        let initial_snapshot = game.snapshot();
        inputs(
            &mut game,
            &[
                Confirm,
                RotateRight,
                RotateRight,
                RotateRight,
                Confirm,
                Confirm,
                Confirm,
            ],
        );
        inputs(&mut game, &[RotateLeft, RotateRight, RotateRight]);
        assert!(
            game.screen
                == Screen::Furniture(Editor::Moving {
                    item: 0,
                    cell: 3,
                    axis: Axis::Horizontal,
                })
        );
        inputs(&mut game, &[Confirm, Confirm, RotateRight, RotateRight]);
        assert!(
            game.screen
                == Screen::Furniture(Editor::Moving {
                    item: 0,
                    cell: 8,
                    axis: Axis::Vertical,
                })
        );
        assert_eq!(game.furniture(), [0; 3]);
        assert_eq!(game.save_checkpoint(), initial_checkpoint);
        assert_eq!(game.snapshot(), initial_snapshot);
        inputs(&mut game, &[Confirm, Confirm]);
        assert!(game.screen == Screen::Home);
        assert_eq!(game.furniture(), [8, 0, 0]);
        assert_ne!(game.save_checkpoint(), initial_checkpoint);
        let mut game = Game::restore(&game.snapshot()).unwrap();
        assert_eq!(game.furniture(), [8, 0, 0]);

        inputs(&mut game, &[OpenRooms, RotateRight, Confirm]);
        assert_eq!(game.furniture(), [0; 3]);
        inputs(&mut game, &[OpenRooms, RotateLeft, Confirm]);
        assert_eq!(game.furniture(), [8, 0, 0]);
        assert_eq!(game.active_resident(), 0);
        inputs(&mut game, &[Visit, Confirm]);
        assert_eq!(game.active_resident(), 1);
        let mut game = Game::restore(&game.snapshot()).unwrap();
        assert_eq!(game.active_resident(), 1);
        assert_eq!(game.furniture(), [8, 0, 0]);
        inputs(
            &mut game,
            &[
                Confirm,
                RotateRight,
                RotateRight,
                RotateRight,
                Confirm,
                Confirm,
                Confirm,
                RotateRight,
                Back,
            ],
        );
        assert_eq!(game.furniture(), [8, 0, 0]);
        assert!(game.screen == Screen::Home);
        inputs(
            &mut game,
            &[
                Confirm,
                RotateRight,
                RotateRight,
                RotateRight,
                Confirm,
                Confirm,
                RotateLeft,
                Confirm,
            ],
        );
        assert_eq!(Game::restore(&game.snapshot()).unwrap().furniture(), [0; 3]);
    }

    #[test]
    fn invalid_furniture_saves_fail_validation_even_with_a_valid_checksum() {
        for invalid in [[11, 0, 0], [1, 0, 1]] {
            let mut corrupted = Game::default().snapshot();
            corrupted[FURNITURE_START..FURNITURE_START + ITEMS.len()].copy_from_slice(&invalid);
            let crc = crc16(&corrupted[..CRC_START]);
            corrupted[CRC_START..].copy_from_slice(&crc.to_le_bytes());
            assert!(!Game::unsupported_save_version(&corrupted));
            assert!(Game::restore(&corrupted).is_none());
        }
    }

    #[test]
    fn occupied_cell_does_not_replace_an_item_and_horizontal_movement_does_not_wrap() {
        let mut game = Game::default();
        inputs(
            &mut game,
            &[
                Confirm,
                RotateRight,
                RotateRight,
                RotateRight,
                Confirm,
                Confirm,
                RotateLeft,
                RotateLeft,
                Confirm,
            ],
        );
        assert_eq!(game.furniture(), [1, 0, 0]);
        inputs(
            &mut game,
            &[
                Confirm,
                RotateRight,
                RotateRight,
                RotateRight,
                Confirm,
                RotateRight,
                Confirm,
                Confirm,
            ],
        );
        inputs(&mut game, &[RotateLeft, Confirm, RotateRight, Confirm]);
        assert!(
            game.screen
                == Screen::Furniture(Editor::Options {
                    item: 1,
                    cell: 1,
                    option: 2,
                })
        );
        assert_eq!(game.furniture(), [1, 0, 0]);
        inputs(&mut game, &[RotateLeft, RotateLeft, Confirm]);
        inputs(&mut game, &[RotateRight; 7]);
        assert!(
            game.screen
                == Screen::Furniture(Editor::Moving {
                    item: 1,
                    cell: 5,
                    axis: Axis::Horizontal,
                })
        );
        inputs(&mut game, &[Confirm, RotateRight, Confirm]);
        assert_eq!(game.furniture(), [1, 5, 0]);
    }

    #[test]
    fn every_resident_is_selectable_and_restorable_from_a_fresh_save() {
        for resident in 0..PETS.len() {
            let game = Game::new_with_resident(resident).unwrap();
            let restored = Game::restore(&game.snapshot()).unwrap();
            assert_eq!(restored.active_resident(), resident);
        }
        assert!(Game::new_with_resident(PETS.len()).is_none());
    }

    #[test]
    fn checks_integrity_before_recognizing_a_newer_save() {
        let mut bytes = Game::default().snapshot();
        bytes[0] = SAVE_VERSION + 1;
        assert!(!Game::unsupported_save_version(&bytes));
        let crc = crc16(&bytes[..CRC_START]);
        bytes[CRC_START..].copy_from_slice(&crc.to_le_bytes());
        assert!(Game::unsupported_save_version(&bytes));
        assert!(Game::restore(&bytes).is_none());
    }

    #[test]
    fn garden_checkpoint_restores_exact_age_and_rejects_out_of_range_values() {
        let mut game = Game {
            room: GARDEN,
            ..Game::default()
        };
        game.furniture[0][0] = 1;
        let empty = game.save_checkpoint();
        assert_eq!(
            Game::restore(&game.snapshot()).unwrap().garden.growth(),
            [Growth::Empty; 2]
        );

        game.garden.tend(Plant::Flower);
        game.garden.tend(Plant::Tree);
        let planted = game.save_checkpoint();
        assert_ne!(planted, empty);
        game.garden.tend(Plant::Flower);
        let watered = game.save_checkpoint();
        assert_ne!(watered, planted);
        game.input(Tick(ElapsedMillis::new(14_999)));
        assert_eq!(game.save_checkpoint(), watered);

        let snapshot = game.snapshot();

        let mut reopened = Game::restore(&snapshot).unwrap();
        assert_eq!(reopened.room, GARDEN);
        assert_eq!(reopened.furniture[0], [1, 0, 0]);
        assert_eq!(reopened.snapshot(), snapshot);
        assert_eq!(reopened.garden.growth(), [Growth::Watered, Growth::Dry]);
        reopened.input(Tick(ElapsedMillis::new(1)));
        assert_eq!(reopened.garden.growth(), [Growth::Sprout, Growth::Dry]);
        let sprout = reopened.save_checkpoint();
        assert_ne!(sprout, watered);
        reopened.input(Tick(ElapsedMillis::new(30_000)));
        assert_eq!(reopened.garden.growth(), [Growth::Mature, Growth::Dry]);
        assert_ne!(reopened.save_checkpoint(), sprout);

        let mut invalid = snapshot;
        invalid[GARDEN_START..GARDEN_START + 4].copy_from_slice(&45_003u32.to_le_bytes());
        let crc = crc16(&invalid[..CRC_START]);
        invalid[CRC_START..].copy_from_slice(&crc.to_le_bytes());
        assert!(Game::restore(&invalid).is_none());
        assert!(!Game::unsupported_save_version(&invalid));
    }

    #[test]
    fn garden_growth_advances_after_leaving_the_garden() {
        let mut game = Game::default();
        for event in [
            OpenRooms,
            RotateLeft,
            Confirm,
            Confirm,
            RotateRight,
            RotateRight,
            RotateRight,
            Confirm,
            Confirm,
        ] {
            game.input(event);
        }
        assert_eq!(game.garden.growth(), [Growth::Dry, Growth::Empty]);
        game.input(Confirm);
        game.input(Tick(ElapsedMillis::new(14_999)));
        assert_eq!(game.garden.growth(), [Growth::Watered, Growth::Empty]);

        for event in [OpenRooms, RotateRight, Confirm, Tick(ElapsedMillis::new(1))] {
            game.input(event);
        }
        assert_eq!(game.room, 0);
        assert_eq!(game.garden.growth(), [Growth::Sprout, Growth::Empty]);
        game.input(Tick(ElapsedMillis::new(30_000)));
        assert_eq!(game.garden.growth(), [Growth::Mature, Growth::Empty]);
    }

    #[test]
    fn version_one_migrates_with_its_precise_timer() {
        let mut old = [0; 24];
        old[..7].copy_from_slice(&[1, 45, 70, 0x40, 0xe2, 1, 0]);
        old[19..22].copy_from_slice(&[0, 3, FIRST_GAME]);
        let crc = crc16(&old[..22]);
        old[22..].copy_from_slice(&crc.to_le_bytes());
        let game = Game::restore(&old).unwrap();
        assert_eq!(game.needs().snapshot(), [45, 70, 80, 0x40, 0xe2, 1, 0]);
        let migrated = game.snapshot();
        assert_eq!(Game::restore(&migrated).unwrap().snapshot(), migrated);
    }

    #[test]
    fn hungry_pet_can_experiment_retry_and_earn_a_meal() {
        let mut game = Game::default();
        game.input(Tick(ElapsedMillis::new(u32::MAX)));
        for event in [Confirm, Confirm, RotateRight, RotateRight, Confirm, Confirm] {
            game.input(event);
        }
        game.input(Confirm);
        assert!(matches!(
            game.screen,
            Screen::Ingredients {
                first: Some(Ingredient::Egg),
                ..
            }
        ));

        for event in [
            RotateRight,
            RotateRight,
            Confirm,
            Tick(ElapsedMillis::new(1_500)),
            Confirm,
        ] {
            game.input(event);
        }
        assert!(game.screen == Screen::Cooked(CookingResult::UnknownRecipe));
        assert_eq!(game.needs().satiety(), 0);

        for event in [
            Confirm,
            Confirm,
            RotateRight,
            Confirm,
            Tick(ElapsedMillis::new(1_000)),
            Tick(ElapsedMillis::new(400)),
            Confirm,
        ] {
            game.input(event);
        }
        assert!(game.screen == Screen::Cooked(CookingResult::Meal(tama_domain::Meal::Omelet)));
        assert_eq!((game.needs().satiety(), game.needs().mood()), (50, 0));
        game.input(Confirm);
        assert_eq!(game.needs().satiety(), 50);

        let mut loaded = Game::restore(&game.snapshot()).unwrap();
        assert!(loaded.screen == Screen::Home);
        assert_eq!(loaded.needs().satiety(), 50);
        assert_eq!(loaded.room, KITCHEN);
        loaded.input(OpenCare);
        loaded.input(Confirm);
        assert_eq!(loaded.needs().satiety(), 70);
    }

    #[test]
    fn early_late_and_cancelled_stove_actions_do_not_feed_the_pet() {
        let mut game = Game::default();
        for (elapsed, finish, expected) in [
            (1_399, Confirm, Screen::Cooked(CookingResult::TooSoon)),
            (u32::MAX, RotateLeft, Screen::Cooked(CookingResult::Burnt)),
            (1_400, Back, Screen::Home),
        ] {
            for event in [
                OpenCare,
                RotateRight,
                RotateRight,
                Confirm,
                Confirm,
                RotateRight,
                Confirm,
            ] {
                game.input(event);
            }
            game.input(Tick(ElapsedMillis::new(elapsed)));
            let before = game.needs();
            game.input(finish);
            assert!(game.screen == expected);
            assert_eq!(game.needs(), before);
        }
    }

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
    fn feeding_moves_the_resident_to_the_kitchen() {
        let mut game = Game::default();
        game.input(OpenCare);
        game.input(Confirm);

        assert_eq!(game.room, KITCHEN);
        assert_eq!(game.needs().satiety(), 100);
        assert!(game.screen == Screen::Home);
    }

    #[test]
    fn sahur_hides_food_only_after_three_consecutive_full_attempts() {
        let mut game = Game::default();
        for expected in [1, PUFFED_CHEEKS, PUFFED_CHEEKS] {
            game.input(OpenCare);
            game.input(Confirm);
            assert_eq!(game.message, expected);
        }
        game.input(Tick(ElapsedMillis::new(15 * 60_000)));
        for expected in [1, PUFFED_CHEEKS, PUFFED_CHEEKS, HIDE_FOOD] {
            game.input(OpenCare);
            game.input(Confirm);
            assert_eq!(game.room_message(), expected);
        }
        assert_eq!(game.needs().satiety(), 100);
        game.input(Tick(ElapsedMillis::new(REACTION_MS - 1)));
        assert_eq!(game.room_message(), HIDE_FOOD);
        game.input(Tick(ElapsedMillis::new(1)));
        assert_eq!(game.room_message(), 0);

        assert!(game.select_resident(1));
        for expected in [1, PUFFED_CHEEKS, PUFFED_CHEEKS, 2] {
            game.input(OpenCare);
            game.input(Confirm);
            assert_eq!(game.room_message(), expected);
        }
    }

    #[test]
    fn first_completed_round_awards_a_sticker_even_on_a_loss() {
        let mut game = Game {
            screen: Screen::Menu(0),
            ..Game::default()
        };
        let before = game.save_checkpoint();
        game.input(Confirm);
        game.input(Back);
        assert_eq!(game.save_checkpoint(), before);

        game.screen = Screen::Menu(0);
        game.input(Confirm);
        game.input(Confirm);
        assert!(matches!(
            game.screen,
            Screen::Result {
                won: false,
                score: 0,
                first_sticker: true,
                ..
            }
        ));
        assert_eq!(game.save_checkpoint()[PETS.len() * 3 + 2], FIRST_GAME);
        game.input(Tick(ElapsedMillis::new(RESULT_MS - 1)));
        assert!(matches!(
            game.screen,
            Screen::Result {
                first_sticker: true,
                ..
            }
        ));
        game.input(Tick(ElapsedMillis::new(1)));
        assert!(game.at_home());

        for mut game in [Game::restore(&game.snapshot()).unwrap(), game] {
            game.screen = Screen::Menu(0);
            game.input(Confirm);
            let Screen::Reaction { signal, .. } = game.screen else {
                panic!("reaction round did not start");
            };
            game.input(Tick(ElapsedMillis::new(signal)));
            game.input(Confirm);
            assert!(matches!(
                game.screen,
                Screen::Result {
                    won: true,
                    first_sticker: false,
                    ..
                }
            ));
            assert_eq!(game.stickers, FIRST_GAME);
        }
    }

    #[test]
    fn mini_game_rewards_once_and_result_is_transient() {
        let mut game = Game::new_with_resident(5).unwrap();
        game.room = BATH;
        game.pets[game.pet].advance(ElapsedMillis::new(898_000));
        for event in [RotateRight, RotateRight, Confirm, Confirm] {
            game.input(event);
        }
        game.input(Tick(ElapsedMillis::new(1_200)));
        let before = game.save_checkpoint();
        assert_eq!(game.needs().mood(), 80);
        game.input(Confirm);
        assert!(matches!(
            game.screen,
            Screen::Result {
                won: true,
                score: 1,
                first_sticker: true,
                ..
            }
        ));
        assert_eq!(game.needs().mood(), 95);
        assert_ne!(game.save_checkpoint(), before);

        let mut restored = Game::restore(&game.snapshot()).unwrap();
        assert!(restored.at_home());
        assert_eq!(restored.save_checkpoint(), game.save_checkpoint());

        game.input(Tick(ElapsedMillis::new(RESULT_MS - 1)));
        assert_eq!(game.screen_name(), "result");
        assert_eq!((game.needs().satiety(), game.needs().mood()), (78, 94));
        game.input(RotateRight);
        assert_eq!(game.screen_name(), "result");
        game.input(Tick(ElapsedMillis::new(1)));
        assert!(game.at_home());
        assert_eq!((game.active_resident(), game.active_room()), (5, BATH));

        restored.input(Tick(ElapsedMillis::new(RESULT_MS)));
        assert_eq!(game.snapshot(), restored.snapshot());
    }

    #[test]
    fn result_can_be_dismissed_early_with_confirm_or_back() {
        for dismiss in [Confirm, Back] {
            let mut game = Game {
                screen: Screen::Menu(0),
                ..Game::default()
            };
            game.input(Confirm);
            game.input(Confirm);
            assert!(matches!(
                game.screen,
                Screen::Result {
                    won: false,
                    score: 0,
                    ..
                }
            ));
            let saved = game.snapshot();
            game.input(dismiss);
            assert!(game.at_home());
            assert_eq!(game.snapshot(), saved);
        }
    }

    #[test]
    fn washing_and_room_selection_survive_reloading() {
        let mut game = Game::default();
        game.input(OpenRooms);
        game.input(RotateRight);
        game.input(RotateRight);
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
        old[13] = 80;
        old[19..22].copy_from_slice(&[2, 3, FIRST_GAME]);
        let crc = crc16(&old[..22]);
        old[22..].copy_from_slice(&crc.to_le_bytes());
        let mut loaded = Game::restore(&old).unwrap();
        assert_eq!(
            (loaded.pet, loaded.room, loaded.stickers),
            (2, 0, FIRST_GAME)
        );
        assert_eq!(loaded.pets[0].satiety(), 100);
        assert_eq!(loaded.pets[0].cleanliness(), 80);
        assert_eq!(loaded.pets[3].snapshot(), PetState::default().snapshot());
        loaded.screen = Screen::Menu(0);
        loaded.input(Confirm);
        loaded.input(Confirm);
        assert!(matches!(
            loaded.screen,
            Screen::Result {
                first_sticker: false,
                ..
            }
        ));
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
        game.input(Tick(ElapsedMillis::new(RESULT_MS)));
        assert!(game.at_home());

        game.screen = Screen::Menu(2);
        game.input(Confirm);
        game.input(Tick(ElapsedMillis::new(720)));
        assert!(matches!(game.screen, Screen::Snake { len: 4, .. }));
        game.input(RotateLeft);
        game.input(Tick(ElapsedMillis::new(u32::MAX)));
        assert!(matches!(game.screen, Screen::Result { score: 1, .. }));
        game.input(Tick(ElapsedMillis::new(u32::MAX)));
        assert!(game.at_home());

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
                score: 8,
                ..
            }
        ));
        game.input(Tick(ElapsedMillis::new(RESULT_MS)));
        assert!(game.at_home());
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
    fn hunger_interrupts_a_scene_and_reminders_are_spaced() {
        let mut game = Game::default();
        game.pets[0].advance(ElapsedMillis::new(30 * 15 * 60_000 - 1));
        game.clock = SCENE_INTERVAL_MS;
        assert!(game.scene_event());

        game.input(Tick(ElapsedMillis::new(1)));
        assert_eq!(game.message, 2);
        assert!(!game.scene_event());
        game.input(Tick(ElapsedMillis::new(REACTION_MS)));
        assert_eq!(game.message, 0);
        assert!(!game.scene_event());
        game.input(Tick(ElapsedMillis::new(
            HUNGER_REMINDER_MS - REACTION_MS - 1,
        )));
        assert_eq!(game.message, 0);
        game.input(Tick(ElapsedMillis::new(1)));
        assert_eq!(game.message, 2);

        game.input(OpenCare);
        game.input(Confirm);
        assert_eq!(game.message, 1);
        game.input(Tick(ElapsedMillis::new(HUNGER_REMINDER_MS)));
        assert_eq!(game.message, 0);
    }

    #[test]
    fn navigation_cancels_the_current_scene_until_the_next_window() {
        let mut game = Game::default();
        game.input(Tick(ElapsedMillis::new(SCENE_INTERVAL_MS)));
        assert!(game.scene_event());
        game.input(RotateRight);
        assert!(game.screen == Screen::Actions(0, false));
        game.input(Back);
        assert!(game.screen == Screen::Home && !game.scene_event());
        game.input(Tick(ElapsedMillis::new(SCENE_INTERVAL_MS)));
        assert!(game.scene_event());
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
    fn four_resident_save_migrates_without_unlocking_the_new_pair() {
        let mut old = [0; 36];
        old[0] = 3;
        for pet in old[1..29].as_chunks_mut::<7>().0 {
            *pet = PetState::default().snapshot();
        }
        old[22..25].copy_from_slice(&[71, 63, 52]);
        old[29..34].copy_from_slice(&[3, 2, 0, 0, 4]);
        let crc = crc16(&old[..34]);
        old[34..].copy_from_slice(&crc.to_le_bytes());
        let mut game = Game::restore(&old).unwrap();
        assert_eq!((game.pet, game.room, game.unlocked), (3, BATH, 4));
        assert_eq!(game.needs().snapshot()[..3], [71, 63, 52]);
        game.visit();
        assert!(matches!(game.screen, Screen::Guest(4)));
        game.input(Confirm);
        game.visit();
        assert!(matches!(game.screen, Screen::Guest(5)));
        game.input(Confirm);
        assert_eq!(Game::restore(&game.snapshot()).unwrap().pet, 5);
        assert_eq!(game.pets[3].snapshot()[..3], [71, 63, 52]);
    }

    #[test]
    fn guest_selector_wraps_and_skips_the_host() {
        let mut game = Game {
            pet: 2,
            unlocked: 6,
            ..Game::default()
        };
        game.visit();
        assert!(matches!(game.screen, Screen::Guest(3)));
        game.input(RotateLeft);
        assert!(matches!(game.screen, Screen::Guest(1)));
        for _ in 0..2 {
            game.input(RotateLeft);
        }
        assert!(matches!(game.screen, Screen::Guest(5)));
        game.input(Confirm);
        assert_eq!(game.pet, 5);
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
                score: 4,
                ..
            }
        ));

        game.input(Tick(ElapsedMillis::new(RESULT_MS)));
        assert!(game.at_home());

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

        game.input(Tick(ElapsedMillis::new(RESULT_MS)));
        assert!(game.at_home());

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
                score: 3,
                ..
            }
        ));
        game.input(Tick(ElapsedMillis::new(RESULT_MS)));
        assert!(game.at_home());
    }
}
