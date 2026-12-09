#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Effect {
    Blocked,
    Continue,
    Win,
    Lose,
}

use Effect::{Blocked, Continue, Lose, Win};

// These declarations keep each game's fields and starting state together.
macro_rules! initial_state {
    ($name:ident { $($field:ident : $kind:ty = $value:expr),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) struct $name { $(pub(super) $field: $kind),+ }
        impl $name {
            pub(super) const START: Self = Self { $($field: $value),+ };
        }
    };
}

initial_state!(Socks {
    dirty: u8 = 2,
    drum: Option<u8> = None,
    line: Option<u8> = None,
    drawer: u8 = 0,
});
impl Socks {
    pub(super) fn commit(&mut self, action: u8, _: u8) -> Effect {
        match action {
            0 if self.dirty > 0 && self.drum.is_none() => {
                self.dirty -= 1;
                self.drum = Some(2);
            }
            1 if self.drum.is_some_and(|moisture| moisture > 0) => self.drum = Some(0),
            2 if self.line.is_none() && self.drum.is_some() => self.line = self.drum.take(),
            3 if self.line == Some(0) => {
                self.line = None;
                self.drawer += 1;
            }
            _ => return Blocked,
        }
        if action != 2 {
            self.line = self.line.map(|moisture| moisture.saturating_sub(1));
        }
        if self.drawer == 2 {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Toast {
    bread: u8 = 3,
    warmth: u8 = 0,
    wrap_turns: u8 = 0,
    crumbs: u8 = 0,
});
impl Toast {
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        let delivery = turn == 3 || turn == 6;
        match action {
            0 if self.bread > 0 && self.warmth == 0 && self.crumbs < 2 => {
                self.bread -= 1;
                self.crumbs += 1;
                self.warmth = 2;
            }
            1 if self.warmth > 0 && self.wrap_turns == 0 => self.wrap_turns = 2,
            2 if self.warmth > 0 => {
                self.warmth = 0;
                self.wrap_turns = 0;
            }
            3 => self.crumbs = 0,
            _ => return Blocked,
        }
        if action != 0 && action != 1 {
            if self.wrap_turns > 0 {
                self.wrap_turns -= 1;
            } else {
                self.warmth = self.warmth.saturating_sub(1);
            }
        }
        match (delivery, action, turn) {
            (true, 2, 6) => Win,
            (true, 2, _) => Continue,
            (true, _, _) => Lose,
            _ => Continue,
        }
    }
}

initial_state!(Ward {
    battery: u8 = 2,
    cooling_debt: u8 = 0
});
impl Ward {
    pub(super) const GRID: [u8; 4] = [5, 1, 1, 3];
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        let grid = Self::GRID[usize::from(turn - 1)];
        let assist = 3_u8.saturating_sub(grid);
        match action {
            0 if grid >= 5 => {
                self.battery = (self.battery + 2).min(4);
                self.cooling_debt = 0;
            }
            1 if self.battery >= assist => {
                self.battery -= assist;
                self.cooling_debt = 0;
            }
            2 => self.cooling_debt += 1,
            3 => return Lose,
            _ => return Blocked,
        }
        if self.cooling_debt >= 2 {
            Lose
        } else if turn == 4 {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Soup {
    liquid: u8 = 4,
    salt: u8 = 0,
    stock: u8 = 2,
    water: u8 = 2,
    bowls: u8 = 0
});
impl Soup {
    pub(super) fn commit(&mut self, action: u8, _: u8) -> Effect {
        match action {
            0 if self.water > 0 && self.liquid < 6 => {
                self.water -= 1;
                self.liquid += 1;
            }
            1 if self.stock > 0 && self.liquid <= 4 => {
                self.stock -= 1;
                self.liquid += 2;
                self.salt += 2;
            }
            2 if self.liquid >= 2 => self.liquid -= 1,
            3 if self.liquid == 4 && self.salt == 2 => {
                self.bowls += 1;
                self.liquid = 0;
                self.salt = 0;
            }
            _ => return Blocked,
        }
        if self.bowls == 2 {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Bridge {
    stock: u8 = 5,
    piers: u8 = 0,
    beams: u8 = 0,
    deck: bool = false
});
impl Bridge {
    pub(super) fn commit(&mut self, action: u8, _: u8) -> Effect {
        if action == 3 {
            return if self.deck && self.beams == 2 && self.piers == 2 {
                Win
            } else {
                Lose
            };
        }
        if self.stock == 0 {
            return Blocked;
        }
        match action {
            0 if self.piers < 2 => self.piers += 1,
            1 if self.beams < 2 => self.beams += 1,
            2 if self.beams == 2 && !self.deck => self.deck = true,
            _ => return Blocked,
        }
        self.stock -= 1;
        Continue
    }
}

initial_state!(Cactus {
    moisture: u8 = 2,
    reserve: u8 = 1
});
impl Cactus {
    pub(super) const SUN: [bool; 5] = [true, true, false, true, true];
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        if action == 0 {
            self.moisture += 2;
        }
        if self.moisture > 5 {
            return Lose;
        }
        if action != 1 && Self::SUN[usize::from(turn - 1)] {
            if self.moisture >= 2 {
                self.reserve += 1;
                self.moisture -= 1;
            } else {
                self.reserve = self.reserve.saturating_sub(1);
            }
        }
        if turn == 5 && (4..=5).contains(&self.reserve) && (1..=3).contains(&self.moisture) {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Landfill {
    bales: u8 = 2,
    marked: bool = false,
    tray: u8 = 0,
    metal: u8 = 0,
    fibre: u8 = 0,
    jam: bool = false,
});
impl Landfill {
    pub(super) fn commit(&mut self, action: u8, _: u8) -> Effect {
        match action {
            0 if self.bales > 0 && !self.marked => {
                self.marked = true;
                self.metal += 1;
            }
            1 if self.bales > 0 && !self.jam && self.tray < 2 => {
                self.bales -= 1;
                self.tray += 1;
                self.jam = !self.marked;
                self.marked = false;
            }
            2 if self.tray > 0 => {
                self.fibre += self.tray;
                self.tray = 0;
            }
            3 if self.jam => {
                self.jam = false;
                self.tray = 0;
            }
            _ => return Blocked,
        }
        if self.metal == 2 && self.fibre == 2 && self.bales == 0 && self.tray == 0 && !self.jam {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Lift {
    bulky: u8 = 3,
    flat: u8 = 2,
    load: u8 = 0,
    trips: u8 = 0
});
impl Lift {
    pub(super) fn commit(&mut self, action: u8, _: u8) -> Effect {
        match action {
            0 if self.bulky > 0 && self.load + 2 <= 5 => {
                self.bulky -= 1;
                self.load += 2;
            }
            1 if self.flat > 0 && self.load < 5 => {
                self.flat -= 1;
                self.load += 1;
            }
            2 if self.load > 0 => {
                let dispatched = self.load;
                self.load = 0;
                self.trips += 1;
                if dispatched < 3 {
                    return Lose;
                }
                if self.trips == 2 {
                    return if self.bulky == 0 && self.flat == 0 {
                        Win
                    } else {
                        Lose
                    };
                }
            }
            _ => return Blocked,
        }
        Continue
    }
}

initial_state!(Moon {
    water: u8 = 3,
    oxygen: u8 = 3,
    carbon: u8 = 0,
    wear: u8 = 0
});
impl Moon {
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        match action {
            0 if self.water > 0 => {
                self.water -= 1;
                self.oxygen = (self.oxygen + 4).min(7);
            }
            1 if self.wear < 2 => {
                self.carbon = self.carbon.saturating_sub(4);
                self.wear += 1;
            }
            2 => self.wear = 0,
            _ => return Blocked,
        }
        self.oxygen = self.oxygen.saturating_sub(1);
        self.carbon += 1;
        if self.oxygen == 0 || self.carbon > 3 {
            Lose
        } else if turn == 6 && self.oxygen >= 2 && self.wear <= 1 {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Blanket {
    heat: [u8; 3] = [2, 1, 1],
    leak: u8 = 0
});
impl Blanket {
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        let [left, middle, right] = self.heat;
        self.heat = match action {
            0 if left > 0 => [left - 1, middle + 1, right],
            1 if middle >= 2 => [left + 1, middle - 2, right + 1],
            2 if right > 0 => [left, middle + 1, right - 1],
            3 => [left + 1, middle + 1, right + 1],
            _ => return Blocked,
        };
        for seat in &mut self.heat {
            self.leak += seat.saturating_sub(3);
            *seat = (*seat).min(3);
        }
        if self.leak > 1 || self.heat.contains(&0) {
            Lose
        } else if turn == 4 {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Puddle {
    street: u8 = 0,
    tank: u8 = 0
});
impl Puddle {
    pub(super) const RAIN: [u8; 6] = [3, 2, 0, 3, 0, 0];
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        let rain = Self::RAIN[usize::from(turn - 1)];
        if action == 2 && rain > 0 {
            return Blocked;
        }
        self.street += rain;
        match action {
            0 => {
                let pumped = self.street.min(3).min(4 - self.tank);
                self.street -= pumped;
                self.tank += pumped;
            }
            2 => self.tank = 0,
            _ => {}
        }
        if self.street > 3 {
            Lose
        } else if turn == 6 && self.street == 0 {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Chairs {
    longs: u8 = 2,
    shorts: u8 = 1,
    bolts: u8 = 2,
    bent: bool = false,
    junk: bool = true,
    stool: bool = false,
    chair: bool = false,
});
impl Chairs {
    pub(super) fn commit(&mut self, action: u8, _: u8) -> Effect {
        match action {
            0 if self.junk => {
                self.junk = false;
                self.shorts += 2;
                self.bent = true;
            }
            1 if self.longs > 0 => {
                self.longs -= 1;
                self.shorts += 2;
            }
            2 if self.shorts >= 4 && self.bent && !self.stool => {
                self.shorts -= 4;
                self.bent = false;
                self.stool = true;
            }
            3 if self.longs > 0 && self.shorts > 0 && self.bolts == 2 && !self.chair => {
                self.longs -= 1;
                self.shorts -= 1;
                self.bolts -= 2;
                self.chair = true;
            }
            _ => return Blocked,
        }
        if self.stool && self.chair {
            Win
        } else if self.longs == 0 && !self.chair {
            Lose
        } else {
            Continue
        }
    }
}

initial_state!(Icebox {
    temperature: i8 = 2,
    packs: u8 = 2
});
impl Icebox {
    pub(super) const DRIFT: [i8; 5] = [2, 1, 3, 0, 2];
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        let drift = Self::DRIFT[usize::from(turn - 1)];
        self.temperature += match action {
            0 => drift - 2,
            1 => (drift - 1).max(0),
            2 if self.packs > 0 => {
                self.packs -= 1;
                drift - 3
            }
            _ => return Blocked,
        };
        if !(1..=4).contains(&self.temperature) {
            Lose
        } else if turn == 5 && self.packs == 1 {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Oven {
    heat: u8 = 0,
    fuel: u8 = 2,
    bake_left: u8 = 0,
    pie_inside: bool = false,
    bun: bool = false,
    pie: bool = false
});
impl Oven {
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        match action {
            0 if self.fuel > 0 => {
                self.fuel -= 1;
                self.heat = 5;
            }
            1 if self.heat >= 2 && self.bake_left == 0 && !self.bun => {
                self.bake_left = 1;
                self.pie_inside = false;
            }
            2 if self.heat >= 2 && self.bake_left == 0 && !self.pie => {
                self.bake_left = 2;
                self.pie_inside = true;
            }
            3 => {}
            _ => return Blocked,
        }
        if self.heat >= 2 && self.bake_left > 0 {
            self.bake_left -= 1;
            if self.bake_left == 0 {
                if self.pie_inside {
                    self.pie = true;
                } else {
                    self.bun = true;
                }
            }
        }
        self.heat = self.heat.saturating_sub(1);
        if turn >= 4 && !self.bun {
            Lose
        } else if self.bun && self.pie {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Yard {
    red: bool = false,
    blue: bool = false,
    sent: u8 = 0
});
impl Yard {
    pub(super) const ARRIVALS_RED: [bool; 6] = [false, true, false, true, true, false];
    pub(super) const DEPARTURES: [Option<bool>; 6] =
        [None, Some(true), Some(false), None, Some(true), Some(false)];
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        let shift = usize::from(turn - 1);
        let arrival_red = Self::ARRIVALS_RED[shift];
        match action {
            0 if arrival_red && !self.red => self.red = true,
            1 if !arrival_red && !self.blue => self.blue = true,
            2 => {}
            _ => return Blocked,
        }
        if let Some(red) = Self::DEPARTURES[shift] {
            let buffer = if red { &mut self.red } else { &mut self.blue };
            if !*buffer {
                return Lose;
            }
            *buffer = false;
            self.sent += 1;
        }
        if turn == 6 {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Noise {
    loads: u8 = 3,
    vibration: u8 = 0,
    complaints: u8 = 0
});
impl Noise {
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        match action {
            0 if self.loads > 0 => {
                self.loads = self.loads.saturating_sub(2);
                self.vibration += 3;
            }
            1 if self.loads > 0 => {
                self.loads -= 1;
                self.vibration += 1;
            }
            2 => self.vibration = self.vibration.saturating_sub(2),
            _ => return Blocked,
        }
        if (turn == 2 || turn == 4) && self.vibration > 2 {
            self.complaints += 1;
        }
        self.vibration = self.vibration.saturating_sub(1);
        if turn == 4 && self.loads == 0 && self.complaints <= 1 {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Dish {
    dish: u8 = 0,
    mount: u8 = 0,
    stock: u8 = 4
});
impl Dish {
    pub(super) fn commit(&mut self, action: u8, _: u8) -> Effect {
        if action == 3 {
            return if self.dish >= 2 && self.mount >= 2 && self.dish.abs_diff(self.mount) <= 1 {
                Win
            } else {
                Lose
            };
        }
        if self.stock == 0 {
            return Blocked;
        }
        match action {
            0 => self.dish += 2,
            1 => self.mount += 1,
            2 if self.dish > 0 => {
                self.dish -= 1;
                self.mount += 1;
            }
            _ => return Blocked,
        }
        self.stock -= 1;
        Continue
    }
}

initial_state!(Biscuits {
    flour: u8 = 3,
    biscuits: u8 = 0,
    trust: u8 = 2
});
impl Biscuits {
    pub(super) const WAGE: [u8; 6] = [0, 1, 0, 3, 0, 2];
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        match action {
            0 if self.flour > 0 => {
                self.flour -= 1;
                self.biscuits += 3;
            }
            1 if self.biscuits >= 2 => {
                self.biscuits -= 2;
                self.flour += 2;
            }
            2 if self.biscuits > 0 => {
                self.biscuits -= 1;
                self.trust = (self.trust + 1).min(4);
            }
            _ => return Blocked,
        }
        let wage = Self::WAGE[usize::from(turn - 1)];
        self.trust = self
            .trust
            .saturating_sub(wage.saturating_sub(self.biscuits));
        self.biscuits = self.biscuits.saturating_sub(wage);
        if self.trust == 0 {
            Lose
        } else if turn == 6 && self.trust >= 3 && self.biscuits >= 1 {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Kiln {
    heat: u8 = 0,
    fuel: u8 = 4,
    tile: u8 = 0,
    cup: u8 = 0
});
impl Kiln {
    pub(super) fn commit(&mut self, action: u8, _: u8) -> Effect {
        match action {
            0 | 1 if self.fuel > 0 => {
                self.fuel -= 1;
                self.heat += action + 1;
            }
            2 => self.heat = self.heat.saturating_sub(1),
            _ => return Blocked,
        }
        if self.heat > 4 || (self.heat >= 3 && self.tile < 2) {
            return Lose;
        }
        if (1..=2).contains(&self.heat) {
            self.tile = (self.tile + 1).min(2);
        } else if (3..=4).contains(&self.heat) {
            self.cup = (self.cup + 1).min(2);
        }
        if self.tile == 2 && self.cup == 2 {
            Win
        } else {
            Continue
        }
    }
}

initial_state!(Returns {
    shells: u8 = 3, wide_latches: u8 = 1, narrow_latches: u8 = 1,
    installed: Option<bool> = Some(true), returned: bool = true, narrow_fixed: bool = false,
});
impl Returns {
    pub(super) fn commit(&mut self, action: u8, turn: u8) -> Effect {
        match action {
            0 if self.installed.is_none() && self.shells > 0 && self.wide_latches > 0 => {
                self.shells -= 1;
                self.wide_latches -= 1;
                self.installed = Some(true);
            }
            1 if self.installed.is_none() && self.shells > 0 && self.narrow_latches > 0 => {
                self.shells -= 1;
                self.narrow_latches -= 1;
                self.installed = Some(false);
            }
            2 if self.installed.is_some() => {
                if self.installed.take() == Some(true) {
                    self.wide_latches += 1;
                } else {
                    self.narrow_latches += 1;
                }
                self.returned = false;
            }
            3 if self.installed.is_some() && !self.returned => {
                let wide = self.installed == Some(true);
                if (wide && !self.narrow_fixed) || (!wide && self.narrow_fixed) {
                    self.returned = true;
                } else {
                    self.installed = None;
                    if wide {
                        return Win;
                    }
                    self.narrow_fixed = true;
                }
            }
            _ => return Blocked,
        }
        let shells_required = if self.narrow_fixed { 1 } else { 2 };
        if turn == 6 || (self.returned && self.shells < shells_required) {
            Lose
        } else {
            Continue
        }
    }
}
