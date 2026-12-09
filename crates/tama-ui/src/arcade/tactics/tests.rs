use super::*;

fn outcome(id: Id, seed: u32, choices: &[u8], direction: Input) -> (bool, u8) {
    let mut round = Round::start(id, seed);
    for (index, &choice) in choices.iter().enumerate() {
        assert!(
            round.rules.legal(choice, round.turn),
            "{id:?} turn {index}: {choice}"
        );
        let before = round;
        assert!(round.step(Input::Tick(u32::MAX)).is_none());
        assert_eq!(round, before);

        for _ in 0..round.rules.actions().len() {
            if round.focus == choice {
                break;
            }
            assert!(round.step(direction).is_none());
        }
        assert_eq!(round.focus, choice);
        assert_eq!(
            (round.turn, round.random, round.rules),
            (before.turn, before.random, before.rules)
        );
        if let Some(result) = round.step(Input::Confirm) {
            assert_eq!(index + 1, choices.len(), "{id:?} ended early");
            let terminal = round;
            for input in [Input::Left, Input::Right, Input::Confirm, Input::Tick(1)] {
                assert!(round.step(input).is_none());
                assert_eq!(round, terminal);
            }
            return (result.won, result.score);
        }
    }
    panic!("{id:?} did not finish in {} moves", choices.len());
}

fn trace(id: Id, seed: u32, choices: &[u8], expected: (bool, u8)) {
    assert_eq!(outcome(id, seed, choices, Input::Right), expected);
    assert_eq!(outcome(id, seed, choices, Input::Left), expected);
}

#[test]
fn customs_respects_guard_and_sealed_chutes() {
    trace(Id::Customs, 1, &[1, 2, 0], (true, 3));
    trace(Id::Customs, 1, &[0, 0, 1, 2], (false, 2));
}

#[test]
fn echo_alters_guard_and_feint_bonus() {
    trace(Id::Echo, 1, &[1, 0, 1], (true, 3));
    trace(Id::Echo, 1, &[2, 0, 1], (true, 3));
    trace(Id::Echo, 1, &[0, 0, 0, 0], (false, 0));
    trace(Id::Echo, 1, &[1, 2, 0, 0], (false, 1));
}

#[test]
fn lantern_scoring_uses_the_first_clockwise_reply() {
    trace(Id::Lantern, 1, &[0, 2], (true, 8));
    trace(Id::Lantern, 1, &[3, 2], (false, 4));
}

#[test]
fn jury_carries_polls_with_targeted_single_use_lobbies() {
    trace(Id::Jury, 1, &[0, 2, 1], (true, 2));
    trace(Id::Jury, 1, &[0, 0, 0], (false, 1));
}

#[test]
fn wake_drift_and_decoy_offer_different_escape_routes() {
    trace(Id::Wake, 1, &[0, 1, 0], (true, 2));
    trace(Id::Wake, 1, &[0, 2], (true, 2));
    trace(Id::Wake, 1, &[0, 0, 1], (false, 1));
}

#[test]
fn pigeon_covers_redirect_but_healing_does_not() {
    trace(Id::Pigeon, 1, &[0, 1, 2, 0], (true, 3));
    trace(Id::Pigeon, 1, &[5, 5, 5, 5], (false, 1));
}

#[test]
fn shield_reflects_two_strong_pulses_or_breaks_on_absorption() {
    trace(Id::Shield, 1, &[1, 0, 2, 0], (true, 6));
    trace(Id::Shield, 1, &[0, 1], (false, 1));
}

#[test]
fn festival_spends_losing_bids_and_withholds_ties() {
    trace(Id::Festival, 1, &[3, 1, 2], (true, 2));
    trace(Id::Festival, 1, &[2, 3, 1], (false, 0));
}

#[test]
fn marble_banks_loose_points_before_a_bust() {
    trace(Id::Marble, 1, &[1, 2, 0], (true, 6));
    trace(Id::Marble, 1, &[2, 2, 2, 2, 0], (false, 0));
}

#[test]
fn fault_returns_samples_or_breaks_the_carrier() {
    trace(Id::Fault, 3, &[0, 0, 1], (true, 4));
    trace(Id::Fault, 1, &[0, 0], (false, 0));
    trace(Id::Fault, 1, &[0, 1], (false, 2));
}

#[test]
fn bubble_draws_without_replacement_unless_you_refile() {
    trace(Id::Bubble, 1, &[0, 0, 0], (true, 2));
    trace(Id::Bubble, 1, &[0, 0, 1, 0, 0], (false, 2));
}

