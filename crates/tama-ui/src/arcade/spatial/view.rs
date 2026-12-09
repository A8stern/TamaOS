use crate::art::{label, PixelOutput};

use super::geometry::{bit, component, neighbor, range, EDGES};
use super::rules::{
    catchments, downhill, fold_stacks, heights, lanes_available, seam, trace, xray, Board,
    ALL_EDGES, ANCHORS, CULTURE_TARGET, LANES, LEAVES, MIRRORS, SKYLINE, SOCKETS, SPORE_EDITS,
    WEIGHTS,
};
use super::Round;

const INK: u16 = 0x3928;
const PAPER: u16 = 0xef1b;
const MINT: u16 = 0xc719;
const PEACH: u16 = 0xfd78;
const RED: u16 = 0x9802;

#[derive(Clone, Copy)]
struct Grid {
    x: u16,
    y: u16,
    side: u8,
    size: u16,
}

impl Grid {
    fn new(x: u16, y: u16, side: u8, size: u16) -> Self {
        Self { x, y, side, size }
    }

    fn pos(self, cell: u8) -> (u16, u16) {
        (
            self.x + u16::from(cell % self.side) * self.size,
            self.y + u16::from(cell / self.side) * self.size,
        )
    }

    fn center(self, cell: u8) -> (u16, u16) {
        let (x, y) = self.pos(cell);
        (x + self.size / 2, y + self.size / 2)
    }

    fn tile<D: PixelOutput>(self, out: &mut D, cell: u8, color: u16) -> Result<(), D::Error> {
        let (x, y) = self.pos(cell);
        out.fill(x, y, self.size - 1, self.size - 1, color)
    }

    fn base<D: PixelOutput>(self, out: &mut D) -> Result<(), D::Error> {
        for cell in 0..self.side * self.side {
            self.tile(out, cell, PAPER)?;
        }
        Ok(())
    }

    fn mark<D: PixelOutput>(self, out: &mut D, cell: u8, ch: u8) -> Result<(), D::Error> {
        let (x, y) = self.center(cell);
        let scale = if self.size >= 24 { 2 } else { 1 };
        mark(out, ch, x - 2 * scale, y - 3 * scale, scale, INK)
    }

    fn ring<D: PixelOutput>(self, out: &mut D, cell: u8, color: u16) -> Result<(), D::Error> {
        let (x, y) = self.pos(cell);
        frame(out, x, y, self.size - 1, self.size - 1, color)
    }

    fn seam<D: PixelOutput>(self, out: &mut D, a: u8, b: u8, color: u16) -> Result<(), D::Error> {
        let (x, y) = self.pos(b);
        if a + 1 == b {
            out.fill(x - 1, y + 1, 3, self.size - 2, color)
        } else {
            out.fill(x + 1, y - 1, self.size - 2, 3, color)
        }
    }

    fn mask<D: PixelOutput>(self, out: &mut D, mask: u32) -> Result<(), D::Error> {
        for cell in 0..self.side * self.side {
            self.tile(out, cell, if mask & bit(cell) == 0 { PAPER } else { MINT })?;
            if mask & bit(cell) != 0 {
                self.mark(out, cell, b'!')?;
            }
        }
        Ok(())
    }
}

fn frame<D: PixelOutput>(
    out: &mut D,
    x: u16,
    y: u16,
    w: u16,
    h: u16,
    color: u16,
) -> Result<(), D::Error> {
    out.fill(x, y, w, 2, color)?;
    out.fill(x, y + h - 2, w, 2, color)?;
    out.fill(x, y, 2, h, color)?;
    out.fill(x + w - 2, y, 2, h, color)
}

fn mark<D: PixelOutput>(
    out: &mut D,
    ch: u8,
    x: u16,
    y: u16,
    scale: u16,
    color: u16,
) -> Result<(), D::Error> {
    label(
        out,
        char::from(ch).encode_utf8(&mut [0; 4]),
        x,
        y,
        scale,
        color,
    )
}

fn text<D: PixelOutput>(out: &mut D, text: &str, x: u16, y: u16) -> Result<(), D::Error> {
    label(out, text, x, y, 1, INK)
}

fn digits<D: PixelOutput>(out: &mut D, value: u8, x: u16, y: u16) -> Result<(), D::Error> {
    if value >= 10 {
        mark(out, b'0' + value / 10, x, y, 1, INK)?;
    }
    mark(
        out,
        b'0' + value % 10,
        x + if value >= 10 { 6 } else { 0 },
        y,
        1,
        INK,
    )
}

fn stroke<D: PixelOutput>(
    out: &mut D,
    from: (u16, u16),
    to: (u16, u16),
    color: u16,
    dotted: bool,
) -> Result<(), D::Error> {
    let (dx, dy) = (from.0.abs_diff(to.0), from.1.abs_diff(to.1));
    let steps = dx.max(dy).max(1);
    let at = |i: u16| {
        let axis = |a: u16, b: u16| (a * (steps - i) + b * i) / steps;
        (axis(from.0, to.0), axis(from.1, to.1))
    };
    for i in (0..=steps).step_by(if dotted { 6 } else { 2 }) {
        let (x, y) = at(i);
        out.fill(x, y, 2, 2, color)?;
    }
    Ok(())
}

