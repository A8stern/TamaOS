use crate::arcade::{self, Legacy};
use crate::game::{
    delivery_lane, recipe_ingredient, Game, Screen, GARDEN, HIDE_FOOD, PETS, PUFFED_CHEEKS, ROOMS,
    SNAKE_SIDE,
};
use tama_domain::{CookingResult, Growth, Ingredient, Meal, STOVE_BURNS_MS, STOVE_READY_MS};

mod doorstep;
use doorstep::{draw_doorstep, draw_envelope, DOORSTEP_ENVELOPE};

use crate::furniture::{self, Activity, Axis, Editor, Layout, COLUMNS, ITEMS, LAMP, POUF, ROWS};

pub const WIDTH: u16 = 240;
pub const HEIGHT: u16 = 320;

pub trait PixelOutput {
    type Error;
    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, rgb565: u16) -> Result<(), Self::Error>;
}

const fn rgb(r: u16, g: u16, b: u16) -> u16 {
    ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
}
const CREAM: u16 = rgb(255, 240, 232);
const PLUM: u16 = rgb(59, 46, 66);
const MINT: u16 = rgb(201, 224, 194);
const PEACH: u16 = rgb(248, 210, 200);
const PAPER: u16 = rgb(255, 250, 237);
const DUST: u16 = rgb(237, 219, 203);
const BROWN: u16 = rgb(173, 103, 71);

/// A nonempty rectangle within the game canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    x: u16,
    y: u16,
    w: u16,
    h: u16,
}

impl Region {
    pub const FULL: Self = area(0, 0, WIDTH, HEIGHT);

    pub const fn new(x: u16, y: u16, width: u16, height: u16) -> Option<Self> {
        if x < WIDTH
            && y < HEIGHT
            && width > 0
            && height > 0
            && width <= WIDTH - x
            && height <= HEIGHT - y
        {
            Some(area(x, y, width, height))
        } else {
            None
        }
    }

    pub const fn bounds(self) -> (u16, u16, u16, u16) {
        (self.x, self.y, self.w, self.h)
    }

    fn cover(self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        area(
            x,
            y,
            (self.x + self.w).max(other.x + other.w) - x,
            (self.y + self.h).max(other.y + other.h) - y,
        )
    }
}

const fn area(x: u16, y: u16, w: u16, h: u16) -> Region {
    Region { x, y, w, h }
}

struct Clip<'a, D>(&'a mut D, Region);

impl<D: PixelOutput> PixelOutput for Clip<'_, D> {
    type Error = D::Error;

    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
        let (a, b, c, d) = self.1.bounds();
        let left = x.max(a);
        let top = y.max(b);
        let right = x.saturating_add(w).min(a + c);
        let bottom = y.saturating_add(h).min(b + d);
        if left < right && top < bottom {
            self.0.fill(left, top, right - left, bottom - top, color)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct HomePose {
    furniture_activity: Option<Activity>,
    motion: u8,
    ambient: u8,
    blink: bool,
    hat: bool,
    emotion: u8,
}

/// A bounded snapshot of visible state, independent of the display and game timers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct VisualFrame {
    screen: Screen,
    pet: usize,
    room: usize,
    needs: [u8; 3],
    pose: HomePose,
    doorstep_envelope: bool,
    furniture: Layout,
    garden: [Growth; 2],
}

impl VisualFrame {
    /// Accept a shutter only when the live camera frame has reached the display.
    pub fn shutter(
        game: &Game,
        event: tama_domain::InputEvent,
        presented: Option<Self>,
    ) -> Option<Self> {
        presented.filter(|frame| {
            game.in_camera() && event == tama_domain::InputEvent::Confirm && frame.is_clean_photo()
        })
    }

    pub fn is_clean_photo(&self) -> bool {
        self.screen == Screen::Camera
    }

    pub fn capture(game: &Game) -> Self {
        use Screen::*;
        let mut frame = Self {
            screen: game.screen,
            pet: 0,
            room: 0,
            needs: [0; 3],
            pose: HomePose::default(),
            doorstep_envelope: game.show_door_envelope(),
            furniture: [0; ITEMS.len()],
            garden: [Growth::Empty; 2],
        };
        frame.screen = match game.screen {
            Visitor { guest, .. } => {
                frame.pet = game.pet;
                frame.room = game.room;
                frame.pose = home_pose(game);
                if frame.room == GARDEN {
                    frame.garden = game.garden.growth();
                } else {
                    frame.furniture = game.furniture();
                }
                Visitor {
                    guest,
                    remaining: 0,
                }
            }
            Home | Camera | Actions(..) | Garden(_) => {
                frame.pet = game.pet;
                frame.room = game.room;
                frame.pose = home_pose(game);
                if frame.room == GARDEN {
                    frame.garden = game.garden.growth();
                } else {
                    frame.furniture = game.furniture();
                }
                game.screen
            }
            Furniture(_) => {
                frame.room = game.room;
                frame.furniture = game.furniture();
                game.screen
            }
            Care(_) => {
                let needs = game.needs();
                frame.pet = game.pet;
                frame.needs = [needs.satiety(), needs.cleanliness(), needs.mood()];
                game.screen
            }
            Guest(_) => {
                frame.pet = game.pet;
                game.screen
            }
            Doorstep {
                visitor,
                later,
                wave_ms,
            } => {
                frame.pet = game.pet;
                Doorstep {
                    visitor,
                    later,
                    wave_ms: u32::from(wave_ms != 0),
                }
            }
            Reaction { clock, signal } => Reaction {
                clock: u32::from(clock >= signal),
                signal: 1,
            },
            Catch {
                clock,
                lane,
                item,
                score,
            } => Catch {
                clock: clock % 800 / 6 * 6,
                lane,
                item,
                score,
            },
            Snake {
                body, len, food, ..
            } => Snake {
                body,
                len,
                food,
                direction: 0,
                queued: 0,
                remaining: 0,
            },
            Rhythm { clock, hit, score } => Rhythm {
                clock: clock % 750,
                score,
                hit: (hit >> (clock / 750)) & 1,
            },
            Sneak { clock, steps, .. } => Sneak {
                clock: if clock % 1_300 < 750 { 0 } else { 750 },
                steps,
                last_step: 0,
            },
            Delivery {
                clock,
                lane,
                collisions,
            } => Delivery {
                clock: clock / 900 * 900 + clock % 900 / 7 * 7,
                lane,
                collisions,
            },
            Recipe {
                clock,
                choice,
                round,
                order,
                ..
            } => Recipe {
                clock: if clock < 1_600 { 0 } else { 1_600 },
                choice,
                round,
                order,
                score: 0,
            },
            Arcade(round) => Arcade(round.visible()),
            Result {
                won,
                score,
                first_sticker,
                ..
            } => Result {
                won,
                score,
                remaining: 0,
                first_sticker,
            },
            Stove {
                first,
                second,
                clock,
            } => Stove {
                first,
                second,
                clock: clock / 20 * 20,
            },
            _ => game.screen,
        };
        frame
    }

    /// Compare against the last successfully presented frame. With no such frame, repaint all.
    pub fn damage_since(&self, previous: Option<&Self>) -> Option<Region> {
        use Screen::*;
        let Some(old) = previous else {
            return Some(Region::FULL);
        };
        if self == old {
            return None;
        }
        match (old.screen, self.screen) {
            (
                Stove {
                    first: old_first,
                    second: old_second,
                    ..
                },
                Stove { first, second, .. },
            ) if first == old_first && second == old_second => Some(area(16, 158, 208, 84)),
            (Home | Actions(..), Home | Actions(..)) | (Camera, Camera)
                if self.room == old.room
                    && self.pet == old.pet
                    && self.furniture == old.furniture
                    && self.garden == old.garden =>
            {
                let active = self.pose.furniture_activity.is_some();
                if active != old.pose.furniture_activity.is_some() {
                    return Some(Region::FULL);
                }
                let pose = (self.pose != old.pose).then(|| {
                    if active {
                        return area(0, 170, WIDTH, 110);
                    }
                    let before = HomePose {
                        blink: self.pose.blink,
                        ..old.pose
                    };
                    if before == self.pose {
                        area(80, 136, 82, 36)
                    } else {
                        let resident = area(48, 70, 164, 190);
                        if self.pose.ambient != old.pose.ambient {
                            resident.cover(match self.room {
                                0 => area(43, 46, 30, 22),
                                1 => area(48, 173, 86, 34),
                                _ => area(181, 102, 42, 71),
                            })
                        } else {
                            resident
                        }
                    }
                });
                let controls = (self.screen != old.screen).then(|| area(9, 280, 222, 33));
                let envelope =
                    (self.doorstep_envelope != old.doorstep_envelope).then_some(DOORSTEP_ENVELOPE);
                [pose, controls, envelope]
                    .into_iter()
                    .flatten()
                    .reduce(Region::cover)
            }
            (
                Catch {
                    clock: a,
                    lane: al,
                    item: ai,
                    score: ascore,
                },
                Catch {
                    clock: b,
                    lane: bl,
                    item: bi,
                    score: bscore,
                },
            ) => {
                let mut region = catch_item(a, ai).cover(catch_item(b, bi));
                if al != bl {
                    region = region.cover(area(
                        30 + u16::from(al.min(bl)) * 38,
                        247,
                        26 + u16::from(al.abs_diff(bl)) * 38,
                        9,
                    ));
                }
                if ascore != bscore {
                    region = region.cover(area(180, 78, 12, 14));
                }
                Some(region)
            }
            (
                Delivery {
                    clock: a,
                    lane: al,
                    collisions: ac,
                },
                Delivery {
                    clock: b,
                    lane: bl,
                    collisions: bc,
                },
            ) => {
                let mut region = projectile(a).cover(projectile(b));
                if al != bl {
                    region = region.cover(area(
                        29 + u16::from(al.min(bl)) * 38,
                        241,
                        18 + u16::from(al.abs_diff(bl)) * 38,
                        14,
                    ));
                }
                if ac != bc {
                    region = region.cover(area(207, 291, 12, 14));
                }
                Some(region)
            }
            (
                Snake {
                    body: a,
                    len: al,
                    food: af,
                    ..
                },
                Snake {
                    body: b,
                    len: bl,
                    food: bf,
                    ..
                },
            ) => {
                let mut region = snake_cell(a[0]);
                for &cell in a[..usize::from(al)].iter().chain(&b[..usize::from(bl)]) {
                    region = region.cover(snake_cell(cell));
                }
                if af != bf {
                    region = region.cover(snake_cell(af)).cover(snake_cell(bf));
                }
                if al != bl {
                    region = region.cover(area(190, 43, 12, 14));
                }
                Some(region)
            }
            (
                Rhythm {
                    clock: a,
                    score: ascore,
                    hit: a_spent,
                },
                Rhythm {
                    clock: b,
                    score: bscore,
                    hit: b_spent,
                },
            ) => {
                let mut region = area(34, 196, 172, 4);
                if a_spent != b_spent || (a_spent == 0 && (a >= 540) != (b >= 540)) {
                    region = region.cover(area(30, 141, 180, 46));
                }
                if ascore != bscore {
                    region = region.cover(area(110, 219, 12, 14));
                }
                Some(region)
            }
            _ => Some(Region::FULL),
        }
    }

    /// Paint complete composited pixels within the region, keeping absolute coordinates.
    pub fn draw_region<D: PixelOutput>(&self, out: &mut D, region: Region) -> Result<(), D::Error> {
        if region == Region::FULL {
            render(self, out)
        } else {
            render(self, &mut Clip(out, region))
        }
    }
}

fn catch_item(clock: u32, item: u8) -> Region {
    area(
        37 + u16::from(item) * 38,
        110 + (clock % 800 / 6) as u16,
        12,
        12,
    )
}

fn projectile(clock: u32) -> Region {
    area(
        28 + u16::from(delivery_lane(clock / 900)) * 38,
        107 + (clock % 900 / 7) as u16,
        20,
        14,
    )
}

fn snake_cell(cell: u8) -> Region {
    area(
        20 + 20 * u16::from(cell % SNAKE_SIDE),
        78 + 20 * u16::from(cell / SNAKE_SIDE),
        20,
        20,
    )
}

pub fn draw<D: PixelOutput>(game: &Game, out: &mut D) -> Result<(), D::Error> {
    render(&VisualFrame::capture(game), out)
}

pub fn draw_menu<D: PixelOutput>(
    out: &mut D,
    title: &str,
    resident: usize,
    rows: &[(&str, bool)],
    selected: usize,
    notice: &str,
) -> Result<(), D::Error> {
    out.fill(0, 0, WIDTH, HEIGHT, CREAM)?;
    label(out, title, 16, 20, 3, PLUM)?;
    pet(&mut TitlePet(out), resident, 0, false, 1)?;
    for (i, (name, enabled)) in rows.iter().take(4).enumerate() {
        let y = 181 + i as u16 * 28;
        panel(
            out,
            16,
            y,
            208,
            24,
            if i == selected { PEACH } else { PAPER },
        )?;
        label(out, name, 19, y + 5, 2, if *enabled { PLUM } else { BROWN })?;
    }
    label(out, notice, 16, 301, 1, PLUM)
}

pub fn resident_name(resident: usize) -> &'static str {
    PETS.get(resident).copied().unwrap_or(PETS[0])
}

pub fn draw_save_warning<D: PixelOutput>(out: &mut D) -> Result<(), D::Error> {
    out.fill(0, 0, WIDTH, 22, PEACH)?;
    label(out, "ОШИБКА СОХРАНЕНИЯ", 10, 4, 2, PLUM)
}

struct TitlePet<'a, D>(&'a mut D);

impl<D: PixelOutput> PixelOutput for TitlePet<'_, D> {
    type Error = D::Error;

    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
        Clip(self.0, area(16, 49, 208, 129)).fill(
            (2 * x).saturating_sub(110),
            (2 * y).saturating_sub(180),
            2 * w,
            2 * h,
            color,
        )
    }
}

