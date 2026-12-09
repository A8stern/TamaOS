use crate::art::{label, PixelOutput};

use super::*;

const LETTERS: &[&str] = &["А", "Б", "В"];
const DESK_FIELDS: &[&str] = &["ИМЯ", "ПУТЬ", "КОД", "ОТПРАВИТЬ"];
const DIGITS: &[&str] = &["0", "1", "2", "3", "4", "5", "6"];
const RETURN: &[&str] = &["ОТПРАВИТЬ"];
const YES_NO: &[&str] = &["НЕТ", "ДА"];
const REPLY_WHEN: &[&str] = &["ВЕЧЕРОМ", "ЗАВТРА", "НИКОГДА"];
const CORRECTION_FIELDS: [&[&str]; 3] = [&["БЕА", "ИЛЬЯ"], &["ПН", "ВТ"], &["ЗАПАД", "ВОСТОК"]];
const COUNTS: &[&str] = &["0", "1", "2", "3", "4", "5"];
const INK: u16 = 0x3968;
const PAPER: u16 = 0xffbd;
const CUE: u16 = 0xfe10;

impl Round {
    pub(super) fn options(&self) -> &'static [&'static str] {
        match (self.id, self.state) {
            (Witness | Habit, _) => LETTERS,
            (_, State::Survey(survey)) => match survey {
                Survey::First => &TRAIT_NAMES,
                Survey::Second(0) => &["ШЕРШАВЫЙ", "С ЗАПАХОМ"],
                Survey::Second(1) => &["ТЁПЛЫЙ", "С ЗАПАХОМ"],
                Survey::Second(_) => &["ТЁПЛЫЙ", "ШЕРШАВЫЙ"],
                Survey::Review(_) => &["НАЗВАТЬ ОБРАЗЕЦ"],
                Survey::Accuse(_) => &["А", "Б", "В", "Г"],
            },
            (Timestamp, _) => &["ВЫЧЕРКНУТЬ 08", "ВЫЧЕРКНУТЬ 11", "ВЫЧЕРКНУТЬ 14"],
            (_, State::Desk(Desk::Study)) => &["НАКРЫТЬ СТОЛ"],
            (_, State::Desk(Desk::Find)) => &["ВЗЯТЬ 1", "ВЗЯТЬ 3", "ВЗЯТЬ 4"],
            (_, State::Desk(Desk::Place(_))) => &["ПОСТАВИТЬ В 2"],
            (_, State::Visitors(Visitors::Study(_))) => {
                &["ГОСТЬ А", "ГОСТЬ Б", "ГОСТЬ В", "ЗАКРЫТЬ"]
            }
            (_, State::Visitors(Visitors::Guess)) => LETTERS,
            (_, State::Type(_)) => &["А", "Б", "АБ", "БА", "ОТМЕНА", "ПЕЧАТЬ"],
            (Grammar, State::Prompt(0)) => &["КРЫСА > ПТИЦА", "ПТИЦА > КРЫСА", "ЛИСА > ПТИЦА"],
            (Grammar, _) => &["ПТИЦА > ЛИСА", "ЛИСА > ПТИЦА", "КРЫСА > ЛИСА"],
            (
                Relay,
                State::Edit(Editor {
                    editing: Some(_), ..
                }),
            ) => LETTERS,
            (Relay, State::Edit(Editor { edits: 3, .. })) => &["ПРОВЕРИТЬ"],
            (Relay, _) => &["НАСТРОИТЬ А", "НАСТРОИТЬ Б", "НАСТРОИТЬ В", "ПРОВЕРИТЬ"],
            (Desks, _) => DESK_FIELDS,
            (Checksum, _) => DIGITS,
            (_, State::Rebuild { column, .. }) => match column {
                0 => &["Л"],
                1 => &["А", "О"],
                2 => &["М"],
                _ => &["П", "Б"],
            },
            (_, State::Compose(Compose::Answer)) => &["ДА", "НЕТ"],
            (_, State::Compose(Compose::Offer(_))) => REPLY_WHEN,
            (_, State::Compose(Compose::Ready { .. })) => RETURN,
            (Ledger, _) => &["1 В СИНИЙ", "2 В СИНИЙ", "3 В СИНИЙ", "2 В КРАСНЫЙ"],
            (Report, _) => &["УЛИКА А", "УЛИКА Б", "УЛИКА В", "УЛИКА Г", "ПОДАТЬ ОТЧЁТ"],
            (Questions, _) => &["КАРТА", "ЧАСЫ", "СПИСОК"],
            (Here, State::Prompt(0)) => &["ЧЕРДАК", "ЗАЛ"],
            (Here, _) => &["ДВЕРЬ", "ОКНО"],
            (Scope, _) => &["ПРАВИЛО А", "ПРАВИЛО Б", "ПРАВИЛО В"],
            (Promises, _) => YES_NO,
            (
                Correction,
                State::Edit(Editor {
                    editing: Some(field),
                    ..
                }),
            ) => CORRECTION_FIELDS[usize::from(field)],
            (Correction, State::Edit(Editor { edits: 2, .. })) => RETURN,
            (Correction, _) => &["ПОЛУЧАТЕЛЬ", "ДЕНЬ", "ВХОД", "ОТПРАВИТЬ"],
            _ => unreachable!("round state must match its ID"),
        }
    }

    pub(in crate::arcade) fn draw<D: PixelOutput>(&self, out: &mut D) -> Result<(), D::Error> {
        out.fill(16, 100, 208, 200, PAPER)?;
        let mut y = 110;
        let mut row = |line: &str| {
            let result = label(out, line, 21, y, 2, INK);
            y += 20;
            result
        };
        self.draw_clues(&mut row)?;
        out.fill(16, 261, 208, 38, INK)?;
        out.fill(18, 263, 204, 34, CUE)?;
        label(
            out,
            self.options()[usize::from(self.focus)],
            21,
            273,
            2,
            INK,
        )
    }

    pub(super) fn draw_clues<E>(
        &self,
        row: &mut impl FnMut(&str) -> Result<(), E>,
    ) -> Result<(), E> {
        let lines: &[&str] = match (self.id, self.state) {
            (Witness, _) => &[
                "А: ХОЗЯИН Б",
                "Б: ХОЗЯИН А",
                "В: ХОЗЯИН НЕ А",
                "",
                "НАЗОВИ ХОЗЯИНА",
            ],
            (_, State::Survey(survey)) => {
                for clue in [
                    "ТЕПЛО ГРУБ ЗАПАХ",
                    "А: 1    1    1",
                    "Б: 1    0    1",
                    "В: 0    1    1",
                    "Г: 0    0    1",
                ] {
                    row(clue)?;
                }
                for trait_id in survey.tests() {
                    let index = usize::from(*trait_id);
                    row([
                        ["ТЕПЛО: НЕТ", "ТЕПЛО: ДА"],
                        ["ГРУБ: НЕТ", "ГРУБ: ДА"],
                        ["ЗАПАХ: НЕТ", "ЗАПАХ: ДА"],
                    ][index][usize::from(SAMPLES[1][index])])?;
                }
                return Ok(());
            }
            (Timestamp, _) => &[
                "ДЕПО 08",
                "ДОК 11",
                "ПИРС 14",
                "",
                "ДЕПО ДОК: 4",
                "ДОК ПИРС: 4",
                "ДЕПО ПИРС: 5",
            ],
            (_, State::Desk(Desk::Study)) => &["1 КРУЖКА", "2 КЛЮЧ", "3 ШАПКА", "4 ПУСТО"],
            (_, State::Desk(Desk::Find)) => &[
                "1 КРУЖКА",
                "2 ПУСТО",
                "3 ШАПКА",
                "4 КЛЮЧ",
                "",
                "ВЫБЕРИ ПРЕДМЕТ",
            ],
            (_, State::Desk(Desk::Place(source))) => &[
                ["ВЗЯТА КРУЖКА", "", "ВЗЯТА ШАПКА", "ВЗЯТ КЛЮЧ"][usize::from(source)],
                "2 ПУСТО",
                "КУДА ВЕРНУТЬ?",
            ],
            (_, State::Visitors(Visitors::Study(guest))) => &[
                "ПРОЧТИ 3 АНКЕТЫ",
                "",
                ["ГОСТЬ А", "ГОСТЬ Б", "ГОСТЬ В"][usize::from(guest)],
                ["ЧАЙ", "ЧАЙ", "СОК"][usize::from(guest)],
                ["САПОГИ", "КЕПКА", "КЕПКА"][usize::from(guest)],
            ],
            (_, State::Visitors(Visitors::Guess)) => &["КОМУ ЖЕТОН?", "ПЬЁТ ЧАЙ", "НОСИТ КЕПКУ"],
            (_, State::Type(state)) => {
                row("ЦЕЛЬ: АБАБА")?;
                row("В НАБОРЕ БЛОКОВ:")?;
                row(COUNTS[usize::from(state.count)])?;
                for block in state.blocks() {
                    row(self.options()[usize::from(*block)])?;
                }
                return row(if state.rejected {
                    "БЛОК НЕ ПОДХОДИТ"
                } else {
                    "СОБЕРИ ДО ПЕЧАТИ"
                });
            }
            (Grammar, State::Prompt(prompt)) => &[
                "КИ МУ: ПТИЦА ЛИСУ",
                "МУ ТА: ЛИСА КРЫСУ",
                "ПЕРВЫЙ ВИДИТ",
                "ВТОРОГО",
                "",
                ["1: ТА КИ", "2: МУ КИ"][usize::from(prompt)],
            ],
            (
                Relay,
                State::Edit(Editor {
                    fields: [a, b, c],
                    edits,
                    editing,
                }),
            ) => &[
                "АБ ДОЛЖНО ДАТЬ БВ",
                "ВА ДОЛЖНО ДАТЬ АБ",
                [
                    if a == b || b == c || c == a {
                        "ПОВТОР НА ВЫХОДЕ"
                    } else {
                        "ТАБЛИЦА ЗАМЕН"
                    },
                    "ЧЕМ ЗАМЕНИТЬ А?",
                    "ЧЕМ ЗАМЕНИТЬ Б?",
                    "ЧЕМ ЗАМЕНИТЬ В?",
                ][editing.map_or(0, |field| usize::from(field) + 1)],
                ["А > А", "А > Б", "А > В"][usize::from(a)],
                ["Б > А", "Б > Б", "Б > В"][usize::from(b)],
                ["В > А", "В > Б", "В > В"][usize::from(c)],
                [
                    "ПРАВКИ 0 ИЗ 3",
                    "ПРАВКИ 1 ИЗ 3",
                    "ПРАВКИ 2 ИЗ 3",
                    "ПРАВКИ 3 ИЗ 3",
                ][usize::from(edits)],
            ],
            (_, State::Disclosure { recipient, fields }) => {
                for line in [
                    ["ОКНО 1: ИМЯ, ПУТЬ", "ОКНО 2: ОДИН КОД"][usize::from(recipient)],
                    ["КОД ЗАПРЕЩЁН", "ИМЯ И ПУТЬ НЕЛЬЗЯ"][usize::from(recipient)],
                    "",
                    "В ПИСЬМЕ:",
                ] {
                    row(line)?;
                }
                for (i, field) in DESK_FIELDS[..3].iter().enumerate() {
                    if fields & (1 << i) != 0 {
                        row(field)?;
                    }
                }
                return Ok(());
            }
            (Checksum, _) => &[
                "2  ?  4",
                "ОСТАТОК: 3",
                "СЛОЖИ 3 ЧИСЛА",
                "ОСТАТОК ОТ",
                "ДЕЛЕНИЯ НА 7",
            ],
            (_, State::Rebuild { column, .. }) => {
                for clue in [
                    "СМОТРИ ПО БУКВАМ",
                    "2 РАВНЫЕ ВЕРНЫ",
                    "Л А М П",
                    "Л О М П",
                    "Л А М Б",
                    "ПОЗИЦИЯ:",
                ] {
                    row(clue)?;
                }
                row(COUNTS[usize::from(column) + 1])?;
                return Ok(());
            }
            (_, State::Compose(reply)) => &[
                "ПРИНЯТЬ ВЕЧЕРОМ?",
                "ОТКРЫТО ДО 12",
                "ПРИЁМ ЗАВТРА",
                "ДАЙ РАННИЙ СРОК",
                "",
                match reply {
                    Compose::Answer => "ОТВЕТЬ ДА ИЛИ НЕТ",
                    Compose::Offer(_) => "ВЫБЕРИ СРОК",
                    Compose::Ready { answer, .. } => ["ДА", "НЕТ"][usize::from(answer)],
                },
                match reply {
                    Compose::Ready { when, .. } => REPLY_WHEN[usize::from(when)],
                    _ => "",
                },
            ],
            (Ledger, _) => &[
                "ДО: КРАСН 6 СИН 2",
                "В СИНИЙ ПРИШЛА 1",
                "ЗАТЕМ ПЕРЕВОД ИЗ",
                "КРАСН В СИНИЙ",
                "ПОСЛЕ: 4 И 5",
                "СКОЛЬКО ПЕРЕВЕЛИ?",
            ],
            (_, State::Evidence(selected)) => {
                for (index, clues) in [
                    ["А: ПРЕДМЕТ", "> А: ПРЕДМЕТ"],
                    ["Б: ВЕЩЬ И МЕСТО", "> Б: ВЕЩЬ И МЕСТО"],
                    ["В: ВРЕМЯ", "> В: ВРЕМЯ"],
                    ["Г: МЕСТО", "> Г: МЕСТО"],
                ]
                .into_iter()
                .enumerate()
                {
                    row(clues[usize::from(selected & (1 << index) != 0)])?;
                }
                row("ВЫБРАНО УЛИК:")?;
                row(COUNTS[selected.count_ones() as usize])?;
                return Ok(());
            }
            (Habit, State::Decisions { prompt, .. }) => &[
                "А: ГЛАГОЛ И !",
                "Б: СУЩ И !",
                "В: ГЛАГОЛ И .",
                "",
                ["ВОРОТА ЗАКРЫТЫ!", "ОСМОТРИ ВОРОТА."][usize::from(prompt)],
                ["ВОРОТА: СУЩ", "ОСМОТРИ: ГЛАГОЛ"][usize::from(prompt)],
            ],
            (Questions, State::Prompt(prompt)) => &[
                "КАРТА: ГДЕ",
                "ЧАСЫ: КОГДА",
                "СПИСОК: КТО",
                ["", "КАРТА: У ВОРОТ", "ЧАСЫ: В ПОЛДЕНЬ"][usize::from(prompt)],
                ["ЛИН В ПОЛДЕНЬ", "ЛИН У ВОРОТ", "У ВОРОТ В ПОЛДЕНЬ"][usize::from(prompt)],
                ["ГДЕ?", "КОГДА?", "КТО?"][usize::from(prompt)],
            ],
            (Here, State::Prompt(prompt)) => &[
                "А НА ЧЕРДАКЕ",
                "А ЛИЦОМ К ДВЕРИ",
                "Б В ЗАЛЕ",
                "Б СМОТРИТ НА ОКНО",
                "ОКНО НАПРОТИВ",
                "ДВЕРИ",
                ["А: ВСТРЕТИМСЯ ТУТ", "Б: ЧТО ЗА СПИНОЙ?"][usize::from(prompt)],
            ],
            (Scope, _) => &[
                "М МОКРЫЙ",
                "К КРАСНЫЙ",
                "В ВЫСОКИЙ",
                "ЯЩИКИ: 1 В, 2 М К",
                "ЯЩИК 3: М",
                ["СНАЧАЛА М И К", "СНАЧАЛА К ИЛИ В", "М ИЛИ К ИЛИ В"][usize::from(self.focus)],
                ["ПОТОМ ИЛИ В", "ПОТОМ И М", ""][usize::from(self.focus)],
            ],
            (Promises, State::Decisions { prompt, .. }) => &[
                "ДОЖДЬ ИДЁТ",
                "ВОРОТА ЗАКРЫТЫ",
                "",
                ["ТЕНТ ЕСЛИ ДОЖДЬ И", "ЛАМПУ ЕСЛИ"][usize::from(prompt)],
                ["ВОРОТА ОТКРЫТЫ", "ВОРОТА НЕ ОТКРЫТЫ"][usize::from(prompt)],
                "",
                "НУЖНО НЕСТИ?",
            ],
            (
                Correction,
                State::Edit(Editor {
                    fields: [a, b, c],
                    edits,
                    ..
                }),
            ) => &[
                "ЗАБЕРЁТ ИЛЬЯ",
                "НА ДЕНЬ ПОЗЖЕ",
                "",
                CORRECTION_FIELDS[0][usize::from(a)],
                CORRECTION_FIELDS[1][usize::from(b)],
                CORRECTION_FIELDS[2][usize::from(c)],
                ["ПРАВКИ 0 ИЗ 2", "ПРАВКИ 1 ИЗ 2", "ПРАВКИ 2 ИЗ 2"][usize::from(edits)],
            ],
            _ => unreachable!("round state must match its ID"),
        };
        for line in lines {
            row(line)?;
        }
        Ok(())
    }
}