fn chars<D: PixelOutput>(grid: Grid, out: &mut D, cells: &[u8]) -> Result<(), D::Error> {
    grid.base(out)?;
    for (i, &ch) in cells.iter().enumerate() {
        grid.mark(out, i as u8, ch)?;
    }
    Ok(())
}

fn arrow(direction: u8) -> &'static str {
    ["NORTH", "EAST", "SOUTH", "WEST"][usize::from(direction)]
}

impl Round {
    pub(super) fn draw_playfield<D: PixelOutput>(&self, out: &mut D) -> Result<(), D::Error> {
        let n = self.board.choices(self.operand);
        let focus = (self.focus < n).then_some(self.focus);
        self.draw_board(out, focus)?;
        out.fill(16, 264, 208, 35, if self.blocked { PEACH } else { PAPER })?;
        let command = focus.map_or_else(
            || {
                if self.operand.is_some() {
                    "CANCEL"
                } else if self.focus == n {
                    "RESET"
                } else {
                    "LEAVE"
                }
            },
            |focus| self.command(focus),
        );
        label(out, command, 22, 269, 2, INK)?;
        if self.blocked {
            text(out, self.blocked_reason(), 22, 288)?;
        } else {
            text(out, "< TURN >   CONFIRM", 22, 288)?;
        }
        if let Some(left) = self.left {
            text(out, "LEFT", 183, 270)?;
            digits(out, left, 211, 270)?;
        }
        Ok(())
    }

