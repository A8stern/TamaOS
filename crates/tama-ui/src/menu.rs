use crate::game::PETS;
use tama_domain::InputEvent::{self, Back, Confirm, RotateLeft, RotateRight};

pub const SLOT_COUNT: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SlotStatus {
    Empty,
    Ready,
    Corrupt,
    Unsupported,
    Unavailable,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum MenuScreen {
    #[default]
    Title,
    New(usize),
    Saves,
    Slot(usize),
    Replace(usize, usize),
    Delete(usize),
    Resident,
}

pub enum MenuAction {
    Load(usize),
    Create { slot: usize, resident: usize },
    Delete(usize),
}

pub struct MenuContext {
    pub slots: [SlotStatus; SLOT_COUNT],
    pub preferred: usize,
}

impl MenuContext {
    pub fn continue_slot(&self) -> Option<usize> {
        if self.slots.get(self.preferred) == Some(&SlotStatus::Ready) {
            Some(self.preferred)
        } else {
            self.slots
                .iter()
                .position(|&slot| slot == SlotStatus::Ready)
        }
    }
}

#[derive(Default)]
pub struct MenuState {
    screen: MenuScreen,
    cursor: usize,
}

impl MenuState {
    pub fn selection(&self) -> (MenuScreen, usize) {
        (self.screen, self.cursor)
    }

    pub fn deleted(&mut self, slot: usize) {
        self.open(MenuScreen::Saves, slot.min(SLOT_COUNT - 1));
    }

    fn open(&mut self, screen: MenuScreen, cursor: usize) {
        self.screen = screen;
        self.cursor = cursor;
    }

    pub fn input(&mut self, event: InputEvent, context: MenuContext) -> Option<MenuAction> {
        use MenuScreen::*;
        let rows = match self.screen {
            Title => 3,
            New(_) | Saves => SLOT_COUNT,
            Resident => PETS.len(),
            _ => 2,
        };
        match event {
            RotateLeft => self.cursor = (self.cursor % rows + rows - 1) % rows,
            RotateRight => self.cursor = (self.cursor % rows + 1) % rows,
            Back => match self.screen {
                Title => {}
                New(resident) => self.open(Resident, resident),
                Saves => self.open(Title, 2),
                Slot(slot) => self.open(Saves, slot),
                Replace(slot, resident) => self.open(New(resident), slot),
                Delete(slot) => self.open(Slot(slot), 1),
                Resident => self.open(Title, 1),
            },
            Confirm => match (self.screen, self.cursor) {
                (Title, 0) => return context.continue_slot().map(MenuAction::Load),
                (Title, 1) => self.open(Resident, 0),
                (Title, 2) => self.open(Saves, context.preferred.min(SLOT_COUNT - 1)),
                (New(resident), slot) => match context.slots[slot] {
                    SlotStatus::Empty => return Some(MenuAction::Create { slot, resident }),
                    SlotStatus::Unavailable => {}
                    _ => self.open(Replace(slot, resident), 0),
                },
                (Saves, slot) => self.open(Slot(slot), 0),
                (Slot(slot), 0) if context.slots[slot] == SlotStatus::Ready => {
                    return Some(MenuAction::Load(slot));
                }
                (Slot(slot), 1)
                    if !matches!(
                        context.slots[slot],
                        SlotStatus::Empty | SlotStatus::Unavailable
                    ) =>
                {
                    self.open(Delete(slot), 0);
                }
                (Replace(slot, resident), 0) => self.open(New(resident), slot),
                (Replace(slot, resident), _) => {
                    return Some(MenuAction::Create { slot, resident });
                }
                (Delete(slot), 0) => self.open(Slot(slot), 1),
                (Delete(slot), _) => return Some(MenuAction::Delete(slot)),
                (Resident, resident) => self.open(New(resident), 0),
                _ => {}
            },
            _ => {}
        }
        None
    }
}

pub fn slot_label(slot: usize, status: SlotStatus) -> &'static str {
    let labels = match status {
        SlotStatus::Empty => ["1  ПУСТО", "2  ПУСТО", "3  ПУСТО"],
        SlotStatus::Ready => ["1  СОХРАНЕНО", "2  СОХРАНЕНО", "3  СОХРАНЕНО"],
        SlotStatus::Corrupt => ["1  ПОВРЕЖДЕНО", "2  ПОВРЕЖДЕНО", "3  ПОВРЕЖДЕНО"],
        SlotStatus::Unsupported => ["1  НОВАЯ ВЕРСИЯ", "2  НОВАЯ ВЕРСИЯ", "3  НОВАЯ ВЕРСИЯ"],
        SlotStatus::Unavailable => ["1  НЕДОСТУПНО", "2  НЕДОСТУПНО", "3  НЕДОСТУПНО"],
    };
    labels.get(slot).copied().unwrap_or("")
}

pub fn slot_title(slot: usize) -> &'static str {
    ["СЛОТ 1", "СЛОТ 2", "СЛОТ 3"]
        .get(slot)
        .copied()
        .unwrap_or("")
}
