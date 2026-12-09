use crate::art::{label, number, panel, PixelOutput};

use super::rules::{festival_minimum, shield_pulse, socket_change, treaty_demand};
use super::{Round, Rules};

const INK: u16 = 0x3968;
const PAPER: u16 = 0xffdc;
const SELECTED: u16 = 0xbef8;
const DISABLED: u16 = 0xe6d9;
const MUTED: u16 = 0x736d;
const POSTS: [&str; 4] = ["А", "Б", "В", "Г"];
const LANES: [&str; 2] = ["ВНУТРИ", "СНАРУЖИ"];

pub(super) fn round<D: PixelOutput>(round: &Round, out: &mut D) -> Result<(), D::Error> {
    if round.done {
        return Ok(());
    }

    panel(out, 16, 100, 208, 98, PAPER)?;
    stats(out, 105, "ХОДОВ", &[round.rules.limit() - round.turn])?;
    let choice = usize::from(round.focus);
    readings(round, out)?;

    for (index, action) in round.rules.actions().iter().enumerate() {
        let enabled = round.rules.legal(index as u8, round.turn);
        let selected = choice == index;
        let x = 16 + (index as u16 % 2) * 106;
        let y = 204 + (index as u16 / 2) * 24;
        let color = if selected {
            SELECTED
        } else if enabled {
            PAPER
        } else {
            DISABLED
        };
        panel(out, x, y, 102, 20, color)?;
        if selected {
            label(out, ">", x + 5, y + 6, 1, INK)?;
        }
        let scale = if action.chars().count() <= 7 { 2 } else { 1 };
        let label_y = if scale == 2 { y + 3 } else { y + 6 };
        label(
            out,
            action,
            x + 14,
            label_y,
            scale,
            if enabled { INK } else { MUTED },
        )?;
    }
    Ok(())
}

