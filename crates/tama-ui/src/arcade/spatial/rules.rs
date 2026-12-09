use super::geometry::{bit, component, neighbor, range, tilt, EDGES};
use super::{Change, Id};

pub(super) const ALL_EDGES: u16 = (1 << EDGES.len()) - 1;
pub(super) const WEIGHTS: [u8; 9] = [1, 4, 2, 6, 3, 5, 7, 8, 9];
pub(super) const ANCHORS: [(u8, u8); 3] = [(0, 11), (2, 10), (7, 24)];
pub(super) const LEAVES: u16 = 0b101101101;
pub(super) const MIRRORS: [u8; 4] = [1, 6, 18, 23];
pub(super) const LANES: [(u8, u8); 6] = [(0, 1), (1, 2), (2, 0), (0, 3), (3, 1), (1, 4)];
pub(super) const SOCKETS: [u8; 7] = [3, 7, 11, 15, 14, 18, 22];
pub(super) const SPORE_EDITS: [u8; 4] = [1, 12, 18, 23];
pub(super) const CULTURE_TARGET: u32 =
    (1 << 6) | (1 << 7) | (1 << 8) | (1 << 11) | (1 << 13) | (1 << 16) | (1 << 17) | (1 << 18);
pub(super) const SKYLINE: [[u8; 4]; 4] = [[4, 3, 2, 1], [1, 2, 2, 2], [4, 3, 2, 1], [1, 2, 2, 2]];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Board {
    Quilt(u16),
    Survey(u16),
    Roads(u16),
    Prism(u8),
    Belts([u8; 9]),
    Biscuits([u8; 3]),
    Towers([u8; 16]),
    Fold(Option<u8>),
    Lanes {
        trail: [u8; 6],
        length: u8,
    },
    Trolleys([u8; 2]),
    Paint {
        cells: [u8; 16],
        used: u8,
    },
    Echo([u8; 2]),
    Rain {
        raised: u8,
        inspect: bool,
    },
    Luggage {
        stored: [u8; 2],
        count: u8,
        arrival: u8,
        delivered: u8,
    },
    Tripod {
        pivot: u8,
        angle: u8,
    },
    Spores {
        live: u32,
        edited: Option<u8>,
        generation: u8,
    },
    Parcels([u8; 6]),
    Gears([u8; 3]),
    Xray(u8),
    Patch([u8; 9]),
}

impl Board {
    pub(super) fn start(id: Id) -> Self {
        match id {
            Id::Quilt => Self::Quilt(0),
            Id::Survey => Self::Survey(0),
            Id::Roads => Self::Roads(0),
            Id::Prism => Self::Prism(0b1010),
            Id::Belts => Self::Belts(*b"ABCDEFghi"),
            Id::Biscuits => Self::Biscuits([7, 17, 14]),
            Id::Towers => Self::Towers([0; 16]),
            Id::Fold => Self::Fold(None),
            Id::Lanes => Self::Lanes {
                trail: [0; 6],
                length: 0,
            },
            Id::Trolleys => Self::Trolleys([0, 24]),
            Id::Paint => Self::Paint {
                cells: [b'.'; 16],
                used: 0,
            },
            Id::Echo => Self::Echo([15, 22]),
            Id::Rain => Self::Rain {
                raised: 0,
                inspect: false,
            },
            Id::Luggage => Self::Luggage {
                stored: [0; 2],
                count: 0,
                arrival: 0,
                delivered: 0,
            },
            Id::Tripod => Self::Tripod { pivot: 0, angle: 0 },
            Id::Spores => Self::Spores {
                live: bit(6) | bit(7) | bit(11) | bit(18),
                edited: None,
                generation: 0,
            },
            Id::Parcels => Self::Parcels(*b"BFDCAE"),
            Id::Gears => Self::Gears([0; 3]),
            Id::Xray => Self::Xray(0),
            Id::Patch => Self::Patch(*b"GBAFEDIHC"),
        }
    }