    fn blocked_reason(&self) -> &'static str {
        match self.board {
            Board::Biscuits(_) => "NO BISCUIT CAN SLIDE",
            Board::Lanes { .. } => "NOTHING TO UNDO",
            Board::Trolleys(_) => "BOTH NEED A CLEAR PATH",
            Board::Echo(_) => "SOCKET OCCUPIED",
            Board::Luggage { count: 2, .. } if self.focus == 1 => "SIDE STACK FULL",
            Board::Luggage { .. } if self.focus == 2 => "SIDE STACK EMPTY",
            Board::Luggage { .. } => "NO CASES LEFT",
            Board::Tripod { pivot, .. } if self.focus >= 4 && ![1, 6, 11, 22].contains(&pivot) => {
                "NO TURNTABLE HERE"
            }
            Board::Tripod { .. } => "FOOTPRINT BLOCKED",
            Board::Spores { .. } => "EDIT ONE SPORE FIRST",
            _ => "BLOCKED",
        }
    }

    fn command(&self, focus: u8) -> &'static str {
        let i = usize::from(focus);
        match self.board {
            Board::Quilt(_) => ["FLIP NW", "FLIP NE", "FLIP SW", "FLIP SE"][i],
            Board::Survey(_) => "CUT / JOIN",
            Board::Roads(_) => "BUILD / REMOVE",
            Board::Prism(_) => "FLIP MIRROR",
            Board::Belts(_) => match self.operand {
                Some(line) if line < 3 => ["EAST", "WEST"][i],
                Some(_) => ["SOUTH", "NORTH"][i],
                None => "CHOOSE LINE",
            },
            Board::Biscuits(_) | Board::Trolleys(_) => arrow(focus),
            Board::Towers(_) => {
                if self.operand.is_some() {
                    ["WRITE 1", "WRITE 2", "WRITE 3", "WRITE 4"][i]
                } else {
                    "CHOOSE CELL"
                }
            }
            Board::Fold(first) => {
                let crease = first.map_or(focus, |a| (2 - (a & 2)) + focus);
                [
                    "LEFT TO RIGHT",
                    "RIGHT TO LEFT",
                    "TOP TO BOTTOM",
                    "BOTTOM TO TOP",
                ][usize::from(crease)]
            }
            Board::Lanes { trail, length } => {
                let (count, _) = lanes_available(&trail[..usize::from(length)]);
                if focus == count {
                    "UNDO"
                } else {
                    "TAKE LANE"
                }
            }
            Board::Paint { .. } => "APPLY STRIP",
            Board::Echo(_) => {
                if self.operand.is_some() {
                    "MOVE HERE"
                } else {
                    ["SELECT B", "SELECT C"][i]
                }
            }
            Board::Rain { .. } => ["SADDLE A", "SADDLE B", "INSPECT FLOW"][i],
            Board::Luggage { .. } => ["SEND", "STORE", "RELEASE"][i],
            Board::Tripod { .. } => {
                if focus < 4 {
                    arrow(focus)
                } else {
                    ["TURN CW", "TURN CCW"][i - 4]
                }
            }
            Board::Spores { generation, .. } => {
                if generation == 1 {
                    "ADVANCE"
                } else if focus == 4 {
                    "RUN"
                } else {
                    "EDIT SPORE"
                }
            }
            Board::Parcels(_) => {
                if self.operand.is_some() {
                    "INSERT HERE"
                } else {
                    "PICK TAG"
                }
            }
            Board::Gears(_) => [
                "TURN A +", "TURN A -", "TURN B +", "TURN B -", "TURN C +", "TURN C -",
            ][i],
            Board::Xray(_) => {
                if self.operand.is_some() {
                    "TOGGLE CUBE"
                } else {
                    ["LOWER LAYER", "UPPER LAYER"][i]
                }
            }
            Board::Patch(_) => {
                if self.operand.is_some() {
                    "SWAP HERE"
                } else {
                    "SELECT TILE"
                }
            }
        }
    }

    fn draw_board<D: PixelOutput>(&self, out: &mut D, focus: Option<u8>) -> Result<(), D::Error> {
        let large = Grid::new(54, 118, 5, 26);
        let small = Grid::new(37, 127, 3, 32);
        let four = Grid::new(42, 127, 4, 27);
        let goal = Grid::new(161, 133, 3, 16);
        match self.board {
            Board::Quilt(stitches) => {
                text(out, "WEAVE", 37, 112)?;
                text(out, "TARGET", 161, 112)?;
                small.mask(out, u32::from(stitches))?;
                goal.mask(out, 0b110011101)?;
                if let Some(focus) = focus {
                    let top = [0, 1, 3, 4][usize::from(focus)];
                    for cell in [top, top + 1, top + 3, top + 4] {
                        small.ring(out, cell, RED)?;
                    }
                }
            }
            Board::Survey(cuts) => draw_survey(out, small, cuts, focus)?,
            Board::Roads(roads) => draw_roads(out, roads, focus)?,
            Board::Prism(slants) => draw_prism(out, large, slants, focus)?,
            Board::Belts(cells) => {
                chars(small, out, &cells)?;
                chars(goal, out, b"IABCDEFGH")?;
                text(out, "TARGET", 161, 112)?;
                let line = self.operand.or(focus);
                if let Some(line) = line {
                    for i in 0..3 {
                        small.ring(
                            out,
                            if line < 3 {
                                line * 3 + i
                            } else {
                                i * 3 + line - 3
                            },
                            RED,
                        )?;
                    }
                }
            }
            Board::Biscuits(cells) => {
                large.base(out)?;
                for wall in [6, 13, 16] {
                    large.mark(out, wall, b'X')?;
                }
                for (i, cell) in cells.into_iter().enumerate() {
                    large.tile(out, cell, MINT)?;
                    large.mark(out, cell, b'A' + i as u8)?;
                }
                for (i, cell) in [2, 0, 7].into_iter().enumerate() {
                    large.ring(out, cell, INK)?;
                    let (x, y) = large.pos(cell);
                    mark(out, b'1' + i as u8, x + 3, y + 3, 1, INK)?;
                }
                if let Some(direction) = focus {
                    for cell in super::geometry::tilt(cells, direction) {
                        large.ring(out, cell, RED)?;
                    }
                }
                text(out, "A:1   B:2   C:3", 54, 106)?;
            }
            Board::Towers(cells) => draw_towers(out, four, cells, self.operand.or(focus))?,
            Board::Fold(first) => {
                let stacks = fold_stacks(first, None);
                for (i, stack) in stacks.iter().enumerate() {
                    if let Some(depth) = stack.iter().rposition(|letter| *letter != 0) {
                        four.tile(out, i as u8, PAPER)?;
                        four.mark(out, i as u8, stack[depth])?;
                        if depth != 0 {
                            let (x, y) = four.pos(i as u8);
                            mark(out, stack[0], x + 3, y + 3, 1, INK)?;
                        }
                    }
                }
                if let Some(focus) = focus {
                    let crease = first.map_or(focus, |a| (2 - (a & 2)) + focus);
                    for i in 0..16 {
                        let axis = if crease < 2 { i % 4 } else { i / 4 };
                        if stacks[usize::from(i)][0] != 0 && (axis < 2) == (crease % 2 == 0) {
                            four.ring(out, i, RED)?;
                        }
                    }
                }
                text(out, "PRINT", 166, 119)?;
                chars(Grid::new(166, 134, 2, 20), out, b"GHCD")?;
                text(out, "LOWER", 166, 183)?;
                text(out, "RIGHT", 166, 195)?;
                if first.is_some() {
                    text(out, "TOP BIG", 166, 215)?;
                    text(out, "BASE SMALL", 160, 227)?;
                }
                text(
                    out,
                    if first.is_some() {
                        "FOLDS: 1/2"
                    } else {
                        "FOLDS: 0/2"
                    },
                    42,
                    245,
                )?;
            }
            Board::Lanes { trail, length } => {
                draw_lanes(out, &trail[..usize::from(length)], focus)?
            }
            Board::Trolleys(cells) => {
                large.base(out)?;
                for wall in [6, 8, 16, 18] {
                    large.mark(out, wall, b'X')?;
                }
                for (i, cell) in cells.into_iter().enumerate() {
                    large.tile(out, cell, MINT)?;
                    large.mark(out, cell, b'A' + i as u8)?;
                }
                for (i, cell) in [19, 5].into_iter().enumerate() {
                    large.ring(out, cell, INK)?;
                    let (x, y) = large.pos(cell);
                    mark(out, b'1' + i as u8, x + 3, y + 3, 1, INK)?;
                }
                if let Some(direction) = focus {
                    for (i, &cell) in cells.iter().enumerate() {
                        if let Some(next) = neighbor(cell, (direction + 2 * i as u8) % 4, 5) {
                            large.ring(out, next, RED)?;
                        }
                    }
                }
                text(out, "A TO 1   B TO 2", 54, 106)?;
            }
            Board::Paint { cells, used } => {
                chars(four, out, &cells)?;
                text(out, "TARGET", 164, 119)?;
                chars(Grid::new(164, 133, 4, 14), out, b".BD.ABDACCDC.BD.")?;
                for strip in 0..4 {
                    mark(
                        out,
                        b'A' + strip,
                        164 + u16::from(strip) * 13,
                        207,
                        1,
                        if used & (1 << strip) == 0 { INK } else { RED },
                    )?;
                }
                if let Some(strip) = focus.and_then(|n| {
                    (0..4)
                        .filter(|strip| used & (1 << strip) == 0)
                        .nth(usize::from(n))
                }) {
                    for i in 0..4 {
                        four.ring(out, [4 + i, 4 * i + 1, 8 + i, 4 * i + 2][strip], RED)?;
                    }
                }
            }
            Board::Echo(cells) => draw_echo(out, cells, self.operand, focus)?,
            Board::Rain { raised, inspect } => draw_rain(out, four, raised, inspect, focus)?,
            Board::Luggage {
                stored,
                count,
                arrival,
                delivered,
            } => draw_luggage(out, stored, count, arrival, delivered)?,
            Board::Tripod { pivot, angle } => {
                large.base(out)?;
                for wall in [8, 12, 15, 18] {
                    large.mark(out, wall, b'X')?;
                }
                for dir in [(angle + 1) % 4, (angle + 2) % 4] {
                    if let Some(arm) = neighbor(pivot, dir, 5) {
                        large.tile(out, arm, MINT)?;
                        let (x, y) = large.pos(arm);
                        mark(out, b'O', x + 7, y + 9, 2, INK)?;
                    }
                }
                large.tile(out, pivot, PEACH)?;
                let (x, y) = large.pos(pivot);
                mark(out, b'P', x + 7, y + 9, 2, INK)?;
                for dock in [11, 10, 6] {
                    large.ring(out, dock, INK)?;
                }
                let (x, y) = large.pos(11);
                mark(out, b'P', x + 3, y + 3, 1, INK)?;
                for turntable in [1, 6, 11, 22] {
                    let (x, y) = large.pos(turntable);
                    mark(out, b'+', x + 17, y + 3, 1, INK)?;
                }
                text(out, "+ TURN   P PIVOT", 54, 106)?;
            }
            Board::Spores {
                live, generation, ..
            } => {
                let dish = Grid::new(22, 119, 5, 25);
                dish.mask(out, live)?;
                text(out, "TARGET", 158, 107)?;
                Grid::new(158, 122, 5, 12).mask(out, CULTURE_TARGET)?;
                text(out, "GEN", 158, 191)?;
                digits(out, generation, 188, 191)?;
                text(out, "ORTHOGONAL ONLY", 22, 246)?;
                text(out, "BIRTH 2  LIVE 1-2", 117, 246)?;
                if generation == 0 {
                    for (i, cell) in SPORE_EDITS.into_iter().enumerate() {
                        dish.ring(out, cell, if focus == Some(i as u8) { RED } else { INK })?;
                    }
                }
            }
            Board::Parcels(tags) => draw_parcels(out, tags, self.operand, focus)?,
            Board::Gears(angles) => draw_gears(out, angles, focus)?,
            Board::Xray(cubes) => draw_xray(out, cubes, self.operand, focus)?,
            Board::Patch(tiles) => draw_patch(out, tiles, self.operand, focus)?,
        }
        Ok(())
    }
}

