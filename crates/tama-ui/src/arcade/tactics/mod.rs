mod draw;
mod rules;
#[cfg(test)]
mod tests;

use super::{Entry, Input, Outcome};
use crate::art::PixelOutput;
use rules::Rules;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Id {
    Customs,
    Echo,
    Lantern,
    Jury,
    Wake,
    Pigeon,
    Shield,
    Festival,
    Marble,
    Fault,
    Bubble,
    Capstan,
    Socket,
    Glass,
    Courier,
    LastLantern,
    Orchard,
    Border,
    Treaty,
    Salvage,
}

pub(super) static GAMES: &[Entry<Id>] = &[
    Entry {
        id: Id::Customs,
        title: "ТРИ ТАЙНИКА",
        objective: &["ПРОНЕСИ 3 ПИСЬМА", "МИМО СТРАЖА"],
    },
    Entry {
        id: Id::Echo,
        title: "ЭХО ДУЭЛИ",
        objective: &["НАБЕРИ 3 ОЧКА", "БЕЙ МИМО ЗАЩИТЫ"],
    },
    Entry {
        id: Id::Lantern,
        title: "СПОР ФОНАРЕЙ",
        objective: &["НАБЕРИ БОЛЬШЕ", "ОЧКОВ ЧЕМ ВРАГ"],
    },
    Entry {
        id: Id::Jury,
        title: "КАЧЕЛИ ЖЮРИ",
        objective: &["ВЫИГРАЙ 2 ОПРОСА", "НУЖНО 2 ГОЛОСА"],
    },
    Entry {
        id: Id::Wake,
        title: "ОХОТА НА СЛЕД",
        objective: &["ДОПЛЫВИ ДО БЕРЕГА", "НЕ ШУМИ ДВАЖДЫ"],
    },
    Entry {
        id: Id::Pigeon,
        title: "ГОЛУБЬ НА КРЫШЕ",
        objective: &["СПАСИ 2 РАСТЕНИЯ", "ПОСЛЕ 4 КЛЕВКОВ"],
    },
    Entry {
        id: Id::Shield,
        title: "ЗАЁМНЫЙ ЩИТ",
        objective: &["ОТРАЗИ 6 ЕДИНИЦ", "СОХРАНИ ЩИТ"],
    },
    Entry {
        id: Id::Festival,
        title: "ТОРГ ЗА МЕСТО",
        objective: &["ВЫИГРАЙ 2 МЕСТА", "СТАВКА ТРАТИТСЯ"],
    },
    Entry {
        id: Id::Marble,
        title: "ДОЖДЬ ИЗ ШАРОВ",
        objective: &["СОХРАНИ 6 ОЧКОВ", "ПРОМАХ СБРОСИТ"],
    },
    Entry {
        id: Id::Fault,
        title: "ПРОБЫ И РАЗЛОМ",
        objective: &["ВЕРНИСЬ С 4", "ПРОБАМИ"],
    },
    Entry {
        id: Id::Bubble,
        title: "МОКРЫЙ АРХИВ",
        objective: &["СОБЕРИ ПАРУ МАРОК", "БРАК СМОЕТ МАРКИ"],
    },
    Entry {
        id: Id::Capstan,
        title: "СПОР ЗА КАНАТ",
        objective: &["ТЯНИ УЗЕЛ НА 2", "ОСЛАБЛЯЙ ХВАТКУ"],
    },
    Entry {
        id: Id::Socket,
        title: "ОСАДА РОЗЕТОК",
        objective: &["НАКОПИ 4 ЗАРЯДА", "ЗАЩИТИ ПОЛНУЮ"],
    },
    Entry {
        id: Id::Glass,
        title: "ХРУПКИЙ МОСТ",
        objective: &["ПРОВЕДИ ОБОИХ", "3 ТРЕЩИНЫ РУШАТ"],
    },
    Entry {
        id: Id::Courier,
        title: "ГОНКА КУРЬЕРОВ",
        objective: &["ДОЙДИ ДО 7 ПЕРВЫМ", "НИЧЬЯ ПРОИГРЫШ"],
    },
    Entry {
        id: Id::LastLantern,
        title: "ПОСЛЕДНИЙ СВЕТ",
        objective: &["ПОСЛЕДНИЙ ФОНАРЬ", "ДОЛЖЕН ВЗЯТЬ ВРАГ"],
    },
    Entry {
        id: Id::Orchard,
        title: "САД ШАНСОВ",
        objective: &["СОБЕРИ 4 ПЛОДА", "ДВА УШИБА ГУБЯТ"],
    },
    Entry {
        id: Id::Border,
        title: "СПОРНАЯ ГРАНИЦА",
        objective: &["УДЕРЖИ 2 ПОСТА", "ПОСЛЕ 4 ХОДОВ"],
    },
    Entry {
        id: Id::Treaty,
        title: "СТОЛ ДОГОВОРОВ",
        objective: &["ДОБУДЬ 3 ПОДПИСИ", "У ТЕБЯ 5 ЖЕТОНОВ"],
    },
    Entry {
        id: Id::Salvage,
        title: "ТУРНИР МАСТЕРОВ",
        objective: &["ВЫИГРАЙ 2 РАУНДА", "ОБЫГРАЙ СОПЕРНИКА"],
    },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Round {
    rules: Rules,
    random: u32,
    turn: u8,
    focus: u8,
    done: bool,
}

impl Round {
    pub(super) fn start(id: Id, seed: u32) -> Self {
        Self {
            rules: Rules::new(id),
            random: seed.max(1),
            turn: 0,
            focus: 0,
            done: false,
        }
    }

    pub(super) fn step(&mut self, input: Input) -> Option<Outcome> {
        if self.done {
            return None;
        }
        let count = self.rules.actions().len() as u8;
        match input {
            Input::Left | Input::Right => {
                let direction = if matches!(input, Input::Left) {
                    count - 1
                } else {
                    1
                };
                loop {
                    self.focus = (self.focus + direction) % count;
                    if self.rules.legal(self.focus, self.turn) {
                        break;
                    }
                }
            }
            Input::Confirm => {
                let result = self.rules.apply(self.focus, self.turn, &mut self.random);
                self.turn += 1;
                if let Some(won) =
                    result.or_else(|| (self.turn == self.rules.limit()).then_some(false))
                {
                    self.done = true;
                    return Some(Outcome {
                        won,
                        score: self.rules.score(),
                    });
                }
                if !self.rules.legal(self.focus, self.turn) {
                    if let Some(first) =
                        (0..count).find(|&action| self.rules.legal(action, self.turn))
                    {
                        self.focus = first;
                    }
                }
            }
            Input::Tick(_) => {}
        }
        None
    }

    pub(super) fn visible(self) -> Self {
        Self { random: 1, ..self }
    }

    pub(super) fn draw<D: PixelOutput>(&self, out: &mut D) -> Result<(), D::Error> {
        draw::round(self, out)
    }
}
