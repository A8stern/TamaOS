use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    time::Instant,
};
use tama_domain::InputEvent;
use tama_ui::{
    draw_menu, resident_name, slot_label, slot_title, Game, MenuAction, MenuContext,
    MenuScreen as Screen, MenuState, PixelOutput, SlotStatus as Slot, CHECKPOINT_LEN, SAVE_LEN,
    SLOT_COUNT,
};

use crate::{save, SAVE_INTERVAL};

pub(super) struct Session {
    pub game: Game,
    pub selection_saved: bool,
    slot: usize,
    saved: Option<[u8; SAVE_LEN]>,
    attempted: [u8; CHECKPOINT_LEN],
    last_save: Instant,
}

impl Session {
    fn new(save: LoadedSave, slot: usize, now: Instant, selection_saved: bool) -> Self {
        let LoadedSave { mut game, current } = save;
        game.set_save_warning(!selection_saved);
        let saved = current.then(|| game.snapshot());
        let attempted = game.save_checkpoint();
        Self {
            game,
            selection_saved,
            slot,
            saved,
            attempted,
            last_save: now,
        }
    }

    pub fn persist(&mut self, menu: &Menu, now: Instant, forced: bool) -> io::Result<()> {
        let checkpoint = self.game.save_checkpoint();
        if !forced
            && checkpoint == self.attempted
            && now.duration_since(self.last_save) < SAVE_INTERVAL
        {
            return Ok(());
        }
        self.last_save = now;
        self.attempted = checkpoint;
        let snapshot = self.game.snapshot();
        if Some(snapshot) != self.saved {
            save(&menu.paths[self.slot], &snapshot)?;
            self.saved = Some(snapshot);
        }
        Ok(())
    }
}

pub(super) struct Menu {
    paths: [PathBuf; SLOT_COUNT],
    marker: PathBuf,
    slots: [Slot; SLOT_COUNT],
    preferred: usize,
    residents: Option<Game>,
    state: MenuState,
    selection_saved: bool,
    notice: &'static str,
}

impl Menu {
    pub fn new(path: &Path, inspect: bool) -> Self {
        let mut menu = Self {
            paths: [
                path.to_owned(),
                path.with_file_name("pet-2.save"),
                path.with_file_name("pet-3.save"),
            ],
            marker: path.with_file_name("active-slot"),
            slots: [Slot::Empty; SLOT_COUNT],
            preferred: 0,
            residents: None,
            state: MenuState::default(),
            selection_saved: true,
            notice: "",
        };
        if inspect {
            let mut selected = Vec::new();
            if let Ok(file) = File::open(&menu.marker) {
                let result = file.take(2).read_to_end(&mut selected);
                if let (Ok(_), [slot]) = (result, selected.as_slice()) {
                    menu.preferred = usize::from(*slot);
                }
            }
            menu.refresh();
        }
        menu
    }

    fn refresh(&mut self) {
        self.slots = self.paths.each_ref().map(|path| read_slot(path).0);
        self.residents = self
            .continue_slot()
            .and_then(|i| read_slot(&self.paths[i]).1)
            .map(|save| save.game);
    }

    fn context(&self) -> MenuContext {
        MenuContext {
            slots: self.slots,
            preferred: self.preferred,
        }
    }

    fn continue_slot(&self) -> Option<usize> {
        self.context().continue_slot()
    }

    pub fn resume_on_boot(&self, now: Instant) -> Option<Session> {
        let slot = self.continue_slot()?;
        let save = read_slot(&self.paths[slot]).1?;
        Some(Session::new(save, slot, now, true))
    }

    pub fn title(&mut self) {
        self.refresh();
        self.state = MenuState::default();
    }

    fn activate(&mut self, slot: usize, loaded: LoadedSave, now: Instant) -> Session {
        if self.preferred != slot || !self.selection_saved {
            self.selection_saved = match save(&self.marker, &[slot as u8]) {
                Ok(()) => true,
                Err(error) => {
                    eprintln!("Could not remember the selected slot: {error}");
                    false
                }
            };
            self.preferred = slot;
        }
        Session::new(loaded, slot, now, self.selection_saved)
    }

    fn start(&mut self, slot: usize, resident: usize, now: Instant) -> io::Result<Option<Session>> {
        let game = Game::new_with_resident(resident)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid resident"))?;
        save(&self.paths[slot], &game.snapshot())?;
        self.refresh();
        Ok(Some(self.activate(
            slot,
            LoadedSave {
                game,
                current: true,
            },
            now,
        )))
    }

