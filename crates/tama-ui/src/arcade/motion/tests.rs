use super::{Id::*, Input, Round, Rules, GAMES, READY_MS};

#[derive(Clone, Copy)]
enum Action {
    Left(u8),
    Right(u8),
    Confirm,
    Frames(u8),
}

use Action::{Confirm as C, Frames as T, Left as L, Right as R};

fn play(id: super::Id, actions: &[Action], won: bool, score: u8) {
    let mut round = Round::start(id, 0);
    assert!(round.step(Input::Tick(u32::from(READY_MS))).is_none());
    let last = actions.len() - 1;
    for (index, action) in actions.iter().enumerate() {
        let outcome = match *action {
            L(count) | R(count) => {
                let input = if matches!(action, L(_)) {
                    Input::Left
                } else {
                    Input::Right
                };
                for _ in 0..count {
                    assert!(round.step(input).is_none());
                }
                None
            }
            C => round.step(Input::Confirm),
            T(frames) => round.step(Input::Tick(id.timing().0 * u32::from(frames))),
        };
        if index == last {
            let outcome = outcome.expect("fixture did not finish");
            assert_eq!((outcome.won, outcome.score), (won, score));
        } else {
            assert!(outcome.is_none(), "finished at action {index}");
        }
    }
    assert!(round.step(Input::Confirm).is_none());
    assert!(round.step(Input::Tick(u32::MAX)).is_none());
    assert_eq!(Round::start(id, 0), Round::start(id, u32::MAX));
}

#[test]
fn buffer_stop_wins_at_mark_and_loses_short() {
    play(BufferStop, &[T(1), R(1), C, T(3)], true, 1);
    play(BufferStop, &[R(2), C, T(2)], false, 0);
}

#[test]
fn umbrella_lift_docks_and_scrapes_misaligned_vent() {
    play(UmbrellaLift, &[C, T(1), L(1), T(1), R(2), T(2)], true, 2);
    play(UmbrellaLift, &[C, T(2)], false, 0);
}

#[test]
fn echo_dolly_replays_matching_marks_and_misses_the_pair() {
    play(
        EchoDolly,
        &[T(1), R(1), T(1), R(1), T(1), C, T(1), R(1), T(1)],
        true,
        1,
    );
    play(
        EchoDolly,
        &[T(1), R(1), T(1), R(1), T(1), C, T(3)],
        false,
        0,
    );
}

#[test]
fn spring_stitch_recovers_after_a_miss_and_runs_out_of_shots() {
    play(SpringStitch, &[R(1), T(2), C, R(1), T(3), C], true, 2);
    play(SpringStitch, &[C, R(1), T(2), C, R(1), T(3), C], true, 2);
    play(SpringStitch, &[C, C, C], false, 0);
}

#[test]
fn valve_coupler_matches_the_pulses_and_recovers_after_slip() {
    play(
        ValveCoupler,
        &[R(1), C, T(1), L(1), T(1), R(1), T(1)],
        true,
        3,
    );
    play(
        ValveCoupler,
        &[C, T(1), C, T(1), R(1), T(1), L(1), T(1)],
        true,
        3,
    );
    play(ValveCoupler, &[C, T(8)], false, 0);
}

#[test]
fn sling_return_receives_an_aimed_return_and_misses_a_still_cradle() {
    play(SlingReturn, &[R(2), C, T(1), R(1), T(2)], true, 1);
    play(SlingReturn, &[R(2), C, T(3)], false, 0);
}

#[test]
fn crossing_arms_latches_at_side_and_exhausts_attempts() {
    play(CrossingArms, &[L(1), T(2), C], true, 1);
    play(CrossingArms, &[C, L(1), T(2), C], true, 1);
    play(CrossingArms, &[T(1), C, C], false, 0);
}

#[test]
fn slackline_reel_holds_center_and_snaps_at_limit() {
    play(
        SlacklineReel,
        &[L(1), T(2), R(2), T(2), L(1), T(1), C],
        true,
        5,
    );
    play(SlacklineReel, &[T(2)], false, 1);
}