fn readings<D: PixelOutput>(round: &Round, out: &mut D) -> Result<(), D::Error> {
    let choice = round.focus;
    let turn = round.turn;
    match round.rules {
        Rules::Customs { guard, delivered } => {
            words(out, 124, "СТРАЖ", POSTS[usize::from(guard)])?;
            stats(out, 143, "ДОСТАВЛЕНО", &[delivered.count_ones() as u8])?;
            words(
                out,
                162,
                "ВЫБОР",
                if choice == guard {
                    "ПЕРЕХВАТ"
                } else {
                    "ПРОХОД"
                },
            )?;
            words(out, 181, "ПРОХОД", "СТРАЖ ИДЁТ ДАЛЬШЕ")
        }
        Rules::Echo {
            guard,
            opening,
            touches,
        } => {
            stats(out, 124, "ОЧКИ", &[touches])?;
            words(out, 143, "ЗАЩИТА", if guard == 0 { "НИЗ" } else { "ВЕРХ" })?;
            if choice == 2 {
                words(out, 162, "ОБМАН", "МЕНЯЕТ ЗАЩИТУ")?;
                words(out, 181, "СЛЕДОМ", "ВЕРНЫЙ УДАР 2")
            } else {
                stats(
                    out,
                    162,
                    "ВЫБОР ДАСТ",
                    &[if choice == guard {
                        0
                    } else {
                        1 + u8::from(opening)
                    }],
                )
            }
        }
        Rules::Lantern {
            taken,
            ours,
            theirs,
        } => {
            stats(out, 124, "ВЫ      ВРАГ", &[ours, theirs])?;
            stats(out, 143, "А Б В Г", &[5, 4, 3, 1])?;
            let reply = (1..=3)
                .map(|offset| (choice + offset) % 4)
                .find(|reply| taken & (1 << reply) == 0);
            words(
                out,
                162,
                "ОТВЕТ ВРАГА",
                reply.map_or("", |index| POSTS[usize::from(index)]),
            )
        }
        Rules::Jury {
            victories, votes, ..
        } => {
            stats(out, 124, "ПОБЕД", &[victories])?;
            let strict = if choice == 1 { 5 } else { 2 };
            let unsure = if choice == 2 { 6 } else { 3 };
            stats(out, 143, "ШАНСЫ ИЗ 6", &[strict, unsure, 4])?;
            if let Some(last) = votes {
                stats(out, 162, "БЫЛО ГОЛОСОВ", &[last])?;
            }
            words(out, 181, "", "УГОВОР ТРАТИТСЯ")
        }
        Rules::Wake { distance, wake, .. } => {
            stats(out, 124, "ДО БЕРЕГА", &[distance])?;
            stats(out, 143, "СЛЕД", &[wake])?;
            let effect = match choice {
                0 if wake >= 1 => "ПАТРУЛЬ ОТБРОСИТ",
                0 => "ШАГ И СЛЕД",
                1 => "СБРОСИТЬ СЛЕД",
                _ => "ШАГ БЕЗ ПАТРУЛЯ",
            };
            words(out, 162, "", effect)
        }
        Rules::Pigeon { health, target } => {
            stats(out, 124, "А Б В", &health)?;
            words(out, 143, "КЛЮНЕТ", POSTS[usize::from(target)])?;
            words(out, 162, "", "ЩИТ СДВИНЕТ ЦЕЛЬ")?;
            words(out, 181, "", "ВОДА ЛЕЧИТ ДО 2")
        }
        Rules::Shield {
            health,
            charge,
            reflected,
            ..
        } => {
            stats(out, 124, "ОТРАЖЕНО", &[reflected])?;
            stats(out, 143, "ЩИТ      ЗАРЯД", &[health, charge])?;
            let pulse = shield_pulse(turn);
            stats(out, 162, "ЛЕТИТ", &[pulse])?;
            match choice {
                0 => words(out, 181, "", "ТРАТИТ 1 ЗАРЯД"),
                1 => stats(out, 181, "ПОТЕРЯ ЩИТА", &[pulse - 1]),
                _ => words(out, 181, "", "УКЛОН РАЗ ЗА ИГРУ"),
            }
        }
        Rules::Festival {
            tickets,
            permits,
            rival_bid,
        } => {
            stats(out, 124, "ЖЕТОНЫ   МЕСТА", &[tickets, permits])?;
            let minimum = festival_minimum(turn);
            stats(out, 143, "ВОЗМОЖНЫЙ ТОРГ", &[minimum, minimum + 1])?;
            if let Some(last) = rival_bid {
                stats(out, 162, "ПРЕЖНЯЯ СТАВКА", &[last])?;
            }
            words(out, 181, "", "НИЧЬЯ БЕЗ МЕСТА")
        }
        Rules::Marble { bank, loose, face } => {
            stats(out, 124, "В БАНКЕ", &[bank])?;
            stats(out, 143, "НА РУКАХ", &[loose])?;
            if choice == 0 {
                words(out, 162, "", "ПЕРЕНЕСТИ В БАНК")?;
            } else {
                stats(out, 162, "ШАНС ИЗ 6", &[5 - choice])?;
            }
            if let Some(last) = face {
                stats(out, 181, "ВЫПАЛО", &[last])?;
            }
            Ok(())
        }
        Rules::Fault {
            samples,
            stress,
            face,
        } => {
            stats(out, 124, "ПРОБЫ", &[samples])?;
            stats(out, 143, "РИСК ИЗ 6", &[stress + 1])?;
            if let Some(last) = face {
                stats(out, 162, "ВЫПАЛО", &[last])?;
            }
            words(
                out,
                181,
                "",
                if choice == 0 {
                    "УДАЧА ДАСТ 2"
                } else {
                    "ВОЗВРАТ С ПРОБАМИ"
                },
            )
        }
        Rules::Bubble {
            a,
            b,
            blank,
            held,
            last,
            ..
        } => {
            stats(out, 124, "В МЕШКЕ А Б ПУСТО", &[a, b, u8::from(blank)])?;
            let hand = ["ПУСТО", "А", "Б", "А Б"][usize::from(held)];
            words(out, 143, "НА РУКАХ", hand)?;
            if let Some(last) = last {
                words(out, 162, "ДОСТАЛИ", ["ПУСТО", "А", "Б"][usize::from(last)])?;
            }
            words(out, 181, "", "БРАК СМОЕТ МАРКИ")
        }
        Rules::Capstan { knot, grip } => {
            let side = if knot < 0 {
                "УЗЕЛ К ВРАГУ"
            } else {
                "УЗЕЛ К ТЕБЕ"
            };
            stats(out, 124, side, &[knot.unsigned_abs()])?;
            stats(out, 143, "ХВАТКА ВРАГА", &[grip])?;
            words(
                out,
                162,
                "",
                match choice {
                    0 => "ТЯГА 2 МИНУС ХВАТКА",
                    1 => "УПОР ОСЛАБИТ ВРАГА",
                    _ => "УСТУПИ 1, СБРОС ХВАТКИ",
                },
            )
        }
        Rules::Socket { charge } => {
            stats(out, 124, "А Б", &charge)?;
            words(out, 143, "", "ВРАГ СНИМЕТ С ПОЛНОЙ")?;
            words(out, 162, "", "ПРИ НИЧЬЕ СНИМЕТ С А")?;
            let effect = if choice < 2 {
                "ДОБАВИТ"
            } else {
                "ПЕРЕНЕСЁТ"
            };
            stats(out, 181, effect, &[socket_change(charge, choice)])
        }
        Rules::Glass {
            distance, cracks, ..
        } => {
            stats(out, 124, "ОСТАЛОСЬ СИН  ЖЁЛ", &distance)?;
            stats(out, 143, "ТРЕЩИНЫ", &[cracks])?;
            if choice < 2 {
                words(out, 162, "", "ШАГ ДАСТ ТРЕЩИНУ")
            } else {
                stats(out, 162, "ЗАДЕЛАЕТ", &[cracks.min(2)])
            }
        }
        Rules::Courier { ours, theirs, lane } => {
            stats(out, 124, "ВЫ      ВРАГ", &[ours, theirs])?;
            words(out, 143, "ВАШ РЯД", LANES[usize::from(lane)])?;
            let rival = turn % 2;
            words(out, 162, "РЯД ВРАГА", LANES[usize::from(rival)])?;
            let distance = if choice == 2 {
                2
            } else if (lane == rival) == (choice == 1) {
                3
            } else {
                1
            };
            stats(out, 181, "ВЫБОР ДАСТ", &[distance])
        }
        Rules::LastLantern { left, .. } => {
            stats(out, 124, "ФОНАРЕЙ", &[left])?;
            let remainder = left - choice - 1;
            if remainder == 0 {
                words(out, 143, "", "ТЫ ВОЗЬМЁШЬ ПОСЛЕДНИЙ")
            } else {
                stats(
                    out,
                    143,
                    "ВРАГ ВОЗЬМЁТ",
                    &[if remainder >= 3 { 2 } else { 1 }],
                )
            }
        }
        Rules::Orchard {
            ripe,
            bruises,
            odds,
            face,
        } => {
            stats(out, 124, "ПЛОДЫ     УШИБЫ", &[ripe, bruises])?;
            stats(out, 143, "ШАНС ИЗ 6", &[odds])?;
            if let Some(last) = face {
                stats(out, 162, "ВЫПАЛО", &[last])?;
            }
            words(
                out,
                181,
                "",
                match choice {
                    0 => "УДАЧА ДАСТ 2 ПЛОДА",
                    1 => "ПЛОД ДАСТ ДО 2 ШАНСОВ",
                    _ => "СНИМЕТ 1 УШИБ",
                },
            )
        }
        Rules::Border {
            markers,
            challenged,
        } => {
            stats(out, 124, "А Б В", &markers)?;
            words(
                out,
                143,
                "ВРАГ",
                if turn.is_multiple_of(2) {
                    "АТАКУЕТ"
                } else {
                    "ОТДЫХАЕТ"
                },
            )?;
            words(out, 162, "", "ИЩЕТ 1 МЕТКУ ПО КРУГУ")?;
            if let Some(last) = challenged {
                words(out, 181, "ПОСЛЕДНЯЯ АТАКА", POSTS[usize::from(last)])?;
            }
            Ok(())
        }
        Rules::Treaty {
            tokens,
            demand,
            signed,
        } => {
            stats(out, 124, "ЖЕТОНЫ   ПОДПИСИ", &[tokens, signed])?;
            stats(out, 143, "ПРОСИТ", &[demand])?;
            let answer = if choice >= demand {
                "ПОДПИШЕТ"
            } else {
                "ОТКАЖЕТ"
            };
            words(out, 162, "", answer)?;
            stats(out, 181, "ПОТОМ ЗАПРОСИТ", &[treaty_demand(demand, choice)])
        }
        Rules::Salvage {
            theirs, next, wins, ..
        } => {
            stats(out, 124, "ПОБЕД", &[wins])?;
            stats(out, 143, "СИЛА ВРАГА", &[next * 2 + 1])?;
            let enemy_tools = rival_tools(theirs);
            stats(out, 162, "ОСТАТОК ВРАГА", &enemy_tools)?;
            words(out, 181, "", "ПРОИГРАВ, БЕРЁТ СЛАБОЕ")
        }
    }
}