fn render<D: PixelOutput>(frame: &VisualFrame, out: &mut D) -> Result<(), D::Error> {
    if !matches!(
        frame.screen,
        Screen::Home
            | Screen::Camera
            | Screen::Actions(..)
            | Screen::Guest(_)
            | Screen::Doorstep { .. }
            | Screen::Visitor { .. }
            | Screen::Furniture(_)
            | Screen::Garden(_)
    ) {
        out.fill(0, 0, WIDTH, HEIGHT, CREAM)?;
    }
    let legacy = match frame.screen {
        Screen::Reaction { .. } => Some(Legacy::Reaction),
        Screen::Catch { .. } => Some(Legacy::Catch),
        Screen::Snake { .. } => Some(Legacy::Snake),
        Screen::Rhythm { .. } => Some(Legacy::Rhythm),
        Screen::Sneak { .. } => Some(Legacy::Sneak),
        Screen::Delivery { .. } => Some(Legacy::Delivery),
        Screen::Recipe { .. } => Some(Legacy::Recipe),
        _ => None,
    };
    if let Some(game) = legacy {
        draw_objective(out, game.objective(), 14)?;
    }
    match frame.screen {
        Screen::Home | Screen::Camera => home(frame, out),
        Screen::Furniture(editor) => furniture_editor(frame, out, editor),
        Screen::Album(_) => label(out, "НЕТ СНИМКОВ", 16, 57, 2, PLUM),
        Screen::Actions(item, door) => {
            home(frame, out)?;
            if door {
                action_row(
                    out,
                    ["УХОД", "ИГРЫ", "ФОТО", "МЕБ.", "КОМН.", "ГОСТИ", "ДВЕРЬ"],
                    item,
                )
            } else if frame.room == GARDEN {
                action_row(out, ["УХОД", "ИГРЫ", "ФОТО", "САД", "КОМН.", "ГОСТИ"], item)
            } else {
                action_row(
                    out,
                    ["УХОД", "ИГРЫ", "ФОТО", "МЕБ.", "КОМН.", "ГОСТИ"],
                    item,
                )
            }
        }
        Screen::Garden(item) => {
            home(frame, out)?;
            let hint = match frame.garden.get(usize::from(item)) {
                Some(Growth::Empty) => "ПОСАДИТЬ",
                Some(Growth::Dry) => "ПОЛИТЬ",
                Some(Growth::Watered | Growth::Sprout) => "РАСТЁТ",
                Some(Growth::Mature) => "ВЫРОСЛО",
                None => "В САД",
            };
            let x = (WIDTH - hint.chars().count() as u16 * 6) / 2;
            label(out, hint, x, 266, 1, PLUM)?;
            action_row(out, ["ЦВЕТОК", "ДЕРЕВО", "НАЗАД"], item)
        }
        Screen::Doorstep {
            visitor,
            later,
            wave_ms,
        } => draw_doorstep(out, frame.pet, visitor, later, wave_ms != 0),
        Screen::Care(item) => {
            label(out, "УХОД", 15, 26, 3, PLUM)?;
            label(out, PETS[frame.pet], 15, 59, 2, PLUM)?;
            meter(out, "СЫТОСТЬ", frame.needs[0], 106, PEACH)?;
            meter(out, "ЧИСТОТА", frame.needs[1], 155, MINT)?;
            meter(out, "НАСТРОЕНИЕ", frame.needs[2], 204, rgb(235, 170, 166))?;
            action_row(out, ["ПЕРЕКУС", "УМЫТЬ", "ПЛИТА", "НАЗАД"], item)
        }
        Screen::Ingredients { first, choice } => {
            label(out, "КУХНЯ", 16, 26, 3, PLUM)?;
            label(
                out,
                if first.is_some() {
                    "ВТОРОЙ ПРОДУКТ"
                } else {
                    "ПЕРВЫЙ ПРОДУКТ"
                },
                16,
                64,
                2,
                PLUM,
            )?;
            for (index, ingredient) in Ingredient::ALL.into_iter().enumerate() {
                let y = 93 + index as u16 * 42;
                let tint = if first == Some(ingredient) {
                    MINT
                } else if index == usize::from(choice) {
                    PEACH
                } else {
                    PAPER
                };
                panel(out, 16, y, 208, 33, tint)?;
                label(out, ingredient_name(ingredient), 26, y + 9, 2, PLUM)?;
                if index == usize::from(choice) {
                    label(out, ">", 200, y + 9, 2, PLUM)?;
                }
            }
            label(out, "< >  ВЫБОР    ENTER", 16, 274, 1, PLUM)?;
            label(out, "ESC  ДОМОЙ", 16, 296, 1, PLUM)
        }
        Screen::Stove {
            first,
            second,
            clock,
        } => {
            label(out, "ПЛИТА", 16, 26, 3, PLUM)?;
            label(out, ingredient_name(first), 16, 80, 2, PLUM)?;
            label(out, ingredient_name(second), 16, 106, 2, PLUM)?;
            const GAUGE_WIDTH: u16 = 192;
            let ready_start = (STOVE_READY_MS * u32::from(GAUGE_WIDTH) / STOVE_BURNS_MS) as u16;
            let progress = (clock * u32::from(GAUGE_WIDTH) / STOVE_BURNS_MS) as u16;
            panel(out, 16, 158, 208, 30, PAPER)?;
            out.fill(24, 167, GAUGE_WIDTH, 12, DUST)?;
            out.fill(24 + ready_start, 167, GAUGE_WIDTH - ready_start, 12, MINT)?;
            out.fill(24 + progress, 164, 3, 18, PLUM)?;
            let prompt = if clock >= STOVE_READY_MS {
                "ENTER  СНИМАЙ!"
            } else {
                "ПОДОЖДИ..."
            };
            label(out, prompt, 16, 213, 2, PLUM)?;
            label(out, "ESC  ДОМОЙ", 16, 296, 1, PLUM)
        }
        Screen::Cooked(result) => {
            let (title, detail) = match result {
                CookingResult::Meal(meal) => (
                    match meal {
                        Meal::Omelet => "ОМЛЕТ",
                        Meal::RicePorridge => "РИСОВАЯ КАША",
                        Meal::MushroomRice => "РИС С ГРИБАМИ",
                    },
                    "ПИТОМЕЦ ПОЕЛ",
                ),
                CookingResult::TooSoon => ("СЫРОЕ БЛЮДО", "СНЯЛИ СЛИШКОМ РАНО"),
                CookingResult::Burnt => ("ПОДГОРЕЛО", "СНЯЛИ СЛИШКОМ ПОЗДНО"),
                CookingResult::UnknownRecipe => ("НЕ УДАЛОСЬ", "ПОПРОБУЙ ДРУГУЮ ПАРУ"),
            };
            label(out, title, 16, 92, 2, PLUM)?;
            label(out, detail, 16, 129, 1, PLUM)?;
            button(out, "ГОТОВИТЬ ЕЩЁ", 16, 220, 208, true)?;
            label(out, "ESC  ДОМОЙ", 16, 296, 1, PLUM)
        }
        Screen::Invite(guest) => {
            label(out, "ПРИГЛАСИТЬ", 16, 40, 2, PLUM)?;
            label(out, "ГОСТЬ", 16, 80, 2, PLUM)?;
            number(out, guest + 1, 150, 80)?;
            button(out, "ВЫБРАТЬ", 45, 274, 150, true)
        }
        Screen::Visitor { guest, .. } => {
            home(frame, out)?;
            out.fill(178, 139, 34, 64, PLUM)?;
            label(out, "ГОСТЬ", 16, 24, 2, PLUM)?;
            number(out, guest + 1, 150, 24)
        }
        Screen::Guest(guest) => {
            bedroom(out)?;
            if frame.pet == 0 {
                hero(out, 0, false, 1)?;
            } else {
                pet(&mut LargePet(out), frame.pet, 0, false, 1)?;
            }
            pet(&mut GuestPet(out), usize::from(guest), 0, false, 1)?;
            label(out, "ГОСТЬ", 16, 24, 2, PLUM)?;
            label(out, PETS[usize::from(guest)], 16, 48, 2, PLUM)?;
            button(out, "ПОСЕЛИТЬ", 45, 274, 150, true)
        }
        Screen::Menu(item) => {
            label(out, "ИГРАТЬ", 16, 63, 3, PLUM)?;
            number(out, item + 1, 136, 66)?;
            label(out, "/", 173, 66, 2, PLUM)?;
            number(out, arcade::COUNT, 187, 66)?;
            for (row, index) in arcade::window(item, arcade::COUNT).enumerate() {
                let Some(entry) = arcade::entry(index) else {
                    break;
                };
                let y = 88 + row as u16 * 29;
                panel(
                    out,
                    16,
                    y,
                    208,
                    25,
                    if index == item { PEACH } else { PAPER },
                )?;
                label(out, entry.title, 26, y + 5, 2, PLUM)?;
            }
            label(out, "КРУТИ И НАЖМИ", 16, 301, 1, PLUM)
        }
        Screen::Arcade(round) => {
            let (title, objective) = round.heading();
            label(out, title, 16, 24, 2, PLUM)?;
            draw_objective(out, objective, 52)?;
            round.draw(out)
        }
        Screen::PhotoMenu(item) => {
            label(out, "ФОТО", 16, 57, 2, PLUM)?;
            button(out, "КАМЕРА", 16, 79, 208, item == 0)?;
            button(out, "АЛЬБОМ", 16, 114, 208, item == 1)?;
            label(out, "НАЖМИ ДЛЯ СНИМКА", 16, 300, 1, PLUM)
        }
        Screen::Rooms(item) => {
            label(out, "КОМНАТЫ", 16, 57, 2, PLUM)?;
            for (i, name) in ROOMS.iter().enumerate() {
                button(
                    out,
                    name,
                    16,
                    79 + i as u16 * 35,
                    208,
                    i == usize::from(item),
                )?;
            }
            label(out, "< >  ДВЕРЬ    ENTER", 16, 300, 1, PLUM)
        }
        Screen::Reaction { clock, signal } => {
            let ready = clock >= signal;
            out.fill(16, 78, 208, 181, if ready { MINT } else { DUST })?;
            label(out, if ready { "ЖМИ!" } else { "ЖДИ..." }, 56, 134, 4, PLUM)?;
            label(out, "ENTER", 85, 209, 2, PLUM)
        }
        Screen::Catch {
            clock,
            lane,
            item,
            score,
        } => {
            out.fill(16, 62, 208, 212, MINT)?;
            label(out, "ЛОВИ ЕДУ", 30, 78, 2, PLUM)?;
            number(out, score, 180, 78)?;
            for i in 0..5 {
                out.fill(33 + i * 38, 108, 2, 141, CREAM)?;
            }
            let (x, y, _, _) = catch_item(clock, item).bounds();
            out.fill(x, y, 12, 12, BROWN)?;
            out.fill(x + 2, y + 2, 8, 8, PEACH)?;
            out.fill(30 + u16::from(lane) * 38, 247, 26, 9, PLUM)?;
            label(out, "< >  ДВИГАЙ", 16, 291, 2, PLUM)
        }
        Screen::Snake {
            body, len, food, ..
        } => {
            label(out, "ЗМЕЙКА", 24, 40, 3, PLUM)?;
            number(out, len, 190, 43)?;
            out.fill(20, 78, 200, 200, MINT)?;
            for (index, cell) in body[..usize::from(len)].iter().enumerate() {
                let (x, y, _, _) = snake_cell(*cell).bounds();
                out.fill(x + 1, y + 1, 18, 18, if index == 0 { PLUM } else { BROWN })?;
                if index == 0 {
                    out.fill(x + 5, y + 5, 3, 3, PAPER)?;
                }
            }
            let (x, y, _, _) = snake_cell(food).bounds();
            out.fill(x + 5, y + 5, 10, 10, PAPER)?;
            out.fill(x + 7, y + 7, 6, 6, BROWN)?;
            label(out, "< >  ПОВОРОТ", 16, 293, 2, PLUM)
        }
        Screen::Rhythm {
            clock: phase,
            hit,
            score,
        } => {
            out.fill(15, 79, 210, 176, PLUM)?;
            label(out, "СТУЧИ В РИТМ", 39, 102, 2, PAPER)?;
            let (prompt, color) = match (hit != 0, phase >= 540) {
                (true, _) => ("НАЖАТО", DUST),
                (false, true) => ("ЖМИ!", MINT),
                (false, false) => ("ЖДИ...", DUST),
            };
            out.fill(30, 141, 180, 46, color)?;
            label(out, prompt, 65, 152, 3, PLUM)?;
            out.fill(34, 196, 172, 4, DUST)?;
            let width = (phase * 172 / 750) as u16;
            if width > 0 {
                out.fill(34, 196, width, 4, PEACH)?;
            }
            out.fill(104, 215, 24, 22, PAPER)?;
            number(out, score, 110, 219)?;
            label(out, "ENTER  В РИТМ", 21, 287, 2, PLUM)
        }
        Screen::Sneak { clock, steps, .. } => {
            let asleep = clock % 1_300 < 750;
            out.fill(15, 68, 210, 204, if asleep { MINT } else { PEACH })?;
            label(out, "ТИШЕ, МИШКА", 36, 85, 2, PLUM)?;
            pet(out, 2, 0, asleep, 0)?;
            label(
                out,
                if asleep {
                    "СПИТ"
                } else {
                    "СМОТРИТ!"
                },
                60,
                194,
                2,
                PLUM,
            )?;
            for i in 0..4 {
                out.fill(
                    66 + i * 27,
                    224,
                    15,
                    8,
                    if i < u16::from(steps) { BROWN } else { PAPER },
                )?;
            }
            label(out, "ENTER  ШАГ", 25, 288, 2, PLUM)
        }
        Screen::Delivery {
            clock,
            lane,
            collisions,
        } => {
            out.fill(15, 63, 210, 208, PLUM)?;
            label(out, "САМОЛЁТИК", 28, 77, 2, CREAM)?;
            for i in 0..4 {
                out.fill(57 + i * 38, 110, 1, 140, DUST)?;
            }
            let (x, y, _, _) = projectile(clock).bounds();
            out.fill(x, y, 20, 14, PEACH)?;
            label(out, "!", x + 7, y + 3, 1, PLUM)?;
            let courier = 29 + u16::from(lane) * 38;
            for (i, width) in [2, 6, 10, 14, 18].into_iter().enumerate() {
                out.fill(
                    courier + (18 - width) / 2,
                    241 + i as u16 * 2,
                    width,
                    2,
                    PAPER,
                )?;
            }
            out.fill(courier + 8, 251, 2, 4, PEACH)?;
            label(out, "< >  УВОРОТ", 16, 291, 2, PLUM)?;
            number(out, 8 - collisions, 207, 291)
        }
        Screen::Recipe {
            clock,
            choice,
            round,
            order,
            ..
        } => {
            let ingredients = ["СЫР", "ЛУК", "РИС"];
            out.fill(15, 64, 210, 208, PEACH)?;
            label(out, "ПОВАР САХУР", 34, 82, 2, PLUM)?;
            if clock < 1_600 {
                label(out, "ЗАПОМНИ РЕЦЕПТ", 24, 120, 2, PLUM)?;
                for i in 0..3 {
                    let name = ingredients[usize::from(recipe_ingredient(order, i))];
                    label(out, name, 31 + u16::from(i) * 63, 164, 2, PLUM)?;
                }
            } else {
                label(out, "ЧТО КЛАДЁМ?", 34, 114, 2, PLUM)?;
                number(out, round + 1, 196, 114)?;
                for (i, name) in ingredients.iter().enumerate() {
                    let y = 139 + i as u16 * 37;
                    let selected = i == usize::from(choice);
                    button(out, name, 30, y, 173, selected)?;
                    if selected {
                        label(out, "<", 181, y + 9, 2, PLUM)?;
                    }
                }
            }
            label(out, "ESC  НАЗАД", 16, 291, 2, PLUM)
        }
        Screen::Result {
            won,
            score,
            first_sticker,
            ..
        } => {
            let (title, title_x, color) = if won {
                ("ПОБЕДА", 67, MINT)
            } else {
                ("ПОРАЖЕНИЕ", 40, PEACH)
            };
            panel(out, 15, 82, 210, 156, color)?;
            label(out, title, title_x, 105, 3, PLUM)?;
            label(out, "СЧЁТ", 85, 151, 3, PLUM)?;
            let digits = 1 + u16::from(score >= 10) + u16::from(score >= 100);
            let score_x = 120 - (digits * 30 - 5) / 2;
            number_at_scale(out, score, score_x, 184, 5)?;
            if first_sticker {
                panel(out, 35, 229, 170, 35, CREAM)?;
                label(out, "★ IT LAUNCHED", 43, 240, 2, PLUM)?;
            }
            Ok(())
        }
    }
}

