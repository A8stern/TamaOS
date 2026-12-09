use super::{Id, Input, Round, GAMES};

fn choose(round: &mut Round, target: u8) -> Option<(bool, u8)> {
    let count = round.count();
    assert!(
        target < count,
        "invalid target {target} with {count} choices"
    );
    let right = (target + count - round.focus) % count;
    let left = (round.focus + count - target) % count;
    if right <= left {
        for _ in 0..right {
            assert!(round.step(Input::Right).is_none());
        }
    } else {
        for _ in 0..left {
            assert!(round.step(Input::Left).is_none());
        }
    }
    assert_eq!(round.focus, target);
    round
        .step(Input::Confirm)
        .map(|result| (result.won, result.score))
}

fn replay(round: &mut Round, choices: &[u8], won: bool) {
    let (&last, prior) = choices.split_last().unwrap();
    for &choice in prior {
        assert_eq!(
            choose(round, choice),
            None,
            "early result in {:?}",
            round.id
        );
    }
    assert_eq!(choose(round, last), Some((won, u8::from(won))));
    assert!(round.step(Input::Confirm).is_none());
    assert!(round.step(Input::Tick(u32::MAX)).is_none());
}

macro_rules! wins {
    ($( $name:ident, $id:ident, $actions:expr; )+) => {
        $(
            #[test]
            fn $name() {
                let mut round = Round::start(Id::$id, 0);
                let before = round.visible();
                assert!(round.step(Input::Tick(u32::MAX)).is_none());
                assert_eq!(round.visible(), before);
                replay(&mut round, $actions, true);
            }
        )+

        #[test]
        fn every_puzzle_is_reachable_and_returns_home() {
            $(catalog_replay(Id::$id, $actions);)+
        }
    };
}

wins! {
    quilt_overlap, Quilt, &[0, 1, 3];
    survey_three_districts, Survey, &[2, 3, 5, 6, 8, 9];
    roads_exact_leaves, Roads, &[0, 2, 5, 7, 10, 11, 3, 8];
    prism_both_detectors, Prism, &[1, 0, 2, 3];
    belts_cross_axis, Belts, &[0, 0, 1, 0, 2, 0, 3, 0];
    tilt_shared_stop, Biscuits, &[0, 1, 2, 3, 0];
    towers_all_sightlines, Towers, &[0,0,1,1,2,2,3,3,4,1,5,2,6,3,7,0,8,2,9,3,10,0,11,1,12,3,13,0,14,1,15,2];
    fold_order_is_visible, Fold, &[0, 0];
    lanes_complete_trail, Lanes, &[1, 0, 0, 0, 0, 0];
    trolleys_opposite, Trolleys, &[1, 1, 1, 1, 2, 2, 2];
    paint_layer_order, Paint, &[0, 0, 0, 0];
    echo_five_ranges, Echo, &[0, 0, 1, 5];
    rain_both_catchments, Rain, &[0, 1];
    siding_lifo_order, Luggage, &[1, 1, 0, 2, 1, 0, 2, 0, 2];
    tripod_two_turntables, Tripod, &[1, 2, 4, 2, 4];
    spores_two_generations, Spores, &[1, 4, 0];
    parcels_insert_order, Parcels, &[5, 0, 5, 1, 5, 2, 3, 5];
    gears_coupled_targets, Gears, &[0, 0, 3, 4];
    xray_three_projections, Xray, &[0, 0, 0, 1, 0, 2, 1, 0];
    patch_restore_seams, Patch, &[0, 1, 2, 6, 7, 5, 3, 3];
}

#[test]
fn irreversible_wrong_choices_lose() {
    for (id, actions) in [
        (Id::Fold, &[2, 0][..]),
        (Id::Lanes, &[0, 1][..]),
        (Id::Paint, &[1, 0, 0, 0][..]),
        (Id::Luggage, &[0][..]),
        (Id::Spores, &[2, 4, 0][..]),
        (Id::Gears, &[0, 1, 0, 1, 0, 1][..]),
    ] {
        replay(&mut Round::start(id, 17), actions, false);
    }
}

