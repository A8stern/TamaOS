pub(super) const EDGES: [(u8, u8); 12] = [
    (0, 1),
    (0, 3),
    (1, 2),
    (1, 4),
    (2, 5),
    (3, 4),
    (3, 6),
    (4, 5),
    (4, 7),
    (5, 8),
    (6, 7),
    (7, 8),
];

pub(super) fn neighbor(cell: u8, direction: u8, side: u8) -> Option<u8> {
    match direction {
        0 if cell >= side => Some(cell - side),
        1 if cell % side + 1 < side => Some(cell + 1),
        2 if cell + side < side * side => Some(cell + side),
        3 if !cell.is_multiple_of(side) => Some(cell - 1),
        _ => None,
    }
}

pub(super) fn bit(cell: u8) -> u32 {
    1 << cell
}

pub(super) fn component(edges: u16, start: u8) -> u16 {
    let mut reached = 1u16 << start;
    loop {
        let before = reached;
        for (i, &(a, b)) in EDGES.iter().enumerate() {
            let pair = (1 << a) | (1 << b);
            if edges & (1 << i) != 0 && reached & pair != 0 {
                reached |= pair;
            }
        }
        if reached == before {
            return reached;
        }
    }
}

pub(super) fn range(a: u8, b: u8) -> u8 {
    (a / 5).abs_diff(b / 5) + (a % 5).abs_diff(b % 5)
}

pub(super) fn tilt(tokens: [u8; 3], direction: u8) -> [u8; 3] {
    let walls = [6, 13, 16];
    let mut next = tokens;
    let mut order = [0, 1, 2];
    let depth = |i: usize| {
        let p = tokens[i];
        match direction {
            0 => p / 5,
            1 => 4 - p % 5,
            2 => 4 - p / 5,
            _ => p % 5,
        }
    };
    order.sort_unstable_by_key(|&index| depth(index));
    for i in order {
        while let Some(cell) = neighbor(next[i], direction, 5) {
            if walls.contains(&cell) || next.contains(&cell) {
                break;
            }
            next[i] = cell;
        }
    }
    next
}