fn rival_tools(tools: u8) -> [u8; 3] {
    [
        u8::from(tools & 1 != 0),
        if tools & 2 != 0 { 3 } else { 0 },
        if tools & 4 != 0 { 5 } else { 0 },
    ]
}

fn stats<D: PixelOutput>(out: &mut D, y: u16, title: &str, values: &[u8]) -> Result<(), D::Error> {
    let first = 214 - values.len() as u16 * 22;
    let scale = if title.chars().count() * 12 + 30 <= usize::from(first) {
        2
    } else {
        1
    };
    label(
        out,
        title,
        24,
        y + if scale == 2 { 0 } else { 3 },
        scale,
        INK,
    )?;
    for (index, &value) in values.iter().enumerate() {
        number(out, value, first + index as u16 * 22, y)?;
    }
    Ok(())
}

fn words<D: PixelOutput>(out: &mut D, y: u16, title: &str, value: &str) -> Result<(), D::Error> {
    let count = title.chars().count() + value.chars().count();
    let scale = if count * 12 + 8 <= 190 { 2 } else { 1 };
    let y = y + if scale == 2 { 0 } else { 3 };
    label(out, title, 24, y, scale, INK)?;
    let right = 214 - value.chars().count() as u16 * 6 * scale;
    label(
        out,
        value,
        if title.is_empty() { 24 } else { right },
        y,
        scale,
        INK,
    )
}