#[test]
fn blocked_moves_preserve_budget() {
    for (id, prefix, blocked) in [
        (Id::Biscuits, &[0][..], 0),
        (Id::Trolleys, &[][..], 3),
        (Id::Tripod, &[][..], 4),
        (Id::Luggage, &[][..], 2),
        (Id::Spores, &[][..], 4),
    ] {
        let mut round = Round::start(id, 0);
        for &choice in prefix {
            assert_eq!(choose(&mut round, choice), None);
        }
        let (board, left) = (round.board, round.left);
        assert_eq!(choose(&mut round, blocked), None);
        assert!(round.blocked);
        assert_eq!((round.board, round.left), (board, left));
    }
}

#[test]
fn reset_leave_cancel_and_undo() {
    let mut round = Round::start(Id::Quilt, 0);
    assert_eq!(choose(&mut round, 0), None);
    assert_eq!(choose(&mut round, 4), None);
    assert_eq!(round, Round::start(Id::Quilt, 1));
    replay(&mut round, &[5], false);

    let mut round = Round::start(Id::Towers, 0);
    let initial = round.board;
    assert_eq!(choose(&mut round, 7), None);
    assert_eq!(choose(&mut round, 4), None);
    assert_eq!(
        (round.board, round.operand, round.focus),
        (initial, None, 7)
    );

    let mut round = Round::start(Id::Lanes, 0);
    let initial = round.board;
    assert_eq!(choose(&mut round, 0), None);
    assert_eq!(choose(&mut round, 2), None);
    assert_eq!(round.board, initial);
}

#[test]
fn metadata_and_size() {
    assert_eq!(GAMES.len(), 20);
    for (i, game) in GAMES.iter().enumerate() {
        assert!(game.title.chars().count() <= 16, "{}", game.title);
        assert!((1..=2).contains(&game.objective.len()));
        assert!(
            game.objective.iter().all(|line| line.chars().count() <= 17),
            "{}",
            game.title
        );
        assert!(!GAMES[..i]
            .iter()
            .any(|other| other.id == game.id || other.title == game.title));
    }
    assert!(core::mem::size_of::<Round>() <= 32);
}

#[test]
fn incomplete_configurations_keep_the_board_open() {
    for (id, actions) in [
        (Id::Survey, &[2, 3, 5, 6, 8][..]),
        (Id::Roads, &[0, 2, 5, 7, 10, 11, 3][..]),
        (Id::Prism, &[0, 2, 3][..]),
        (
            Id::Towers,
            &[
                0, 1, 1, 1, 2, 2, 3, 3, 4, 1, 5, 2, 6, 3, 7, 0, 8, 2, 9, 3, 10, 0, 11, 1, 12, 3,
                13, 0, 14, 1, 15, 2,
            ][..],
        ),
        (Id::Echo, &[0, 0][..]),
        (Id::Rain, &[0][..]),
        (Id::Parcels, &[5, 0, 5, 1, 5, 2][..]),
        (Id::Xray, &[0, 0, 0, 1, 0, 2][..]),
        (Id::Patch, &[0, 1, 2, 6, 7, 5][..]),
    ] {
        let mut round = Round::start(id, 0);
        for &choice in actions {
            assert_eq!(choose(&mut round, choice), None, "{id:?}");
        }
        let reset = round.count() - 2;
        assert_eq!(choose(&mut round, reset), None);
        assert_eq!(round, Round::start(id, 1));
    }
}

#[test]
fn inverse_actions_spend_moves_only_in_budgeted_games() {
    let mut quilt = Round::start(Id::Quilt, 0);
    let initial = quilt.board;
    assert_eq!(choose(&mut quilt, 0), None);
    assert_eq!(choose(&mut quilt, 0), None);
    assert_eq!(quilt.board, initial);

    for (id, actions, expected) in [
        (Id::Belts, &[0, 1, 0, 0][..], 4),
        (Id::Gears, &[0, 1][..], 4),
    ] {
        let mut round = Round::start(id, 0);
        let initial = round.board;
        for &choice in actions {
            assert_eq!(choose(&mut round, choice), None);
        }
        assert_eq!(round.board, initial);
        assert_eq!(round.left, Some(expected));
    }
}

#[test]
fn last_legal_move_can_win() {
    let mut round = Round::start(Id::Belts, 0);
    // Spend two moves restoring the opening arrangement, then solve in four.
    replay(&mut round, &[0, 1, 0, 0, 0, 0, 1, 0, 2, 0, 3, 0], true);
}