    pub(super) fn choices(&self, operand: Option<u8>) -> u8 {
        match *self {
            Self::Quilt(_) | Self::Prism(_) | Self::Biscuits(_) | Self::Trolleys(_) => 4,
            Self::Survey(_) | Self::Roads(_) => 12,
            Self::Belts(_) => {
                if operand.is_some() {
                    2
                } else {
                    6
                }
            }
            Self::Towers(_) => {
                if operand.is_some() {
                    4
                } else {
                    16
                }
            }
            Self::Fold(first) => {
                if first.is_some() {
                    2
                } else {
                    4
                }
            }
            Self::Lanes { trail, length } => lanes_available(&trail[..usize::from(length)]).0 + 1,
            Self::Paint { used, .. } => 4 - used.count_ones() as u8,
            Self::Echo(_) => {
                if operand.is_some() {
                    SOCKETS.len() as u8
                } else {
                    2
                }
            }
            Self::Rain { .. } | Self::Luggage { .. } => 3,
            Self::Tripod { .. } | Self::Parcels(_) | Self::Gears(_) => 6,
            Self::Spores { generation, .. } => {
                if generation == 0 {
                    5
                } else {
                    1
                }
            }
            Self::Xray(_) => {
                if operand.is_some() {
                    4
                } else {
                    2
                }
            }
            Self::Patch(_) => {
                if operand.is_some() {
                    7
                } else {
                    8
                }
            }
        }
    }