#[test]
fn capstan_braces_against_escalating_grip() {
    trace(Id::Capstan, 1, &[0, 1, 0], (true, 2));
    trace(Id::Capstan, 1, &[2, 2], (false, 0));
}

#[test]
fn socket_alternating_feeds_beats_the_fullest_socket_drain() {
    trace(Id::Socket, 1, &[0, 1, 0, 1], (true, 4));
    trace(Id::Socket, 1, &[0, 0, 0, 0], (false, 3));
}

#[test]
fn glass_repairs_cracks_between_the_two_crossings() {
    trace(Id::Glass, 1, &[0, 0, 2, 1, 1], (true, 2));
    trace(Id::Glass, 1, &[0, 1, 0], (false, 1));
}

#[test]
fn courier_uses_rival_lane_to_draft_or_sprint() {
    trace(Id::Courier, 1, &[1, 0, 1], (true, 9));
    trace(Id::Courier, 1, &[0, 1, 0, 1], (false, 4));
}

#[test]
fn last_lantern_forces_the_rival_or_the_player_to_empty_the_row() {
    trace(Id::LastLantern, 1, &[2, 2], (true, 1));
    trace(Id::LastLantern, 1, &[1, 1, 0], (false, 0));
}

#[test]
fn orchard_reduces_the_odds_after_a_ripe_harvest() {
    trace(Id::Orchard, 1, &[0, 0], (true, 4));
    trace(Id::Orchard, 1, &[0, 1, 0, 0, 0], (false, 3));
}

#[test]
fn border_fortifies_through_the_challenge_before_the_final_rest() {
    trace(Id::Border, 1, &[0, 0, 3, 1], (true, 2));
    trace(Id::Border, 1, &[0, 0, 0, 0], (false, 1));
}

#[test]
fn treaty_passes_to_reduce_the_next_demand() {
    trace(Id::Treaty, 1, &[0, 1, 2, 0, 2], (true, 3));
    trace(Id::Treaty, 1, &[2, 3, 0, 0, 0], (false, 2));
}

#[test]
fn salvage_saves_its_strongest_tool_and_exploits_a_rival_loss() {
    trace(Id::Salvage, 1, &[1, 0], (true, 2));
    trace(Id::Salvage, 1, &[0, 1, 2], (false, 1));
}

#[test]
fn forecasts_match_capped_socket_and_treaty_effects() {
    assert_eq!(rules::socket_change([0, 0], 2), 0);
    assert_eq!(rules::socket_change([3, 0], 0), 1);
    assert_eq!(rules::socket_change([1, 3], 2), 1);
    assert_eq!(rules::treaty_demand(1, 0), 1);
    assert_eq!(rules::treaty_demand(2, 0), 1);
    assert_eq!(rules::treaty_demand(3, 3), 3);
}
#[test]
fn all_routes_are_bounded_and_draw_inside_the_playfield() {
    assert_eq!(GAMES.len(), 20);
    assert!(core::mem::size_of::<Round>() <= 24);
    for (index, entry) in GAMES.iter().enumerate() {
        assert!(GAMES[..index].iter().all(|other| other.id != entry.id));
        assert!(entry.title.chars().count() <= 16);
        assert!(entry.objective.len() <= 2);
        for line in core::iter::once(&entry.title).chain(entry.objective) {
            assert!(line.chars().count() <= 17, "{line}");
            assert!(
                line.chars()
                    .all(|c| matches!(c, 'А'..='Я' | 'Ё' | '0'..='9' | ' ')),
                "{line}"
            );
        }
        for seed in [0, 1, 3, u32::MAX] {
            explore(Round::start(entry.id, seed));
        }
    }
}

fn explore(mut round: Round) {
    let legal = round.rules.legal(round.focus, round.turn);
    assert!(legal, "{round:?}");
    let visible = round.visible();
    assert_eq!(visible.visible(), visible);
    assert!(visible.draw(&mut Bounds).is_ok());
    let start = round.focus;
    loop {
        let mut next = round;
        if next.step(Input::Confirm).is_none() {
            assert_eq!(next.turn, round.turn + 1);
            assert!(next.turn < next.rules.limit());
            explore(next);
        }
        round.step(Input::Right);
        if round.focus == start {
            break;
        }
    }
}

struct Bounds;

impl PixelOutput for Bounds {
    type Error = ();

    fn fill(&mut self, x: u16, y: u16, width: u16, height: u16, _rgb565: u16) -> Result<(), ()> {
        assert!(x >= 16 && x + width <= 224, "{x} {width}");
        assert!(y >= 100 && y + height <= 300, "{y} {height}");
        assert!(width > 0 && height > 0);
        Ok(())
    }
}
