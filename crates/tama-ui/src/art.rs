use crate::game::{
    delivery_lane, recipe_ingredient, Game, Screen, GAMES, PETS, ROOMS, ROOM_ACTIONS, SHELF,
};

pub const WIDTH: u16 = 240;
pub const HEIGHT: u16 = 320;

pub trait PixelOutput {
    type Error;
    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, rgb565: u16) -> Result<(), Self::Error>;
}

const fn rgb(r: u16, g: u16, b: u16) -> u16 {
    ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
}
const CREAM: u16 = rgb(255, 244, 223);
const PLUM: u16 = rgb(59, 46, 66);
const MINT: u16 = rgb(201, 224, 194);
const PEACH: u16 = rgb(250, 190, 153);
const PAPER: u16 = rgb(255, 250, 237);
const DUST: u16 = rgb(237, 219, 203);
const BROWN: u16 = rgb(173, 103, 71);

pub fn draw<D: PixelOutput>(game: &Game, out: &mut D) -> Result<(), D::Error> {
    out.fill(0, 0, WIDTH, HEIGHT, CREAM)?;
    out.fill(0, 0, WIDTH, 44, PLUM)?;
    label(out, "TAMA OS", 14, 13, 3, CREAM)?;
    label(
        out,
        if game.stickers != 0 { "★" } else { "♥" },
        205,
        13,
        3,
        PEACH,
    )?;
    match game.screen {
        Screen::Home => home(game, out),
        Screen::Menu(item) => {
            label(out, "ИГРАТЬ", 16, 63, 3, PLUM)?;
            for (i, name) in GAMES.iter().enumerate() {
                let y = 88 + i as u16 * 29;
                panel(
                    out,
                    16,
                    y,
                    208,
                    25,
                    if i == usize::from(item) { PEACH } else { PAPER },
                )?;
                label(out, name, 26, y + 5, 2, PLUM)?;
            }
            label(out, "ESC  НАЗАД", 16, 301, 1, PLUM)
        }
        Screen::Rooms(item) => {
            label(out, "КОМНАТЫ", 16, 57, 2, PLUM)?;
            for (i, name) in ROOMS[..usize::from(game.room_count())].iter().enumerate() {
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
        Screen::Collection => {
            label(out, "НАКЛЕЙКИ", 16, 61, 3, PLUM)?;
            for (i, name) in SHELF.iter().enumerate() {
                let unlocked = game.stickers & (1 << i) != 0;
                let y = 98 + i as u16 * 34;
                panel(out, 16, y, 208, 29, if unlocked { MINT } else { PAPER })?;
                label(out, if unlocked { "★" } else { "?" }, 24, y + 8, 2, PLUM)?;
                label(
                    out,
                    if unlocked { name } else { "СЕКРЕТ" },
                    45,
                    y + 10,
                    1,
                    PLUM,
                )?;
            }
            label(
                out,
                if game.hat_unlocked() {
                    "ENTER  ШАПКА"
                } else {
                    "ESC  НАЗАД"
                },
                16,
                291,
                2,
                PLUM,
            )
        }
        Screen::Reaction { clock, signal } => {
            let ready = clock >= signal;
            panel(out, 16, 78, 208, 181, if ready { MINT } else { DUST })?;
            label(out, if ready { "ЖМИ!" } else { "ЖДИ..." }, 56, 134, 4, PLUM)?;
            label(out, "ENTER", 85, 209, 2, PLUM)
        }
        Screen::Catch {
            clock,
            lane,
            item,
            score,
        } => {
            panel(out, 16, 62, 208, 212, MINT)?;
            label(out, "ЛОВИ ЕДУ", 30, 78, 2, PLUM)?;
            number(out, score, 180, 78)?;
            for i in 0..5 {
                out.fill(33 + i * 38, 108, 2, 141, CREAM)?;
            }
            let x = 37 + u16::from(item) * 38;
            let y = 110 + (clock % 800 / 6) as u16;
            out.fill(x, y, 12, 12, BROWN)?;
            out.fill(x + 2, y + 2, 8, 8, PEACH)?;
            out.fill(30 + u16::from(lane) * 38, 247, 26, 9, PLUM)?;
            label(out, "< >  ДВИГАЙ", 16, 291, 2, PLUM)
        }
        Screen::Code {
            choice,
            round,
            score,
        } => {
            panel(out, 13, 61, 214, 225, PLUM)?;
            label(out, "> ВАЙБКОД", 24, 75, 2, MINT)?;
            let prompt = ["НУЖЕН КОТ", "СНОВА БАГ", "ДОЛОЙ ПН"][usize::from(round)];
            label(out, prompt, 24, 108, 2, PEACH)?;
            for (i, action) in ["УБРАТЬ ПН", "ДОБАВИТЬ КОТА", "ЧИНИТЬ БАГ"]
                .iter()
                .enumerate()
            {
                button(
                    out,
                    action,
                    23,
                    135 + i as u16 * 40,
                    194,
                    i == usize::from(choice),
                )?;
            }
            number(out, score, 165, 263)
        }
        Screen::Rhythm { clock, score, .. } => {
            panel(out, 15, 79, 210, 176, PLUM)?;
            label(out, "СТУЧИ В РИТМ", 39, 102, 2, PAPER)?;
            let phase = clock % 750;
            panel(
                out,
                30,
                141,
                180,
                46,
                if phase >= 540 { MINT } else { DUST },
            )?;
            label(
                out,
                if phase >= 540 { "ЖМИ!" } else { "ЖДИ..." },
                65,
                152,
                3,
                PLUM,
            )?;
            out.fill(34, 196, 172, 4, DUST)?;
            let width = (phase * 172 / 750) as u16;
            if width > 0 {
                out.fill(34, 196, width, 4, PEACH)?;
            }
            number(out, score, 110, 219)?;
            label(out, "ENTER  В РИТМ", 21, 287, 2, PLUM)
        }
        Screen::Sneak { clock, steps, .. } => {
            let asleep = clock % 1_300 < 750;
            panel(out, 15, 68, 210, 204, if asleep { MINT } else { PEACH })?;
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
            panel(out, 15, 63, 210, 208, PLUM)?;
            label(out, "НОЧНАЯ ДОСТАВКА", 28, 77, 2, CREAM)?;
            for i in 0..4 {
                out.fill(57 + i * 38, 110, 1, 140, DUST)?;
            }
            let x = 28 + u16::from(delivery_lane(clock / 900)) * 38;
            let y = 107 + (clock % 900 / 7) as u16;
            out.fill(x, y, 20, 14, PEACH)?;
            label(out, "!", x + 7, y + 3, 1, PLUM)?;
            let courier = 29 + u16::from(lane) * 38;
            out.fill(courier, 245, 18, 10, MINT)?;
            out.fill(courier + 4, 241, 10, 5, DUST)?;
            label(out, "< >  ОБЪЕЗЖАЙ", 16, 291, 2, PLUM)?;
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
            panel(out, 15, 64, 210, 208, PEACH)?;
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
                    button(
                        out,
                        name,
                        30,
                        139 + i as u16 * 37,
                        173,
                        i == usize::from(choice),
                    )?;
                }
            }
            label(out, "ESC  НАЗАД", 16, 291, 2, PLUM)
        }
        Screen::Result { won, score } => {
            panel(out, 15, 83, 210, 162, if won { MINT } else { PEACH })?;
            label(out, if won { "УРА!" } else { "ОЙ!" }, 69, 105, 4, PLUM)?;
            label(
                out,
                if won {
                    "ОНО РАБОТАЕТ"
                } else {
                    "БАГ ПОБЕДИЛ"
                },
                36,
                163,
                2,
                PLUM,
            )?;
            number(out, score, 111, 200)?;
            label(out, "ENTER  ДОМОЙ", 16, 288, 2, PLUM)
        }
    }
}

