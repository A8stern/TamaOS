extern crate std;

use core::convert::Infallible;
use std::vec::Vec;

use crate::art::PixelOutput;

use super::*;

fn choose(round: &mut Round, option: &str) -> Option<Outcome> {
    let count = round.options().len();
    let target = round
        .options()
        .iter()
        .position(|label| *label == option)
        .unwrap_or_else(|| panic!("action {option} absent in {:?}", round.options()));
    let start = usize::from(round.focus);
    let forward = (target + count - start) % count;
    let backward = (start + count - target) % count;
    let (direction, detents) = if forward <= backward {
        (Input::Right, forward)
    } else {
        (Input::Left, backward)
    };
    for _ in 0..detents {
        assert!(round.step(direction).is_none());
    }
    assert_eq!(round.options()[usize::from(round.focus)], option);
    round.step(Input::Confirm)
}

fn trace(id: Id, actions: &[&str], won: bool) {
    let mut round = Round::start(id, 0);
    let (commit, prior) = actions.split_last().unwrap();
    for action in prior {
        assert!(
            choose(&mut round, action).is_none(),
            "early result on {action}"
        );
    }
    let outcome = choose(&mut round, commit).unwrap_or_else(|| panic!("no result on {commit}"));
    assert_eq!(outcome.won, won);
    assert_eq!(outcome.score, u8::from(won));
    assert!(round.step(Input::Confirm).is_none());
    assert!(round.step(Input::Tick(u32::MAX)).is_none());
}

macro_rules! case {
    ($name:ident, $id:ident, [$($success:expr),+], [$($failure:expr),+]) => {
        #[test]
        fn $name() {
            trace($id, &[$($success),+], true);
            trace($id, &[$($failure),+], false);
        }
    };
}

case!(witness_truth_count, Witness, ["Б"], ["А"]);
case!(
    sample_unique_match,
    Specimen,
    ["ТЁПЛЫЙ", "ШЕРШАВЫЙ", "НАЗВАТЬ ОБРАЗЕЦ", "Б"],
    ["ТЁПЛЫЙ", "С ЗАПАХОМ", "НАЗВАТЬ ОБРАЗЕЦ", "Б"]
);
case!(
    timestamp_travel_minima,
    Timestamp,
    ["ВЫЧЕРКНУТЬ 11"],
    ["ВЫЧЕРКНУТЬ 08"]
);
case!(
    snapshot_restore_location,
    Snapshot,
    ["НАКРЫТЬ СТОЛ", "ВЗЯТЬ 4", "ПОСТАВИТЬ В 2"],
    ["НАКРЫТЬ СТОЛ", "ВЗЯТЬ 3", "ПОСТАВИТЬ В 2"]
);
case!(
    badge_remember_attributes,
    Badge,
    ["ГОСТЬ А", "ГОСТЬ Б", "ГОСТЬ В", "ЗАКРЫТЬ", "Б"],
    ["ЗАКРЫТЬ", "А"]
);
case!(
    proof_token_budget,
    Proof,
    ["АБ", "АБ", "А", "ПЕЧАТЬ"],
    ["АБ", "ПЕЧАТЬ"]
);
case!(
    grammar_subject_and_object,
    Grammar,
    ["КРЫСА > ПТИЦА", "ЛИСА > ПТИЦА"],
    ["ПТИЦА > КРЫСА"]
);
case!(
    relay_match_both_probes,
    Relay,
    [
        "НАСТРОИТЬ А",
        "Б",
        "НАСТРОИТЬ Б",
        "В",
        "НАСТРОИТЬ В",
        "А",
        "ПРОВЕРИТЬ"
    ],
    ["НАСТРОИТЬ А", "Б", "ПРОВЕРИТЬ"]
);
case!(
    desks_exact_fields,
    Desks,
    ["ИМЯ", "ПУТЬ", "ОТПРАВИТЬ", "КОД", "ОТПРАВИТЬ"],
    ["ИМЯ", "ПУТЬ", "КОД", "ОТПРАВИТЬ"]
);
case!(missing_digit_checksum, Checksum, ["4"], ["3"]);
case!(
    copies_majority_by_column,
    Copies,
    ["Л", "А", "М", "П"],
    ["Л", "О", "М", "П"]
);
case!(
    reply_valid_alternative,
    Reply,
    ["НЕТ", "ЗАВТРА", "ОТПРАВИТЬ"],
    ["НЕТ", "НИКОГДА", "ОТПРАВИТЬ"]
);
case!(
    ledger_reconcile_drawers,
    Ledger,
    ["2 В СИНИЙ"],
    ["3 В СИНИЙ"]
);
case!(
    report_cover_three_claims,
    Report,
    ["УЛИКА Б", "УЛИКА В", "ПОДАТЬ ОТЧЁТ"],
    ["УЛИКА А", "УЛИКА Г", "ПОДАТЬ ОТЧЁТ"]
);
case!(habit_two_authors, Habit, ["Б", "В"], ["А", "В"]);
case!(
    questions_forward_by_missing_field,
    Questions,
    ["КАРТА", "ЧАСЫ", "СПИСОК"],
    ["ЧАСЫ"]
);
case!(here_sender_viewpoint, Here, ["ЧЕРДАК", "ДВЕРЬ"], ["ЗАЛ"]);
case!(scope_group_conditions, Scope, ["ПРАВИЛО А"], ["ПРАВИЛО Б"]);
case!(
    promises_conditional_obligation,
    Promises,
    ["НЕТ", "ДА"],
    ["ДА", "ДА"]
);
case!(
    correction_preserve_other_fields,
    Correction,
    ["ПОЛУЧАТЕЛЬ", "ИЛЬЯ", "ДЕНЬ", "ВТ", "ОТПРАВИТЬ"],
    ["ПОЛУЧАТЕЛЬ", "ИЛЬЯ", "ВХОД", "ВОСТОК", "ОТПРАВИТЬ"]
);

