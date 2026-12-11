extern crate std;

use crate::game::{Screen, CARE_ARRIVAL_MS};
use crate::{Game, PixelOutput, Region, VisualFrame, HEIGHT, WIDTH};
use core::convert::Infallible;
use std::{vec, vec::Vec};
use tama_domain::{ElapsedMillis, InputEvent, InputEvent::*};

use super::{Doorstep, COOLDOWN_MS};

fn input(game: &mut Game, events: &[InputEvent]) {
    for &event in events {
        game.input(event);
    }
}

fn tick(game: &mut Game, ms: u32) {
    game.input(Tick(ElapsedMillis::new(ms)));
}

fn wash(game: &mut Game) {
    input(game, &[Confirm, Confirm, RotateRight, Confirm]);
}

fn bedroom(game: &mut Game) {
    input(game, &[OpenRooms, RotateRight, RotateRight, Confirm]);
    assert_eq!(game.active_room(), 0);
}

fn open_door(game: &mut Game) {
    input(game, &[Confirm, RotateLeft, Confirm]);
}

#[test]
fn wash_must_complete_and_pass_the_powered_grace_period() {
    let mut door = Doorstep::default();
    door.advance(COOLDOWN_MS - 1);
    door.wash(3);
    door.advance(1);
    assert!(!door.ready());
    door.advance(1);
    assert!(!door.ready());
    door.advance(1);
    assert!(door.ready());
}

#[test]
fn pending_slot_has_no_backlog_and_dismissal_requires_a_fresh_wash() {
    let mut door = Doorstep::default();
    door.wash(1);
    door.advance(COOLDOWN_MS);
    door.wash(100);
    assert!(door.ready());
    door.dismiss();
    door.advance(u32::MAX);
    assert!(!door.ready());

    door.wash(1);
    door.advance(1);
    assert!(door.ready());
    door.dismiss();
    door.wash(1);
    door.advance(COOLDOWN_MS - 1);
    assert!(!door.ready());
    door.advance(1);
    assert!(door.ready());
}

#[test]
fn visitors_follow_the_roster_and_repeat_order_wraps_past_the_host() {
    let mut visit = Doorstep::default();
    let mut unlocked = 1;
    for visitor in 1..6 {
        assert_eq!(visit.visitor(unlocked, 6, 0), visitor);
        visit.greet(visitor, &mut unlocked);
    }
    for visitor in [3, 4, 5, 0, 1, 3] {
        assert_eq!(visit.visitor(unlocked, 6, 2), visitor);
        visit.greet(visitor, &mut unlocked);
        assert_eq!(unlocked, 6);
    }
}

#[test]
fn greeting_is_the_only_natural_step_that_changes_the_unlock_checkpoint() {
    let mut game = Game::default();
    wash(&mut game);
    tick(&mut game, COOLDOWN_MS + 2_400);
    bedroom(&mut game);
    assert!(game.show_door_envelope());
    let before = game.save_checkpoint();
    let mut restored = Game::restore(&game.snapshot()).unwrap();
    assert_eq!(restored.save_checkpoint(), before);
    tick(&mut restored, COOLDOWN_MS + 2_400);
    assert!(!restored.show_door_envelope());

    open_door(&mut game);
    assert!(matches!(
        game.screen,
        Screen::Doorstep {
            visitor: 1,
            later: false,
            ..
        }
    ));
    assert_eq!(game.save_checkpoint(), before);
    game.input(Confirm);
    assert!(game.at_home());
    assert_eq!(game.active_resident(), 0);
    assert_eq!(game.resident_count(), 2);

    let after = game.save_checkpoint();
    let mut changes = before
        .into_iter()
        .zip(after)
        .filter(|(old, new)| old != new);
    assert_eq!(changes.next(), Some((1, 2)));
    assert_eq!(changes.next(), None);
    let mut restored = Game::restore(&game.snapshot()).unwrap();
    assert_eq!(restored.save_checkpoint(), after);
    assert_eq!(restored.active_resident(), 0);
    assert!(!restored.show_door_envelope());
    wash(&mut restored);
    tick(&mut restored, 3_000);
    bedroom(&mut restored);
    assert!(!restored.show_door_envelope());
    tick(&mut restored, COOLDOWN_MS);
    assert!(restored.show_door_envelope());

    let other_slot = Game::new_with_resident(0).unwrap();
    assert_eq!(other_slot.resident_count(), 1);
    assert!(!other_slot.show_door_envelope());
}

