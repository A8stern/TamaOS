use super::rules::{self, Effect};

macro_rules! roster {
    ($($id:ident($limit:literal, $title:literal, [$line1:literal, $line2:literal], [$($action:literal),+]);)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(in crate::arcade) enum Id { $($id),+ }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) enum State { $($id(rules::$id)),+ }

        impl Id {
            pub(super) const fn limit(self) -> u8 {
                match self { $(Self::$id => $limit),+ }
            }

            pub(super) const fn actions(self) -> &'static [&'static str] {
                match self { $(Self::$id => &[$($action),+]),+ }
            }

        }

        pub(super) static ENTRIES: &[super::Entry<Id>] = &[
            $(super::Entry { id: Id::$id, title: $title, objective: &[$line1, $line2] }),+
        ];

        impl State {
            const fn from_id(id: Id) -> Self {
                match id { $(Id::$id => Self::$id(rules::$id::START)),+ }
            }

            pub(super) const fn id(self) -> Id {
                match self { $(Self::$id(_) => Id::$id),+ }
            }

            fn commit(&mut self, choice: u8, turn: u8) -> Effect {
                match self { $(Self::$id(state) => state.commit(choice, turn)),+ }
            }
        }
    };
}

roster! {
    Socks(7, "Sock Census", ["Put 2 dry pairs", "in the drawer."], ["Wash", "Spin", "Hang", "Pair"]);
    Toast(6, "Toast Embassy", ["Serve warm toast", "on turns 3 and 6."], ["Toast", "Wrap", "Serve", "Wipe"]);
    Ward(4, "Blackout Ward", ["Keep oxygen and", "cooling online."], ["Charge", "Assist", "Oxygen", "Cooling"]);
    Soup(8, "Soup of Theseus", ["Bottle two pots:", "4 liquid, 2 salt."], ["Water", "Stock", "Reduce", "Bottle"]);
    Bridge(6, "Scaffold & Span", ["Build and test", "a two-pier span."], ["Pier", "Beam", "Deck", "Load Test"]);
    Cactus(5, "Cactus Daycare", ["Reserve 4 to 5.", "Soil 1 to 3."], ["Water", "Shade", "Air"]);
    Landfill(6, "Landfill Jam", ["Recover 2 metal", "and 2 fibre."], ["Magnet", "Shred", "Screen", "Unload"]);
    Lift(7, "Pillow Lift", ["Lift all parcels", "in two trips."], ["Bulky", "Flat", "Send"]);
    Moon(6, "Moonbase Breath", ["Oxygen 2 or more.", "Wear at most 1."], ["Electrolyse", "Scrub", "Service"]);
    Blanket(4, "Blanket Senate", ["Warm every seat.", "Leak at most 1."], ["Left", "Middle", "Right", "Fluff"]);
    Puddle(6, "Puddle Permits", ["Drain the street", "without flooding."], ["Pump", "Hold", "Release"]);
    Chairs(5, "Chair Repair", ["Build one stool", "and one chair."], ["Salvage", "Cut", "Stool", "Chair"]);
    Icebox(5, "Icebox Lifeline", ["Keep temp 1 to 4.", "Save 1 ice pack."], ["Vent", "Seal", "Ice"]);
    Oven(7, "Odd Job Oven", ["Bun by turn 4.", "Pie by turn 7."], ["Preheat", "Bun", "Pie", "Cool"]);
    Yard(6, "Switchyard", ["Meet four crate", "departures."], ["To Red", "To Blue", "Bypass"]);
    Noise(4, "Blanket Wash", ["Wash all 3 loads.", "Max 1 complaint."], ["Turbo", "Gentle", "Pause"]);
    Dish(5, "Observatory", ["Raise both to 2.", "Lock at gap 0-1."], ["Rough Cut", "Shim", "Trim", "Lock"]);
    Biscuits(6, "Biscuit Co-op", ["Trust 3 or more.", "Keep 1 biscuit."], ["Bake", "Barter", "Hand Out"]);
    Kiln(5, "Kiln Queue", ["Fire tile and cup", "without cracks."], ["Low", "High", "Off"]);
    Returns(6, "Shutter Returns", ["Fit narrow first,", "then wide."], ["Build Wide", "Build Narrow", "Strip", "Fit"]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Play {
    pub(super) state: State,
    pub(super) turn: u8,
    pub(super) choice: u8,
    pub(super) blocked: bool,
    outcome: Option<bool>,
}

impl Play {
    pub(super) const fn start(id: Id) -> Self {
        Self {
            state: State::from_id(id),
            turn: 0,
            choice: 0,
            blocked: false,
            outcome: None,
        }
    }

    pub(super) fn actions(self) -> &'static [&'static str] {
        self.state.id().actions()
    }

    pub(super) fn rotate(&mut self, right: bool) {
        if self.outcome.is_some() {
            return;
        }
        let count = self.actions().len() as u8;
        self.choice = if right {
            (self.choice + 1) % count
        } else {
            (self.choice + count - 1) % count
        };
        self.blocked = false;
    }

    pub(super) fn confirm(&mut self) -> Option<bool> {
        if self.outcome.is_some() {
            return self.outcome;
        }
        let turn = self.turn + 1;
        let mut next = self.state;
        let effect = next.commit(self.choice, turn);
        self.blocked = effect == Effect::Blocked;
        if self.blocked {
            return None;
        }
        self.state = next;
        self.turn = turn;
        self.outcome = match effect {
            Effect::Win => Some(true),
            Effect::Lose => Some(false),
            Effect::Continue if turn == self.state.id().limit() => Some(false),
            Effect::Continue
                if (0..self.actions().len() as u8).all(|choice| {
                    let mut preview = self.state;
                    preview.commit(choice, turn + 1) == Effect::Blocked
                }) =>
            {
                Some(false)
            }
            _ => None,
        };
        self.outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replay(id: Id, actions: &[u8], expected: bool) -> Play {
        use super::super::{Input, Round};

        let mut round = Round::start(id, 0);
        for (index, &target) in actions.iter().enumerate() {
            while round.0.choice != target {
                let input = if index % 2 == 0 {
                    Input::Right
                } else {
                    Input::Left
                };
                assert!(round.step(input).is_none());
            }
            let visible = round.visible();
            assert!(round.step(Input::Tick(1000)).is_none());
            assert!(round.visible() == visible);
            let outcome = round
                .step(Input::Confirm)
                .map(|result| (result.won, result.score));
            assert!(!round.0.blocked, "{id:?} blocked at turn {}", index + 1);
            assert_eq!(
                outcome,
                (index + 1 == actions.len()).then_some((expected, u8::from(expected))),
                "{id:?} turn {}",
                index + 1
            );
        }
        round.0
    }

    macro_rules! fixtures {
        ($($win:ident, $lose:ident: $id:ident, [$($good:literal),+], [$($bad:literal),+];)+) => {
            $(
                #[test] fn $win() { replay(Id::$id, &[$($good),+], true); }
                #[test] fn $lose() { replay(Id::$id, &[$($bad),+], false); }
            )+
        };
    }

    fixtures! {
        socks_dry_while_washing, socks_spin_both_runs_out: Socks, [0,2,0,1,3,2,3], [0,1,2,3,0,1,2];
        toast_serves_both_windows, toast_misses_first_window: Toast, [0,1,2,3,0,2], [3,3,3];
        ward_battery_bridges_outage, ward_cooling_debt: Ward, [0,1,1,1], [2,2];
        soup_concentrates_first_pot, soup_wastes_ingredients: Soup, [1,2,2,3,1,0,0,3], [1,2,2,2,1,0,2,0];
        bridge_holds_payload, bridge_tests_without_piers: Bridge, [0,1,0,1,2,3], [1,1,2,3];
        cactus_balances_growth_and_soil, cactus_overwaters: Cactus, [0,2,1,2,0], [0,0,0];
        landfill_sorts_both_bales, landfill_shreds_mixed_bale: Landfill, [0,1,0,1,2], [1,3,0,1,2];
        lift_dispatches_two_full_enough_trips, lift_dispatches_too_light: Lift, [0,1,1,2,0,0,2], [0,2];
        moon_services_scrubber, moon_runs_out_of_oxygen: Moon, [0,1,1,2,1,0], [2,2,2];
        blanket_redistributes, blanket_leaks: Blanket, [0,3,1,0], [3,3,3];
        puddle_discharges_on_dry_turns, puddle_floods: Puddle, [0,1,2,0,2,0], [1,1];
        chairs_preserve_long_blank, chairs_cut_both_blanks: Chairs, [0,1,3,2], [1,1];
        icebox_holds_safe_band, icebox_overcools: Icebox, [1,0,2,1,1], [0,2];
        oven_reuses_residual_heat, oven_misses_bun_deadline: Oven, [0,1,2,3], [3,3,3,3];
        yard_buffers_early_crate, yard_misses_red_dispatch: Yard, [1,0,2,0,2,1], [1,2];
        noise_spaces_turbo_from_inspection, noise_gets_two_complaints: Noise, [0,2,1,2], [2,0,2,0];
        dish_reuses_offcut, dish_locks_misaligned: Dish, [0,0,2,1,3], [0,1,3];
        biscuits_fund_payroll, biscuits_overdraw_trust: Biscuits, [0,1,0,0,2,0], [0,1,0,1];
        kiln_fires_low_first, kiln_cracks_tile: Kiln, [0,0,1,2], [1,1];
        returns_recovers_wide_latch, returns_repeats_wrong_width: Returns, [2,1,3,0,3], [2,0,3,2,0,3];
    }

    #[test]
    fn catalog_fits_shared_title_and_objectives() {
        assert_eq!(ENTRIES.len(), 20);
        for entry in ENTRIES {
            let (id, title, lines) = (entry.id, entry.title, entry.objective);
            assert!(title.chars().count() <= 16, "{title}");
            assert!(
                lines.iter().all(|line| line.chars().count() <= 17),
                "{title}"
            );
            assert!((3..=4).contains(&id.actions().len()));
        }
    }

    #[test]
    fn blocked_choice_preserves_material_and_turn() {
        let mut play = Play::start(Id::Soup);
        let initial = play.state;
        play.rotate(false);
        assert_eq!(play.actions()[usize::from(play.choice)], "Bottle");
        assert_eq!(play.confirm(), None);
        assert!(play.blocked);
        assert_eq!(play.state, initial);
        assert_eq!(play.turn, 0);
        play.rotate(true);
        assert_eq!(play.choice, 0);
        assert!(!play.blocked);
    }

    #[test]
    fn terminal_round_stays_terminal_until_a_fresh_start() {
        let mut play = replay(Id::Bridge, &[3], false);
        let terminal = play;
        play.rotate(true);
        assert_eq!(play.confirm(), Some(false));
        assert_eq!(play, terminal);
        assert_eq!(Play::start(Id::Bridge).turn, 0);
    }
}
