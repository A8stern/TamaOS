use super::{investigation, motion, resources, spatial, tactics, Entry};

const ROWS: u8 = 7;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Legacy {
    Reaction = 0,
    Catch = 1,
    Snake = 2,
    Rhythm = 3,
    Sneak = 4,
    Delivery = 5,
    Recipe = 6,
}

impl Legacy {
    pub(crate) fn objective(self) -> &'static [&'static str] {
        LEGACY[self as usize].objective
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct PackId(pub(super) PackKind);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PackKind {
    Tactics(tactics::Id),
    Investigation(investigation::Id),
    Motion(motion::Id),
    Spatial(spatial::Id),
    Resources(resources::Id),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CatalogId {
    Legacy(Legacy),
    Pack(PackId),
}

pub(crate) struct CatalogEntry {
    pub(crate) id: CatalogId,
    pub(crate) title: &'static str,
    pub(crate) objective: &'static [&'static str],
}

static LEGACY: &[Entry<Legacy>] = &[
    Entry {
        id: Legacy::Reaction,
        title: "РЕАКЦИЯ",
        objective: &["ЖМИ ПО СИГНАЛУ"],
    },
    Entry {
        id: Legacy::Catch,
        title: "ЛОВИ ЕДУ",
        objective: &["ПОЙМАЙ 3 КУСКА"],
    },
    Entry {
        id: Legacy::Snake,
        title: "ЗМЕЙКА",
        objective: &["ВЫРАСТИ ДО 8"],
    },
    Entry {
        id: Legacy::Rhythm,
        title: "СТУЧИ В РИТМ",
        objective: &["4 ПОПАДАНИЯ"],
    },
    Entry {
        id: Legacy::Sneak,
        title: "ТИШЕ, МИШКА",
        objective: &["4 ШАГА ПОКА СПИТ"],
    },
    Entry {
        id: Legacy::Delivery,
        title: "САМОЛЁТИК",
        objective: &["СОХРАНИ 7 ИЗ 8"],
    },
    Entry {
        id: Legacy::Recipe,
        title: "ПОВАР САХУР",
        objective: &["ПОВТОРИ РЕЦЕПТ", "3 ПРОДУКТА"],
    },
];

const LEN: usize = LEGACY.len()
    + tactics::GAMES.len()
    + investigation::GAMES.len()
    + motion::GAMES.len()
    + spatial::GAMES.len()
    + resources::GAMES.len();
const _: () = assert!(LEN > 0 && LEN <= u8::MAX as usize);
pub(crate) const COUNT: u8 = LEN as u8;

fn entries<Id: Copy + 'static>(
    entries: &'static [Entry<Id>],
    id: impl Fn(Id) -> CatalogId,
) -> impl Iterator<Item = CatalogEntry> {
    entries.iter().map(move |entry| CatalogEntry {
        id: id(entry.id),
        title: entry.title,
        objective: entry.objective,
    })
}

pub(crate) fn entry(index: u8) -> Option<CatalogEntry> {
    entries(LEGACY, CatalogId::Legacy)
        .chain(entries(tactics::GAMES, |id| {
            CatalogId::Pack(PackId(PackKind::Tactics(id)))
        }))
        .chain(entries(investigation::GAMES, |id| {
            CatalogId::Pack(PackId(PackKind::Investigation(id)))
        }))
        .chain(entries(motion::GAMES, |id| {
            CatalogId::Pack(PackId(PackKind::Motion(id)))
        }))
        .chain(entries(spatial::GAMES, |id| {
            CatalogId::Pack(PackId(PackKind::Spatial(id)))
        }))
        .chain(entries(resources::GAMES, |id| {
            CatalogId::Pack(PackId(PackKind::Resources(id)))
        }))
        .nth(usize::from(index))
}

pub(crate) fn move_focus(focus: u8, count: u8, left: bool) -> u8 {
    if left {
        if focus == 0 {
            count - 1
        } else {
            focus - 1
        }
    } else if focus == count - 1 {
        0
    } else {
        focus + 1
    }
}

pub(crate) fn window(focus: u8, count: u8) -> core::ops::Range<u8> {
    let first = focus / ROWS * ROWS;
    first..first.saturating_add(ROWS).min(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_catalog_visits_every_fixture_once_in_both_directions() {
        let fixtures: [u8; 107] = core::array::from_fn(|index| index as u8);
        let count = fixtures.len() as u8;
        let mut focus = 0;
        for expected in fixtures {
            assert_eq!(fixtures[usize::from(focus)], expected);
            let visible = window(focus, count);
            assert!(visible.contains(&focus));
            assert!(visible.len() <= usize::from(ROWS));
            focus = move_focus(focus, count, false);
        }
        assert_eq!(focus, 0);
        for expected in fixtures.into_iter().rev() {
            focus = move_focus(focus, count, true);
            assert_eq!(focus, expected);
        }
        assert_eq!(window(6, count), 0..7);
        assert_eq!(window(7, count), 7..14);
        assert_eq!(window(106, count), 105..107);
        assert_eq!(focus, 0);
    }
}