#[test]
fn air_puck_finishes_after_a_bank_and_rejects_the_same_finish_without_one() {
    play(AirPuck, &[C, T(3)], true, 1);
    play(AirPuck, &[R(2), C, T(3)], false, 0);
}

#[test]
fn lantern_sweep_changes_speed_to_cover_all_buoys() {
    play(LanternSweep, &[L(1), T(1), R(2), T(2), C], true, 3);
    play(LanternSweep, &[T(3), C], false, 2);
}

#[test]
fn landslide_lever_stops_the_stone_and_overshoots() {
    play(LandslideLever, &[T(2), L(1), C, T(1)], true, 1);
    play(LandslideLever, &[T(2), C, T(1)], false, 0);
}

#[test]
fn double_exposure_accepts_both_exposure_plans_and_rejects_a_blank() {
    play(DoubleExposure, &[T(1), R(1), C, T(5)], true, 2);
    play(DoubleExposure, &[T(1), C, T(3), C, T(2)], true, 2);
    play(DoubleExposure, &[R(1), C, T(1)], false, 0);
}

#[test]
fn dye_wake_lifts_over_the_crossing_and_detects_a_double_stamp() {
    play(
        DyeWake,
        &[L(1), C, T(1), C, R(2), T(1), C, T(1), L(2), T(1)],
        true,
        3,
    );
    play(DyeWake, &[C, T(2)], false, 1);
}

#[test]
fn rolling_hinge_reverses_at_the_lock_and_hits_the_second_jamb_without_it() {
    play(RollingHinge, &[R(1), T(2), C, T(2)], true, 1);
    play(RollingHinge, &[R(1), T(4)], false, 0);
}

#[test]
fn belt_bridge_delays_commands_and_distinguishes_brake_from_idle() {
    play(
        BeltBridge,
        &[R(1), C, T(1), L(1), C, T(1), L(1), C, T(2)],
        true,
        3,
    );
    play(BeltBridge, &[C, T(2)], false, 0);
}

#[test]
fn tow_pair_alternates_power_and_detects_a_broken_rope() {
    play(TowPair, &[R(1), T(1), C, T(2), C, T(1), C, T(1)], true, 1);
    play(TowPair, &[R(1), T(2)], false, 0);
}

#[test]
fn tidal_sluice_splits_the_boats_and_detects_the_wrong_exit() {
    play(TidalSluice, &[C, T(2)], true, 2);
    play(TidalSluice, &[L(1), C, T(1), R(1), T(3)], true, 2);
    play(TidalSluice, &[T(3)], false, 1);
}

#[test]
fn brake_stack_lands_slowly_and_crushes_a_shim_at_full_speed() {
    play(BrakeStack, &[T(2), C, R(1), T(1)], true, 1);
    play(BrakeStack, &[T(3)], false, 0);
}

#[test]
fn flywheel_zero_cancels_kicks_and_fails_with_the_same_sign() {
    play(FlywheelZero, &[T(1), C, T(1), L(1), T(1)], true, 1);
    play(FlywheelZero, &[T(1), C, T(2)], false, 0);
}

#[test]
fn magnet_flip_captures_after_the_barrier_and_hits_a_wall_without_reversal() {
    play(MagnetFlip, &[T(2), R(4), C, T(2)], true, 1);
    play(MagnetFlip, &[T(4)], false, 0);
}

#[test]
fn catalog_text_fits_and_ids_are_unique() {
    assert_eq!(GAMES.len(), 20);
    assert!(core::mem::size_of::<Round>() <= 24);
    for (index, entry) in GAMES.iter().enumerate() {
        assert!(entry.title.len() <= 16);
        assert!(entry.objective.len() <= 2);
        assert!(entry.objective.iter().all(|line| line.len() <= 20));
        assert!(GAMES[..index].iter().all(|earlier| earlier.id != entry.id));
    }
}

