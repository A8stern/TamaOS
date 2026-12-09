mod view;

#[cfg(test)]
mod tests;

use super::{Entry, Input, Outcome};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Id {
    Witness,
    Specimen,
    Timestamp,
    Snapshot,
    Badge,
    Proof,
    Grammar,
    Relay,
    Desks,
    Checksum,
    Copies,
    Reply,
    Ledger,
    Report,
    Habit,
    Questions,
    Here,
    Scope,
    Promises,
    Correction,
}

use Id::*;

pub(super) static GAMES: &[Entry<Id>] = &[
    Entry {
        id: Witness,
        title: "ТРИ СВИДЕТЕЛЯ",
        objective: &["НАЙДИ ХОЗЯИНА", "ОДИН СОЛГАЛ"],
    },
    Entry {
        id: Specimen,
        title: "ТАЙНЫЙ ОБРАЗЕЦ",
        objective: &["ПРОВЕРЬ 2 ТЕСТА", "НАЗОВИ ОБРАЗЕЦ"],
    },
    Entry {
        id: Timestamp,
        title: "ЛОЖНЫЙ ШТАМП",
        objective: &["ВЫЧЕРКНИ ЛОЖНУЮ", "ЗАПИСЬ О ВРЕМЕНИ"],
    },
    Entry {
        id: Snapshot,
        title: "СНИМОК СТОЛА",
        objective: &["ЗАПОМНИ ПРЕДМЕТЫ", "ВЕРНИ ОДИН НАЗАД"],
    },
    Entry {
        id: Badge,
        title: "ЧЕЙ ЖЕТОН",
        objective: &["ИЗУЧИ ПОСЕТИТЕЛЕЙ", "ВЕРНИ ЖЕТОН"],
    },
    Entry {
        id: Proof,
        title: "НАБОРЩИК",
        objective: &["НАПЕЧАТАЙ СТРОКУ", "НЕ БОЛЕЕ 3 БЛОКОВ"],
    },
    Entry {
        id: Grammar,
        title: "ЯЗЫК СИГНАЛОВ",
        objective: &["ИЗУЧИ 2 ПРИМЕРА", "ПЕРЕВЕДИ СИГНАЛЫ"],
    },
    Entry {
        id: Relay,
        title: "НАСТРОЙКА РЕЛЕ",
        objective: &["ЗАМЕНИ БУКВЫ", "ПРОВЕРЬ 2 СИГНАЛА"],
    },
    Entry {
        id: Desks,
        title: "ДВА ОКНА",
        objective: &["ОТПРАВЬ ТОЛЬКО", "НУЖНЫЕ ДАННЫЕ"],
    },
    Entry {
        id: Checksum,
        title: "ПРОПАВШЕЕ ЧИСЛО",
        objective: &["НАЙДИ ЧИСЛО ПО", "ОСТАТКУ ОТ СУММЫ"],
    },
    Entry {
        id: Copies,
        title: "ТРИ КОПИИ",
        objective: &["СРАВНИ 3 КОПИИ", "ВОССТАНОВИ СЛОВО"],
    },
    Entry {
        id: Reply,
        title: "ОТВЕТ ДЕЖУРНОГО",
        objective: &["ОТВЕТЬ НА ВОПРОС", "ПРЕДЛОЖИ СРОК"],
    },
    Entry {
        id: Ledger,
        title: "ПРОПУСК В КНИГЕ",
        objective: &["СВЕРЬ ОСТАТКИ", "НАЙДИ ПЕРЕВОД"],
    },
    Entry {
        id: Report,
        title: "СБОР УЛИК",
        objective: &["ДОКАЖИ 3 ТЕЗИСА", "НЕ БОЛЕЕ 2 УЛИК"],
    },
    Entry {
        id: Habit,
        title: "ЧЕЙ ПОЧЕРК",
        objective: &["ИЗУЧИ СТИЛИ", "НАЗОВИ АВТОРОВ"],
    },
    Entry {
        id: Questions,
        title: "КУДА СПРОСИТЬ",
        objective: &["НАЙДИ НУЖНОЕ ОКНО", "ДЛЯ ТРЁХ ЗАПИСОК"],
    },
    Entry {
        id: Here,
        title: "ЧЬЁ ЗДЕСЬ",
        objective: &["СМОТРИ ГЛАЗАМИ", "АВТОРА ЗАПИСКИ"],
    },
    Entry {
        id: Scope,
        title: "СКОБКИ В ПРАВИЛЕ",
        objective: &["РАССТАВЬ СКОБКИ", "НУЖНЫ ЯЩИКИ 1 И 2"],
    },
    Entry {
        id: Promises,
        title: "ДВА ОБЕЩАНИЯ",
        objective: &["ПРОВЕРЬ УСЛОВИЯ", "ЧТО НУЖНО НЕСТИ"],
    },
    Entry {
        id: Correction,
        title: "ПРАВКА ЗАПИСКИ",
        objective: &["ВНЕСИ 2 ПРАВКИ", "ОТПРАВЬ ЗАПИСКУ"],
    },
];