const THOUGHT_POSE: u8 = 9;

fn home_pose(game: &Game) -> HomePose {
    if let Some(activity) = game.furniture_activity() {
        return HomePose {
            furniture_activity: Some(activity),
            hat: game.hat(),
            ..HomePose::default()
        };
    }
    let idle = (game.at_home() || game.in_camera()) && game.message == 0;
    let emotion = game.room_message();
    let ambient = if idle && game.scene_event() {
        if game.idle_thought() {
            THOUGHT_POSE
        } else {
            1 + (game.clock % 60_000 / 300) as u8
        }
    } else {
        0
    };
    let motion = if emotion == HIDE_FOOD {
        // Progress starts after the room arrival and ends with the care timer.
        (game.reaction_elapsed().saturating_sub(175) / 175).min(4) as u8
    } else if matches!(emotion, 1 | 7) {
        (game.clock / 180 % 5) as u8
    } else if idle {
        (game.clock / 3_000 % 4) as u8
    } else {
        0
    };
    HomePose {
        furniture_activity: None,
        motion,
        ambient,
        blink: idle && game.clock % 4_600 >= 4_480,
        hat: game.hat(),
        emotion,
    }
}

fn room_background<D: PixelOutput>(out: &mut D, room: usize) -> Result<(), D::Error> {
    match room {
        0 => bedroom(out),
        1 => kitchen(out),
        _ => bathroom(out),
    }
}

fn home<D: PixelOutput>(frame: &VisualFrame, out: &mut D) -> Result<(), D::Error> {
    if frame.room == GARDEN {
        garden(out, frame.garden)?;
    } else {
        room_background(out, frame.room)?;
    }
    if let Some(activity) = frame.pose.furniture_activity {
        return furniture_activity(out, frame.pet, frame.pose.hat, frame.furniture, activity);
    }
    let HomePose {
        furniture_activity: _,
        motion,
        ambient,
        blink,
        hat,
        emotion,
    } = frame.pose;
    let expression = if frame.room == 1 && (6..=8).contains(&ambient) {
        1
    } else {
        emotion
    };
    let (shadow, edge) = if frame.room == GARDEN {
        (rgb(111, 153, 101), rgb(129, 165, 104))
    } else {
        (rgb(163, 104, 111), rgb(175, 116, 119))
    };
    out.fill(68, 249, 112, 6, shadow)?;
    out.fill(79, 255, 92, 3, edge)?;
    if frame.pet == 0 {
        if emotion == HIDE_FOOD {
            let (x, y) =
                [(160, 71), (166, 86), (159, 100), (144, 111), (131, 119)][usize::from(motion)];
            paint(
                out,
                &[
                    (x + 5, y, 11, 3, PLUM),
                    (x + 2, y + 3, 17, 3, PLUM),
                    (x, y + 6, 21, 6, PLUM),
                    (x + 2, y + 12, 17, 3, PLUM),
                    (x + 5, y + 2, 11, 4, CREAM),
                    (x + 2, y + 6, 17, 2, CREAM),
                    (x + 2, y + 8, 17, 3, rgb(142, 175, 87)),
                    (x + 3, y + 11, 15, 2, BROWN),
                ],
            )?;
        }
        hero(
            out,
            u16::from(motion == 1 && emotion == 0),
            blink,
            expression,
        )?;
    } else {
        pet(&mut LargePet(out), frame.pet, motion, blink, expression)?;
    }
    care_motion(out, emotion, motion)?;
    if hat {
        out.fill(103, 92, 34, 8, PLUM)?;
        out.fill(108, 82, 24, 10, MINT)?;
    }
    if ambient == THOUGHT_POSE && frame.screen != Screen::Camera {
        paint(
            out,
            &[
                (156, 74, 44, 24, PAPER),
                (152, 100, 6, 6, PAPER),
                (145, 109, 4, 4, PAPER),
            ],
        )?;
        label(out, "?", 173, 79, 2, PLUM)?;
    } else if ambient != 0 && ambient != THOUGHT_POSE && frame.room != GARDEN {
        room_beat(out, frame.room, ambient)?;
    }
    if emotion == 7 {
        for (x, y, s) in [(64, 142, 8), (171, 166, 10), (159, 113, 7), (59, 184, 5)] {
            out.fill(x, y, s, s, PAPER)?;
            out.fill(x + 2, y + 2, 2, 2, MINT)?;
        }
    }
    draw_layout(out, frame.furniture)?;
    if frame.doorstep_envelope {
        draw_envelope(out)?;
    }
    Ok(())
}

fn furniture_activity<D: PixelOutput>(
    out: &mut D,
    resident: usize,
    hat: bool,
    layout: Layout,
    Activity { item, cell, phase }: Activity,
) -> Result<(), D::Error> {
    let (x, y) = furniture_cell(cell);
    let center = x + CELL_W / 2;
    let lit = item == LAMP && phase >= 2;
    if lit {
        let light = rgb(255, 228, 149);
        paint(
            out,
            &[
                (x + 5, y + 6, 34, 3, light),
                (x + 2, y + 12, 40, 4, light),
                (x + 6, y + 25, 32, 6, light),
            ],
        )?;
    }
    draw_layout(out, layout)?;
    let (mut center, mut feet) = if item == POUF {
        (center, y + 15)
    } else {
        let beside = if center < WIDTH / 2 {
            center + 24
        } else {
            center - 24
        };
        (beside, y + 30)
    };
    if phase == 0 {
        center = (center + WIDTH / 2) / 2;
        feet = (feet + 246) / 2;
    }
    pet(
        &mut FurnitureResident { out, center, feet },
        resident,
        phase % 4,
        item == POUF && phase != 0,
        u8::from(lit || (item != POUF && item != LAMP && phase != 0)),
    )?;
    if hat {
        out.fill(center - 9, feet - 32, 18, 4, PLUM)?;
        out.fill(center - 6, feet - 37, 12, 5, MINT)?;
    }
    if phase == 0 {
        return Ok(());
    }
    match item {
        POUF => {
            let drift = u16::from(phase % 3) * 2;
            paint(
                out,
                &[
                    (x + 30, y - 10 - drift, 7, 3, CREAM),
                    (x + 34, y - 15 - drift, 8, 3, CREAM),
                ],
            )
        }
        LAMP => Ok(()),
        _ => {
            let wipe = 7 + u16::from(phase % 3) * 8;
            paint(
                out,
                &[
                    (x + wipe, y + 13, 9, 5, MINT),
                    (x + wipe + 2, y + 11, 5, 2, PAPER),
                ],
            )
        }
    }
}

struct FurnitureResident<'a, D> {
    out: &'a mut D,
    center: u16,
    feet: u16,
}

impl<D: PixelOutput> PixelOutput for FurnitureResident<'_, D> {
    type Error = D::Error;

    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
        self.out.fill(
            self.center + x / 2 - 56,
            self.feet + y / 2 - 87,
            w.div_ceil(2),
            h.div_ceil(2),
            color,
        )
    }
}

const CELL_W: u16 = 44;
const CELL_H: u16 = 40;

fn furniture_cell(cell: u8) -> (u16, u16) {
    let index = u16::from(cell - 1);
    (
        10 + index % u16::from(COLUMNS) * CELL_W,
        196 + index / u16::from(COLUMNS) * CELL_H,
    )
}

fn draw_layout<D: PixelOutput>(out: &mut D, layout: Layout) -> Result<(), D::Error> {
    for (item, cell) in layout.into_iter().enumerate() {
        if cell != 0 {
            furniture_item(out, item, cell)?;
        }
    }
    Ok(())
}

fn furniture_item<D: PixelOutput>(out: &mut D, item: usize, cell: u8) -> Result<(), D::Error> {
    let (x, y) = furniture_cell(cell);
    match item {
        0 => paint(
            out,
            &[
                (x + 5, y + 22, 34, 15, PLUM),
                (x + 7, y + 17, 30, 14, rgb(197, 110, 150)),
                (x + 10, y + 19, 24, 5, PEACH),
            ],
        ),
        1 => paint(
            out,
            &[
                (x + 13, y + 34, 18, 3, PLUM),
                (x + 20, y + 16, 4, 18, BROWN),
                (x + 13, y + 5, 18, 7, rgb(250, 201, 111)),
                (x + 9, y + 11, 26, 8, rgb(250, 201, 111)),
                (x + 9, y + 18, 26, 2, BROWN),
            ],
        ),
        _ => paint(
            out,
            &[
                (x + 8, y + 22, 4, 15, PLUM),
                (x + 32, y + 22, 4, 15, PLUM),
                (x + 4, y + 17, 36, 8, BROWN),
                (x + 7, y + 15, 30, 4, rgb(211, 152, 109)),
            ],
        ),
    }
}

fn furniture_editor<D: PixelOutput>(
    frame: &VisualFrame,
    out: &mut D,
    editor: Editor,
) -> Result<(), D::Error> {
    room_background(out, frame.room)?;
    panel(out, 10, 12, 220, 47, PAPER)?;
    label(out, ROOMS[frame.room], 17, 21, 1, PLUM)?;
    let (item, cell) = match editor {
        Editor::Catalog(item) => {
            label(out, "ВЫБЕРИ ПРЕДМЕТ", 17, 35, 2, PLUM)?;
            draw_layout(out, frame.furniture)?;
            return action_row(out, ITEMS, item);
        }
        Editor::Options { item, cell, .. } | Editor::Moving { item, cell, .. } => (item, cell),
    };
    label(out, ITEMS[usize::from(item)], 17, 35, 2, PLUM)?;
    let free = furniture::available(frame.furniture, item, cell);
    if !free {
        label(out, "ЗАНЯТО", 177, 37, 1, BROWN)?;
    }
    for index in 1..=COLUMNS * ROWS {
        let (x, y) = furniture_cell(index);
        let color = if index == cell {
            if free {
                MINT
            } else {
                rgb(197, 75, 96)
            }
        } else {
            DUST
        };
        paint(
            out,
            &[
                (x, y, CELL_W - 1, 1, color),
                (x, y + CELL_H - 2, CELL_W - 1, 1, color),
                (x, y, 1, CELL_H - 1, color),
                (x + CELL_W - 2, y, 1, CELL_H - 1, color),
            ],
        )?;
    }
    let mut placed = frame.furniture;
    placed[usize::from(item)] = 0;
    draw_layout(out, placed)?;
    if free {
        furniture_item(out, usize::from(item), cell)?;
    }
    match editor {
        Editor::Options { option, .. } => {
            action_row(out, ["ПО ГОР.", "ПО ВЕРТ.", "ПОСТАВЬ", "УБЕРИ"], option)
        }
        Editor::Moving { axis, .. } => {
            let hint = match axis {
                Axis::Horizontal => "ВЛЕВО / ВПРАВО",
                Axis::Vertical => "ВЫШЕ / НИЖЕ",
            };
            button(out, hint, 10, 280, 220, true)
        }
        Editor::Catalog(_) => Ok(()),
    }
}

fn room_beat<D: PixelOutput>(out: &mut D, room: usize, phase: u8) -> Result<(), D::Error> {
    let phase = u16::from(phase);
    match room {
        0 => {
            let (x, y) = match phase {
                1 => (59, 49),
                2 => (53, 53),
                8 => (58, 48),
                _ => (47, 55),
            };
            paint(
                out,
                &[
                    (x, y + 3, 10, 5, rgb(113, 143, 169)),
                    (x + 5, y, 5, 6, rgb(131, 167, 193)),
                    (x + 10, y + 2, 2, 2, rgb(201, 140, 78)),
                    (x + 7, y + 1, 1, 1, PLUM),
                    (x + 4, y + 8, 2, 1, BROWN),
                ],
            )
        }
        1 => match phase {
            1..=5 => {
                let (x, y) = [(51, 194), (63, 195), (76, 202), (93, 197), (108, 183)]
                    [usize::from(phase - 1)];
                paint(out, &[(x, y, 5, 4, BROWN), (x + 1, y, 3, 2, CREAM)])
            }
            6 => paint(out, &[(117, 177, 3, 2, CREAM), (123, 174, 2, 2, CREAM)]),
            _ => Ok(()),
        },
        _ => {
            let x = 216 - phase * 4;
            let y = 172 - phase * 8;
            if phase == 8 {
                paint(out, &[(x, y + 2, 2, 2, PAPER), (x + 9, y, 2, 2, PAPER)])
            } else {
                paint(
                    out,
                    &[
                        (x + 2, y, 6, 2, PAPER),
                        (x, y + 2, 2, 6, PAPER),
                        (x + 8, y + 2, 2, 6, PAPER),
                        (x + 2, y + 8, 6, 2, PAPER),
                        (x + 3, y + 3, 2, 2, CREAM),
                    ],
                )
            }
        }
    }
}