fn draw_survey<D: PixelOutput>(
    out: &mut D,
    grid: Grid,
    cuts: u16,
    focus: Option<u8>,
) -> Result<(), D::Error> {
    let open = ALL_EDGES ^ cuts;
    grid.base(out)?;
    for (i, &weight) in WEIGHTS.iter().enumerate() {
        let cell = i as u8;
        grid.mark(out, cell, b'0' + weight)?;
        let area = component(open, cell);
        let mut anchors = ANCHORS
            .iter()
            .enumerate()
            .filter(|(_, (anchor, _))| area & (1 << anchor) != 0);
        let first = anchors.next();
        let symbol = if let Some(i) = ANCHORS.iter().position(|&(anchor, _)| anchor == cell) {
            b'A' + i as u8
        } else {
            match (first, anchors.next()) {
                (Some((i, _)), None) => b'A' + i as u8,
                _ => b'?',
            }
        };
        let (x, y) = grid.pos(cell);
        mark(out, symbol, x + 3, y + 3, 1, INK)?;
    }
    for (i, &(a, b)) in EDGES.iter().enumerate() {
        if focus == Some(i as u8) || cuts & (1 << i) != 0 {
            grid.seam(out, a, b, if focus == Some(i as u8) { RED } else { INK })?;
        }
    }
    text(out, "SUM  GOAL", 156, 118)?;
    for (i, (anchor, target)) in ANCHORS.into_iter().enumerate() {
        let y = 138 + i as u16 * 24;
        let area = component(open, anchor);
        let total = WEIGHTS
            .iter()
            .enumerate()
            .filter(|(index, _)| area & (1 << index) != 0)
            .map(|(_, weight)| weight)
            .sum();
        mark(out, b'A' + i as u8, 151, y, 1, INK)?;
        digits(out, total, 166, y)?;
        digits(out, target, 187, y)?;
        grid.ring(out, anchor, INK)?;
    }
    text(out, "3 CELLS EACH", 151, 221)
}