    pub(super) fn apply(&mut self, choice: u8, operand: Option<u8>) -> Change {
        let i = usize::from(choice);
        match self {
            Self::Quilt(stitches) => {
                *stitches ^= [0b000011011, 0b000110110, 0b011011000, 0b110110000][i];
                progress(*stitches == 0b110011101)
            }
            Self::Survey(cuts) => {
                *cuts ^= 1 << choice;
                progress(districts(*cuts))
            }
            Self::Roads(roads) => {
                *roads ^= 1 << choice;
                progress(roads_solved(*roads))
            }
            Self::Prism(slants) => {
                *slants ^= 1 << choice;
                progress(trace(5, *slants).0 == Some(0) && trace(15, *slants).0 == Some(20))
            }
            Self::Belts(cells) => {
                let Some(line) = operand else {
                    return Change::Select;
                };
                let line = usize::from(line);
                let mut belt = if line < 3 {
                    [line * 3, line * 3 + 1, line * 3 + 2]
                } else {
                    [line - 3, line, line + 3]
                };
                if choice == 1 {
                    belt.reverse();
                }
                cells.swap(belt[0], belt[1]);
                cells.swap(belt[0], belt[2]);
                progress(cells == b"iABCDEFgh")
            }
            Self::Biscuits(cells) => {
                let moved = tilt(*cells, choice);
                if moved == *cells {
                    return Change::Blocked;
                }
                *cells = moved;
                progress(*cells == [2, 0, 7])
            }
            Self::Towers(cells) => {
                let Some(cell) = operand else {
                    return Change::Select;
                };
                cells[usize::from(cell)] = choice + 1;
                progress(towers_solved(cells))
            }
            Self::Fold(first) => {
                let Some(initial) = *first else {
                    *first = Some(choice);
                    return Change::Progress;
                };
                let second = (2 - (initial & 2)) + choice;
                final_judgment(fold_matches(initial, second))
            }
            Self::Lanes { trail, length } => {
                let (count, lanes) = lanes_available(&trail[..usize::from(*length)]);
                if choice == count {
                    if *length == 0 {
                        return Change::Blocked;
                    }
                    *length -= 1;
                    trail[usize::from(*length)] = 0;
                    return Change::Progress;
                }
                let lane = lanes[i];
                trail[usize::from(*length)] = lane;
                *length += 1;
                if LANES[usize::from(lane)].1 == 4 {
                    final_judgment(usize::from(*length) == LANES.len())
                } else {
                    Change::Progress
                }
            }
            Self::Trolleys(cells) => {
                let [a, b] = *cells;
                let (Some(next_a), Some(next_b)) =
                    (neighbor(a, choice, 5), neighbor(b, (choice + 2) % 4, 5))
                else {
                    return Change::Blocked;
                };
                let walls = [6, 8, 16, 18];
                if walls.contains(&next_a)
                    || walls.contains(&next_b)
                    || next_a == next_b
                    || [next_a, next_b] == [b, a]
                {
                    return Change::Blocked;
                }
                *cells = [next_a, next_b];
                progress(*cells == [19, 5])
            }
            Self::Paint { cells, used } => {
                let Some(strip) = (0..4).filter(|strip| *used & (1 << strip) == 0).nth(i) else {
                    return Change::Blocked;
                };
                *used |= 1 << strip;
                for line in 0..4 {
                    let cell = [4 + line, line * 4 + 1, 8 + line, line * 4 + 2][strip];
                    cells[cell] = b'A' + strip as u8;
                }
                if *used == 15 {
                    final_judgment(cells == b".BD.ABDACCDC.BD.")
                } else {
                    Change::Progress
                }
            }
            Self::Echo(cells) => {
                let Some(beacon) = operand else {
                    return Change::Select;
                };
                let next = SOCKETS[i];
                if next == cells[usize::from(1 - beacon)] {
                    return Change::Blocked;
                }
                cells[usize::from(beacon)] = next;
                let [b, c] = *cells;
                progress(
                    [
                        range(0, b),
                        range(b, 24),
                        range(0, c),
                        range(c, 24),
                        range(b, c),
                    ] == [3, 5, 6, 2, 3],
                )
            }
            Self::Rain { raised, inspect } => {
                if choice == 2 {
                    *inspect = !*inspect;
                } else {
                    *raised ^= 1 << choice;
                }
                progress(catchments(*raised) == [6, 10, 0])
            }
            Self::Luggage {
                stored,
                count,
                arrival,
                delivered,
            } => {
                let case = match choice {
                    0 if *arrival < 6 => {
                        *arrival += 1;
                        b'A' + *arrival - 1
                    }
                    1 if *arrival < 6 && *count < 2 => {
                        stored[usize::from(*count)] = b'A' + *arrival;
                        *count += 1;
                        *arrival += 1;
                        return Change::Progress;
                    }
                    2 if *count > 0 => {
                        *count -= 1;
                        let case = stored[usize::from(*count)];
                        stored[usize::from(*count)] = 0;
                        case
                    }
                    _ => return Change::Blocked,
                };
                if case != b"CBEDFA"[usize::from(*delivered)] {
                    return Change::Loss;
                }
                *delivered += 1;
                progress(*delivered == 6)
            }
            Self::Tripod { pivot, angle } => {
                let mut next = *pivot;
                let mut rotation = *angle;
                if choice < 4 {
                    let Some(cell) = neighbor(*pivot, choice, 5) else {
                        return Change::Blocked;
                    };
                    next = cell;
                } else if [1, 6, 11, 22].contains(pivot) {
                    rotation = (*angle + if choice == 4 { 1 } else { 3 }) % 4;
                } else {
                    return Change::Blocked;
                }
                let (Some(a), Some(b)) = (
                    neighbor(next, (rotation + 1) % 4, 5),
                    neighbor(next, (rotation + 2) % 4, 5),
                ) else {
                    return Change::Blocked;
                };
                let walls = [8, 12, 15, 18];
                if [next, a, b].iter().any(|cell| walls.contains(cell)) {
                    return Change::Blocked;
                }
                *pivot = next;
                *angle = rotation;
                progress(next == 11 && rotation == 2)
            }
            Self::Spores {
                live,
                edited,
                generation,
            } => {
                if *generation == 0 && choice < 4 {
                    let cell = SPORE_EDITS[i];
                    if let Some(old) = edited.take() {
                        *live ^= bit(old);
                        if old == cell {
                            return Change::Progress;
                        }
                    }
                    *live ^= bit(cell);
                    *edited = Some(cell);
                    return Change::Progress;
                }
                if edited.is_none() {
                    return Change::Blocked;
                }
                *live = grow(*live);
                *generation += 1;
                if *generation == 2 {
                    final_judgment(*live == CULTURE_TARGET)
                } else {
                    Change::Progress
                }
            }
            Self::Parcels(tags) => {
                let Some(taken) = operand else {
                    return Change::Select;
                };
                let taken = usize::from(taken);
                if taken < i {
                    tags[taken..=i].rotate_left(1);
                } else {
                    tags[i..=taken].rotate_right(1);
                }
                progress(parcels_ordered(tags))
            }
            Self::Gears(angles) => {
                let gear = i / 2;
                let (own, linked) = if i % 2 == 0 { (1, 6) } else { (7, 2) };
                angles[gear] = (angles[gear] + own) % 8;
                angles[(gear + 1) % 3] = (angles[(gear + 1) % 3] + linked) % 8;
                progress(*angles == [0, 3, 3])
            }
            Self::Xray(cubes) => {
                let Some(layer) = operand else {
                    return Change::Select;
                };
                *cubes ^= 1 << (layer * 4 + choice);
                progress(xray(*cubes) == [[2, 1, 1, 0]; 3])
            }
            Self::Patch(tiles) => {
                let Some(first) = operand else {
                    return Change::Select;
                };
                let second = choice + u8::from(choice >= first);
                let cell = |slot: u8| usize::from(slot + u8::from(slot >= 4));
                tiles.swap(cell(first), cell(second));
                progress(patch_matches(tiles))
            }
        }
    }
}