fn garden<D: PixelOutput>(out: &mut D, growth: [Growth; 2]) -> Result<(), D::Error> {
    let sky = rgb(186, 218, 223);
    let grass = rgb(177, 201, 140);
    let foliage = rgb(79, 137, 91);
    let leaf = rgb(119, 170, 95);
    out.fill(0, 0, WIDTH, HEIGHT, sky)?;
    paint(
        out,
        &[
            (18, 30, 43, 13, PAPER),
            (27, 24, 21, 8, PAPER),
            (164, 47, 49, 11, PAPER),
            (170, 40, 23, 8, PAPER),
            (0, 117, 70, 29, MINT),
            (155, 110, 85, 36, MINT),
            (0, 143, WIDTH, HEIGHT - 143, grass),
            (0, 148, WIDTH, 11, rgb(205, 176, 128)),
            (0, 168, WIDTH, 5, rgb(205, 176, 128)),
        ],
    )?;
    for x in (4..WIDTH - 7).step_by(19) {
        out.fill(x, 142, 7, 37, rgb(218, 190, 145))?;
    }
    for (x, stage) in [30u16, 209].into_iter().zip(growth) {
        let soil = if matches!(stage, Growth::Watered | Growth::Sprout) {
            rgb(113, 79, 78)
        } else {
            BROWN
        };
        out.fill(x - 19, 232, 38, 17, soil)?;
        out.fill(x - 14, 229, 28, 4, soil)?;
        match stage {
            Growth::Empty => {}
            Growth::Dry | Growth::Watered => out.fill(x - 3, 235, 6, 4, PEACH)?,
            Growth::Sprout => paint(out, &[(x - 2, 218, 4, 17, foliage), (x, 217, 8, 6, leaf)])?,
            Growth::Mature if x == 30 => paint(
                out,
                &[
                    (x - 2, 198, 4, 37, foliage),
                    (x - 10, 218, 10, 6, leaf),
                    (x, 211, 10, 6, leaf),
                    (x - 11, 193, 22, 8, rgb(229, 126, 158)),
                    (x - 4, 187, 8, 19, rgb(229, 126, 158)),
                    (x - 3, 194, 6, 6, PAPER),
                ],
            )?,
            Growth::Mature => paint(
                out,
                &[
                    (x - 5, 192, 10, 43, BROWN),
                    (x - 20, 188, 40, 19, foliage),
                    (x - 16, 174, 32, 19, foliage),
                    (x - 10, 166, 20, 15, leaf),
                    (x + 5, 181, 9, 8, leaf),
                ],
            )?,
        }
    }
    Ok(())
}

type Layer = (u16, u16, u16, u16, u16);

fn paint<D: PixelOutput>(out: &mut D, layers: &[Layer]) -> Result<(), D::Error> {
    for &(x, y, w, h, color) in layers {
        out.fill(x, y, w, h, color)?;
    }
    Ok(())
}

fn walls<D: PixelOutput>(out: &mut D, main: u16, side: u16, floor: u16) -> Result<(), D::Error> {
    out.fill(0, 0, WIDTH, HEIGHT, main)?;
    for band in 0..23u16 {
        let y = band * 8;
        let boundary = 182 + band;
        out.fill(boundary, y, WIDTH - boundary, 8, side)?;
    }
    for row in 0..19u16 {
        let y = 171 + row;
        let x = 94 - row * 5;
        out.fill(x, y, WIDTH - x, 1, floor)?;
    }
    out.fill(0, 190, WIDTH, 130, floor)?;
    for (x, y, w) in [
        (10, 205, 84),
        (154, 215, 86),
        (35, 228, 155),
        (1, 267, 96),
        (138, 277, 84),
        (20, 302, 101),
        (165, 307, 75),
    ] {
        out.fill(x, y, w, 1, rgb(226, 166, 151))?;
    }
    Ok(())
}

fn daylight_window<D: PixelOutput>(out: &mut D, x: u16, y: u16, trim: u16) -> Result<(), D::Error> {
    let sky = rgb(178, 216, 226);
    let hill = rgb(155, 181, 176);
    let leaves = rgb(115, 163, 128);
    paint(
        out,
        &[
            (x, y, 77, 61, trim),
            (x + 4, y + 4, 69, 51, CREAM),
            (x + 7, y + 7, 63, 45, sky),
            (x + 52, y + 13, 9, 7, PAPER),
            (x + 42, y + 28, 12, 24, hill),
            (x + 37, y + 34, 22, 18, hill),
            (x + 32, y + 40, 32, 12, hill),
            (x + 43, y + 28, 9, 5, PAPER),
            (x + 7, y + 46, 63, 6, rgb(166, 189, 145)),
            (x + 21, y + 29, 4, 23, rgb(133, 103, 91)),
            (x + 23, y + 39, 10, 3, rgb(133, 103, 91)),
            (x + 12, y + 24, 21, 12, leaves),
            (x + 16, y + 20, 13, 17, leaves),
            (x + 15, y + 25, 9, 5, rgb(150, 186, 139)),
            (x + 37, y + 5, 3, 50, CREAM),
            (x, y + 55, 77, 6, trim),
            (x + 2, y + 55, 73, 2, PAPER),
        ],
    )
}

fn bedroom<D: PixelOutput>(out: &mut D) -> Result<(), D::Error> {
    let rose = rgb(198, 129, 146);
    let quilt = rgb(230, 163, 177);
    let wood = rgb(174, 114, 100);
    walls(
        out,
        rgb(250, 208, 199),
        rgb(233, 179, 179),
        rgb(245, 193, 172),
    )?;
    daylight_window(out, 22, 25, rose)?;
    paint(
        out,
        &[
            // Three-light chandelier.
            (120, 0, 17, 4, wood),
            (126, 4, 5, 23, wood),
            (109, 25, 39, 4, wood),
            (109, 19, 4, 9, wood),
            (144, 19, 4, 9, wood),
            (105, 16, 11, 6, rgb(255, 227, 180)),
            (141, 16, 11, 6, rgb(255, 227, 180)),
            (123, 17, 11, 7, CREAM),
            (105, 17, 11, 2, PAPER),
            (141, 17, 11, 2, PAPER),
            (125, 18, 7, 2, PAPER),
            // Wardrobe, then the bed and its bedside table.
            (184, 54, 45, 136, wood),
            (180, 51, 52, 8, rgb(205, 143, 125)),
            (188, 60, 17, 119, rgb(223, 163, 141)),
            (208, 60, 17, 119, rgb(223, 163, 141)),
            (201, 111, 3, 11, CREAM),
            (209, 111, 3, 11, CREAM),
            (185, 183, 44, 5, rgb(146, 98, 91)),
            (187, 190, 6, 8, wood),
            (220, 190, 6, 8, wood),
            (10, 105, 46, 63, wood),
            (14, 108, 38, 42, rgb(218, 152, 131)),
            (8, 151, 59, 52, wood),
            (12, 148, 51, 45, PAPER),
            (17, 142, 41, 18, CREAM),
            (17, 159, 49, 37, rose),
            (20, 162, 46, 24, quilt),
            (20, 170, 45, 3, rgb(244, 191, 199)),
            (20, 181, 45, 3, rgb(244, 191, 199)),
            (10, 201, 6, 9, wood),
            (59, 201, 6, 9, wood),
            (10, 221, 38, 21, wood),
            (8, 217, 42, 6, rgb(216, 151, 127)),
            (14, 226, 30, 8, rgb(211, 147, 130)),
            (23, 228, 10, 2, CREAM),
            (13, 241, 4, 7, wood),
            (41, 241, 4, 7, wood),
        ],
    )?;
    // Stepped silhouette and short tufts keep the circular rug soft in perspective.
    for (x, y, w, h) in [
        (55, 232, 82, 43),
        (46, 239, 100, 30),
        (41, 246, 110, 15),
        (66, 227, 60, 52),
        (78, 223, 36, 60),
    ] {
        out.fill(x, y, w, h, rose)?;
    }
    for (x, y, w, h) in [
        (57, 234, 78, 38),
        (49, 243, 94, 15),
        (69, 230, 54, 46),
        (81, 227, 30, 52),
    ] {
        out.fill(x, y, w, h, quilt)?;
    }
    for (x, y) in [
        (50, 247),
        (52, 257),
        (56, 263),
        (62, 235),
        (67, 270),
        (79, 274),
        (92, 276),
        (108, 274),
        (130, 266),
        (139, 251),
    ] {
        out.fill(x, y, 4, 2, CREAM)?;
    }
    Ok(())
}

fn kitchen<D: PixelOutput>(out: &mut D) -> Result<(), D::Error> {
    let honey = rgb(196, 146, 90);
    let gold = rgb(231, 185, 114);
    let clay = rgb(167, 107, 85);
    let iron = rgb(94, 105, 109);
    let enamel = rgb(118, 143, 146);
    walls(
        out,
        rgb(255, 237, 182),
        rgb(244, 211, 147),
        rgb(241, 202, 158),
    )?;
    daylight_window(out, 78, 15, honey)?;
    paint(
        out,
        &[
            // Pendant centered above the dining table.
            (45, 0, 11, 3, clay),
            (49, 3, 3, 32, clay),
            (43, 33, 15, 5, honey),
            (40, 37, 21, 5, gold),
            (36, 42, 29, 5, gold),
            (33, 47, 35, 3, honey),
            (37, 49, 27, 3, CREAM),
            (47, 52, 7, 3, PAPER),
            // Refrigerator, sink and range.
            (9, 76, 52, 116, honey),
            (13, 72, 43, 116, CREAM),
            (15, 75, 38, 36, PAPER),
            (15, 115, 38, 66, rgb(249, 225, 180)),
            (45, 93, 4, 12, honey),
            (45, 122, 4, 15, honey),
            (65, 138, 50, 51, gold),
            (62, 133, 58, 8, honey),
            (67, 132, 38, 5, iron),
            (72, 132, 28, 3, rgb(174, 202, 200)),
            (84, 119, 4, 13, iron),
            (85, 118, 10, 4, iron),
            (176, 125, 53, 69, iron),
            (173, 120, 59, 8, enamel),
            (178, 121, 17, 4, PLUM),
            (205, 121, 17, 4, PLUM),
            (179, 131, 47, 53, enamel),
            (183, 145, 39, 35, iron),
            (187, 151, 31, 24, rgb(69, 82, 91)),
            (189, 147, 27, 3, PAPER),
            (184, 135, 4, 4, PAPER),
            (199, 135, 4, 4, PAPER),
            (215, 135, 4, 4, PAPER),
            (178, 93, 49, 13, enamel),
            (184, 86, 37, 8, iron),
            (177, 105, 51, 3, iron),
            // Two chairs and the small table.
            (14, 197, 8, 44, clay),
            (14, 221, 24, 6, clay),
            (32, 220, 5, 21, clay),
            (74, 194, 8, 45, clay),
            (60, 214, 21, 6, clay),
            (62, 216, 5, 23, clay),
            (31, 204, 38, 31, honey),
            (24, 199, 53, 9, gold),
            (26, 207, 48, 5, clay),
            (32, 210, 6, 28, clay),
            (63, 210, 6, 28, clay),
            (39, 197, 19, 3, PAPER),
        ],
    )
}

fn bathroom<D: PixelOutput>(out: &mut D) -> Result<(), D::Error> {
    let blue = rgb(147, 194, 211);
    let shadow = rgb(112, 158, 177);
    let water = rgb(178, 220, 231);
    let pink = rgb(229, 168, 179);
    let fold = rgb(201, 137, 155);
    walls(
        out,
        rgb(196, 226, 232),
        rgb(166, 206, 220),
        rgb(206, 228, 232),
    )?;
    for y in (16..166).step_by(21) {
        out.fill(0, y, 183, 1, PAPER)?;
    }
    for x in (10..183).step_by(24) {
        out.fill(x, 16, 1, 150, PAPER)?;
    }
    daylight_window(out, 86, 13, blue)?;
    paint(
        out,
        &[
            // Sheer curtains and a plant on the sill.
            (84, 11, 81, 3, shadow),
            (88, 14, 10, 47, rgb(227, 242, 240)),
            (92, 18, 3, 37, PAPER),
            (152, 14, 9, 47, rgb(227, 242, 240)),
            (155, 18, 3, 35, PAPER),
            (135, 57, 12, 12, fold),
            (140, 45, 3, 14, rgb(66, 121, 105)),
            (133, 47, 8, 5, rgb(80, 146, 122)),
            (142, 44, 8, 5, rgb(80, 146, 122)),
            // Mirror, sink and towel rail.
            (23, 38, 45, 48, shadow),
            (27, 42, 37, 40, water),
            (33, 48, 4, 20, PAPER),
            (42, 109, 5, 16, shadow),
            (46, 109, 9, 4, shadow),
            (16, 122, 63, 9, PAPER),
            (21, 131, 53, 13, blue),
            (40, 144, 15, 36, CREAM),
            (5, 91, 29, 4, shadow),
            (9, 94, 17, 25, pink),
            (9, 113, 17, 3, CREAM),
            // Toilet and freestanding bath.
            (12, 168, 23, 29, PAPER),
            (10, 166, 27, 5, blue),
            (14, 191, 42, 8, blue),
            (18, 199, 34, 10, PAPER),
            (23, 209, 22, 13, CREAM),
            (19, 221, 30, 4, blue),
            (158, 178, 74, 10, shadow),
            (154, 174, 80, 10, PAPER),
            (160, 176, 68, 5, water),
            (160, 184, 69, 27, CREAM),
            (165, 206, 59, 8, blue),
            (169, 214, 7, 8, shadow),
            (214, 214, 7, 8, shadow),
            (186, 76, 50, 4, shadow),
            (216, 81, 17, 114, pink),
            (218, 83, 3, 107, fold),
            (227, 83, 3, 108, fold),
            (135, 234, 91, 34, fold),
            (130, 239, 101, 24, fold),
            (134, 241, 93, 20, pink),
            (138, 238, 85, 26, pink),
            (143, 241, 75, 2, CREAM),
            (143, 260, 75, 2, CREAM),
        ],
    )
}