#[test]
fn care_game_and_save_warning_can_take_priority_without_consuming_the_offer() {
    let mut game = Game::default();
    wash(&mut game);
    tick(&mut game, COOLDOWN_MS);
    assert!(!game.show_door_envelope());
    bedroom(&mut game);
    game.set_save_warning(true);
    assert!(!game.show_door_envelope());
    input(
        &mut game,
        &[
            Confirm,
            RotateRight,
            RotateRight,
            RotateRight,
            RotateRight,
            Confirm,
        ],
    );
    assert_eq!(game.screen_name(), "rooms");
    game.input(Back);
    game.set_save_warning(false);
    assert!(game.show_door_envelope());

    input(&mut game, &[Confirm, Confirm, Confirm]);
    assert_eq!(game.active_room(), 1);
    assert!(!game.show_door_envelope());
    tick(&mut game, 3_000);
    input(&mut game, &[OpenRooms, RotateLeft, Confirm]);
    assert!(game.show_door_envelope());

    input(&mut game, &[Confirm, RotateRight, Confirm, Confirm]);
    assert_eq!(game.screen_name(), "reaction");
    assert!(!game.show_door_envelope());
    tick(&mut game, 4_000);
    assert_eq!(game.screen_name(), "result");
    assert!(!game.show_door_envelope());
    tick(&mut game, 3_000);
    assert!(game.show_door_envelope());

    open_door(&mut game);
    game.set_save_warning(true);
    assert!(game.at_home());
    assert!(!game.show_door_envelope());
    game.set_save_warning(false);
    assert!(game.show_door_envelope());
    open_door(&mut game);
    assert_eq!(game.screen_name(), "doorstep");
}

#[test]
fn back_and_later_decline_without_unlocking_and_diagnostics_are_independent() {
    for decline in [&[Back][..], &[RotateRight, Confirm]] {
        let mut game = Game::default();
        wash(&mut game);
        tick(&mut game, COOLDOWN_MS);
        bedroom(&mut game);
        open_door(&mut game);
        let before = game.save_checkpoint();
        input(&mut game, decline);
        assert!(game.at_home());
        assert_eq!(game.save_checkpoint(), before);
        tick(&mut game, COOLDOWN_MS + 2_400);
        assert!(!game.show_door_envelope());

        game.input(Visit);
        assert_eq!(game.resident_count(), 2);
        game.input(Confirm);
        assert_eq!(game.active_resident(), 1);
        assert!(!game.show_door_envelope());
    }
}

#[test]
fn back_dismisses_the_visible_envelope_before_leaving_the_slot() {
    let mut game = Game::default();
    assert!(game.back_returns_to_title());
    wash(&mut game);
    tick(&mut game, COOLDOWN_MS + 2_400);
    bedroom(&mut game);
    let checkpoint = game.save_checkpoint();
    assert!(game.at_home());
    assert!(!game.back_returns_to_title());

    game.input(Back);
    assert!(game.at_home());
    assert!(game.back_returns_to_title());
    assert!(!game.show_door_envelope());
    assert_eq!(game.save_checkpoint(), checkpoint);
}

struct Pixels(Vec<u16>);

impl Pixels {
    fn new() -> Self {
        Self(vec![0; usize::from(WIDTH) * usize::from(HEIGHT)])
    }
}

impl PixelOutput for Pixels {
    type Error = Infallible;

    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Infallible> {
        assert!(x + w <= WIDTH && y + h <= HEIGHT);
        for row in y..y + h {
            let start = usize::from(row) * usize::from(WIDTH) + usize::from(x);
            self.0[start..start + usize::from(w)].fill(color);
        }
        Ok(())
    }
}

#[test]
fn dirty_render_matches_full_when_envelope_appears_and_after_dismissing() {
    let mut game = Game::default();
    tick(&mut game, COOLDOWN_MS + 2_400);
    wash(&mut game);
    tick(&mut game, CARE_ARRIVAL_MS);
    bedroom(&mut game);
    let mut previous = None;
    let mut painted = Pixels::new();
    let mut compare = |game: &Game| {
        let visual = VisualFrame::capture(game);
        if let Some(region) = visual.damage_since(previous.as_ref()) {
            visual.draw_region(&mut painted, region).unwrap();
        }
        let mut full = Pixels::new();
        visual.draw_region(&mut full, Region::FULL).unwrap();
        assert_eq!(painted.0, full.0);
        previous = Some(visual);
    };
    compare(&game);
    assert!(!game.show_door_envelope());
    tick(&mut game, 1_750);
    assert!(game.show_door_envelope());
    compare(&game);
    game.input(Confirm);
    compare(&game);
    game.input(RotateLeft);
    compare(&game);
    game.input(Confirm);
    compare(&game);
    game.input(RotateRight);
    compare(&game);
    tick(&mut game, 450);
    compare(&game);
    game.input(Confirm);
    assert!(!game.show_door_envelope());
    compare(&game);
}