fn home<D: PixelOutput>(game: &Game, out: &mut D) -> Result<(), D::Error> {
    label(out, ROOMS[game.room], 15, 56, 2, PLUM)?;
    label(out, PETS[game.pet], 15, 76, 2, PLUM)?;
    let scene = [
        MINT,
        PEACH,
        rgb(199, 222, 217),
        rgb(221, 207, 234),
        rgb(199, 207, 237),
        rgb(224, 190, 172),
    ][game.room];
    panel(out, 14, 98, 212, 108, scene)?;
    out.fill(18, 176, 204, 26, DUST)?;
    for x in [27, 42, 184, 198] {
        out.fill(x, 183, 8, 2, PAPER)?;
    }
    match game.room {
        0 => {
            out.fill(30, 112, 31, 26, PLUM)?;
            out.fill(33, 115, 25, 20, PAPER)?;
            out.fill(44, 115, 3, 20, PEACH)?;
            let lamp = if game.room_actions & 1 != 0 {
                rgb(255, 216, 126)
            } else {
                DUST
            };
            out.fill(174, 135, 5, 37, BROWN)?;
            out.fill(162, 128, 29, 15, lamp)?;
            out.fill(166, 172, 21, 4, BROWN)?;
        }
        1 => {
            out.fill(160, 141, 40, 32, BROWN)?;
            out.fill(156, 137, 48, 7, PAPER)?;
            out.fill(173, 127, 12, 10, PEACH)?;
        }
        2 => {
            out.fill(172, 139, 11, 37, BROWN)?;
            out.fill(154, 119, 47, 30, MINT)?;
            out.fill(163, 125, 8, 7, PEACH)?;
            if game.room_actions & 4 != 0 {
                out.fill(45, 155, 18, 20, PEACH)?;
                out.fill(48, 161, 3, 3, PLUM)?;
                out.fill(57, 161, 3, 3, PLUM)?;
                out.fill(49, 149, 5, 7, MINT)?;
                out.fill(55, 146, 5, 10, MINT)?;
            }
        }
        3 => {
            out.fill(153, 127, 52, 34, PLUM)?;
            out.fill(157, 131, 44, 26, MINT)?;
            label(out, ">_", 165, 138, 2, PLUM)?;
        }
        4 => {
            out.fill(160, 116, 40, 60, PLUM)?;
            out.fill(165, 124, 30, 24, MINT)?;
            label(out, "★", 176, 132, 1, BROWN)?;
            out.fill(166, 153, 28, 6, PEACH)?;
        }
        _ => {
            out.fill(160, 149, 40, 26, BROWN)?;
            out.fill(158, 147, 44, 8, PLUM)?;
            out.fill(177, 153, 6, 7, PEACH)?;
            out.fill(33, 114, 7, 46, DUST)?;
            out.fill(27, 154, 19, 6, BROWN)?;
        }
    }
    let pose = (game.clock / 320 % 3).min(1) as u16;
    out.fill(78, 184, 73, 7, BROWN)?;
    pet(out, game.pet, pose, game.clock % 4_600 < 150, game.message)?;
    if game.hat() {
        let y = 108 + pose * 2;
        out.fill(103, y, 22, 9, PLUM)?;
        out.fill(105, y + 2, 18, 7, MINT)?;
        out.fill(99, y + 8, 30, 4, PLUM)?;
    }
    let caption = match game.message {
        1 => ["НЯМ!", "МУР И ПЕЧЕНЬЕ", "МЁД!", "ГДЕ МОЙ БАНАН?"][game.pet],
        2 => "УБРАЛ ЗА СПИНУ",
        5 => "МОРКОВКА СМОТРИТ",
        6 => "СУНДУК ПОМНИТ ВСЁ",
        9 => "Я УЖЕ СЫТ!",
        _ if game.needs().satiety() == 0 => "ХОЧУ ЕСТЬ!",
        _ if game.clock / 1_000 % 23 >= 20 => [
            "Я ДЕРЕВЯННЫЙ?",
            "Я ТУТ ГЛАВНАЯ",
            "Я НА РЕПЕТИЦИИ",
            "ЭТО МОЯ КРУЖКА!",
        ][game.pet],
        _ => "",
    };
    if !caption.is_empty() {
        out.fill(20, 186, 200, 15, PAPER)?;
        label(out, caption, 25, 190, 1, PLUM)?;
    }
    meter(out, "СЫТ", game.needs().satiety(), 218, PEACH)?;
    meter(out, "ДУХ", game.needs().mood(), 239, MINT)?;
    let actions = [
        "КОРМИТЬ",
        "ИГРЫ",
        "КОМНАТЫ",
        "ПИТОМЕЦ",
        "НАКЛЕЙКИ",
        ROOM_ACTIONS[game.room],
    ];
    for (i, action) in actions.iter().enumerate() {
        let x = 10 + (i % 3) as u16 * 74;
        let y = 259 + (i / 3) as u16 * 22;
        panel(
            out,
            x,
            y,
            70,
            19,
            if i == usize::from(game.selection) {
                PEACH
            } else {
                PAPER
            },
        )?;
        label(out, action, x + 7, y + 6, 1, PLUM)?;
    }
    label(out, "< >  ВЫБОР     ENTER", 15, 305, 1, PLUM)
}

