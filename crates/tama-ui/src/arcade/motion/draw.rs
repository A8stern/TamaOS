use crate::art::{label, number, panel, PixelOutput};

use super::{
    rules::{lantern_step, subject, valve_input, BUOYS, KICKS, LOAD},
    Round, Rules,
};

const INK: u16 = 0x3968;
const PAPER: u16 = 0xffdd;
const MARK: u16 = 0xff37;

impl Round {
    pub(in crate::arcade) fn draw<D: PixelOutput>(&self, out: &mut D) -> Result<(), D::Error> {
        panel(out, 16, 105, 208, 184, PAPER)?;
        if self.ready_ms != 0 {
            label(out, "READY", 27, 119, 2, INK)?;
        } else {
            label(out, "MOVES LEFT", 27, 119, 1, INK)?;
            number(out, self.id.timing().1 - self.frame, 96, 116)?;
            for part in 0..4 {
                let x = 137 + part * 17;
                let filled = part <= self.remainder_ms / self.quarter_ms();
                out.fill(x, 119, 14, 8, if filled { INK } else { MARK })?;
            }
        }
        draw_rules(out, self.rules, self.frame)
    }
}

fn draw_rules<D: PixelOutput>(out: &mut D, rules: Rules, frame: u8) -> Result<(), D::Error> {
    match rules {
        Rules::Tram {
            x,
            speed,
            drag,
            braked,
        } => {
            track(out, "TRAM", 147, 10, bit(9), x)?;
            read(out, "SPEED", speed, 28, 207)?;
            read(out, "DRAG", drag, 126, 207)?;
            line(out, if braked { "BRAKE ON" } else { "C  APPLY BRAKE" })
        }
        Rules::Lift {
            height,
            vent,
            lifted,
            ledge,
        } => {
            track(out, "LIFT HEIGHT", 147, 5, bit(2) | bit(4), height)?;
            read(out, "VENT", vent, 28, 207)?;
            line(
                out,
                match (lifted, ledge) {
                    (true, false) => "UP  LEDGE NEEDS L",
                    (true, true) => "UP  DOCK NEEDS R",
                    (false, _) => "C  SWITCH LIFT",
                },
            )
        }
        Rules::Dolly {
            a,
            b,
            samples,
            recorded,
            replay,
        } => {
            track(out, "A  RECORDING", 142, 5, bit(1), a)?;
            track(out, "B  REPLAY", 199, 5, bit(3), b)?;
            for i in 0..recorded {
                number(
                    out,
                    samples[usize::from(i)].unsigned_abs(),
                    159 + u16::from(i) * 16,
                    145,
                )?;
            }
            line(
                out,
                match replay {
                    Some(_) => "MOVE B TO MARK 3",
                    None if recorded == 3 => "C  START REPLAY",
                    None => "RECORD 3 FRAMES",
                },
            )
        }
        Rules::Spring {
            tension,
            cap,
            shots,
            closed,
        } => {
            track(
                out,
                "TENSION",
                147,
                4,
                bit(i8::try_from(closed).unwrap_or(0) + 2),
                tension,
            )?;
            read(out, "CAP", cap, 28, 207)?;
            read(out, "SHOTS", i8::try_from(3 - shots).unwrap_or(0), 126, 207)?;
            line(out, "C  RELEASE")
        }
        Rules::Valve {
            ratio,
            coupled,
            streak,
            ..
        } => {
            read(out, "NEXT SPEED", valve_input(frame + 1), 28, 148)?;
            read(out, "RATIO", ratio, 94, 148)?;
            read(out, "TARGET", 2, 160, 148)?;
            track(out, "TRANSFER", 199, 4, bit(3), streak as i8)?;
            line(
                out,
                if coupled {
                    "CLUTCH CLOSED"
                } else {
                    "C  CLOSE CLUTCH"
                },
            )
        }
        Rules::Sling { cradle, flight } => {
            let (origin, age) = flight.unwrap_or((cradle, 0));
            let dock = (origin + 1) % 6;
            let position = (origin + 2 * age as i8) % 6;
            track(out, "ORBIT", 142, 6, bit(dock), position)?;
            track(out, "CRADLE", 199, 6, bit(dock), cradle)?;
            line(
                out,
                if flight.is_some() {
                    "MEET THE OUTLINE"
                } else {
                    "C  LAUNCH"
                },
            )
        }
        Rules::Arms {
            a,
            b,
            motion,
            attempts,
        } => {
            let bays = bit(2) | bit(4);
            track(out, "ARM A", 142, 5, bays, a)?;
            track(out, "ARM B", 199, 5, bays, b)?;
            read(out, "DRIVE B", motion, 28, 261)?;
            read(out, "TRIES", (2 - attempts) as i8, 126, 261)
        }
        Rules::Reel { slack, speed, .. } => {
            track(out, "SLACK", 147, 5, bit(1) | bit(2) | bit(3), slack)?;
            read(out, "REEL", speed, 28, 207)?;
            read(
                out,
                "NEXT LOAD",
                LOAD.get(usize::from(frame)).copied().unwrap_or(0),
                126,
                207,
            )?;
            line(
                out,
                if frame >= 5 {
                    "C  TIE AT 2"
                } else {
                    "STAY IN BAND"
                },
            )
        }
        Rules::Puck {
            x,
            speed,
            bumper,
            shot,
            used,
            banks,
        } => {
            track(out, "PUCK", 142, 7, bit(2), x)?;
            track(out, "BUMPER", 199, 7, 0, if used { -1 } else { bumper })?;
            if shot.is_none() {
                line(out, "C  FIRE")
            } else {
                read(out, "VELOCITY", speed, 28, 261)?;
                read(out, "BANKS", banks as i8, 126, 261)
            }
        }
        Rules::Lantern {
            heading,
            setting,
            lit,
        } => {
            track(out, "BEAM", 142, 8, u16::from(BUOYS), heading)?;
            track(out, "LIT BUOYS", 199, 8, u16::from(lit), -1)?;
            read(out, "STEP", lantern_step(setting), 28, 261)?;
            label(out, "C CLEAR", 126, 261, 1, INK)
        }
        Rules::Stone {
            x,
            velocity,
            selected,
            gravity,
            switched,
        } => {
            track(out, "STONE", 147, 8, bit(3), x)?;
            read(out, "VELOCITY", velocity, 28, 207)?;
            read(out, "GRAVITY", gravity, 94, 207)?;
            if !switched {
                read(out, "SET", [-2, -1, 1][selected as usize], 160, 207)?;
            }
            line(
                out,
                if switched {
                    "LEVER USED"
                } else {
                    "C  SWITCH GRAVITY"
                },
            )
        }
        Rules::Exposure {
            length,
            remaining,
            hits,
        } => {
            let portraits = (1..=6)
                .filter(|n| subject(*n))
                .fold(0, |mask, n| mask | bit(n as i8 - 1));
            track(out, "PORTRAIT FRAMES", 147, 6, portraits, frame as i8)?;
            read(out, "LENGTH", length, 28, 207)?;
            read(out, "HITS", hits as i8, 126, 207)?;
            line(
                out,
                if remaining == 0 {
                    "C  OPEN SHUTTER"
                } else {
                    "SHUTTER OPEN"
                },
            )
        }
        Rules::Brush {
            x,
            drift,
            down,
            marks,
        } => {
            track(out, "BRUSH", 142, 5, 0b1110, x)?;
            track(out, "PAINT", 199, 5, u16::from(marks), -1)?;
            read(out, "DRIFT", drift, 28, 261)?;
            label(
                out,
                if down { "BRUSH DOWN" } else { "BRUSH UP" },
                126,
                261,
                1,
                INK,
            )
        }
        Rules::Hinge {
            angle,
            reversed,
            locked,
        } => {
            track(out, "GATE TRAVEL", 147, 5, bit(2) | bit(4), frame as i8)?;
            read(out, "ANGLE", if reversed { -angle } else { angle }, 28, 207)?;
            read(out, "ARCH NEEDS", if frame < 2 { 1 } else { -1 }, 126, 207)?;
            line(
                out,
                if locked {
                    "LOCKED  C FLIPS"
                } else {
                    "C  FLIP LINK"
                },
            )
        }
        Rules::Belt {
            command,
            input,
            output,
            legs,
        } => {
            track(out, "DOCK LEGS", 147, 4, bit(3), legs as i8)?;
            option(out, "IN", input, 28, 207)?;
            option(out, "OUT", output, 94, 207)?;
            read(out, "SET", command, 160, 207)?;
            line(out, "C  LOAD COMMAND")
        }
        Rules::Tow {
            front,
            rear,
            drive,
            power_front,
        } => {
            track(out, "FRONT CART", 142, 6, bit(4), front)?;
            track(out, "REAR CART", 199, 6, bit(3), rear)?;
            read(out, "DRIVE", drive, 28, 261)?;
            label(
                out,
                if power_front { "C  FRONT" } else { "C  REAR" },
                126,
                261,
                1,
                INK,
            )
        }
        Rules::Sluice {
            a,
            b,
            current,
            reverse,
            ..
        } => {
            track(out, "BOAT A", 142, 5, bit(4), a)?;
            track(out, "BOAT B", 199, 5, bit(0), b)?;
            read(out, "FLOW A", current, 28, 261)?;
            read(
                out,
                "FLOW B",
                if reverse { -current } else { current },
                126,
                261,
            )
        }
        Rules::Stamp {
            height,
            wedge,
            braked,
        } => {
            track(out, "HEIGHT", 147, 8, bit(wedge), height)?;
            read(out, "WEDGE", wedge, 28, 207)?;
            read(out, "SPEED", if braked { 1 } else { 2 }, 126, 207)?;
            line(
                out,
                if braked {
                    "BRAKE ON"
                } else {
                    "C  RELEASE BRAKE"
                },
            )
        }
        Rules::Flywheel {
            sign,
            coupled,
            applied,
            twist,
        } => {
            track(out, "TWIST", 142, 9, bit(4), twist + 4)?;
            read(
                out,
                "NEXT KICK",
                KICKS.get(usize::from(frame)).copied().unwrap_or(0),
                28,
                207,
            )?;
            read(out, "SIGN", sign, 96, 207)?;
            read(out, "APPLIED", applied as i8, 160, 207)?;
            line(out, if coupled { "COUPLING ON" } else { "C  COUPLE" })
        }
        Rules::Magnet {
            bead,
            field,
            attract,
            crossed,
        } => {
            track(out, "BEAD", 142, 7, bit(4) | bit(5), bead)?;
            track(out, "MAGNET", 199, 7, bit(5), field)?;
            label(
                out,
                if crossed { "CROSSED" } else { "BARRIER 4" },
                28,
                261,
                1,
                INK,
            )?;
            label(
                out,
                if attract { "ATTRACT" } else { "REPEL" },
                126,
                261,
                1,
                INK,
            )
        }
    }
}