fn ingredient_name(ingredient: Ingredient) -> &'static str {
    match ingredient {
        Ingredient::Egg => "ЯЙЦО",
        Ingredient::Milk => "МОЛОКО",
        Ingredient::Rice => "РИС",
        Ingredient::Mushroom => "ГРИБЫ",
    }
}

fn action_row<D: PixelOutput, const N: usize>(
    out: &mut D,
    labels: [&str; N],
    active: u8,
) -> Result<(), D::Error> {
    let stride = 225 / N as u16;
    let width = stride - 3;
    for (i, title) in labels.into_iter().enumerate() {
        let x = 9 + i as u16 * stride;
        panel(out, x, 280, width, 31, PLUM)?;
        out.fill(
            x + 2,
            282,
            width - 5,
            26,
            if i == usize::from(active) {
                rgb(237, 162, 150)
            } else {
                CREAM
            },
        )?;
        let text_width = (title.chars().count() as u16 * 6).saturating_sub(1);
        let offset = width.saturating_sub(text_width) / 2;
        label(out, title, x + offset, 291, 1, PLUM)?;
    }
    Ok(())
}

fn hero<D: PixelOutput>(out: &mut D, rise: u16, blink: bool, emotion: u8) -> Result<(), D::Error> {
    let y = 96 - rise;
    let bark = rgb(109, 61, 62);
    let shade = rgb(156, 86, 64);
    let wood = rgb(204, 127, 77);
    let light = rgb(237, 167, 105);
    let grain = rgb(184, 104, 70);
    paint(
        out,
        &[
            (92, y, 62, 5, bark),
            (83, y + 5, 79, 8, bark),
            (77, y + 13, 92, 103, bark),
            (83, y + 116, 79, 8, bark),
            (91, y + 123, 17, 26, bark),
            (137, y + 123, 17, 26, bark),
            (85, y + 145, 26, 7, bark),
            (135, y + 145, 26, 7, bark),
            (64, y + 69, 15, 20, bark),
            (58, y + 85, 18, 13, bark),
            (168, y + 62, 15, 21, bark),
            (179, y + 52, 11, 15, bark),
            (81, y + 13, 83, 100, shade),
            (90, y + 11, 62, 105, wood),
            (92, y + 6, 59, 11, light),
            (86, y + 11, 69, 11, light),
            (95, y + 9, 49, 3, grain),
            (99, y + 15, 39, 3, grain),
            (106, y + 13, 15, 3, grain),
            (86, y + 28, 6, 48, light),
            (91, y + 23, 7, 21, light),
            (90, y + 79, 6, 22, light),
            (150, y + 27, 5, 77, grain),
            (155, y + 21, 4, 60, shade),
            (111, y + 24, 3, 17, grain),
            (118, y + 97, 4, 18, grain),
            (126, y + 100, 3, 13, light),
            (103, y + 91, 3, 24, grain),
            (100, y + 102, 3, 9, light),
            (141, y + 86, 3, 22, light),
            (144, y + 103, 3, 10, grain),
            (95, y + 125, 9, 19, wood),
            (140, y + 125, 9, 19, shade),
            (86, y + 147, 22, 3, shade),
            (138, y + 147, 21, 3, shade),
            (65, y + 75, 9, 15, wood),
            (62, y + 88, 11, 7, light),
            (171, y + 65, 8, 14, wood),
            (181, y + 55, 6, 9, light),
        ],
    )?;
    for x in [96, 129] {
        let annoyed = emotion == 2 || emotion == HIDE_FOOD;
        let eyebrow_y = if annoyed && x == 96 { y + 45 } else { y + 42 };
        out.fill(x, eyebrow_y, 16, 4, bark)?;
        if blink {
            out.fill(x, y + 60, 16, 3, bark)?;
        } else {
            out.fill(x, y + 53, 18, 22, bark)?;
            out.fill(x + 2, y + 56, 14, 16, CREAM)?;
            out.fill(x + 5, y + 56, 8, 15, PLUM)?;
            out.fill(x + 6, y + 57, 4, 4, PAPER)?;
        }
    }
    let blush = rgb(229, 131, 124);
    if emotion == PUFFED_CHEEKS {
        paint(
            out,
            &[(84, y + 76, 21, 12, blush), (141, y + 76, 21, 12, blush)],
        )?;
        return out.fill(119, y + 84, 6, 6, bark);
    }
    out.fill(88, y + 78, 12, 5, blush)?;
    out.fill(143, y + 78, 12, 5, blush)?;
    if emotion == 1 || emotion == 7 {
        out.fill(111, y + 83, 22, 10, bark)?;
        out.fill(114, y + 83, 15, 3, CREAM)?;
        out.fill(117, y + 90, 11, 3, PEACH)?;
    } else {
        out.fill(114, y + 86, 16, 4, bark)?;
        let edge = if emotion == 2 { y + 89 } else { y + 83 };
        out.fill(111, edge, 3, 4, bark)?;
        out.fill(130, edge, 3, 4, bark)?;
    }
    Ok(())
}

struct LargePet<'a, D>(&'a mut D);
impl<D: PixelOutput> PixelOutput for LargePet<'_, D> {
    type Error = D::Error;
    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
        self.0.fill(x * 2 - 108, y * 2 - 132, w * 2, h * 2, color)
    }
}

struct GuestPet<'a, D>(&'a mut D);
impl<D: PixelOutput> PixelOutput for GuestPet<'_, D> {
    type Error = D::Error;
    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
        self.0.fill(x + 69, y + 56, w, h, color)
    }
}

fn pet<D: PixelOutput>(
    out: &mut D,
    kind: usize,
    motion: u8,
    blink: bool,
    message: u8,
) -> Result<(), D::Error> {
    let bob = match motion {
        1 | 3 => 1,
        2 => 2,
        _ => 0,
    };
    let y = 116 + bob;
    match kind {
        1 => kitty(out, y, blink, message),
        2 => freddy(out, y, blink, message),
        3 => minion(out, y, blink, message),
        4 => cartman(out, y, blink, message),
        5 => butters(out, y, blink, message),
        _ => {
            paint(
                out,
                &[
                    (90, y, 48, 7, PLUM),
                    (85, y + 7, 58, 48, PLUM),
                    (89, y + 7, 50, 44, BROWN),
                    (92, y + 8, 8, 36, rgb(232, 153, 94)),
                    (133, y + 12, 4, 25, rgb(140, 75, 60)),
                    (92, y + 52, 13, 11, PLUM),
                    (123, y + 52, 13, 11, PLUM),
                    (80, y + 30, 12, 8, BROWN),
                    (141, y + 27, 12, 8, BROWN),
                ],
            )?;
            little_face(out, y + 23, blink, message)
        }
    }
}