fn progress(won: bool) -> Change {
    if won {
        Change::Win
    } else {
        Change::Progress
    }
}

fn final_judgment(won: bool) -> Change {
    if won {
        Change::Win
    } else {
        Change::Loss
    }
}

fn districts(cuts: u16) -> bool {
    let open = ALL_EDGES ^ cuts;
    let mut assigned = 0;
    for (anchor, target) in ANCHORS {
        let area = component(open, anchor);
        if area & assigned != 0 || area.count_ones() != 3 {
            return false;
        }
        let total: u8 = WEIGHTS
            .iter()
            .enumerate()
            .filter_map(|(i, weight)| (area & (1 << i) != 0).then_some(*weight))
            .sum();
        if total != target {
            return false;
        }
        if EDGES.iter().enumerate().any(|(i, &(a, b))| {
            cuts & (1 << i) != 0 && area & ((1 << a) | (1 << b)) == (1 << a) | (1 << b)
        }) {
            return false;
        }
        assigned |= area;
    }
    true
}

fn roads_solved(roads: u16) -> bool {
    if roads.count_ones() != 8 || component(roads, 0).count_ones() != 9 {
        return false;
    }
    let mut degrees = [0; 9];
    for (i, &(a, b)) in EDGES.iter().enumerate() {
        if roads & (1 << i) != 0 {
            degrees[usize::from(a)] += 1;
            degrees[usize::from(b)] += 1;
        }
    }
    degrees
        .into_iter()
        .enumerate()
        .all(|(i, degree)| (degree == 1) == (LEAVES & (1 << i) != 0))
}

pub(super) fn trace(mut cell: u8, slants: u8) -> (Option<u8>, [u32; 4]) {
    let mut heading = 1;
    let mut sampled = [0; 4];
    loop {
        if [9, 19].contains(&cell) || sampled[usize::from(heading)] & bit(cell) != 0 {
            return (None, sampled);
        }
        sampled[usize::from(heading)] |= bit(cell);
        if let Some(i) = MIRRORS.iter().position(|&mirror| mirror == cell) {
            heading ^= if slants & (1 << i) == 0 { 1 } else { 3 };
        }
        let Some(next) = neighbor(cell, heading, 5) else {
            return ((heading == 3).then_some(cell), sampled);
        };
        cell = next;
    }
}

fn towers_solved(cells: &[u8; 16]) -> bool {
    (0..4).all(|i| {
        let row = [
            cells[i * 4],
            cells[i * 4 + 1],
            cells[i * 4 + 2],
            cells[i * 4 + 3],
        ];
        let column = [cells[i], cells[i + 4], cells[i + 8], cells[i + 12]];
        distinct_heights(row)
            && distinct_heights(column)
            && visible_count(row) == SKYLINE[0][i]
            && visible_count(row.into_iter().rev()) == SKYLINE[1][i]
            && visible_count(column) == SKYLINE[2][i]
            && visible_count(column.into_iter().rev()) == SKYLINE[3][i]
    })
}

fn distinct_heights(line: [u8; 4]) -> bool {
    line.into_iter()
        .fold(0, |mask, height| mask | (1 << height))
        == 0b11110
}

fn visible_count(line: impl IntoIterator<Item = u8>) -> u8 {
    let mut high = 0;
    let mut count = 0;
    for height in line {
        if height > high {
            high = height;
            count += 1;
        }
    }
    count
}

pub(super) fn fold_stacks(first: Option<u8>, second: Option<u8>) -> [[u8; 4]; 16] {
    let mut stacks = [[0; 4]; 16];
    for (i, stack) in stacks.iter_mut().enumerate() {
        stack[0] = b'A' + i as u8;
    }
    for (depth, crease) in [(1, first), (2, second)] {
        let Some(crease) = crease else { break };
        let horizontal = crease >= 2;
        for i in 0..16 {
            let axis = if horizontal { i / 4 } else { i % 4 };
            let moving = (axis < 2) == (crease % 2 == 0);
            if !moving || stacks[i][0] == 0 {
                continue;
            }
            let target = if horizontal {
                (3 - axis) * 4 + i % 4
            } else {
                i / 4 * 4 + 3 - axis
            };
            let stack = core::mem::take(&mut stacks[i]);
            for offset in 0..depth {
                stacks[target][depth + offset] = stack[depth - 1 - offset];
            }
        }
    }
    stacks
}