#[test]
fn batched_and_fragmented_ticks_agree_for_every_id() {
    for entry in GAMES {
        let mut batched = Round::start(entry.id, 0);
        let mut split = batched;
        batched.step(Input::Confirm);
        split.step(Input::Confirm);
        let elapsed = u32::from(READY_MS) + entry.id.timing().0;
        let one = batched.step(Input::Tick(elapsed));
        assert!(split.step(Input::Tick(elapsed - 1)).is_none());
        let two = split.step(Input::Tick(1));
        assert_eq!(batched, split);
        assert_eq!(one.map(|o| (o.won, o.score)), two.map(|o| (o.won, o.score)));
    }
}

#[test]
fn magnet_flip_realtime_fixture_leaves_a_human_input_window() {
    let mut round = Round::start(MagnetFlip, 0);
    for (delta_ms, input) in [
        (1_799, Input::Tick(0)),
        (1, Input::Tick(0)),
        (4_400, Input::Tick(0)),
        (350, Input::Right),
        (350, Input::Right),
        (350, Input::Right),
        (350, Input::Right),
        (500, Input::Confirm),
    ] {
        assert!(round.step(Input::Tick(delta_ms)).is_none());
        assert!(round.step(input).is_none());
    }
    assert!(matches!(
        round.rules,
        Rules::Magnet {
            bead: 4,
            field: 5,
            attract: true,
            ..
        }
    ));
    assert_eq!(round.frame, 2);
    assert!(round.step(Input::Tick(2_499)).is_none());
    let result = round
        .step(Input::Tick(1))
        .expect("trap closes at 10,600 ms");
    assert_eq!((result.won, result.score), (true, 1));
}

struct CheckedOutput(u64);

impl crate::art::PixelOutput for CheckedOutput {
    type Error = ();

    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
        assert!(x >= 16 && x + w <= 224, "x={x}, w={w}");
        assert!(y >= 100 && y + h <= 300, "y={y}, h={h}");
        assert!(w > 0 && h > 0);
        for value in [x, y, w, h, color] {
            self.0 = self.0.wrapping_mul(31).wrapping_add(u64::from(value));
        }
        Ok(())
    }
}

fn drawing(round: &Round) -> u64 {
    let mut output = CheckedOutput(0);
    round.draw(&mut output).expect("pack draw");
    assert_ne!(output.0, 0);
    output.0
}

#[test]
fn every_pack_render_stays_within_the_playfield() {
    for entry in GAMES {
        let mut round = Round::start(entry.id, 0);
        drawing(&round);
        for input in [
            Input::Tick(u32::from(READY_MS)),
            Input::Left,
            Input::Confirm,
            Input::Tick(entry.id.timing().0),
            Input::Right,
            Input::Tick(u32::MAX),
        ] {
            round.step(input);
            assert_eq!(drawing(&round), drawing(&round.visible()));
        }
    }
}

#[test]
fn visible_state_only_changes_on_drawn_timer_boundaries() {
    let mut round = Round::start(MagnetFlip, 0);
    let ready = round.visible();
    round.step(Input::Tick(u32::from(READY_MS - 1)));
    assert_eq!(round.visible(), ready);
    round.step(Input::Tick(1));
    let live = round.visible();
    assert_ne!(live, ready);
    assert_ne!(drawing(&live), drawing(&ready));
    round.step(Input::Tick(u32::from(round.quarter_ms() - 1)));
    assert_eq!(round.visible(), live);
    round.step(Input::Tick(1));
    assert_ne!(drawing(&round), drawing(&live));
}

#[test]
fn visible_projection_clears_counters_that_do_not_change_the_pixels() {
    let mut before = Round::start(ValveCoupler, 0);
    let mut after = before;
    let Rules::Valve { best, .. } = &mut after.rules else {
        unreachable!();
    };
    *best = 2;
    assert_ne!(before, after);
    assert_eq!(before.visible(), after.visible());
    assert_eq!(drawing(&before), drawing(&after));

    before = Round::start(DoubleExposure, 0);
    after = before;
    let Rules::Exposure { remaining, .. } = &mut before.rules else {
        unreachable!();
    };
    *remaining = 1;
    let Rules::Exposure { remaining, .. } = &mut after.rules else {
        unreachable!();
    };
    *remaining = 2;
    assert_ne!(before, after);
    assert_eq!(before.visible(), after.visible());
    assert_eq!(drawing(&before), drawing(&after));
}