fn draw_roads<D: PixelOutput>(out: &mut D, roads: u16, focus: Option<u8>) -> Result<(), D::Error> {
    let grid = Grid::new(27, 109, 3, 46);
    let mut degree = [0; 9];
    for (i, &(a, b)) in EDGES.iter().enumerate() {
        let chosen = roads & (1 << i) != 0;
        if chosen {
            degree[usize::from(a)] += 1;
            degree[usize::from(b)] += 1;
        }
        let focused = focus == Some(i as u8);
        stroke(
            out,
            grid.center(a),
            grid.center(b),
            if focused { RED } else { INK },
            !chosen,
        )?;
    }
    let area = component(roads, 0);
    for cell in 0..9 {
        let (x, y) = grid.center(cell);
        let expected = LEAVES & (1 << cell) != 0;
        let actual = degree[usize::from(cell)] == 1;
        out.fill(
            x - 9,
            y - 9,
            18,
            18,
            if area & (1 << cell) != 0 { MINT } else { PAPER },
        )?;
        frame(
            out,
            x - 9,
            y - 9,
            18,
            18,
            if expected == actual { INK } else { RED },
        )?;
        mark(
            out,
            if expected { b'L' } else { b'O' },
            x - 2,
            y - 3,
            1,
            INK,
        )?;
    }
    let reached = area.count_ones() as u8;
    let roots = (0..9)
        .filter(|&cell| component(roads, cell).trailing_zeros() == u32::from(cell))
        .count() as u32;
    text(out, "LINKED", 166, 132)?;
    digits(out, reached, 166, 144)?;
    text(out, "/ 9", 178, 144)?;
    text(out, "LEAVES", 166, 166)?;
    digits(
        out,
        degree.iter().filter(|&&d| d == 1).count() as u8,
        166,
        178,
    )?;
    text(out, "/ 6", 178, 178)?;
    text(
        out,
        if roads.count_ones() > 9 - roots {
            "CYCLE!"
        } else {
            "NO CYCLE"
        },
        166,
        200,
    )
}

fn draw_prism<D: PixelOutput>(
    out: &mut D,
    grid: Grid,
    slants: u8,
    focus: Option<u8>,
) -> Result<(), D::Error> {
    grid.base(out)?;
    for (i, source) in [5, 15].into_iter().enumerate() {
        let (exit, path) = trace(source, slants);
        let target = (i * 20) as u8;
        let (_, sy) = grid.center(source);
        let (_, ty) = grid.center(target);
        let letter = b'A' + i as u8;
        mark(out, letter, 20, sy - 4, 1, INK)?;
        text(out, ">", 35, sy - 4)?;
        mark(out, letter, 20, ty - 4, 1, INK)?;
        mark(
            out,
            if exit == Some(target) { b'+' } else { b'?' },
            35,
            ty - 4,
            1,
            INK,
        )?;
        for (dir, incoming) in path.into_iter().enumerate() {
            for cell in 0..25 {
                if incoming & bit(cell) == 0 {
                    continue;
                }
                let (x, y) = grid.center(cell);
                let d = [(x, y + 12), (x - 12, y), (x, y - 12), (x + 12, y)][dir];
                stroke(out, (x, y), d, if i == 0 { INK } else { RED }, i == 1)?;
                mark(out, letter, x + 4, y - 9, 1, INK)?;
            }
        }
    }
    for barrier in [9, 19] {
        grid.mark(out, barrier, b'X')?;
    }
    for (i, cell) in MIRRORS.into_iter().enumerate() {
        let (x, y) = grid.center(cell);
        let flipped = slants & (1 << i) != 0;
        let (a, b) = if flipped {
            (y - 8, y + 8)
        } else {
            (y + 8, y - 8)
        };
        stroke(out, (x - 8, a), (x + 8, b), INK, false)?;
        if focus == Some(i as u8) {
            grid.ring(out, cell, RED)?;
        }
    }
    Ok(())
}

fn draw_towers<D: PixelOutput>(
    out: &mut D,
    grid: Grid,
    cells: [u8; 16],
    focus: Option<u8>,
) -> Result<(), D::Error> {
    grid.base(out)?;
    for (i, height) in cells.into_iter().enumerate() {
        if height > 0 {
            grid.mark(out, i as u8, b'0' + height)?;
        }
    }
    for i in 0u8..4 {
        let offset = u16::from(i) * grid.size;
        for (side, x, y) in [
            (0, grid.x - 12, grid.y + offset + 10),
            (1, grid.x + 113, grid.y + offset + 10),
            (2, grid.x + offset + 12, grid.y - 12),
            (3, grid.x + offset + 12, grid.y + 113),
        ] {
            mark(out, b'0' + SKYLINE[side][usize::from(i)], x, y, 1, INK)?;
        }
    }
    if let Some(cell) = focus {
        grid.ring(out, cell, RED)?;
    }
    text(out, "1-4 ONCE", 170, 143)?;
    text(out, "PER LINE", 170, 155)?;
    text(out, "TALLER", 170, 188)?;
    text(out, "SHOWS", 170, 200)
}