const TRAIT_NAMES: [&str; 3] = ["ТЁПЛЫЙ", "ШЕРШАВЫЙ", "С ЗАПАХОМ"];
const SAMPLES: [[bool; 3]; 4] = [
    [true, true, true],
    [true, false, true],
    [false, true, true],
    [false, false, true],
];
const PROOF_WORD: &[u8] = b"ABABA";
const BLOCKS: [&[u8]; 4] = [b"A", b"B", b"AB", b"BA"];
const COPY_WORDS: [[u8; 4]; 3] = [*b"LAMP", *b"LOMP", *b"LAMB"];
const COVERAGE: [u8; 4] = [0b001, 0b011, 0b100, 0b010];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Round {
    id: Id,
    focus: u8,
    state: State,
    done: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Verdict,
    Prompt(u8),
    Survey(Survey),
    Desk(Desk),
    Visitors(Visitors),
    Type(ProofState),
    Edit(Editor),
    Disclosure { recipient: u8, fields: u8 },
    Rebuild { column: u8, correct: bool },
    Compose(Compose),
    Evidence(u8),
    Decisions { prompt: u8, correct: bool },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Survey {
    First,
    Second(u8),
    Review([u8; 2]),
    Accuse([u8; 2]),
}

impl Survey {
    fn tests(&self) -> &[u8] {
        match self {
            Self::First => &[],
            Self::Second(first) => core::slice::from_ref(first),
            Self::Review(tests) | Self::Accuse(tests) => tests,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Desk {
    Study,
    Find,
    Place(u8),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Visitors {
    Study(u8),
    Guess,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ProofState {
    blocks: [u8; 3],
    count: u8,
    rejected: bool,
}

impl ProofState {
    fn blocks(&self) -> &[u8] {
        &self.blocks[..usize::from(self.count)]
    }

    fn confirm(&mut self, choice: u8) -> Option<bool> {
        if choice == 4 {
            self.count = self.count.saturating_sub(1);
            self.blocks[usize::from(self.count)] = 0;
            self.rejected = false;
            return None;
        }
        let length: usize = self
            .blocks()
            .iter()
            .map(|&block| BLOCKS[usize::from(block)].len())
            .sum();
        let Some(block) = BLOCKS.get(usize::from(choice)) else {
            return Some(length == PROOF_WORD.len());
        };
        self.rejected = PROOF_WORD.get(length..length + block.len()) != Some(*block);
        if !self.rejected {
            let Some(slot) = self.blocks.get_mut(usize::from(self.count)) else {
                return Some(false);
            };
            *slot = choice;
            self.count += 1;
        }
        None
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Editor {
    fields: [u8; 3],
    edits: u8,
    editing: Option<u8>,
}

impl Editor {
    fn new(fields: [u8; 3]) -> Self {
        Self {
            fields,
            edits: 0,
            editing: None,
        }
    }

    fn confirm(&mut self, choice: u8, limit: u8, valid: bool) -> Option<bool> {
        if let Some(field) = self.editing.take() {
            self.fields[usize::from(field)] = choice;
            self.edits += 1;
        } else if choice == 3 || self.edits == limit {
            return Some(valid);
        } else {
            self.editing = Some(choice);
        }
        None
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Compose {
    Answer,
    Offer(u8),
    Ready { answer: u8, when: u8 },
}

impl Round {
    pub(super) fn start(id: Id, _seed: u32) -> Self {
        let state = match id {
            Witness | Timestamp | Checksum | Ledger | Scope => State::Verdict,
            Specimen => State::Survey(Survey::First),
            Snapshot => State::Desk(Desk::Study),
            Badge => State::Visitors(Visitors::Study(0)),
            Proof => State::Type(ProofState {
                blocks: [0; 3],
                count: 0,
                rejected: false,
            }),
            Grammar | Questions | Here => State::Prompt(0),
            Relay => State::Edit(Editor::new([0, 1, 2])),
            Correction => State::Edit(Editor::new([0, 0, 0])),
            Desks => State::Disclosure {
                recipient: 0,
                fields: 0,
            },
            Copies => State::Rebuild {
                column: 0,
                correct: true,
            },
            Reply => State::Compose(Compose::Answer),
            Report => State::Evidence(0),
            Habit | Promises => State::Decisions {
                prompt: 0,
                correct: true,
            },
        };
        Self {
            id,
            focus: 0,
            state,
            done: false,
        }
    }

    pub(super) fn visible(mut self) -> Self {
        self.done = false;
        match &mut self.state {
            State::Rebuild { correct, .. } | State::Decisions { correct, .. } => *correct = true,
            State::Compose(Compose::Offer(answer)) => *answer = 0,
            _ => {}
        }
        self
    }

    pub(super) fn step(&mut self, input: Input) -> Option<Outcome> {
        if self.done {
            return None;
        }
        let count = self.options().len() as u8;
        match input {
            Input::Left => self.focus = (self.focus + count - 1) % count,
            Input::Right => self.focus = (self.focus + 1) % count,
            Input::Confirm => {
                let won = self.confirm()?;
                self.done = true;
                return Some(Outcome {
                    won,
                    score: u8::from(won),
                });
            }
            Input::Tick(_) => {}
        }
        None
    }

    fn confirm(&mut self) -> Option<bool> {
        let choice = usize::from(self.focus);
        match &mut self.state {
            State::Verdict => return Some(verdict(self.id, choice)),
            State::Prompt(prompt) => {
                let expected: &[u8] = match self.id {
                    Grammar => &[0, 1],
                    Questions => &[0, 1, 2],
                    Here => &[0, 0],
                    _ => unreachable!("prompt state belongs to prompt games"),
                };
                if self.focus != expected[usize::from(*prompt)] {
                    return Some(false);
                }
                if usize::from(*prompt) + 1 == expected.len() {
                    return Some(true);
                }
                *prompt += 1;
            }
            State::Survey(survey) => {
                *survey = match *survey {
                    Survey::First => Survey::Second(self.focus),
                    Survey::Second(first) => {
                        let second = self.focus + u8::from(self.focus >= first);
                        Survey::Review([first, second])
                    }
                    Survey::Review(tests) => Survey::Accuse(tests),
                    Survey::Accuse(tests) => {
                        let fits = SAMPLES.map(|row| {
                            tests.iter().all(|&trait_id| {
                                let index = usize::from(trait_id);
                                row[index] == SAMPLES[1][index]
                            })
                        });
                        return Some(
                            fits[choice] && fits.into_iter().filter(|fit| *fit).count() == 1,
                        );
                    }
                };
            }
            State::Desk(desk) => {
                *desk = match *desk {
                    Desk::Study => Desk::Find,
                    Desk::Find => Desk::Place([0, 2, 3][choice]),
                    Desk::Place(source) => return Some(source == 3),
                };
            }
            State::Visitors(visitors) => {
                *visitors = match *visitors {
                    Visitors::Study(_) if choice == 3 => Visitors::Guess,
                    Visitors::Study(_) => {
                        *visitors = Visitors::Study(self.focus);
                        return None;
                    }
                    Visitors::Guess => return Some(choice == 1),
                };
            }
            State::Type(state) => return state.confirm(self.focus),
            State::Edit(editor) => {
                let [a, b, c] = editor.fields;
                let (limit, valid) = if self.id == Relay {
                    (3, [a, b] == [1, 2] && [c, a] == [0, 1])
                } else {
                    (2, [a, b, c] == [1, 1, 0])
                };
                if let Some(won) = editor.confirm(self.focus, limit, valid) {
                    return Some(won);
                }
            }
            State::Disclosure { recipient, fields } => {
                if choice != 3 {
                    *fields ^= 1 << choice;
                    return None;
                }
                let allowed = [0b011, 0b100][usize::from(*recipient)];
                if *fields != allowed || *recipient == 1 {
                    return Some(*fields == allowed);
                }
                *fields = 0;
                *recipient = 1;
            }
            State::Rebuild { column, correct } => {
                let position = usize::from(*column);
                let source = if choice == 0 {
                    0
                } else {
                    [0, 1, 0, 2][position]
                };
                let letter = COPY_WORDS[source][position];
                *correct &= COPY_WORDS
                    .iter()
                    .filter(|copy| copy[position] == letter)
                    .count()
                    >= 2;
                if position == 3 {
                    return Some(*correct);
                }
                *column += 1;
            }
            State::Compose(reply) => {
                *reply = match *reply {
                    Compose::Answer => Compose::Offer(self.focus),
                    Compose::Offer(answer) => Compose::Ready {
                        answer,
                        when: self.focus,
                    },
                    Compose::Ready { answer, when } => return Some(answer == 1 && when == 1),
                };
            }
            State::Evidence(selected) => {
                if choice < COVERAGE.len() {
                    *selected ^= 1 << choice;
                    return None;
                }
                let coverage = COVERAGE.iter().enumerate().fold(0, |mask, (index, row)| {
                    if *selected & (1 << index) == 0 {
                        mask
                    } else {
                        mask | row
                    }
                });
                return Some(coverage == 0b111 && selected.count_ones() <= 2);
            }
            State::Decisions { prompt, correct } => {
                let expected = if self.id == Habit { [1, 2] } else { [0, 1] };
                *correct &= self.focus == expected[usize::from(*prompt)];
                if *prompt == 1 {
                    return Some(*correct);
                }
                *prompt = 1;
            }
        }
        self.focus = 0;
        None
    }
}

fn verdict(id: Id, choice: usize) -> bool {
    match id {
        Witness => {
            let truths =
                usize::from(choice == 1) + usize::from(choice == 0) + usize::from(choice != 0);
            truths == 2
        }
        Timestamp => {
            let (elapsed, minimum) = [(3, 4), (6, 5), (3, 4)][choice];
            elapsed >= minimum
        }
        Checksum => (2 + choice + 4) % 7 == 3,
        Ledger => {
            let amount = [1, 2, 3, -2][choice];
            6 - amount == 4 && 2 + 1 + amount == 5
        }
        Scope => {
            // Each tuple is (wet, red, tall), in the order shown on screen.
            let bins = [
                (false, false, true),
                (true, true, false),
                (true, false, false),
            ];
            let marked = bins.map(|(wet, red, tall)| match choice {
                0 => (wet && red) || tall,
                1 => wet && (red || tall),
                _ => wet || red || tall,
            });
            marked == [true, true, false]
        }
        _ => unreachable!("verdict state belongs to one-decision games"),
    }
}
