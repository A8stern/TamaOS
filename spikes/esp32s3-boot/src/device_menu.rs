use esp_println::println;
use tama_domain::InputEvent;
use tama_ui::{
    Game, MenuAction, MenuContext, MenuScreen, MenuState, PixelOutput, SLOT_COUNT, SlotStatus,
    draw_menu, resident_name, slot_label, slot_title,
};

use crate::{save_record, slot_flash::Store};

const SAVE_RETRY_MS: u32 = 5_000;

#[derive(Default)]
pub struct DeviceMenu {
    nav: MenuState,
    playing: Option<usize>,
    retry_in_ms: Option<u32>,
    notice: &'static str,
}

impl DeviceMenu {
    pub fn at_title(&self) -> bool {
        self.playing.is_none()
    }

    pub fn active_slot(&self) -> Option<usize> {
        self.playing
    }

    pub fn save_pending(&self) -> bool {
        self.retry_in_ms.is_some()
    }

    fn persist_play(
        &mut self,
        store: Option<&mut Store<'_>>,
        slot: usize,
        game: &Game,
    ) -> Result<(), &'static str> {
        let snapshot = game.snapshot();
        let result = store.ok_or("partition unavailable").and_then(|store| {
            if store.snapshot(slot) == Some(snapshot.as_slice()) {
                Ok(())
            } else {
                Self::commit(store, slot, Some(snapshot), false)
            }
        });
        self.retry_in_ms = result.is_err().then_some(SAVE_RETRY_MS);
        result
    }

    pub fn resume_on_boot(&mut self, store: &Store<'_>, game: &mut Game) {
        let slot = store.preferred();
        if let Some(restored) = Self::preferred_game(store) {
            *game = restored;
            self.playing = Some(slot);
            log_slot(store, slot, "auto-loaded");
        }
    }

    fn preferred_game(store: &Store<'_>) -> Option<Game> {
        Game::restore(store.snapshot(store.preferred())?)
    }

    fn commit(
        store: &mut Store<'_>,
        slot: usize,
        snapshot: Option<[u8; tama_ui::SAVE_LEN]>,
        replace: bool,
    ) -> Result<(), &'static str> {
        store.commit(slot, snapshot, replace)?;
        log_slot(store, slot, "committed");
        Ok(())
    }

    pub fn input(&mut self, event: InputEvent, store: Option<&mut Store<'_>>, game: &mut Game) {
        match self.apply(event, store, game) {
            Ok(()) => {}
            Err(error) => {
                self.notice = "ОШИБКА СОХРАНЕНИЯ";
                println!("TamaOS save error: {}", error);
            }
        }
        game.set_save_warning(self.save_pending());
    }

    fn apply(
        &mut self,
        event: InputEvent,
        store: Option<&mut Store<'_>>,
        game: &mut Game,
    ) -> Result<(), &'static str> {
        if let Some(slot) = self.playing {
            if event == InputEvent::Back && game.back_returns_to_title() {
                self.persist_play(store, slot, game)?;
                self.playing = None;
                self.nav = MenuState::default();
                self.notice = "СОХРАНЕНО";
            } else {
                let before = game.save_checkpoint();
                game.input(event);
                if let Some(remaining) = &mut self.retry_in_ms {
                    if let InputEvent::Tick(elapsed) = event {
                        *remaining = remaining.saturating_sub(elapsed.get());
                        if *remaining == 0 {
                            self.persist_play(store, slot, game)?;
                        }
                    }
                } else if game.save_checkpoint() != before {
                    self.persist_play(store, slot, game)?;
                }
            }
            return Ok(());
        }
        self.notice = "";
        let Some(store) = store else {
            self.notice = "ПАМЯТЬ НЕДОСТУПНА";
            return Ok(());
        };
        let action = self.nav.input(
            event,
            MenuContext {
                slots: store.statuses(),
                preferred: store.preferred(),
            },
        );
        match action {
            Some(MenuAction::Create { slot, resident }) => {
                let fresh = Game::new_with_resident(resident).ok_or("invalid resident")?;
                Self::commit(store, slot, Some(fresh.snapshot()), true)?;
                *game = fresh;
                self.playing = Some(slot);
            }
            Some(MenuAction::Load(slot)) => {
                let snapshot = store.snapshot(slot).ok_or("save unavailable")?;
                let restored = Game::restore(snapshot).ok_or("invalid save")?;
                if slot != store.preferred() {
                    Self::commit(store, slot, Some(restored.snapshot()), false)?;
                }
                log_slot(store, slot, "loaded");
                *game = restored;
                self.playing = Some(slot);
            }
            Some(MenuAction::Delete(slot)) => {
                Self::commit(store, slot, None, true)?;
                self.nav.deleted(slot);
            }
            None => {}
        }
        Ok(())
    }

    pub fn visual(&self) -> (MenuScreen, usize, &'static str) {
        let (screen, cursor) = self.nav.selection();
        (screen, cursor, self.notice)
    }

    pub fn draw<D: PixelOutput>(
        &self,
        out: &mut D,
        store: Option<&Store<'_>>,
    ) -> Result<(), D::Error> {
        let (screen, selected, notice) = self.visual();
        let slots = store.map_or([SlotStatus::Unavailable; SLOT_COUNT], Store::statuses);
        let slot_rows: [(&str, bool); SLOT_COUNT] = core::array::from_fn(|slot| {
            (
                slot_label(slot, slots[slot]),
                slots[slot] != SlotStatus::Unavailable,
            )
        });
        let game = store.and_then(Self::preferred_game);
        let resident = match screen {
            MenuScreen::New(resident) | MenuScreen::Replace(_, resident) => resident,
            _ => game.as_ref().map_or(0, Game::active_resident),
        };
        let mut draw =
            |title, rows: &[(&str, bool)]| draw_menu(out, title, resident, rows, selected, notice);
        match screen {
            MenuScreen::Title => draw(
                "TAMAOS",
                &[
                    ("ПРОДОЛЖИТЬ", game.is_some()),
                    ("НОВАЯ ИГРА", store.is_some()),
                    ("СОХРАНЕНИЯ", store.is_some()),
                ],
            ),
            MenuScreen::New(_) | MenuScreen::Saves => draw(
                if matches!(screen, MenuScreen::New(_)) {
                    "ВЫБЕРИ СЛОТ"
                } else {
                    "СОХРАНЕНИЯ"
                },
                &slot_rows,
            ),
            MenuScreen::Slot(slot) => draw(
                slot_title(slot),
                &[
                    ("ЗАГРУЗИТЬ", slots[slot] == SlotStatus::Ready),
                    (
                        "УДАЛИТЬ",
                        !matches!(slots[slot], SlotStatus::Empty | SlotStatus::Unavailable),
                    ),
                ],
            ),
            MenuScreen::Replace(..) => {
                draw("ПЕРЕЗАПИСАТЬ?", &[("ОТМЕНА", true), ("ПЕРЕЗАПИСАТЬ", true)])
            }
            MenuScreen::Delete(_) => draw("УДАЛИТЬ?", &[("ОТМЕНА", true), ("УДАЛИТЬ", true)]),
            MenuScreen::Resident => draw_menu(
                out,
                "ПЕРСОНАЖ",
                selected,
                &[(resident_name(selected), true)],
                0,
                if notice.is_empty() {
                    "< >  ВЫБОР    НАЖАТЬ  ОК"
                } else {
                    notice
                },
            ),
        }
    }
}

pub fn log_slot(store: &Store<'_>, slot: usize, action: &str) {
    if let Some(snapshot) = store.snapshot(slot) {
        if let Some(game) = Game::restore(snapshot) {
            println!(
                "TamaOS save {}: slot={} resident={} crc={:08x}",
                action,
                slot + 1,
                game.active_resident() + 1,
                save_record::crc(&snapshot[..snapshot.len() - 2])
            );
        }
    } else {
        println!(
            "TamaOS save {}: slot={} unavailable or empty",
            action,
            slot + 1
        );
    }
}