    fn resume(&mut self, slot: usize, now: Instant) -> io::Result<Option<Session>> {
        match read_slot(&self.paths[slot]).1 {
            Some(save) => Ok(Some(self.activate(slot, save, now))),
            None => {
                self.refresh();
                self.notice = "СОХРАНЕНИЕ НЕДОСТУПНО";
                Ok(None)
            }
        }
    }

    pub fn input(&mut self, event: InputEvent, now: Instant) -> io::Result<Option<Session>> {
        self.notice = "";
        let context = self.context();
        match self.state.input(event, context) {
            Some(MenuAction::Load(slot)) => return self.resume(slot, now),
            Some(MenuAction::Create { slot, resident }) => return self.start(slot, resident, now),
            Some(MenuAction::Delete(slot)) => {
                fs::remove_file(&self.paths[slot])?;
                self.refresh();
                self.state.deleted(slot);
            }
            None => {}
        }
        Ok(None)
    }

    pub fn storage_error(&mut self) {
        self.refresh();
        self.notice = "ОШИБКА СОХРАНЕНИЯ";
    }

    pub fn draw<D: PixelOutput>(&self, frame: &mut D) -> Result<(), D::Error> {
        let (screen, cursor) = self.state.selection();
        let resident = match screen {
            Screen::New(resident) | Screen::Replace(_, resident) => resident,
            _ => self.residents.as_ref().map_or(0, Game::active_resident),
        };
        let slot_rows: [(&str, bool); SLOT_COUNT] = std::array::from_fn(|slot| {
            (
                slot_label(slot, self.slots[slot]),
                self.slots[slot] != Slot::Unavailable,
            )
        });
        let mut draw = |title, rows: &[(&str, bool)]| {
            draw_menu(frame, title, resident, rows, cursor, self.notice)
        };
        match screen {
            Screen::Title => draw(
                "TAMAOS",
                &[
                    ("ПРОДОЛЖИТЬ", self.continue_slot().is_some()),
                    ("НОВАЯ ИГРА", true),
                    ("СОХРАНЕНИЯ", true),
                ],
            ),
            Screen::New(_) | Screen::Saves => draw(
                if matches!(screen, Screen::New(_)) {
                    "ВЫБЕРИ СЛОТ"
                } else {
                    "СОХРАНЕНИЯ"
                },
                &slot_rows,
            ),
            Screen::Slot(slot) => draw(
                slot_title(slot),
                &[
                    ("ЗАГРУЗИТЬ", self.slots[slot] == Slot::Ready),
                    (
                        "УДАЛИТЬ",
                        !matches!(self.slots[slot], Slot::Empty | Slot::Unavailable),
                    ),
                ],
            ),
            Screen::Replace(..) => {
                draw("ПЕРЕЗАПИСАТЬ?", &[("ОТМЕНА", true), ("ПЕРЕЗАПИСАТЬ", true)])
            }
            Screen::Delete(_) => draw("УДАЛИТЬ?", &[("ОТМЕНА", true), ("УДАЛИТЬ", true)]),
            Screen::Resident => draw_menu(
                frame,
                "ПЕРСОНАЖ",
                cursor,
                &[(resident_name(cursor), true)],
                0,
                if self.notice.is_empty() {
                    "< >  ВЫБОР    ВВОД  ОК"
                } else {
                    self.notice
                },
            ),
        }
    }
}

struct LoadedSave {
    game: Game,
    current: bool,
}