fn pet<D: PixelOutput>(
    out: &mut D,
    kind: usize,
    pose: u16,
    blink: bool,
    message: u8,
) -> Result<(), D::Error> {
    let y = 116 + pose * 2;
    let body = [
        rgb(197, 131, 84),
        PAPER,
        rgb(167, 119, 94),
        rgb(246, 209, 103),
    ][kind];
    if kind == 1 || kind == 2 {
        out.fill(84, y - 5, 16, 18, PLUM)?;
        out.fill(126, y - 5, 16, 18, PLUM)?;
        out.fill(87, y - 2, 10, 14, if kind == 1 { PEACH } else { body })?;
        out.fill(129, y - 2, 10, 14, body)?;
    }
    out.fill(87, y, 52, 60, PLUM)?;
    out.fill(82, y + 6, 62, 47, PLUM)?;
    out.fill(87, y + 7, 52, 45, body)?;
    out.fill(92, y + 4, 42, 50, body)?;
    out.fill(90, y + 54, 14, 10, PLUM)?;
    out.fill(123, y + 54, 14, 10, PLUM)?;
    if kind == 0 {
        out.fill(94, y + 9, 3, 15, PEACH)?;
        out.fill(128, y + 8, 2, 11, BROWN)?;
        out.fill(129, y + 40, 3, 10, BROWN)?;
        out.fill(143, y + 32, 16, 6, BROWN)?;
    } else if kind == 1 {
        out.fill(126, y + 5, 19, 9, PEACH)?;
    } else if kind == 2 {
        out.fill(102, y - 6, 22, 9, PLUM)?;
        out.fill(97, y + 1, 33, 4, PLUM)?;
    } else {
        out.fill(88, y + 18, 50, 3, PLUM)?;
        out.fill(102, y + 18, 24, 20, PLUM)?;
        out.fill(105, y + 21, 18, 14, PAPER)?;
        out.fill(110, y + 24, 7, 8, PLUM)?;
        out.fill(89, y + 46, 48, 9, rgb(136, 166, 205))?;
    }
    for x in if kind == 3 { &[][..] } else { &[98, 122] } {
        let x = *x;
        out.fill(x, y + 24, 6, if blink { 2 } else { 9 }, PLUM)?;
        if !blink {
            out.fill(x + 1, y + 25, 2, 2, PAPER)?;
        }
    }
    let cheek = if message == 2 || message == 9 { 7 } else { 4 };
    out.fill(90, y + 37, 8, cheek, PEACH)?;
    out.fill(128, y + 37, 8, cheek, PEACH)?;
    out.fill(108, y + 39, 10, if message == 1 { 8 } else { 3 }, PLUM)
}