fn draw_lanes<D: PixelOutput>(
    out: &mut D,
    trail: &[u8],
    focus: Option<u8>,
) -> Result<(), D::Error> {
    let points = [(116, 124), (117, 207), (56, 165), (180, 164), (116, 242)];
    let (count, available) = lanes_available(trail);
    let selected = focus
        .filter(|&i| i < count)
        .map(|i| available[usize::from(i)]);
    for (i, &(a, b)) in LANES.iter().enumerate() {
        let used = trail.contains(&(i as u8));
        let color = if selected == Some(i as u8) { RED } else { INK };
        let from = points[usize::from(a)];
        let to = points[usize::from(b)];
        stroke(out, from, to, color, used)?;
        let (x, y) = ((from.0 + 2 * to.0) / 3, (from.1 + 2 * to.1) / 3);
        mark(
            out,
            if to.0 > from.0 + 8 {
                b'>'
            } else if from.0 > to.0 + 8 {
                b'<'
            } else {
                b'V'
            },
            x,
            y - 7,
            1,
            color,
        )?;
    }
    let at = trail.last().map_or(0, |&edge| LANES[usize::from(edge)].1);
    for (i, (x, y)) in points.into_iter().enumerate() {
        out.fill(
            x - 10,
            y - 8,
            20,
            16,
            if i == usize::from(at) { MINT } else { PAPER },
        )?;
        frame(out, x - 10, y - 8, 20, 16, INK)?;
        mark(out, b'A' + i as u8, x - 2, y - 3, 1, INK)?;
    }
    if let Some(edge) = selected {
        let (source, target) = LANES[usize::from(edge)];
        mark(out, b'A' + source, 155, 113, 1, INK)?;
        text(out, ">", 162, 113)?;
        mark(out, b'A' + target, 170, 113, 1, INK)?;
    }
    text(out, "LANES", 25, 228)?;
    digits(out, trail.len() as u8, 25, 241)?;
    text(out, "/ 6", 37, 241)?;
    text(out, "DEPOT E", 165, 240)
}

fn draw_echo<D: PixelOutput>(
    out: &mut D,
    cells: [u8; 2],
    operand: Option<u8>,
    focus: Option<u8>,
) -> Result<(), D::Error> {
    let grid = Grid::new(21, 119, 5, 24);
    grid.base(out)?;
    for cell in SOCKETS {
        grid.mark(out, cell, b'.')?;
    }
    for (i, cell) in [0, cells[0], cells[1], 24].into_iter().enumerate() {
        grid.tile(out, cell, if i == 0 || i == 3 { PEACH } else { MINT })?;
        grid.mark(out, cell, b'A' + i as u8)?;
    }
    if let Some(beacon) = operand.or(focus) {
        grid.ring(out, cells[usize::from(beacon)], INK)?;
        if let Some(socket) = focus.filter(|_| operand.is_some()) {
            grid.ring(out, SOCKETS[usize::from(socket)], RED)?;
        }
    }
    let [b, c] = cells;
    text(out, "NOW GOAL", 172, 115)?;
    for (i, (pair, live, target)) in [
        ("AB", range(0, b), 3),
        ("BD", range(b, 24), 5),
        ("AC", range(0, c), 6),
        ("CD", range(c, 24), 2),
        ("BC", range(b, c), 3),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 133 + i as u16 * 20;
        text(out, pair, 149, y)?;
        digits(out, live, 173, y)?;
        digits(out, target, 203, y)?;
    }
    Ok(())
}

fn draw_rain<D: PixelOutput>(
    out: &mut D,
    grid: Grid,
    raised: u8,
    inspect: bool,
    focus: Option<u8>,
) -> Result<(), D::Error> {
    let terrain = heights(raised);
    grid.base(out)?;
    for (i, height) in terrain.into_iter().enumerate() {
        let cell = i as u8;
        grid.mark(
            out,
            cell,
            if height == 0 {
                if cell == 0 {
                    b'A'
                } else {
                    b'B'
                }
            } else {
                b'0' + height
            },
        )?;
        if inspect && height != 0 {
            let arrow = downhill(cell, &terrain).map_or(b'X', |next| {
                if next > cell + 1 {
                    b'V'
                } else if next > cell {
                    b'>'
                } else if next + 1 == cell {
                    b'<'
                } else {
                    b'^'
                }
            });
            let (x, y) = grid.pos(cell);
            mark(
                out,
                if arrow == b'^' { b'N' } else { arrow },
                x + 20,
                y + 2,
                1,
                INK,
            )?;
        }
    }
    for (i, cell) in [5, 10].into_iter().enumerate() {
        let (x, y) = grid.pos(cell);
        mark(out, b'A' + i as u8, x + 2, y + 2, 1, INK)?;
        grid.ring(out, cell, if focus == Some(i as u8) { RED } else { INK })?;
    }
    for (i, (name, count)) in ["A / 6", "B / 10", "TRAPPED"]
        .into_iter()
        .zip(catchments(raised))
        .enumerate()
    {
        let y = 140 + i as u16 * 27;
        text(out, name, 165, y)?;
        digits(out, count, 165, y + 10)?;
    }
    Ok(())
}