fn read_slot(path: &Path) -> (Slot, Option<LoadedSave>) {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return (Slot::Empty, None),
        Err(_) => return (Slot::Unavailable, None),
    };
    let mut data = Vec::new();
    if file.take(1025).read_to_end(&mut data).is_err() {
        (Slot::Unavailable, None)
    } else if let Some(game) = Game::restore(&data) {
        (
            Slot::Ready,
            Some(LoadedSave {
                game,
                current: data.len() == SAVE_LEN,
            }),
        )
    } else if data.len() <= 1024 && Game::unsupported_save_version(&data) {
        (Slot::Unsupported, None)
    } else {
        (Slot::Corrupt, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tama_domain::{
        ElapsedMillis,
        InputEvent::{Back, Confirm, OpenCare, OpenRooms, RotateLeft, RotateRight, Tick},
    };

    fn with_save_path(name: &str, test: impl FnOnce(&Path)) {
        let directory = std::env::temp_dir().join(format!("tamaos-{}-{name}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        test(&directory.join("pet.save"));
        fs::remove_dir_all(directory).unwrap();
    }

    fn press(menu: &mut Menu, events: &[InputEvent]) -> Option<Session> {
        let mut session = None;
        for &event in events {
            assert!(session.is_none());
            session = menu.input(event, Instant::now()).unwrap();
        }
        session
    }

    #[test]
    fn migrates_a_v4_file_on_the_next_save_and_reopens_it() {
        with_save_path("migrate-v4", |path| {
            let legacy = [
                4, 70, 80, 90, 64, 226, 1, 0, 80, 80, 80, 0, 0, 0, 0, 80, 80, 80, 0, 0, 0, 0, 80,
                80, 80, 0, 0, 0, 0, 80, 80, 80, 0, 0, 0, 0, 80, 80, 80, 0, 0, 0, 0, 0, 2, 1, 1, 3,
                3, 50,
            ];
            fs::write(path, legacy).unwrap();
            let menu = Menu::new(path, true);
            let now = Instant::now();
            let mut session = menu.resume_on_boot(now).unwrap();
            assert_eq!(fs::read(path).unwrap(), legacy);
            session.persist(&menu, now, true).unwrap();
            let migrated = fs::read(path).unwrap();
            assert_eq!(migrated.len(), 67);
            assert_eq!(migrated[0], 5);
            assert_eq!(migrated[1..48], legacy[1..48]);
            assert_eq!(migrated[48..65], [0; 17]);
            let reopened = Menu::new(path, true).resume_on_boot(now).unwrap();
            assert_eq!(reopened.game.snapshot().as_slice(), migrated);
        });
    }

    #[test]
    fn release_journey_continues_from_the_saved_checkpoint_after_restart() {
        with_save_path("core-journey", |path| {
            let mut menu = Menu::new(path, true);
            let mut session = press(
                &mut menu,
                &[RotateRight, Confirm, RotateLeft, Confirm, Confirm],
            )
            .unwrap();
            assert_eq!(session.game.active_resident(), 5);
            assert!(session.game.at_home());
            assert_eq!(session.game.active_room(), 0);

            session.game.input(Tick(ElapsedMillis::new(15 * 60_000)));
            let hungry = session.game.needs();
            session.game.input(OpenCare);
            session.game.input(Confirm);
            assert!(session.game.needs().satiety() > hungry.satiety());
            assert_eq!(session.game.active_room(), 1);

            let dirty = session.game.needs();
            session.game.input(OpenCare);
            session.game.input(RotateRight);
            session.game.input(Confirm);
            assert!(session.game.needs().cleanliness() > dirty.cleanliness());
            assert_eq!(session.game.active_room(), 2);

            let mood = session.game.needs().mood();
            let mut active = Some(session);
            for event in [Confirm, RotateRight, Confirm, Confirm] {
                assert!(!crate::input_game(&mut active, &mut menu, event, Instant::now()).unwrap());
            }
            let game = &mut active.as_mut().unwrap().game;
            assert_eq!(game.screen_name(), "reaction");
            // Start time is exactly 15 minutes, so the reaction signal is at 2450 ms.
            game.input(Tick(ElapsedMillis::new(2_450)));
            game.input(Confirm);
            assert_eq!(game.screen_name(), "result");
            assert_eq!(game.needs().mood(), mood + 15);

            assert!(!crate::input_game(&mut active, &mut menu, Back, Instant::now()).unwrap());
            let game = &active.as_ref().unwrap().game;
            assert!(game.at_home());
            assert_eq!(game.active_room(), 2);
            assert_eq!(game.needs().mood(), mood + 15);
            let checkpoint = game.snapshot();
            assert!(crate::input_game(&mut active, &mut menu, Back, Instant::now()).unwrap());
            assert!(active.is_none());
            assert_eq!(fs::read(path).unwrap(), checkpoint);

            assert!(matches!(menu.state.selection(), (Screen::Title, 0)));
            assert_eq!(
                press(&mut menu, &[Confirm]).unwrap().game.snapshot(),
                checkpoint
            );

            let restarted = Menu::new(path, true)
                .resume_on_boot(Instant::now())
                .unwrap();
            assert_eq!(restarted.game.snapshot(), checkpoint);
            assert!(path.exists());
        });
    }

    #[test]
    fn corrupt_active_slot_falls_back_to_an_intact_save_on_restart() {
        with_save_path("corrupt-active", |path| {
            let mut game = Game::new_with_resident(3).unwrap();
            game.input(OpenCare);
            game.input(Confirm);
            let good = game.snapshot();
            let second_path = path.with_file_name("pet-2.save");
            save(&second_path, &good).unwrap();

            let mut corrupt = good;
            corrupt[1] ^= 1;
            save(path, &corrupt).unwrap();
            save(&path.with_file_name("active-slot"), &[0]).unwrap();

            let menu = Menu::new(path, true);
            assert!(menu.slots[0] == Slot::Corrupt);
            let resumed = menu.resume_on_boot(Instant::now()).unwrap();
            assert_eq!(resumed.slot, 1);
            assert_eq!(resumed.game.snapshot(), good);
            assert_eq!(fs::read(path).unwrap(), corrupt);
        });
    }

    #[test]
    fn backing_out_of_hero_and_slot_choice_preserves_existing_save() {
        with_save_path("cancel-new", |path| {
            let original = Game::default().snapshot();
            save(path, &original).unwrap();
            let mut menu = Menu::new(path, true);
            assert!(press(
                &mut menu,
                &[RotateRight, Confirm, RotateLeft, Confirm, Back, Back]
            )
            .is_none());
            assert_eq!(fs::read(path).unwrap(), original);
            assert!(!path.with_file_name("pet-2.save").exists());
            assert!(!path.with_file_name("active-slot").exists());
        });
    }

    #[test]
    fn third_slot_resumes_on_boot_with_any_resident_and_keeps_earlier_slots() {
        with_save_path("third-slot", |path| {
            let first = Game::default().snapshot();
            save(path, &first).unwrap();
            let second_path = path.with_file_name("pet-2.save");
            let mut second = Game::default();
            second.select_resident(1);
            save(&second_path, &second.snapshot()).unwrap();

            let mut menu = Menu::new(path, true);
            assert!(press(
                &mut menu,
                &[
                    RotateRight,
                    Confirm,
                    RotateLeft,
                    Confirm,
                    RotateLeft,
                    Confirm
                ]
            )
            .is_some());
            let boot = Menu::new(path, true)
                .resume_on_boot(Instant::now())
                .unwrap();
            assert_eq!(boot.slot, 2);
            assert_eq!(boot.game.active_resident(), 5);
            assert_eq!(fs::read(path).unwrap(), first);
            assert_eq!(fs::read(second_path).unwrap(), second.snapshot());
        });
    }

    #[test]
    fn legacy_path_and_second_slot_keep_independent_progress_after_restart() {
        with_save_path("two-slots", |path| {
            let mut first = Game::default();
            first.visit();
            first.select_resident(1);
            save(path, &first.snapshot()).unwrap();
            let mut menu = Menu::new(path, true);
            assert_eq!(
                press(&mut menu, &[Confirm]).unwrap().game.snapshot(),
                first.snapshot()
            );
            let mut second = press(
                &mut menu,
                &[RotateRight, Confirm, Confirm, RotateRight, Confirm],
            )
            .unwrap();
            second.game.input(InputEvent::OpenCare);
            second.game.input(Confirm);
            second.persist(&menu, Instant::now(), true).unwrap();
            assert_ne!(first.snapshot(), second.game.snapshot());
            let mut reopened = Menu::new(path, true);
            assert_eq!(
                press(&mut reopened, &[Confirm]).unwrap().game.snapshot(),
                second.game.snapshot()
            );
            assert_eq!(fs::read(path).unwrap(), first.snapshot());

            // Loading slot 1 preserves its existing resident and leaves slot 2 untouched.
            press(
                &mut reopened,
                &[
                    RotateRight,
                    RotateRight,
                    Confirm,
                    RotateLeft,
                    Confirm,
                    Confirm,
                ],
            )
            .unwrap();
            assert_eq!(read_slot(path).1.unwrap().game.active_resident(), 1);
            assert_eq!(
                read_slot(&path.with_file_name("pet-2.save"))
                    .1
                    .unwrap()
                    .game
                    .resident_count(),
                1
            );
        });
    }

    #[test]
    fn destructive_actions_default_to_cancel_and_bad_data_is_preserved() {
        with_save_path("confirmation", |path| {
            let invalid = [0; SAVE_LEN + 1];
            fs::write(path, invalid).unwrap();
            let mut menu = Menu::new(path, true);
            assert!(menu.slots[0] == Slot::Corrupt);
            assert!(press(&mut menu, &[Confirm]).is_none());
            assert!(press(
                &mut menu,
                &[RotateRight, Confirm, Confirm, Confirm, Confirm]
            )
            .is_none());
            assert_eq!(fs::read(path).unwrap(), invalid);
            assert!(press(&mut menu, &[Confirm, RotateRight, Confirm]).is_some());
            menu.title();
            assert!(press(
                &mut menu,
                &[
                    RotateRight,
                    RotateRight,
                    Confirm,
                    Confirm,
                    RotateRight,
                    Confirm,
                    Confirm
                ]
            )
            .is_none());
            assert!(path.exists());
            press(&mut menu, &[Confirm, RotateRight, Confirm]);
            assert!(!path.exists());
        });
    }

    fn make_doorstep_eligible(game: &mut Game) {
        for event in [
            OpenCare,
            RotateRight,
            Confirm,
            Tick(ElapsedMillis::new(610_000)),
            OpenRooms,
            RotateRight,
            Confirm,
        ] {
            game.input(event);
        }
        assert_eq!(game.active_room(), 0);
    }

    #[test]
    fn marker_failure_does_not_prevent_loading_or_confirmed_replacement() {
        with_save_path("marker-failure", |path| {
            let mut first = Game::default();
            first.visit();
            save(path, &first.snapshot()).unwrap();
            let second_path = path.with_file_name("pet-2.save");
            let mut second = Game::default();
            second.input(InputEvent::OpenCare);
            second.input(Confirm);
            save(&second_path, &second.snapshot()).unwrap();
            fs::create_dir(path.with_file_name("active-slot")).unwrap();

            let mut menu = Menu::new(path, true);
            let mut loaded = press(
                &mut menu,
                &[
                    RotateRight,
                    RotateRight,
                    Confirm,
                    RotateRight,
                    Confirm,
                    Confirm,
                ],
            )
            .unwrap();
            assert!(!loaded.selection_saved);
            assert_eq!(loaded.game.snapshot(), second.snapshot());
            make_doorstep_eligible(&mut loaded.game);
            assert!(loaded.game.back_returns_to_title());
            assert_eq!(menu.preferred, 1);
            assert_eq!(Menu::new(path, true).continue_slot(), Some(0));
            let mut reopened = Menu::new(path, true);
            let replacement = press(
                &mut reopened,
                &[
                    RotateRight,
                    Confirm,
                    Confirm,
                    RotateRight,
                    Confirm,
                    RotateRight,
                    Confirm,
                ],
            )
            .unwrap();
            assert!(!replacement.selection_saved);
            assert_eq!(replacement.game.snapshot(), Game::default().snapshot());
            assert_eq!(fs::read(&second_path).unwrap(), replacement.game.snapshot());
            assert_eq!(fs::read(path).unwrap(), first.snapshot());
            assert_eq!(Menu::new(path, true).continue_slot(), Some(0));
        });
    }

    #[test]
    fn failed_save_does_not_replace_the_active_session() {
        with_save_path("write-failure", |path| {
            let mut menu = Menu::new(path, true);
            let mut session = press(&mut menu, &[RotateRight, Confirm, Confirm, Confirm]).unwrap();
            let original = fs::read(path).unwrap();
            session.game.input(InputEvent::OpenCare);
            session.game.input(Confirm);
            let pending = path.with_extension(format!("{}.tmp", std::process::id()));
            File::create(&pending).unwrap();
            let mut active = Some(session);
            assert!(crate::input_game(&mut active, &mut menu, Back, Instant::now()).is_err());
            let failed = &mut active.as_mut().unwrap().game;
            make_doorstep_eligible(failed);
            assert!(failed.back_returns_to_title());
            assert_eq!(fs::read(path).unwrap(), original);
            fs::remove_file(pending).unwrap();
            let snapshot = active.as_ref().unwrap().game.snapshot();
            assert!(crate::input_game(&mut active, &mut menu, Back, Instant::now()).unwrap());
            assert!(active.is_none());
            assert_eq!(fs::read(path).unwrap(), snapshot);

            let mut resumed = menu.resume_on_boot(Instant::now()).unwrap();
            make_doorstep_eligible(&mut resumed.game);
            assert!(!resumed.game.back_returns_to_title());
        });
    }
}