#[test]
fn playfield_stays_inside_contract_bounds() {
    struct Bounds {
        fills: usize,
    }

    impl crate::art::PixelOutput for Bounds {
        type Error = core::convert::Infallible;
        fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, _rgb: u16) -> Result<(), Self::Error> {
            assert!(
                x >= 16 && y >= 100 && w > 0 && h > 0,
                "invalid origin or size {:?}",
                (x, y, w, h)
            );
            assert!(
                x + w <= 224 && y + h <= 300,
                "out of bounds {:?}",
                (x, y, w, h)
            );
            self.fills += 1;
            Ok(())
        }
    }

    fn assert_draws(round: Round) {
        let mut output = Bounds { fills: 0 };
        round.draw(&mut output).unwrap();
        assert!(output.fills >= 3, "{:?}", round.id);
    }

    for game in GAMES {
        let initial = Round::start(game.id, 0);
        let mut menu = initial;
        for pick in 0..initial.count() {
            assert_draws(menu);
            let mut committed = initial;
            if choose(&mut committed, pick).is_none() {
                for _ in 0..committed.count() {
                    assert_draws(committed);
                    assert!(committed.step(Input::Right).is_none());
                }
            }
            assert!(menu.step(Input::Right).is_none());
        }
    }
}

fn catalog_replay(id: Id, actions: &[u8]) {
    use crate::{Game, VisualFrame};
    use tama_domain::InputEvent::{Confirm, RotateLeft, RotateRight, Tick};

    let title = GAMES.iter().find(|entry| entry.id == id).unwrap().title;
    let index = (0..crate::arcade::COUNT)
        .find(|&index| crate::arcade::entry(index).is_some_and(|entry| entry.title == title))
        .unwrap();
    let mut game = Game::default();
    for input in [Confirm, RotateRight, Confirm] {
        game.input(input);
    }
    assert_eq!(game.screen_name(), "games");
    let left = crate::arcade::COUNT - index;
    if index <= left {
        for _ in 0..index {
            game.input(RotateRight);
        }
    } else {
        for _ in 0..left {
            game.input(RotateLeft);
        }
    }
    game.input(Confirm);
    assert_eq!(game.screen_name(), "arcade", "{title}");
    let before = VisualFrame::capture(&game);
    game.input(Tick(tama_domain::ElapsedMillis::new(1000)));
    assert!(VisualFrame::capture(&game)
        .damage_since(Some(&before))
        .is_none());

    let mut round = Round::start(id, 0);
    for (i, &choice) in actions.iter().enumerate() {
        let count = round.count();
        let right = (choice + count - round.focus) % count;
        let left = (round.focus + count - choice) % count;
        for _ in 0..right.min(left) {
            game.input(if right <= left {
                RotateRight
            } else {
                RotateLeft
            });
        }
        let result = choose(&mut round, choice);
        game.input(Confirm);
        if i == 0 && result.is_none() {
            assert_partial_draw_matches_full(&before, &VisualFrame::capture(&game));
        }
        if i + 1 == actions.len() {
            assert_eq!(result, Some((true, 1)));
            assert!(
                matches!(
                    game.screen,
                    crate::game::Screen::Result {
                        won: true,
                        score: 1,
                        ..
                    }
                ),
                "{title}"
            );
        } else {
            assert_eq!(game.screen_name(), "arcade", "{title}");
        }
    }
    game.input(Tick(tama_domain::ElapsedMillis::new(2999)));
    assert_eq!(game.screen_name(), "result", "{title}");
    game.input(Tick(tama_domain::ElapsedMillis::new(1)));
    assert!(game.at_home(), "{title}");
}

fn assert_partial_draw_matches_full(before: &crate::VisualFrame, after: &crate::VisualFrame) {
    use crate::{PixelOutput, Region, HEIGHT, WIDTH};

    struct Target([u16; WIDTH as usize * HEIGHT as usize]);

    impl PixelOutput for Target {
        type Error = core::convert::Infallible;
        fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
            for row in y..y + h {
                let start = usize::from(row) * usize::from(WIDTH) + usize::from(x);
                self.0[start..start + usize::from(w)].fill(color);
            }
            Ok(())
        }
    }

    let mut partial = Target([0; WIDTH as usize * HEIGHT as usize]);
    let mut full = Target([0; WIDTH as usize * HEIGHT as usize]);
    before.draw_region(&mut partial, Region::FULL).unwrap();
    if let Some(region) = after.damage_since(Some(before)) {
        after.draw_region(&mut partial, region).unwrap();
    }
    after.draw_region(&mut full, Region::FULL).unwrap();
    assert!(partial.0 == full.0);
}