fn draw_luggage<D: PixelOutput>(
    out: &mut D,
    stored: [u8; 2],
    count: u8,
    arrival: u8,
    delivered: u8,
) -> Result<(), D::Error> {
    text(out, "ARRIVALS", 24, 110)?;
    text(out, "SIDE STACK", 153, 110)?;
    text(out, "TARGET ORDER", 24, 174)?;
    text(out, "DELIVERED", 24, 219)?;
    for (i, &case) in b"CBEDFA".iter().enumerate() {
        let x = 25 + i as u16 * 21;
        if i >= usize::from(arrival) {
            out.fill(
                x,
                125,
                19,
                20,
                if i == usize::from(arrival) {
                    MINT
                } else {
                    PAPER
                },
            )?;
            mark(out, b'A' + i as u8, x + 7, 132, 1, INK)?;
        }
        out.fill(x, 186, 19, 20, PAPER)?;
        mark(out, case, x + 7, 193, 1, INK)?;
        if i < usize::from(delivered) {
            out.fill(x, 229, 19, 20, MINT)?;
            mark(out, case, x + 7, 236, 1, INK)?;
        }
    }
    for i in 0..2 {
        let y = 154 - i * 27;
        frame(out, 167, y, 34, 24, INK)?;
        if i < u16::from(count) {
            mark(out, stored[usize::from(i)], 177, y + 6, 2, INK)?;
        }
    }
    Ok(())
}

fn draw_parcels<D: PixelOutput>(
    out: &mut D,
    tags: [u8; 6],
    operand: Option<u8>,
    focus: Option<u8>,
) -> Result<(), D::Error> {
    text(out, "E BEFORE A", 31, 166)?;
    text(out, "A JUST BEFORE C", 31, 182)?;
    text(out, "D TWO SLOTS AFTER C", 31, 198)?;
    text(out, "B AFTER D", 31, 214)?;
    let mut line = [b'.'; 6];
    let mut source = tags
        .into_iter()
        .enumerate()
        .filter(|(index, _)| Some(*index as u8) != operand);
    for (i, tile) in line.iter_mut().enumerate() {
        if let Some(picked) = operand.filter(|_| focus == Some(i as u8)) {
            *tile = tags[usize::from(picked)];
            continue;
        }
        if let Some((_, tag)) = source.next() {
            *tile = tag;
        }
    }
    for (i, &tag) in line.iter().enumerate() {
        let x = 30 + i as u16 * 30;
        out.fill(
            x,
            121,
            27,
            30,
            if focus == Some(i as u8) { PEACH } else { PAPER },
        )?;
        mark(out, tag, x + 8, 129, 2, INK)?;
    }
    Ok(())
}

fn draw_gears<D: PixelOutput>(
    out: &mut D,
    angles: [u8; 3],
    focus: Option<u8>,
) -> Result<(), D::Error> {
    let offsets = [
        (0, -22),
        (15, -15),
        (22, 0),
        (15, 15),
        (0, 22),
        (-15, 15),
        (-22, 0),
        (-15, -15),
    ];
    for (i, &angle) in angles.iter().enumerate() {
        let (x, y) = (55 + i as u16 * 64, 166);
        let selected = focus.map(|choice| usize::from(choice / 2)) == Some(i);
        frame(
            out,
            x - 26,
            y - 26,
            53,
            53,
            if selected { RED } else { INK },
        )?;
        let (dx, dy) = offsets[usize::from(angle)];
        stroke(
            out,
            (x, y),
            (x.saturating_add_signed(dx), y.saturating_add_signed(dy)),
            INK,
            false,
        )?;
        let target = [0, 3, 3][i];
        let (dx, dy) = offsets[usize::from(target)];
        frame(
            out,
            x.saturating_add_signed(dx) - 3,
            y.saturating_add_signed(dy) - 3,
            7,
            7,
            RED,
        )?;
        mark(out, b'A' + i as u8, x - 3, 129, 1, INK)?;
        digits(out, angle, x - 11, 201)?;
        text(out, "/", x, 201)?;
        digits(out, target, x + 10, 201)?;
    }
    text(out, "A MOVES B  B MOVES C  C MOVES A", 29, 222)?;
    text(out, "ONE TICK  /  LINKED TWO BACK", 29, 237)
}

fn draw_xray<D: PixelOutput>(
    out: &mut D,
    cubes: u8,
    operand: Option<u8>,
    focus: Option<u8>,
) -> Result<(), D::Error> {
    let active = operand.or(focus);
    for (layer, label) in ["LOWER", "UPPER"].into_iter().enumerate() {
        let x = 40 + layer as u16 * 102;
        let grid = Grid::new(x, 119, 2, 24);
        text(out, label, x, 106)?;
        grid.mask(out, u32::from(cubes >> (layer * 4)) & 15)?;
        if active == Some(layer as u8) {
            frame(out, x - 2, 117, 51, 51, RED)?;
            if let Some(cell) = focus.filter(|_| operand.is_some()) {
                grid.ring(out, cell, RED)?;
            }
        }
    }
    for (i, (name, view)) in ["TOP", "FRONT", "SIDE"]
        .into_iter()
        .zip(xray(cubes))
        .enumerate()
    {
        let x = 25 + i as u16 * 70;
        text(out, name, x, 184)?;
        let affected = operand
            .zip(focus)
            .map(|(layer, square)| [square, layer * 2 + square % 2, layer * 2 + square / 2][i]);
        for (j, (&value, target)) in view.iter().zip([2, 1, 1, 0]).enumerate() {
            let at = x + (j as u16 % 2) * 28;
            let y = 198 + (j as u16 / 2) * 19;
            if affected == Some(j as u8) {
                frame(out, at - 2, y - 2, 22, 12, RED)?;
            }
            digits(out, value, at, y)?;
            text(out, "/", at + 6, y)?;
            digits(out, target, at + 12, y)?;
        }
    }
    text(out, "CURRENT / TARGET", 72, 244)
}

