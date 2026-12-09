use crate::art::{label, number, panel, PixelOutput};

use super::play::{Play, State};
use super::rules::{Biscuits, Cactus, Icebox, Puddle, Ward, Yard};

const INK: u16 = 0x3928;
const PAPER: u16 = 0xffdd;
const LIME: u16 = 0xceed;
const PEACH: u16 = 0xfe55;
const RULE: u16 = 0xe6b8;

#[derive(Clone, Copy)]
enum Readout {
    Number(u8),
    Text(&'static str),
}

use Readout::{Number as N, Text as T};

const fn yes_no(flag: bool) -> Readout {
    T(if flag { "YES" } else { "NO" })
}

const fn slot(value: Option<u8>) -> Readout {
    match value {
        Some(moisture) => N(moisture),
        None => T("EMPTY"),
    }
}

fn metrics<D: PixelOutput>(out: &mut D, cells: &[(&str, Readout)]) -> Result<(), D::Error> {
    for (index, (heading, value)) in cells.iter().enumerate() {
        let x = 20 + 104 * (index as u16 % 2);
        let y = 124 + 21 * (index as u16 / 2);
        label(out, heading, x, y, 1, INK)?;
        match value {
            N(value) => number(out, *value, x + 61, y - 2)?,
            T(text) => label(out, text, x + 61, y, 1, INK)?,
        }
        out.fill(x, y + 13, 94, 1, RULE)?;
    }
    Ok(())
}

pub(super) fn playfield<D: PixelOutput>(play: Play, out: &mut D) -> Result<(), D::Error> {
    let next = play.turn.min(play.state.id().limit() - 1);
    label(out, "TURN", 20, 103, 1, INK)?;
    number(out, next + 1, 53, 100)?;
    label(out, "/", 67, 103, 1, INK)?;
    number(out, play.state.id().limit(), 77, 100)?;

    let hint = match play.state {
        State::Socks(s) => {
            metrics(
                out,
                &[
                    ("DIRTY", N(s.dirty)),
                    ("DRUM WET", slot(s.drum)),
                    ("LINE WET", slot(s.line)),
                    ("DRAWER", N(s.drawer)),
                ],
            )?;
            [
                "WASH LOADS ONE PAIR",
                "SPIN DRIES DRUM PAIR",
                "HANG MOVES PAIR TO LINE",
                "PAIR STORES DRY SOCKS",
            ][usize::from(play.choice)]
        }
        State::Toast(s) => {
            metrics(
                out,
                &[
                    ("BREAD", N(s.bread)),
                    ("WARMTH", N(s.warmth)),
                    ("CRUMBS", N(s.crumbs)),
                    ("WRAP TURNS", N(s.wrap_turns)),
                    (
                        "ORDER",
                        if next == 2 || next == 5 {
                            T("NOW")
                        } else {
                            T("WAIT")
                        },
                    ),
                ],
            )?;
            [
                "BREAD -1 / WARMTH 2",
                "HOLD WARMTH TWO TURNS",
                "SERVE ON TURN 3 OR 6",
                "CLEAR THE CRUMB TRAY",
            ][usize::from(play.choice)]
        }
        State::Ward(s) => {
            metrics(
                out,
                &[
                    ("BATTERY", N(s.battery)),
                    ("COOL DEBT", N(s.cooling_debt)),
                    ("GRID NOW", N(Ward::GRID[usize::from(next)])),
                ],
            )?;
            label(out, "GRID BY TURN  5 1 1 3", 20, 205, 1, INK)?;
            [
                "SURPLUS GRID / BATTERY +2",
                "SPEND BATTERY FOR BOTH",
                "SKIP COOLING / DEBT +1",
                "SKIP OXYGEN / FAIL",
            ][usize::from(play.choice)]
        }
        State::Soup(s) => {
            metrics(
                out,
                &[
                    ("LIQUID", N(s.liquid)),
                    ("SALT", N(s.salt)),
                    ("STOCK", N(s.stock)),
                    ("WATER", N(s.water)),
                    ("BOTTLES", N(s.bowls)),
                ],
            )?;
            [
                "ADD 1 LIQUID",
                "ADD 2 LIQUID AND 2 SALT",
                "BOIL OFF 1 LIQUID",
                "AT 4 LIQUID AND 2 SALT",
            ][usize::from(play.choice)]
        }
        State::Bridge(s) => {
            metrics(
                out,
                &[
                    ("STOCK", N(s.stock)),
                    ("PIERS", N(s.piers)),
                    ("BEAMS", N(s.beams)),
                    ("DECK", yes_no(s.deck)),
                    ("TEST LOAD", N(4)),
                    ("PER PIER", 4_u8.checked_div(s.piers).map_or(T("NONE"), N)),
                ],
            )?;
            [
                "SPEND 1 STOCK / PIER +1",
                "SPEND 1 STOCK / BEAM +1",
                "TWO BEAMS / SPEND 1 STOCK",
                "TEST LOAD 4 / LIMIT 2 PER PIER",
            ][usize::from(play.choice)]
        }
        State::Cactus(s) => {
            metrics(
                out,
                &[
                    ("SOIL", N(s.moisture)),
                    ("RESERVE", N(s.reserve)),
                    (
                        "WEATHER",
                        T(if Cactus::SUN[usize::from(next)] {
                            "SUN"
                        } else {
                            "CLOUD"
                        }),
                    ),
                ],
            )?;
            label(out, "SUN SUN CLOUD SUN SUN", 20, 205, 1, INK)?;
            [
                "ADD 2 MOISTURE / MAX 5",
                "SKIP DIRECT SUN",
                "SUN USES SOIL TO GROW",
            ][usize::from(play.choice)]
        }
        State::Landfill(s) => {
            metrics(
                out,
                &[
                    ("BALES", N(s.bales)),
                    ("PULP", N(s.tray)),
                    ("METAL", N(s.metal)),
                    ("FIBRE", N(s.fibre)),
                    ("SORTED", yes_no(s.marked)),
                    ("JAMMED", yes_no(s.jam)),
                ],
            )?;
            [
                "RECOVER METAL FROM FIRST BALE",
                "PULP +1 / MIXED BALE JAMS",
                "MOVE ALL PULP TO FIBRE",
                "CLEAR JAM AND DISCARD PULP",
            ][usize::from(play.choice)]
        }
        State::Lift(s) => {
            metrics(
                out,
                &[
                    ("BULKY LEFT", N(s.bulky)),
                    ("FLAT LEFT", N(s.flat)),
                    ("LOAD / 5", N(s.load)),
                    ("TRIPS / 2", N(s.trips)),
                ],
            )?;
            [
                "LOAD A SIZE-2 PARCEL",
                "LOAD A SIZE-1 PARCEL",
                "DISPATCH A LOAD OF 3 TO 5",
            ][usize::from(play.choice)]
        }
        State::Moon(s) => {
            metrics(
                out,
                &[
                    ("WATER", N(s.water)),
                    ("OXYGEN", N(s.oxygen)),
                    ("CO2", N(s.carbon)),
                    ("WEAR", N(s.wear)),
                ],
            )?;
            label(out, "EACH TURN  O2 -1 / CO2 +1", 20, 205, 1, INK)?;
            [
                "WATER -1 / OXYGEN +4",
                "CO2 -4 / WEAR +1",
                "RESET SCRUBBER WEAR",
            ][usize::from(play.choice)]
        }
        State::Blanket(s) => {
            metrics(
                out,
                &[
                    ("LEFT", N(s.heat[0])),
                    ("MIDDLE", N(s.heat[1])),
                    ("RIGHT", N(s.heat[2])),
                    ("LEAK", N(s.leak)),
                ],
            )?;
            [
                "MOVE 1 HEAT TO MIDDLE",
                "MOVE 1 HEAT TO EACH SIDE",
                "MOVE 1 HEAT TO MIDDLE",
                "ADD 1 HEAT TO EACH SEAT",
            ][usize::from(play.choice)]
        }
        State::Puddle(s) => {
            metrics(
                out,
                &[
                    ("STREET", N(s.street)),
                    ("TANK / 4", N(s.tank)),
                    ("RAIN NOW", N(Puddle::RAIN[usize::from(next)])),
                    ("DOOR LIP", N(3)),
                ],
            )?;
            label(out, "RAIN BY TURN  3 2 0 3 0 0", 20, 205, 1, INK)?;
            [
                "PUMP UP TO 3 INTO TANK",
                "LET RAIN COLLECT",
                "ON DRY TURN / EMPTY TANK",
            ][usize::from(play.choice)]
        }
        State::Chairs(s) => {
            metrics(
                out,
                &[
                    ("LONGS", N(s.longs)),
                    ("SHORTS", N(s.shorts)),
                    ("BOLTS", N(s.bolts)),
                    ("BENT BOLT", yes_no(s.bent)),
                    ("STOOL", yes_no(s.stool)),
                    ("CHAIR", yes_no(s.chair)),
                    ("JUNK", yes_no(s.junk)),
                ],
            )?;
            [
                "JUNK INTO 2 SHORTS AND BENT BOLT",
                "LONG INTO 2 SHORTS",
                "4 SHORTS AND BENT BOLT",
                "1 LONG 1 SHORT AND 2 BOLTS",
            ][usize::from(play.choice)]
        }
        State::Icebox(s) => {
            metrics(
                out,
                &[
                    ("TEMP", N(s.temperature.max(0) as u8)),
                    ("PACKS", N(s.packs)),
                    ("DRIFT", N(Icebox::DRIFT[usize::from(next)] as u8)),
                ],
            )?;
            label(out, "HEAT BY TURN  2 1 3 0 2", 20, 205, 1, INK)?;
            ["DRIFT MINUS 2", "BLOCK 1 DRIFT", "DRIFT MINUS 3 / ICE -1"][usize::from(play.choice)]
        }
        State::Oven(s) => {
            metrics(
                out,
                &[
                    ("HEAT", N(s.heat)),
                    ("FUEL", N(s.fuel)),
                    ("STEPS LEFT", N(s.bake_left)),
                    (
                        "IN OVEN",
                        T(if s.bake_left == 0 {
                            "EMPTY"
                        } else if s.pie_inside {
                            "PIE"
                        } else {
                            "BUN"
                        }),
                    ),
                    ("BUN DONE", yes_no(s.bun)),
                    ("PIE DONE", yes_no(s.pie)),
                ],
            )?;
            label(out, "BAKE AT HEAT 2+ / HEAT -1 PER TURN", 20, 205, 1, INK)?;
            [
                "FUEL -1 / HEAT SET TO 5",
                "LOAD BUN / NEEDS 1 STEP",
                "LOAD PIE / NEEDS 2 STEPS",
                "LET CURRENT BATCH BAKE",
            ][usize::from(play.choice)]
        }
        State::Yard(s) => {
            let shift = usize::from(next);
            metrics(
                out,
                &[
                    ("RED BAY", yes_no(s.red)),
                    ("BLUE BAY", yes_no(s.blue)),
                    (
                        "ARRIVAL",
                        T(if Yard::ARRIVALS_RED[shift] {
                            "RED"
                        } else {
                            "BLUE"
                        }),
                    ),
                    (
                        "SEND NOW",
                        T(match Yard::DEPARTURES[shift] {
                            Some(true) => "RED",
                            Some(false) => "BLUE",
                            None => "NONE",
                        }),
                    ),
                    ("SENT / 4", N(s.sent)),
                ],
            )?;
            label(out, "ARR  B R B R R B / OUT  - R B - R B", 20, 205, 1, INK)?;
            [
                "STORE RED ARRIVAL",
                "STORE BLUE ARRIVAL",
                "DISCARD CURRENT ARRIVAL",
            ][usize::from(play.choice)]
        }
        State::Noise(s) => {
            metrics(
                out,
                &[
                    ("LOADS", N(s.loads)),
                    ("VIBRATION", N(s.vibration)),
                    ("COMPLAINTS", N(s.complaints)),
                ],
            )?;
            label(out, "TEST IN TURNS 2 AND 4  /  LIMIT 2", 20, 205, 1, INK)?;
            [
                "WASH 2 / VIBRATION +3",
                "WASH 1 / VIBRATION +1",
                "VIBRATION -2 BEFORE CHECK",
            ][usize::from(play.choice)]
        }
        State::Dish(s) => {
            metrics(
                out,
                &[
                    ("STOCK", N(s.stock)),
                    ("GAP", N(s.dish.abs_diff(s.mount))),
                    ("DISH", N(s.dish)),
                    ("MOUNT", N(s.mount)),
                ],
            )?;
            [
                "SPEND 1 STOCK / DISH +2",
                "SPEND 1 STOCK / MOUNT +1",
                "SPEND 1 / DISH -1 / MOUNT +1",
                "CHECK HEIGHTS AND GAP",
            ][usize::from(play.choice)]
        }
        State::Biscuits(s) => {
            metrics(
                out,
                &[
                    ("FLOUR", N(s.flour)),
                    ("BISCUITS", N(s.biscuits)),
                    ("TRUST", N(s.trust)),
                    ("WAGE NOW", N(Biscuits::WAGE[usize::from(next)])),
                ],
            )?;
            label(out, "WAGES BY TURN  0 1 0 3 0 2", 20, 205, 1, INK)?;
            [
                "1 FLOUR FOR 3 BISCUITS",
                "2 BISCUITS FOR 2 FLOUR",
                "1 BISCUIT FOR 1 TRUST",
            ][usize::from(play.choice)]
        }
        State::Kiln(s) => {
            metrics(
                out,
                &[
                    ("HEAT", N(s.heat)),
                    ("FUEL", N(s.fuel)),
                    ("TILE / 2", N(s.tile)),
                    ("CUP / 2", N(s.cup)),
                ],
            )?;
            label(out, "TILE HEAT 1 TO 2 / CUP HEAT 3 TO 4", 20, 205, 1, INK)?;
            [
                "FUEL -1 / HEAT +1",
                "FUEL -1 / HEAT +2",
                "COOL BY 1 WITHOUT FUEL",
            ][usize::from(play.choice)]
        }
        State::Returns(s) => {
            metrics(
                out,
                &[
                    ("SHELLS", N(s.shells)),
                    ("ORDER", T(if s.narrow_fixed { "WIDE" } else { "NARROW" })),
                    ("WIDE PART", N(s.wide_latches)),
                    ("THIN PART", N(s.narrow_latches)),
                    (
                        "ON BENCH",
                        T(match s.installed {
                            Some(true) => "WIDE",
                            Some(false) => "NARROW",
                            None => "EMPTY",
                        }),
                    ),
                    ("REJECTED", yes_no(s.returned)),
                ],
            )?;
            [
                "SHELL -1 / WIDE LATCH -1",
                "SHELL -1 / NARROW LATCH -1",
                "RECOVER LATCH / LOSE SHELL",
                "MATCH THE CURRENT ORDER",
            ][usize::from(play.choice)]
        }
    };

    let actions = play.actions();
    let selected = usize::from(play.choice);
    for (row, index) in [
        (selected + actions.len() - 1) % actions.len(),
        selected,
        (selected + 1) % actions.len(),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 218 + row as u16 * 22;
        panel(out, 18, y, 204, 20, if row == 1 { LIME } else { PAPER })?;
        label(out, actions[index], 27, y + 3, 2, INK)?;
    }
    if play.blocked {
        panel(out, 18, 286, 204, 12, PEACH)?;
        label(out, "UNAVAILABLE / TURN KEPT", 20, 289, 1, INK)
    } else {
        label(out, hint, 20, 289, 1, INK)
    }
}