fn bit(position: i8) -> u16 {
    if (0..16).contains(&position) {
        1 << position
    } else {
        0
    }
}

fn track<D: PixelOutput>(
    out: &mut D,
    name: &str,
    y: u16,
    cells: u16,
    marks: u16,
    position: i8,
) -> Result<(), D::Error> {
    label(out, name, 28, y, 1, INK)?;
    let stride = 180 / cells;
    for cell in 0..cells {
        let x = 28 + cell * stride;
        let y = y + 13;
        let w = stride - 3;
        out.fill(x, y, w, 23, INK)?;
        out.fill(x + 1, y + 1, w - 2, 21, PAPER)?;
        if marks & (1 << cell) != 0 {
            out.fill(x + 2, y + 3, w - 4, 17, MARK)?;
            out.fill(x + 3, y + 15, w - 6, 3, INK)?;
        }
        if i8::try_from(cell).ok() == Some(position) {
            out.fill(x + (w - 8) / 2, y + 5, 8, 8, INK)?;
        }
        label(
            out,
            DIGITS[usize::from(cell)],
            x + (w - 5) / 2,
            y + 27,
            1,
            INK,
        )?;
    }
    Ok(())
}

const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];

fn read<D: PixelOutput>(
    out: &mut D,
    name: &str,
    value: i8,
    x: u16,
    y: u16,
) -> Result<(), D::Error> {
    label(out, name, x, y, 1, INK)?;
    let offset = if value < 0 {
        out.fill(x, y + 18, 8, 2, INK)?;
        11
    } else {
        0
    };
    number(out, value.unsigned_abs(), x + offset, y + 12)
}

fn option<D: PixelOutput>(
    out: &mut D,
    name: &str,
    value: Option<i8>,
    x: u16,
    y: u16,
) -> Result<(), D::Error> {
    match value {
        Some(value) => read(out, name, value, x, y),
        None => {
            label(out, name, x, y, 1, INK)?;
            label(out, "EMPTY", x, y + 15, 1, INK)
        }
    }
}

fn line<D: PixelOutput>(out: &mut D, hint: &str) -> Result<(), D::Error> {
    label(out, hint, 28, 261, 1, INK)
}
