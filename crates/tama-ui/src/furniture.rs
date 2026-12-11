use tama_domain::InputEvent;

pub(crate) const ITEMS: [&str; 3] = ["ПУФ", "ТОРШЕР", "СТОЛИК"];
pub(crate) const POUF: usize = 0;
pub(crate) const LAMP: usize = 1;
pub(crate) const COLUMNS: u8 = 5;
pub(crate) const ROWS: u8 = 2;
const CELL_COUNT: u8 = COLUMNS * ROWS;

// Each slot is one catalog item. Zero means absent, and the remaining values are floor cells.
pub(crate) type Layout = [u8; ITEMS.len()];

pub(crate) fn available(layout: Layout, item: u8, cell: u8) -> bool {
    layout
        .iter()
        .enumerate()
        .all(|(index, &placed)| index == usize::from(item) || placed != cell)
}

pub(crate) fn valid(layout: Layout) -> bool {
    layout.iter().enumerate().all(|(item, &cell)| {
        cell == 0 || (cell <= CELL_COUNT && available(layout, item as u8, cell))
    })
}

pub(crate) fn initial_cell(layout: Layout, item: u8) -> u8 {
    let placed = layout[usize::from(item)];
    if placed == 0 {
        (1..=CELL_COUNT)
            .find(|&cell| available(layout, item, cell))
            .unwrap_or(1)
    } else {
        placed
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    pub(crate) fn move_cell(self, cell: u8, event: InputEvent) -> u8 {
        let shift = |index: u8, count: u8| match event {
            InputEvent::RotateLeft => index.saturating_sub(1),
            InputEvent::RotateRight => (index + 1).min(count - 1),
            _ => index,
        };
        let x = (cell - 1) % COLUMNS;
        let y = (cell - 1) / COLUMNS;
        1 + match self {
            Self::Horizontal => y * COLUMNS + shift(x, COLUMNS),
            Self::Vertical => shift(y, ROWS) * COLUMNS + x,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Editor {
    Catalog(u8),
    Options { item: u8, cell: u8, option: u8 },
    Moving { item: u8, cell: u8, axis: Axis },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Activity {
    pub item: usize,
    pub cell: u8,
    pub phase: u8,
}

pub(crate) fn activity(layout: Layout, turn: u32, phase: u8) -> Option<Activity> {
    let mut placed = layout
        .into_iter()
        .enumerate()
        .filter(|&(_, cell)| cell != 0);
    let count = placed.clone().count() as u32;
    if count == 0 {
        return None;
    }
    let (item, cell) = placed.nth((turn % count) as usize)?;
    Some(Activity { item, cell, phase })
}