#[test]
fn invalid_block_preserves_buffer_and_undo_recovers() {
    let mut round = Round::start(Proof, 0);
    assert!(choose(&mut round, "АБ").is_none());
    assert!(choose(&mut round, "БА").is_none());
    let State::Type(state) = round.state else {
        panic!("Press Proof lost its state");
    };
    assert_eq!(state.blocks(), &[2]);
    assert!(state.rejected);
    for action in ["ОТМЕНА", "А", "БА", "БА"] {
        assert!(choose(&mut round, action).is_none());
    }
    assert!(choose(&mut round, "ПЕЧАТЬ").unwrap().won);
    trace(Proof, &["А", "Б", "А", "Б"], false);
}

#[test]
fn left_wrap_and_untimed_focus() {
    let mut round = Round::start(Witness, 0);
    assert!(round.step(Input::Left).is_none());
    assert_eq!(round.focus, 2);
    let visible = round.visible();
    assert!(round.step(Input::Tick(u32::MAX)).is_none());
    assert!(round.visible() == visible);
    assert!(round.step(Input::Right).is_none());
    assert_eq!(round.focus, 0);
}

#[test]
fn hidden_study_clues_are_removed() {
    for (id, close, secret) in [
        (Badge, "ЗАКРЫТЬ", "САПОГИ"),
        (Snapshot, "НАКРЫТЬ СТОЛ", "2 КЛЮЧ"),
    ] {
        let mut round = Round::start(id, 0);
        let contains_secret = |round: &Round| {
            let mut found = false;
            round
                .draw_clues(&mut |line| {
                    found |= line == secret;
                    Ok::<_, Infallible>(())
                })
                .unwrap();
            found
        };
        assert!(contains_secret(&round));
        assert!(choose(&mut round, close).is_none());
        assert!(!contains_secret(&round));
    }
}

#[test]
fn visible_projection_clears_hidden_answers_without_changing_live_outcomes() {
    for (id, right, wrong, finish) in [(Habit, "Б", "А", "В"), (Promises, "НЕТ", "ДА", "ДА")]
    {
        let mut correct = Round::start(id, 0);
        let mut incorrect = correct;
        assert!(choose(&mut correct, right).is_none());
        assert!(choose(&mut incorrect, wrong).is_none());
        assert!(correct != incorrect);
        assert!(correct.visible() == incorrect.visible());
        assert!(choose(&mut correct, finish).unwrap().won);
        assert!(!choose(&mut incorrect, finish).unwrap().won);
    }

    let mut first = Round::start(Reply, 0);
    let mut second = first;
    assert!(choose(&mut first, "НЕТ").is_none());
    assert!(choose(&mut second, "ДА").is_none());
    assert!(first.visible() == second.visible());
    assert!(choose(&mut first, "ЗАВТРА").is_none());
    assert!(choose(&mut second, "ЗАВТРА").is_none());
    assert!(first.visible() != second.visible());
}

struct Bounds;

impl PixelOutput for Bounds {
    type Error = Infallible;

    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, _: u16) -> Result<(), Self::Error> {
        assert!(w > 0 && h > 0 && x >= 16 && y >= 100 && x + w <= 224 && y + h <= 300);
        Ok(())
    }
}

const ALPHABET: &str = "АБВГДЕЁЖЗИЙКЛМНОПРСТУХЦЧШЩЪЫЬЮЯ0123456789!?>:,.";

fn label_fits(label: &str, width: usize) {
    assert!(label.chars().count() <= width, "{label}");
    assert!(
        label.chars().all(|ch| ch == ' ' || ALPHABET.contains(ch)),
        "unsupported glyph in {label}"
    );
}

#[test]
fn allowed_alphabet_is_present_in_the_bitmap_font() {
    struct Painted(bool);

    impl PixelOutput for Painted {
        type Error = Infallible;

        fn fill(&mut self, _: u16, _: u16, _: u16, _: u16, _: u16) -> Result<(), Infallible> {
            self.0 = true;
            Ok(())
        }
    }

    for ch in ALPHABET.chars() {
        let mut paint = Painted(false);
        let mut bytes = [0; 4];
        crate::art::label(&mut paint, ch.encode_utf8(&mut bytes), 0, 0, 1, 0).unwrap();
        assert!(paint.0, "bitmap font cannot draw {ch}");
    }
}

#[test]
fn every_reachable_pack_frame_fits_with_supported_glyphs() {
    assert_eq!(GAMES.len(), 20);
    assert!(core::mem::size_of::<Round>() <= 12);
    for (index, entry) in GAMES.iter().enumerate() {
        assert!(!GAMES[..index].iter().any(|other| other.id == entry.id));
        label_fits(entry.title, 16);
        assert!(entry.objective.len() <= 2);
        for line in entry.objective {
            label_fits(line, 17);
        }
        let start = Round::start(entry.id, 0);
        let mut visited = Vec::from([start]);
        let mut next = 0;
        while next < visited.len() {
            let state = visited[next];
            next += 1;
            let mut lines = 0;
            state
                .draw_clues(&mut |line| {
                    label_fits(line, 17);
                    lines += 1;
                    Ok::<_, Infallible>(())
                })
                .unwrap();
            assert!(lines <= 7);
            for option in state.options() {
                label_fits(option, 17);
            }
            state.draw(&mut Bounds).unwrap();
            for action in [Input::Left, Input::Right, Input::Confirm] {
                let mut after = state;
                if after.step(action).is_none() && !visited.contains(&after) {
                    visited.push(after);
                }
            }
        }
        assert!(visited.len() > 2);
    }
}