fn care_motion<D: PixelOutput>(out: &mut D, message: u8, frame: u8) -> Result<(), D::Error> {
    let frame = u16::from(frame.min(4));
    match message {
        1 => {
            out.fill(174 - frame * 4, 176 - frame * 3, 12, 4, BROWN)?;
            out.fill(177 - frame * 4, 171 - frame * 3, 7, 6, PEACH)?;
            out.fill(181 - frame * 3, 166 - frame * 2, 3, 3, CREAM)
        }
        7 => {
            for (x, y, size) in [
                (72 + frame * 3, 171 - frame * 2, 5),
                (164 - frame * 2, 151 + frame * 3, 7),
                (180 - frame * 4, 194 - frame, 4),
            ] {
                out.fill(x, y, size, size, PAPER)?;
                out.fill(
                    x + 1,
                    y + 1,
                    size.saturating_sub(2),
                    size.saturating_sub(2),
                    MINT,
                )?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn kitty<D: PixelOutput>(out: &mut D, y: u16, blink: bool, message: u8) -> Result<(), D::Error> {
    let ink = rgb(83, 54, 70);
    let outline = rgb(181, 126, 141);
    let red = rgb(211, 58, 82);
    let dress = rgb(210, 85, 107);
    paint(
        out,
        &[
            (90, y + 40, 49, 21, outline),
            (95, y + 42, 39, 17, dress),
            (91, y + 47, 9, 7, PAPER),
            (129, y + 47, 9, 7, PAPER),
            (96, y + 60, 13, 6, outline),
            (120, y + 60, 13, 6, outline),
            (98, y + 59, 9, 5, PAPER),
            (122, y + 59, 9, 5, PAPER),
            (85, y + 3, 15, 16, outline),
            (88, y, 9, 15, PAPER),
            (126, y + 3, 15, 16, outline),
            (129, y, 9, 15, PAPER),
            (83, y + 12, 62, 27, outline),
            (86, y + 8, 56, 36, outline),
            (86, y + 13, 57, 24, PAPER),
            (90, y + 10, 49, 31, PAPER),
            (120, y + 3, 9, 11, red),
            (132, y + 1, 11, 13, red),
            (127, y + 5, 8, 8, rgb(166, 43, 72)),
            (134, y + 2, 5, 3, PEACH),
            (109, y + 32, 10, 5, rgb(240, 174, 79)),
        ],
    )?;
    for x in [97, 126] {
        out.fill(x, y + 25, 4, if blink { 2 } else { 7 }, ink)?;
    }
    for row in 0..3 {
        out.fill(81 + row, y + 23 + row * 5, 8, 1, ink)?;
        out.fill(140 - row, y + 23 + row * 5, 8, 1, ink)?;
    }
    if message == 1 || message == 7 {
        out.fill(94, y + 34, 7, 3, PEACH)?;
        out.fill(128, y + 34, 7, 3, PEACH)?;
    } else if message == 2 {
        frown(out, 108, y + 37, ink)?;
    }
    Ok(())
}

fn freddy<D: PixelOutput>(out: &mut D, y: u16, blink: bool, message: u8) -> Result<(), D::Error> {
    let ink = rgb(59, 37, 48);
    let fur = rgb(161, 101, 71);
    let light = rgb(195, 133, 86);
    let muzzle = rgb(219, 164, 108);
    let hat = rgb(48, 37, 43);
    paint(
        out,
        &[
            (87, y + 42, 55, 21, ink),
            (90, y + 43, 49, 16, fur),
            (94, y + 61, 15, 6, ink),
            (122, y + 61, 15, 6, ink),
            (101, y + 48, 11, 8, hat),
            (118, y + 48, 11, 8, hat),
            (111, y + 50, 8, 4, hat),
            (85, y + 6, 16, 16, ink),
            (127, y + 6, 16, 16, ink),
            (88, y + 8, 11, 12, fur),
            (130, y + 8, 11, 12, fur),
            (91, y + 11, 6, 7, muzzle),
            (132, y + 11, 6, 7, muzzle),
            (88, y + 13, 52, 36, ink),
            (92, y + 15, 44, 30, fur),
            (96, y + 16, 36, 9, light),
            (94, y + 20, 13, 3, ink),
            (122, y + 20, 13, 3, ink),
            (98, y + 32, 33, 10, muzzle),
            (101, y + 30, 27, 10, muzzle),
            (107, y + 30, 15, 5, ink),
            (110, y + 31, 6, 1, rgb(126, 92, 107)),
            (102, y + 36, 2, 2, fur),
            (107, y + 37, 1, 1, fur),
            (122, y + 36, 2, 2, fur),
            (127, y + 37, 1, 1, fur),
            (97, y + 5, 35, 6, hat),
            (102, y - 3, 25, 11, hat),
            (105, y - 2, 4, 9, rgb(78, 60, 67)),
            (104, y + 4, 21, 2, rgb(124, 76, 65)),
            (143, y + 42, 7, 17, fur),
            (147, y + 35, 5, 17, ink),
            (144, y + 31, 11, 7, rgb(183, 158, 196)),
        ],
    )?;
    for x in [95, 123] {
        if blink {
            out.fill(x, y + 26, 11, 2, ink)?;
        } else {
            out.fill(x, y + 24, 11, 7, ink)?;
            out.fill(x + 1, y + 25, 8, 5, CREAM)?;
            out.fill(x + 4, y + 25, 4, 5, rgb(91, 142, 177))?;
            out.fill(x + 5, y + 26, 2, 3, ink)?;
        }
    }
    let opening = if message == 1 { 5 } else { 2 };
    out.fill(102, y + 40, 25, opening, ink)?;
    out.fill(104, y + 40 + opening, 21, 3, muzzle)?;
    if message == 2 {
        return frown(out, 109, y + 37, ink);
    }
    for x in [105, 111, 117, 123] {
        out.fill(x, y + 40, 3, 1, PAPER)?;
    }
    Ok(())
}

fn minion<D: PixelOutput>(out: &mut D, y: u16, blink: bool, message: u8) -> Result<(), D::Error> {
    let ink = rgb(61, 52, 75);
    let yellow = rgb(244, 205, 78);
    let denim = rgb(80, 133, 185);
    paint(
        out,
        &[
            (96, y + 1, 37, 5, ink),
            (91, y + 5, 47, 52, ink),
            (87, y + 12, 55, 40, ink),
            (91, y + 11, 47, 39, yellow),
            (95, y + 6, 39, 45, yellow),
            (94, y + 11, 6, 31, rgb(255, 230, 138)),
            (106, y - 3, 2, 6, ink),
            (112, y - 5, 2, 7, ink),
            (119, y - 3, 2, 6, ink),
            (82, y + 35, 8, 12, yellow),
            (139, y + 35, 8, 12, yellow),
            (80, y + 45, 10, 7, ink),
            (140, y + 45, 10, 7, ink),
            (92, y + 46, 45, 11, denim),
            (100, y + 41, 28, 15, denim),
            (99, y + 39, 6, 8, denim),
            (123, y + 39, 6, 8, denim),
            (109, y + 47, 10, 5, rgb(118, 172, 205)),
            (94, y + 56, 16, 7, ink),
            (119, y + 56, 16, 7, ink),
            (89, y + 19, 51, 6, ink),
            (101, y + 13, 27, 22, ink),
            (103, y + 15, 23, 18, rgb(153, 154, 166)),
            (106, y + 17, 17, 14, PAPER),
        ],
    )?;
    out.fill(111, y + 21, 7, if blink { 2 } else { 7 }, ink)?;
    if message == 2 {
        return frown(out, 108, y + 36, ink);
    }
    out.fill(108, y + 36, 13, if message == 1 { 5 } else { 2 }, ink)
}

fn frown<D: PixelOutput>(out: &mut D, x: u16, y: u16, ink: u16) -> Result<(), D::Error> {
    paint(
        out,
        &[
            (x + 2, y, 8, 2, ink),
            (x, y + 2, 2, 3, ink),
            (x + 10, y + 2, 2, 3, ink),
        ],
    )
}

fn cartman<D: PixelOutput>(out: &mut D, y: u16, blink: bool, message: u8) -> Result<(), D::Error> {
    let ink = rgb(71, 48, 63);
    let skin = rgb(251, 214, 178);
    let gold = rgb(250, 203, 79);
    let teal = rgb(100, 178, 192);
    paint(
        out,
        &[
            (84, y + 38, 61, 23, ink),
            (87, y + 40, 55, 17, rgb(197, 63, 78)),
            (82, y + 46, 10, 9, gold),
            (137, y + 46, 10, 9, gold),
            (87, y + 57, 55, 6, BROWN),
            (86, y + 62, 57, 4, ink),
            (85, y + 15, 59, 22, ink),
            (89, y + 10, 51, 32, ink),
            (89, y + 16, 51, 21, skin),
            (93, y + 13, 43, 27, skin),
            (113, y + 43, 2, 14, ink),
            (91, y + 6, 47, 10, teal),
            (97, y + 2, 35, 8, teal),
            (87, y + 13, 55, 4, gold),
            (109, y - 4, 12, 7, gold),
            (106, y - 1, 18, 5, gold),
            (96, y + 31, 8, 3, PEACH),
            (124, y + 31, 8, 3, PEACH),
        ],
    )?;
    little_face(out, y + 21, blink, message)
}

fn butters<D: PixelOutput>(out: &mut D, y: u16, blink: bool, message: u8) -> Result<(), D::Error> {
    let ink = rgb(82, 57, 64);
    let skin = rgb(255, 224, 187);
    let hair = rgb(252, 209, 67);
    let shirt = rgb(105, 206, 191);
    let pants = rgb(72, 146, 113);
    paint(
        out,
        &[
            (98, y + 37, 32, 25, ink),
            (101, y + 39, 26, 17, shirt),
            (96, y + 43, 7, 10, shirt),
            (126, y + 43, 7, 10, shirt),
            (102, y + 55, 24, 8, pants),
            (104, y + 57, 20, 3, rgb(104, 167, 133)),
            (100, y + 62, 14, 4, ink),
            (115, y + 62, 14, 4, ink),
            (112, y + 40, 3, 11, rgb(61, 152, 145)),
            (106, y + 47, 14, 5, skin),
            (109, y + 50, 8, 4, skin),
            (112, y + 48, 1, 4, rgb(199, 153, 127)),
            (106, y + 6, 16, 1, ink),
            (98, y + 7, 32, 4, ink),
            (93, y + 11, 42, 5, ink),
            (89, y + 16, 50, 12, ink),
            (91, y + 28, 46, 7, ink),
            (96, y + 35, 36, 4, ink),
            (103, y + 39, 22, 3, ink),
            (99, y + 9, 30, 4, skin),
            (94, y + 13, 40, 5, skin),
            (91, y + 18, 46, 10, skin),
            (94, y + 28, 40, 7, skin),
            (99, y + 35, 30, 3, skin),
            (104, y + 38, 20, 2, skin),
            (104, y + 4, 20, 8, hair),
            (102, y + 1, 5, 8, hair),
            (99, y - 2, 4, 5, hair),
            (108, y - 4, 4, 10, hair),
            (112, y - 7, 3, 10, hair),
            (116, y - 3, 4, 9, hair),
            (120, y - 1, 4, 8, hair),
            (124, y + 1, 4, 5, hair),
            (109, y + 6, 8, 3, rgb(255, 229, 125)),
            (101, y + 16, 7, 2, ink),
            (121, y + 16, 7, 2, ink),
        ],
    )?;
    for x in [102, 115] {
        if blink {
            out.fill(x, y + 24, 10, 2, ink)?;
        } else {
            out.fill(x + 2, y + 19, 7, 14, PAPER)?;
            out.fill(x, y + 21, 11, 10, PAPER)?;
            out.fill(x + 4, y + 24, 3, 4, ink)?;
        }
    }
    let mouth_y = y + 36;
    match message {
        1 => {
            out.fill(110, mouth_y - 1, 2, 1, ink)?;
            out.fill(117, mouth_y - 1, 2, 1, ink)?;
            out.fill(111, mouth_y, 7, 2, ink)?;
            out.fill(113, mouth_y + 2, 3, 1, ink)
        }
        2 => {
            out.fill(113, mouth_y - 1, 3, 1, ink)?;
            out.fill(112, mouth_y, 5, 2, ink)?;
            out.fill(113, mouth_y + 2, 3, 1, ink)
        }
        7 => {
            out.fill(99, y + 32, 4, 2, PEACH)?;
            out.fill(125, y + 32, 4, 2, PEACH)?;
            out.fill(109, mouth_y - 1, 2, 1, ink)?;
            out.fill(118, mouth_y - 1, 2, 1, ink)?;
            out.fill(110, mouth_y, 9, 2, ink)
        }
        9 => {
            out.fill(111, mouth_y, 6, 1, ink)?;
            out.fill(116, mouth_y - 1, 3, 1, ink)
        }
        _ => {
            out.fill(111, mouth_y, 6, 1, ink)?;
            out.fill(110, mouth_y - 1, 2, 1, ink)?;
            out.fill(117, mouth_y - 1, 2, 1, ink)
        }
    }
}

fn little_face<D: PixelOutput>(
    out: &mut D,
    y: u16,
    blink: bool,
    message: u8,
) -> Result<(), D::Error> {
    for x in [103, 116] {
        if blink {
            out.fill(x, y + 4, 9, 2, PLUM)?;
        } else {
            out.fill(x, y, 9, 10, PAPER)?;
            out.fill(x + 4, y + 3, 3, 4, PLUM)?;
        }
    }
    let width = if message == 2 { 7 } else { 10 };
    out.fill(109, y + 13, width, if message == 1 { 5 } else { 2 }, PLUM)
}

fn meter<D: PixelOutput>(
    out: &mut D,
    title: &str,
    value: u8,
    y: u16,
    color: u16,
) -> Result<(), D::Error> {
    label(out, title, 15, y, 2, PLUM)?;
    out.fill(15, y + 18, 174, 12, DUST)?;
    let fill = 170 * u16::from(value) / 100;
    if fill > 0 {
        out.fill(17, y + 20, fill, 8, color)?;
    }
    number(out, value, 194, y + 17)
}

pub(crate) fn number<D: PixelOutput>(
    out: &mut D,
    value: u8,
    x: u16,
    y: u16,
) -> Result<(), D::Error> {
    number_at_scale(out, value, x, y, 2)
}

fn number_at_scale<D: PixelOutput>(
    out: &mut D,
    value: u8,
    x: u16,
    y: u16,
    scale: u16,
) -> Result<(), D::Error> {
    let bytes = [
        b'0' + value / 100,
        b'0' + (value / 10) % 10,
        b'0' + value % 10,
    ];
    let offset = if value >= 100 {
        0
    } else if value >= 10 {
        1
    } else {
        2
    };
    for (i, byte) in bytes[offset..].iter().enumerate() {
        glyph(
            out,
            char::from(*byte),
            x + i as u16 * 6 * scale,
            y,
            scale,
            PLUM,
        )?;
    }
    Ok(())
}

fn button<D: PixelOutput>(
    out: &mut D,
    title: &str,
    x: u16,
    y: u16,
    w: u16,
    selected: bool,
) -> Result<(), D::Error> {
    panel(out, x, y, w, 33, if selected { PEACH } else { PAPER })?;
    label(out, title, x + 10, y + 9, 2, PLUM)
}

pub(crate) fn panel<D: PixelOutput>(
    out: &mut D,
    x: u16,
    y: u16,
    w: u16,
    h: u16,
    color: u16,
) -> Result<(), D::Error> {
    out.fill(x + 3, y + 2, w - 3, h, PLUM)?;
    out.fill(x, y + 3, w - 2, h - 6, color)?;
    out.fill(x + 3, y, w - 8, h, color)
}

pub(crate) fn label<D: PixelOutput>(
    out: &mut D,
    text: &str,
    x: u16,
    y: u16,
    scale: u16,
    color: u16,
) -> Result<(), D::Error> {
    for (i, ch) in text.chars().enumerate() {
        glyph(out, ch, x + i as u16 * 6 * scale, y, scale, color)?;
    }
    Ok(())
}

fn draw_objective<D: PixelOutput>(out: &mut D, lines: &[&str], y: u16) -> Result<(), D::Error> {
    for (row, line) in lines.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            glyph(out, ch, 10 + col as u16 * 11, y + row as u16 * 17, 2, PLUM)?;
        }
    }
    Ok(())
}

fn glyph<D: PixelOutput>(
    out: &mut D,
    ch: char,
    x: u16,
    y: u16,
    scale: u16,
    color: u16,
) -> Result<(), D::Error> {
    let rows = match ch.to_ascii_uppercase() {
        'А' | 'A' => [14, 17, 17, 31, 17, 17, 17],
        'Б' => [31, 16, 16, 30, 17, 17, 30],
        'В' => [30, 17, 17, 30, 17, 17, 30],
        'Г' => [31, 16, 16, 16, 16, 16, 16],
        'Д' => [6, 10, 10, 10, 10, 31, 17],
        'Е' | 'E' => [31, 16, 16, 30, 16, 16, 31],
        'Ё' => [10, 0, 31, 16, 30, 16, 31],
        'Ж' => [21, 21, 14, 4, 14, 21, 21],
        'З' => [14, 17, 1, 6, 1, 17, 14],
        'И' => [17, 17, 19, 21, 25, 17, 17],
        'Й' => [10, 4, 17, 19, 21, 25, 17],
        'К' => [17, 18, 20, 24, 20, 18, 17],
        'Л' => [7, 9, 17, 17, 17, 17, 17],
        'М' | 'M' => [17, 27, 21, 21, 17, 17, 17],
        'Н' => [17, 17, 17, 31, 17, 17, 17],
        'О' | 'O' => [14, 17, 17, 17, 17, 17, 14],
        'П' => [31, 17, 17, 17, 17, 17, 17],
        'Р' => [30, 17, 17, 30, 16, 16, 16],
        'С' | 'C' => [14, 17, 16, 16, 16, 17, 14],
        'Т' | 'T' => [31, 4, 4, 4, 4, 4, 4],
        'У' => [17, 17, 17, 15, 1, 17, 14],
        'Х' => [17, 17, 10, 4, 10, 17, 17],
        'Ц' => [18, 18, 18, 18, 18, 31, 1],
        'Ч' => [17, 17, 17, 15, 1, 1, 1],
        'Ш' => [21, 21, 21, 21, 21, 21, 31],
        'Щ' => [21, 21, 21, 21, 21, 31, 1],
        'Ъ' => [24, 8, 8, 14, 9, 9, 14],
        'Ы' => [17, 17, 17, 25, 21, 21, 25],
        'Ь' => [16, 16, 16, 30, 17, 17, 30],
        'Ю' => [18, 21, 21, 29, 21, 21, 18],
        'Я' => [15, 17, 17, 15, 5, 9, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '♥' => [0, 10, 31, 31, 14, 4, 0],
        '★' => [4, 4, 31, 14, 10, 17, 0],
        '!' => [4, 4, 4, 4, 4, 0, 4],
        '?' => [14, 17, 1, 2, 4, 0, 4],
        '<' => [0, 2, 4, 8, 4, 2, 0],
        '>' => [0, 8, 4, 2, 4, 8, 0],
        '_' => [0, 0, 0, 0, 0, 0, 31],
        ':' => [0, 4, 4, 0, 4, 4, 0],
        ',' => [0, 0, 0, 0, 0, 4, 8],
        '.' => [0, 0, 0, 0, 0, 0, 4],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 14],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 10, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        'Ф' => [4, 14, 21, 21, 21, 14, 4],
        'Э' => [14, 17, 1, 15, 1, 17, 14],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        '&' => [12, 18, 20, 8, 21, 18, 13],
        _ => [0; 7],
    };
    for (row, bits) in rows.into_iter().enumerate() {
        let mut col = 0;
        while col < 5 {
            if bits & (16 >> col) == 0 {
                col += 1;
                continue;
            }
            let start = col;
            col += 1;
            while col < 5 && bits & (16 >> col) != 0 {
                col += 1;
            }
            out.fill(
                x + start * scale,
                y + row as u16 * scale,
                (col - start) * scale,
                scale,
                color,
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use std::{vec, vec::Vec};
    use tama_domain::{ElapsedMillis, InputEvent::*};

    struct Bounds;
    impl PixelOutput for Bounds {
        type Error = core::convert::Infallible;
        fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, _: u16) -> Result<(), Self::Error> {
            assert!(w > 0 && h > 0 && x + w <= WIDTH && y + h <= HEIGHT);
            Ok(())
        }
    }

    #[test]
    fn catalog_metadata_uses_drawable_glyphs_and_fits() {
        #[derive(Default)]
        struct Ink(bool);
        impl PixelOutput for Ink {
            type Error = core::convert::Infallible;
            fn fill(
                &mut self,
                x: u16,
                y: u16,
                w: u16,
                h: u16,
                color: u16,
            ) -> Result<(), Self::Error> {
                self.0 = true;
                Bounds.fill(x, y, w, h, color)
            }
        }

        let check_glyphs = |text: &str| {
            for ch in text.chars().filter(|ch| *ch != ' ') {
                let mut ink = Ink::default();
                glyph(&mut ink, ch, 0, 0, 2, PLUM).unwrap();
                assert!(ink.0, "missing glyph {ch:?} in {text:?}");
            }
        };
        check_glyphs("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz");
        check_glyphs("АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ0123456789!?<>_:,.-+/&♥★");
        check_glyphs("Queue +1, 0, -1");
        check_glyphs("Scaffold & Span");
        let mut catalog = Game::default();
        for event in [Confirm, RotateRight, Confirm] {
            catalog.input(event);
        }
        let mut comparison = Comparison::new();
        for index in 0..arcade::COUNT {
            let entry = arcade::entry(index).unwrap();
            assert!((0..index).all(|earlier| arcade::entry(earlier).unwrap().id != entry.id));
            assert!(entry.title.chars().count() <= 16, "{}", entry.title);
            assert!((1..=2).contains(&entry.objective.len()), "{}", entry.title);
            check_glyphs(entry.title);
            for line in entry.objective {
                assert!(line.chars().count() <= 20, "{line}");
                check_glyphs(line);
            }

            assert!(catalog.screen == Screen::Menu(index));
            comparison.verify(&catalog);
            let mut active = Game::default();
            active.screen = catalog.screen;
            let checkpoint = active.save_checkpoint();
            active.input(Confirm);
            assert_eq!(active.save_checkpoint(), checkpoint);
            match entry.id {
                arcade::CatalogId::Legacy(game) => {
                    let legacy_screens = [
                        "reaction", "catch", "snake", "rhythm", "sneak", "delivery", "recipe",
                    ];
                    assert_eq!(active.screen_name(), legacy_screens[game as usize]);
                }
                arcade::CatalogId::Pack(_) => {
                    let Screen::Arcade(round) = active.screen else {
                        panic!("missing round for {}", entry.title);
                    };
                    assert_eq!(round.heading(), (entry.title, entry.objective));
                }
            }
            comparison.verify(&active);
            catalog.input(RotateRight);
        }
        assert!(catalog.screen == Screen::Menu(0));
    }

    #[test]
    fn title_screen_fits_each_resident() {
        let rows = [
            ("ПРОДОЛЖИТЬ", false),
            ("НОВАЯ ИГРА", true),
            ("СОХРАНЕНИЯ", true),
        ];
        for resident in 0..PETS.len() {
            draw_menu(&mut Bounds, "TAMAOS", resident, &rows, 2, "").unwrap();
        }
    }

    #[test]
    fn room_overlays_poses_and_guests_fit_the_device_screen() {
        let mut game = Game::default();
        draw(&game, &mut Bounds).unwrap();
        game.input(Tick(ElapsedMillis::new(120_300)));
        draw(&game, &mut Bounds).unwrap();
        for event in [
            RotateRight,
            OpenCare,
            OpenRooms,
            RotateRight,
            Confirm,
            OpenRooms,
            RotateRight,
            Confirm,
            Visit,
            Confirm,
        ] {
            game.input(event);
            draw(&game, &mut Bounds).unwrap();
        }
    }

    #[test]
    fn all_six_residents_fit_as_hosts_and_visitors() {
        let mut game = Game::default();
        for _ in 0..PETS.len() {
            game.input(Visit);
            draw(&game, &mut Bounds).unwrap();
            game.input(Confirm);
            draw(&game, &mut Bounds).unwrap();
        }
    }

    #[test]
    fn feeding_pose_wins_over_blink_and_renders_incrementally() {
        let mut game = Game::default();
        let mut comparison = Comparison::new();
        game.input(Tick(ElapsedMillis::new(4_490)));
        assert!(home_pose(&game).blink);
        comparison.verify(&game);
        game.input(OpenCare);
        comparison.verify(&game);
        game.input(Confirm);
        assert_eq!(game.room, 1);
        assert_eq!(home_pose(&game).emotion, 0);
        comparison.verify(&game);
        game.input(Tick(ElapsedMillis::new(crate::game::CARE_ARRIVAL_MS)));
        let pose = home_pose(&game);
        assert_eq!(pose.emotion, 1);
        assert!(!pose.blink);
        comparison.verify(&game);
    }

    #[test]
    fn washing_shows_the_bath_before_the_pose_and_keeps_navigation_available() {
        let mut game = Game::default();
        let mut comparison = Comparison::new();
        for event in [OpenCare, RotateRight, Confirm] {
            game.input(event);
            comparison.verify(&game);
        }
        assert_eq!(game.room, crate::game::BATH);
        game.input(Tick(ElapsedMillis::new(crate::game::CARE_ARRIVAL_MS - 1)));
        assert_eq!(home_pose(&game).emotion, 0);
        comparison.verify(&game);
        game.input(Tick(ElapsedMillis::new(1)));
        assert_eq!(home_pose(&game).emotion, 7);
        comparison.verify(&game);
        game.input(OpenRooms);
        assert!(matches!(game.screen, Screen::Rooms(_)));
        comparison.verify(&game);
    }

    #[test]
    fn hunger_is_visible_for_every_resident() {
        let mut game = Game::default();
        let mut comparison = Comparison::new();
        for pet in 0..PETS.len() {
            game.pet = pet;
            game.message = 0;
            comparison.verify(&game);
            let idle = comparison.full.0.clone();
            game.message = 2;
            comparison.verify(&game);
            assert!(
                idle != comparison.full.0,
                "resident {pet} has no visible hunger cue"
            );
        }
    }

    #[test]
    fn every_resident_has_idle_feeding_and_washing_motion() {
        for pet in 0..PETS.len() {
            let mut game = Game::default();
            game.pet = pet;

            game.clock = 0;
            let mut idle = Image(vec![0; usize::from(WIDTH) * usize::from(HEIGHT)]);
            draw(&game, &mut idle).unwrap();
            game.clock = 3_000;
            let mut moved = Image(vec![0; usize::from(WIDTH) * usize::from(HEIGHT)]);
            draw(&game, &mut moved).unwrap();
            assert_ne!(idle.0, moved.0, "resident {pet} has no idle motion");

            for message in [1, 7] {
                let mut frames = vec![];
                game.message = message;
                for frame in 0..5 {
                    game.clock = frame * 180;
                    let mut image = Image(vec![0; usize::from(WIDTH) * usize::from(HEIGHT)]);
                    draw(&game, &mut image).unwrap();
                    assert!(
                        !frames.contains(&image.0),
                        "resident {pet} repeats care frame {frame}"
                    );
                    frames.push(image.0);
                }
            }
        }
    }

    struct Image(Vec<u16>);
    impl PixelOutput for Image {
        type Error = core::convert::Infallible;
        fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
            Bounds.fill(x, y, w, h, color)?;
            for row in y..y + h {
                let start = usize::from(row) * usize::from(WIDTH) + usize::from(x);
                self.0[start..start + usize::from(w)].fill(color);
            }
            Ok(())
        }
    }

    struct Comparison {
        full: Image,
        incremental: Image,
        previous: Option<VisualFrame>,
    }

    impl Comparison {
        fn new() -> Self {
            let pixels = usize::from(WIDTH) * usize::from(HEIGHT);
            Self {
                full: Image(vec![0; pixels]),
                incremental: Image(vec![0; pixels]),
                previous: None,
            }
        }

        fn verify(&mut self, game: &Game) {
            let frame = VisualFrame::capture(game);
            draw(game, &mut self.full).unwrap();
            if let Some(damage) = frame.damage_since(self.previous.as_ref()) {
                frame.draw_region(&mut self.incremental, damage).unwrap();
            }
            assert!(
                self.full.0 == self.incremental.0,
                "pixels diverged at {} ms, room {}, pet {}",
                game.clock,
                game.room,
                game.pet
            );
            self.previous = Some(frame);
        }
    }

    #[test]
    fn camera_shutter_uses_only_the_last_presented_live_pose() {
        let mut game = Game::default();
        for event in [Confirm, RotateRight, RotateRight, Confirm, Confirm] {
            game.input(event);
        }
        assert!(game.in_camera());
        let ordinary = VisualFrame::capture(&Game::default());
        assert!(VisualFrame::shutter(&game, Confirm, Some(ordinary)).is_none());
        assert!(VisualFrame::shutter(&game, Confirm, None).is_none());
        let mut image = Comparison::new();
        image.verify(&game);
        let first = image.previous.unwrap();
        let first_pixels = image.full.0.clone();

        game.input(Tick(ElapsedMillis::new(3_000)));
        let shot = VisualFrame::shutter(&game, Confirm, Some(first)).unwrap();
        shot.draw_region(&mut image.full, Region::FULL).unwrap();
        assert_eq!(image.full.0, first_pixels);
        game.input(Confirm);
        assert!(game.in_camera());
        image.verify(&game);
        assert_ne!(image.full.0, first_pixels);
        let second = image.previous.unwrap();
        assert!(VisualFrame::shutter(&game, Confirm, Some(second)) == Some(second));

        game.input(Back);
        assert!(game.at_home());
        assert!(VisualFrame::shutter(&game, Confirm, Some(second)).is_none());
        for event in [
            Confirm,
            RotateRight,
            RotateRight,
            Confirm,
            RotateRight,
            Confirm,
        ] {
            game.input(event);
        }
        assert_eq!(game.album_index(), Some(0));
        game.set_album_count(3);
        game.input(RotateLeft);
        assert_eq!(game.album_index(), Some(2));
        game.input(RotateRight);
        assert_eq!(game.album_index(), Some(0));
    }

    #[test]
    fn camera_draws_the_room_without_the_idle_prompt() {
        let mut game = Game::default();
        game.clock = 180_000;
        let mut image = Comparison::new();
        image.verify(&game);
        let with_prompt = image.full.0.clone();
        assert_eq!(image.previous.unwrap().pose.ambient, THOUGHT_POSE);

        game.screen = Screen::Camera;
        image.verify(&game);
        let clean = image.full.0.clone();
        assert_ne!(with_prompt, clean);
        let mut expected = VisualFrame::capture(&game);
        expected.screen = Screen::Home;
        expected.pose.ambient = 0;
        expected.draw_region(&mut image.full, Region::FULL).unwrap();
        assert_eq!(clean, image.full.0);
    }

    #[test]
    fn result_frames_stay_static_until_returning_home() {
        for won in [false, true] {
            let mut game = Game::default();
            game.screen = Screen::Menu(0);
            game.input(Confirm);
            if won {
                game.input(Tick(ElapsedMillis::new(1_200)));
            }
            game.input(Confirm);

            let mut comparison = Comparison::new();
            comparison.verify(&game);
            let shown = VisualFrame::capture(&game);
            game.input(Tick(ElapsedMillis::new(crate::game::RESULT_MS - 1)));
            assert_eq!(VisualFrame::capture(&game).damage_since(Some(&shown)), None);
            comparison.verify(&game);
            game.input(Tick(ElapsedMillis::new(1)));
            assert_eq!(
                VisualFrame::capture(&game).damage_since(Some(&shown)),
                Some(Region::FULL)
            );
            comparison.verify(&game);
        }
    }

    #[test]
    fn doorstep_envelope_stays_visible_over_furniture() {
        let mut frame = VisualFrame::capture(&Game::default());
        frame.furniture = [0, 5, 0];
        let mut pixels = Image(vec![0; usize::from(WIDTH) * usize::from(HEIGHT)]);
        frame.draw_region(&mut pixels, Region::FULL).unwrap();
        let seal = 211 * usize::from(WIDTH) + 212;
        assert_ne!(pixels.0[seal], rgb(195, 115, 129));

        let old = frame;
        frame.doorstep_envelope = true;
        let damage = frame.damage_since(Some(&old)).unwrap();
        frame.draw_region(&mut pixels, damage).unwrap();
        assert_eq!(pixels.0[seal], rgb(195, 115, 129));
    }

    #[test]
    fn furniture_editor_and_committed_room_match_incremental_drawing() {
        let mut game = Game::default();
        let mut comparison = Comparison::new();
        comparison.verify(&game);
        let empty = comparison.full.0.clone();
        for event in [
            Confirm,
            RotateRight,
            RotateRight,
            RotateRight,
            Confirm,
            Confirm,
            Confirm,
            RotateRight,
            Confirm,
            Confirm,
            RotateRight,
            Confirm,
            Confirm,
        ] {
            game.input(event);
            comparison.verify(&game);
        }
        assert_eq!(game.furniture(), [7, 0, 0]);
        assert!(game.screen == Screen::Home);
        let (x, y) = furniture_cell(7);
        let edge = usize::from(y + 23) * usize::from(WIDTH) + usize::from(x + 5);
        assert_eq!(comparison.full.0[edge], PLUM);
        assert_ne!(empty[edge], PLUM);

        for ms in [4_490, 60_100, 62_401, 120_300] {
            game.clock = ms;
            comparison.verify(&game);
            assert_eq!(comparison.full.0[edge], PLUM);
        }

        for event in [Confirm, RotateRight, RotateRight, Confirm, Confirm] {
            game.input(event);
            comparison.verify(&game);
        }
        let live = VisualFrame::capture(&game);
        let photo = VisualFrame::shutter(&game, Confirm, Some(live)).unwrap();
        assert!(photo.is_clean_photo());
        photo
            .draw_region(&mut comparison.full, Region::FULL)
            .unwrap();
        assert_eq!(comparison.full.0[edge], PLUM);
    }

    #[test]
    fn garden_render_changes_at_planting_watering_and_growth_boundaries() {
        let mut game = Game::default();
        let mut comparison = Comparison::new();
        for event in [
            OpenRooms,
            RotateLeft,
            Confirm,
            Confirm,
            RotateRight,
            RotateRight,
            RotateRight,
            Confirm,
        ] {
            game.input(event);
            comparison.verify(&game);
        }
        for (start, select, sprout_at, mature_at) in [
            (11, Confirm, 15_000, 45_000),
            (190, RotateRight, 30_000, 90_000),
        ] {
            if select == RotateRight {
                game.input(select);
            }
            comparison.verify(&game);
            let plot = |image: &Image| {
                (166..249)
                    .flat_map(|row| {
                        let offset = row * usize::from(WIDTH) + start;
                        image.0[offset..offset + 39].iter().copied()
                    })
                    .collect::<Vec<_>>()
            };
            let mut last_plot = plot(&comparison.full);
            for event in [
                Confirm,
                Confirm,
                Tick(ElapsedMillis::new(sprout_at - 1)),
                Tick(ElapsedMillis::new(1)),
                Tick(ElapsedMillis::new(mature_at - sprout_at - 1)),
                Tick(ElapsedMillis::new(1)),
            ] {
                game.input(event);
                comparison.verify(&game);
                let new_plot = plot(&comparison.full);
                let should_change =
                    matches!(event, Confirm) || event == Tick(ElapsedMillis::new(1));
                assert_eq!(new_plot != last_plot, should_change);
                last_plot = new_plot;
            }
        }
        game.input(Back);
        comparison.verify(&game);
        game.input(OpenRooms);
        game.input(RotateRight);
        game.input(Confirm);
        comparison.verify(&game);
    }

    #[test]
    fn garden_growth_remains_visible_in_clean_camera_frames() {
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
            Confirm,
            Back,
            Confirm,
            RotateRight,
            RotateRight,
            Confirm,
            Confirm,
        ] {
            game.input(event);
        }
        let mut comparison = Comparison::new();
        comparison.verify(&game);
        let before = comparison.previous.unwrap();
        assert!(before.is_clean_photo());

        game.input(Tick(ElapsedMillis::new(15_000)));
        comparison.verify(&game);
        let after = comparison.previous.unwrap();
        assert!(after.is_clean_photo());
        assert_eq!(before.garden, [Growth::Watered, Growth::Empty]);
        assert_eq!(after.garden, [Growth::Sprout, Growth::Empty]);
        assert_eq!(after.damage_since(Some(&before)), Some(Region::FULL));
    }

    #[test]
    fn camera_keeps_the_legacy_hat_visible_during_a_furniture_activity() {
        let mut frame = VisualFrame::capture(&Game::default());
        frame.screen = Screen::Camera;
        frame.furniture = [1, 0, 0];
        frame.pose.furniture_activity = Some(Activity {
            item: POUF,
            cell: 1,
            phase: 2,
        });
        let (x, y) = furniture_cell(1);
        let spot = usize::from(y + 15 - 36) * usize::from(WIDTH) + usize::from(x + CELL_W / 2);
        let mut pixels = Image(vec![0; usize::from(WIDTH) * usize::from(HEIGHT)]);
        frame.draw_region(&mut pixels, Region::FULL).unwrap();
        assert_ne!(pixels.0[spot], MINT);
        frame.pose.hat = true;
        frame.draw_region(&mut pixels, Region::FULL).unwrap();
        assert_eq!(pixels.0[spot], MINT);
    }

    #[test]
    fn furniture_poses_fit_every_cell_and_match_incremental_drawing() {
        let normal = VisualFrame::capture(&Game::default());
        let mut incremental = Image(vec![0; usize::from(WIDTH) * usize::from(HEIGHT)]);
        let mut full = Image(vec![0; usize::from(WIDTH) * usize::from(HEIGHT)]);
        for pet in 0..PETS.len() {
            for item in 0..ITEMS.len() {
                for cell in 1..=COLUMNS * ROWS {
                    let mut before = normal;
                    before.pet = pet;
                    before.furniture[item] = cell;
                    before.draw_region(&mut incremental, Region::FULL).unwrap();
                    for phase in 0..6 {
                        let after = VisualFrame {
                            pose: HomePose {
                                furniture_activity: Some(Activity { item, cell, phase }),
                                hat: pet < 4,
                                ..HomePose::default()
                            },
                            ..before
                        };
                        let damaged = after.damage_since(Some(&before)).unwrap();
                        after.draw_region(&mut incremental, damaged).unwrap();
                        after.draw_region(&mut full, Region::FULL).unwrap();
                        assert!(
                            incremental.0 == full.0,
                            "resident {pet}, item {item}, cell {cell}, phase {phase}"
                        );
                        before = after;
                    }
                    let clean = VisualFrame {
                        screen: Screen::Camera,
                        ..before
                    };
                    clean.draw_region(&mut full, Region::FULL).unwrap();
                    assert!(incremental.0 == full.0);
                }
            }
        }
    }

    #[test]
    fn partial_rooms_match_full_frames_for_all_residents() {
        let mut comparison = Comparison::new();
        let mut game = Game::default();
        for pet in 0..PETS.len() {
            game.pet = pet;
            for room in 0..ROOMS.len() {
                game.room = room;
                for clock in [
                    0, 4_490, 4_600, 59_988, 60_100, 62_401, 120_100, 120_330, 120_720, 121_000,
                ] {
                    game.clock = clock;
                    for message in [0, 1, 2, 7, 9, 0] {
                        game.message = message;
                        comparison.verify(&game);
                    }
                    for event in [RotateRight, RotateRight, Back] {
                        game.input(event);
                        comparison.verify(&game);
                    }
                }
            }
        }
    }

    #[test]
    fn room_beats_render_all_phases_and_yield_to_input() {
        for room in 0..ROOMS.len() {
            let mut game = Game::default();
            game.room = room;
            game.clock = 59_999;
            let mut comparison = Comparison::new();
            comparison.verify(&game);
            for phase in 1..=8 {
                game.clock = 60_000 + u32::from(phase - 1) * 300;
                assert_eq!(home_pose(&game).ambient, phase);
                comparison.verify(&game);
            }
            game.clock = 62_400;
            assert_eq!(home_pose(&game).ambient, 0);
            comparison.verify(&game);

            game.clock = 120_300;
            comparison.verify(&game);
            game.input(OpenCare);
            assert_eq!(home_pose(&game).ambient, 0);
            comparison.verify(&game);
        }
    }

    #[test]
    fn sahur_thought_is_rare_expires_and_yields_to_input() {
        let mut game = Game::default();
        let mut comparison = Comparison::new();
        game.input(Tick(ElapsedMillis::new(60_000)));
        assert_eq!(home_pose(&game).ambient, 1);
        comparison.verify(&game);

        game.input(Tick(ElapsedMillis::new(120_000)));
        assert_eq!(home_pose(&game).ambient, THOUGHT_POSE);
        comparison.verify(&game);
        game.input(Tick(ElapsedMillis::new(2_399)));
        assert_eq!(home_pose(&game).ambient, THOUGHT_POSE);
        game.input(Tick(ElapsedMillis::new(1)));
        assert_eq!(home_pose(&game).ambient, 0);
        comparison.verify(&game);

        game.input(Tick(ElapsedMillis::new(177_600)));
        assert_eq!(home_pose(&game).ambient, THOUGHT_POSE);
        comparison.verify(&game);
        game.input(RotateRight);
        assert!(matches!(game.screen, Screen::Actions(0, false)));
        comparison.verify(&game);
        game.input(Back);
        assert_eq!(home_pose(&game).ambient, 0);
        comparison.verify(&game);

        assert!(game.select_resident(1));
        game.input(Tick(ElapsedMillis::new(180_000)));
        assert_eq!(home_pose(&game).ambient, 1);
        comparison.verify(&game);
    }

    #[test]
    fn food_moves_behind_sahur_and_the_frame_restores_on_expiry() {
        let mut game = Game::default();
        let mut comparison = Comparison::new();
        for _ in 0..4 {
            game.input(OpenCare);
            comparison.verify(&game);
            game.input(Confirm);
            comparison.verify(&game);
        }

        let pixel = |x: usize, y: usize| y * usize::from(WIDTH) + x;
        comparison.verify(&game);
        let bread = pixel(170, 75);
        assert_eq!(comparison.full.0[bread], CREAM);
        assert_eq!(comparison.full.0[pixel(170, 79)], rgb(142, 175, 87));
        game.input(Tick(ElapsedMillis::new(349)));
        assert_eq!(home_pose(&game).motion, 0);
        game.input(Tick(ElapsedMillis::new(1)));

        for phase in 1..=3 {
            assert_eq!(home_pose(&game).motion, phase);
            comparison.verify(&game);
            assert_ne!(comparison.full.0[bread], CREAM);
            game.input(Tick(ElapsedMillis::new(175)));
        }
        let hidden = comparison.full.0.clone();
        assert_eq!(home_pose(&game).motion, 4);
        comparison.verify(&game);
        assert!(
            comparison.full.0 == hidden,
            "food leaked through Sahur's silhouette"
        );

        game.input(Tick(ElapsedMillis::new(875)));
        assert_eq!(home_pose(&game).emotion, 0);
        comparison.verify(&game);
        assert_eq!(comparison.full.0[bread], hidden[bread]);
    }

    #[test]
    fn rhythm_spent_beat_redraws_and_fresh_window_prompts_again() {
        let mut game = Game::default();
        game.screen = Screen::Menu(Legacy::Rhythm as u8);
        game.input(Confirm);

        let mut comparison = Comparison::new();
        let panel_pixel = 142 * usize::from(WIDTH) + 31;
        game.input(Tick(ElapsedMillis::new(539)));
        comparison.verify(&game);
        let waiting = comparison.full.0.clone();

        game.input(Confirm);
        comparison.verify(&game);
        assert!(comparison.full.0 != waiting);
        game.input(Tick(ElapsedMillis::new(1)));
        comparison.verify(&game);
        assert_eq!(comparison.full.0[panel_pixel], DUST);

        game.input(Tick(ElapsedMillis::new(750)));
        comparison.verify(&game);
        assert_eq!(comparison.full.0[panel_pixel], MINT);
        game.input(Confirm);
        comparison.verify(&game);
        assert_eq!(comparison.full.0[panel_pixel], DUST);
    }

    #[test]
    fn recipe_focus_marker_follows_the_dial_and_resets_after_an_answer() {
        let mut game = Game::default();
        game.screen = Screen::Menu(Legacy::Recipe as u8);
        game.input(Confirm);
        let mut comparison = Comparison::new();
        let markers = |image: &Image| {
            core::array::from_fn::<_, 3, _>(|row| {
                let first_y = 148 + row * 37;
                (first_y..first_y + 14).any(|y| {
                    let start = y * usize::from(WIDTH) + 181;
                    image.0[start..start + 10].contains(&PLUM)
                })
            })
        };

        comparison.verify(&game);
        assert_eq!(markers(&comparison.full), [false, false, false]);
        game.input(Tick(ElapsedMillis::new(1_600)));
        comparison.verify(&game);
        assert_eq!(markers(&comparison.full), [true, false, false]);
        game.input(RotateLeft);
        comparison.verify(&game);
        assert_eq!(markers(&comparison.full), [false, false, true]);
        game.input(RotateRight);
        comparison.verify(&game);
        assert_eq!(markers(&comparison.full), [true, false, false]);
        game.input(RotateRight);
        comparison.verify(&game);
        assert_eq!(markers(&comparison.full), [false, true, false]);
        game.input(Confirm);
        comparison.verify(&game);
        assert_eq!(markers(&comparison.full), [true, false, false]);
    }

    #[test]
    fn partial_games_match_full_frames_at_motion_and_result_transitions() {
        let mut comparison = Comparison::new();
        let mut game = Game::default();
        for i in 0..=Legacy::Recipe as u8 {
            game.screen = Screen::Menu(i);
            comparison.verify(&game);
            game.input(Confirm);
            comparison.verify(&game);
            for step in 0..240 {
                if step % 19 == 7 {
                    game.input(RotateLeft);
                }
                if step % 31 == 22 {
                    game.input(RotateRight);
                }
                if step % 23 == 15 && !matches!(game.screen, Screen::Result { .. }) {
                    game.input(Confirm);
                }
                game.input(Tick(ElapsedMillis::new(33)));
                comparison.verify(&game);
            }
            game.input(Back);
        }
    }

    #[test]
    fn partial_stove_frames_match_full_frames() {
        let mut game = Game::default();
        let mut comparison = Comparison::new();
        for event in [
            OpenCare,
            RotateRight,
            RotateRight,
            Confirm,
            Confirm,
            RotateRight,
            Confirm,
            Tick(ElapsedMillis::new(1_399)),
            Tick(ElapsedMillis::new(1)),
            Tick(ElapsedMillis::new(979)),
            Confirm,
        ] {
            game.input(event);
            comparison.verify(&game);
        }
        // A batch of inputs can replace a stove frame without presenting the intervening menus.
        game.screen = Screen::Stove {
            first: Ingredient::Egg,
            second: Ingredient::Milk,
            clock: 60,
        };
        comparison.verify(&game);
        game.screen = Screen::Stove {
            first: Ingredient::Rice,
            second: Ingredient::Mushroom,
            clock: 60,
        };
        comparison.verify(&game);
        game.input(Tick(ElapsedMillis::new(STOVE_BURNS_MS)));
        comparison.verify(&game);
    }

    #[derive(Default)]
    struct Writes {
        calls: u64,
        pixels: u64,
    }
    impl PixelOutput for Writes {
        type Error = core::convert::Infallible;
        fn fill(&mut self, _: u16, _: u16, w: u16, h: u16, _: u16) -> Result<(), Self::Error> {
            self.calls += 1;
            self.pixels += u64::from(w) * u64::from(h);
            Ok(())
        }
    }

    #[test]
    fn dirty_rendering_reduces_pixel_writes_in_idle_and_flight() {
        for (label, divisor) in [("idle", 100), ("plane", 5)] {
            let mut game = Game::default();
            if label == "plane" {
                game.screen = Screen::Menu(5);
                game.input(Confirm);
            }
            let mut full = Writes::default();
            let mut clipped = Writes::default();
            let mut previous = None;
            for _ in 0..180 {
                game.input(Tick(ElapsedMillis::new(33)));
                let frame = VisualFrame::capture(&game);
                frame.draw_region(&mut full, Region::FULL).unwrap();
                if let Some(region) = frame.damage_since(previous.as_ref()) {
                    frame.draw_region(&mut clipped, region).unwrap();
                }
                previous = Some(frame);
            }
            std::println!(
                "{label}: {} -> {} fill calls; {} -> {} pixel writes",
                full.calls,
                clipped.calls,
                full.pixels,
                clipped.pixels
            );
            assert!(clipped.pixels <= full.pixels / divisor);
        }
    }
}