fn draw_patch<D: PixelOutput>(
    out: &mut D,
    tiles: [u8; 9],
    operand: Option<u8>,
    focus: Option<u8>,
) -> Result<(), D::Error> {
    let compact = |slot: u8| slot + u8::from(slot >= 4);
    let primary = operand.or(focus).map(compact);
    let secondary = operand
        .zip(focus)
        .map(|(first, second)| compact(second + u8::from(second >= first)));
    let grid = Grid::new(54, 118, 3, 43);
    grid.base(out)?;
    for (i, &tile) in tiles.iter().enumerate() {
        let cell = i as u8;
        let (x, y) = grid.pos(cell);
        if cell == 4 {
            grid.tile(out, cell, PEACH)?;
        }
        if primary == Some(cell) || secondary == Some(cell) {
            grid.ring(out, cell, RED)?;
        }
        for (direction, (dx, dy)) in [(19, 4), (32, 19), (19, 32), (5, 19)]
            .into_iter()
            .enumerate()
        {
            let local = seam(tile - b'A', direction as u8);
            let near = neighbor(cell, direction as u8, 3);
            let matching = if let Some(near) = near {
                local.is_some()
                    && local == seam(tiles[usize::from(near)] - b'A', (direction as u8 + 2) % 4)
            } else {
                local.is_none()
            };
            if let Some(value) = local {
                let symbol = if value < 10 {
                    b'0' + value
                } else {
                    b'A' + value - 10
                };
                mark(
                    out,
                    symbol,
                    x + dx,
                    y + dy,
                    1,
                    if matching { INK } else { RED },
                )?;
            } else if !matching {
                mark(out, b'-', x + dx, y + dy, 1, RED)?;
            }
        }
    }
    text(out, "MATCH EDGE MARKS", 54, 105)?;
    text(out, "CENTER FIXED", 54, 252)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arcade::spatial::{Id, Input};

    struct GlyphCapture {
        origin: (u16, u16),
        color: u16,
        ink: [[bool; 5]; 7],
    }

    impl GlyphCapture {
        fn at(x: u16, y: u16) -> Self {
            Self {
                origin: (x, y),
                color: INK,
                ink: [[false; 5]; 7],
            }
        }
    }

    impl PixelOutput for GlyphCapture {
        type Error = core::convert::Infallible;
        fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
            for (row, line) in self.ink.iter_mut().enumerate() {
                let py = self.origin.1 + row as u16;
                if py < y || py >= y + h {
                    continue;
                }
                for (col, pixel) in line.iter_mut().enumerate() {
                    let px = self.origin.0 + col as u16;
                    if px >= x && px < x + w {
                        *pixel = color == self.color;
                    }
                }
            }
            Ok(())
        }
    }

    fn assert_mark(round: &Round, ch: u8, x: u16, y: u16) {
        let mut actual = GlyphCapture::at(x, y);
        let mut expected = GlyphCapture::at(x, y);
        round.draw(&mut actual).unwrap();
        mark(&mut expected, ch, x, y, 1, INK).unwrap();
        assert_eq!(
            actual.ink,
            expected.ink,
            "{:?} hiding {:?}",
            round.id,
            char::from(ch)
        );
        assert!(expected.ink.iter().flatten().any(|&pixel| pixel));
    }

    #[test]
    fn spatial_clues_stay_visible_after_overlapping_moves() {
        let survey = Round::start(Id::Survey, 0);
        assert_mark(&survey, b'A', 40, 130);
        assert_mark(&survey, b'B', 104, 130);
        assert_mark(&survey, b'C', 72, 194);

        let biscuits = Round::start(Id::Biscuits, 0);
        assert_mark(&biscuits, b'3', 109, 147);

        let mut trolleys = Round::start(Id::Trolleys, 0);
        trolleys.step(Input::Right);
        trolleys.step(Input::Right);
        for (x, y) in [(158, 196), (54, 144)] {
            let mut preview = GlyphCapture::at(x, y);
            preview.color = RED;
            trolleys.draw(&mut preview).unwrap();
            assert!(
                preview.ink[0][0],
                "goal masks the trolley destination preview"
            );
        }
        trolleys.step(Input::Confirm);
        assert_mark(&trolleys, b'1', 161, 199);
        assert_mark(&trolleys, b'2', 57, 147);

        let tripod = Round::start(Id::Tripod, 0);
        assert_mark(&tripod, b'+', 97, 121);

        let mut fold = Round::start(Id::Fold, 0);
        fold.step(Input::Confirm);
        assert_mark(&fold, b'C', 99, 130);
    }
}