fn fold_matches(first: u8, second: u8) -> bool {
    let stacks = fold_stacks(Some(first), Some(second));
    [stacks[10][3], stacks[11][3], stacks[14][3], stacks[15][3]] == *b"GHCD"
}

pub(super) fn lanes_available(trail: &[u8]) -> (u8, [u8; 2]) {
    let at = trail.last().map_or(0, |&edge| LANES[usize::from(edge)].1);
    let mut available = [0; 2];
    let mut count = 0;
    for (i, lane) in LANES.iter().enumerate() {
        if lane.0 == at && !trail.contains(&(i as u8)) {
            available[usize::from(count)] = i as u8;
            count += 1;
        }
    }
    (count, available)
}

pub(super) fn heights(raised: u8) -> [u8; 16] {
    let mut heights = [0, 3, 5, 5, 6, 1, 8, 3, 8, 6, 1, 2, 7, 5, 4, 0];
    heights[5] += (raised & 1) * 6;
    heights[10] += (raised >> 1) * 6;
    heights
}

pub(super) fn downhill(cell: u8, heights: &[u8; 16]) -> Option<u8> {
    (0..4)
        .filter_map(|direction| neighbor(cell, direction, 4))
        .min_by_key(|&next| heights[usize::from(next)])
        .filter(|&next| heights[usize::from(next)] < heights[usize::from(cell)])
}

pub(super) fn catchments(raised: u8) -> [u8; 3] {
    let heights = heights(raised);
    let mut counts = [0; 3];
    for start in 0..16 {
        let mut cell = start;
        loop {
            let altitude = heights[usize::from(cell)];
            if altitude == 0 {
                counts[usize::from(cell != 0)] += 1;
                break;
            }
            match downhill(cell, &heights) {
                Some(next) => cell = next,
                _ => {
                    counts[2] += 1;
                    break;
                }
            }
        }
    }
    counts
}

fn grow(live: u32) -> u32 {
    let mut next = 0;
    for cell in 0..25 {
        let count = (0..4)
            .filter_map(|d| neighbor(cell, d, 5))
            .filter(|&p| live & bit(p) != 0)
            .count();
        if count == 2 || (count == 1 && live & bit(cell) != 0) {
            next |= bit(cell);
        }
    }
    next
}

fn parcels_ordered(tags: &[u8; 6]) -> bool {
    let mut positions = [0; 6];
    for (index, tag) in tags.iter().enumerate() {
        positions[usize::from(*tag - b'A')] = index;
    }
    let [a, b, c, d, e, _] = positions;
    e < a && a + 1 == c && c + 2 == d && b > d
}

pub(super) fn xray(cubes: u8) -> [[u8; 4]; 3] {
    let mut views = [[0; 4]; 3];
    for i in 0..8 {
        if cubes & (1 << i) != 0 {
            let (layer, row, column) = (i / 4, i / 2 % 2, i % 2);
            views[0][row * 2 + column] += 1;
            views[1][layer * 2 + column] += 1;
            views[2][layer * 2 + row] += 1;
        }
    }
    views
}

pub(super) fn seam(tile: u8, direction: u8) -> Option<u8> {
    let mark = neighbor(tile, direction, 3)?;
    Some(match direction {
        1 => tile / 3 * 2 + tile % 3 + 1,
        3 => mark / 3 * 2 + mark % 3 + 1,
        2 => tile + 7,
        _ => mark + 7,
    })
}

fn patch_matches(tiles: &[u8; 9]) -> bool {
    (0..9).all(|cell| {
        let tile = tiles[usize::from(cell)] - b'A';
        (0..4).all(|direction| {
            let label = seam(tile, direction);
            match neighbor(cell, direction, 3) {
                Some(other) => {
                    let adjacent = tiles[usize::from(other)] - b'A';
                    label.is_some() && label == seam(adjacent, (direction + 2) % 4)
                }
                None => label.is_none(),
            }
        })
    })
}