fn meter<D: PixelOutput>(
    out: &mut D,
    title: &str,
    value: u8,
    y: u16,
    color: u16,
) -> Result<(), D::Error> {
    label(out, title, 15, y, 2, PLUM)?;
    out.fill(58, y - 1, 124, 14, DUST)?;
    let fill = 120 * u16::from(value) / 100;
    if fill > 0 {
        out.fill(60, y + 1, fill, 10, color)?;
    }
    number(out, value, 190, y)
}

fn number<D: PixelOutput>(out: &mut D, value: u8, x: u16, y: u16) -> Result<(), D::Error> {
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
        glyph(out, char::from(*byte), x + i as u16 * 12, y, 2, PLUM)?;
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

fn panel<D: PixelOutput>(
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

fn label<D: PixelOutput>(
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

fn glyph<D: PixelOutput>(
    out: &mut D,
    ch: char,
    x: u16,
    y: u16,
    scale: u16,
    color: u16,
) -> Result<(), D::Error> {
    let rows = match ch {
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
        _ => [0; 7],
    };
    for (row, bits) in rows.into_iter().enumerate() {
        for col in 0..5 {
            if bits & (16 >> col) != 0 {
                out.fill(x + col * scale, y + row as u16 * scale, scale, scale, color)?;
            }
        }
    }
    Ok(())
}
