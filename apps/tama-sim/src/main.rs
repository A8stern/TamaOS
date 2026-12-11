use std::{
    cell::RefCell,
    convert::Infallible,
    error::Error,
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Write},
    path::Path,
    rc::Rc,
    time::{Duration, Instant},
};

use minifb::{InputCallback, Key, Scale, Window, WindowOptions};
use tama_domain::{ElapsedMillis, InputEvent};
use tama_ui::{PixelOutput, VisualFrame, HEIGHT, WIDTH};

mod album;
mod menu;
use menu::{Menu, Session};

const SAVE_PATH: &str = ".tamaos/pet.save";
const SAVE_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Default)]
struct Keys {
    held: [bool; 8],
    events: Vec<InputEvent>,
}

struct Keyboard(Rc<RefCell<Keys>>);

impl InputCallback for Keyboard {
    fn add_char(&mut self, _: u32) {}

    fn set_key_state(&mut self, key: Key, pressed: bool) {
        let (index, event) = match key {
            Key::Left => (0, InputEvent::RotateLeft),
            Key::Right => (1, InputEvent::RotateRight),
            Key::Enter => (2, InputEvent::Confirm),
            Key::Escape => (3, InputEvent::Back),
            Key::Key1 => (4, InputEvent::Back),
            Key::Key2 => (5, InputEvent::OpenCare),
            Key::Key3 => (6, InputEvent::OpenRooms),
            Key::V => (7, InputEvent::Visit),
            _ => return,
        };
        let mut keys = self.0.borrow_mut();
        if pressed && !keys.held[index] {
            keys.events.push(event);
        }
        keys.held[index] = pressed;
    }
}

fn rgb888(color: u16) -> u32 {
    let r = u32::from((color >> 11) & 31) * 255 / 31;
    let g = u32::from((color >> 5) & 63) * 255 / 63;
    let b = u32::from(color & 31) * 255 / 31;
    (r << 16) | (g << 8) | b
}

struct Frame(Vec<u32>);

impl Frame {
    fn new() -> Self {
        Self(vec![0; usize::from(WIDTH) * usize::from(HEIGHT)])
    }
}

impl PixelOutput for Frame {
    type Error = Infallible;

    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
        let color = rgb888(color);
        let right = x.saturating_add(w).min(WIDTH);
        if x < right {
            for row in y..y.saturating_add(h).min(HEIGHT) {
                let start = usize::from(row) * usize::from(WIDTH);
                self.0[start + usize::from(x)..start + usize::from(right)].fill(color);
            }
        }
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let smoke = std::env::args().nth(1).as_deref() == Some("--smoke-test");
    let path = Path::new(SAVE_PATH);
    let _save_lock = if smoke { None } else { Some(lock_save(path)?) };
    let mut menu = Menu::new(path, !smoke);
    let mut session: Option<Session> = menu.resume_on_boot(Instant::now());
    let mut menu_dirty = true;
    let mut window = Window::new(
        "TamaOS",
        WIDTH.into(),
        HEIGHT.into(),
        WindowOptions {
            scale: Scale::X2,
            ..WindowOptions::default()
        },
    )?;
    window.set_target_fps(30);
    let keys = Rc::new(RefCell::new(Keys::default()));
    window.set_input_callback(Box::new(Keyboard(Rc::clone(&keys))));
    let mut frame = Frame::new();
    let mut presented = None;
    let mut photos = None;
    let mut photo_displayed = None;
    let mut last_tick = Instant::now();
    let mut frames = 0;

    while window.is_open() {
        let now = Instant::now();
        let elapsed = now
            .duration_since(last_tick)
            .as_millis()
            .min(u128::from(u32::MAX)) as u32;
        last_tick += Duration::from_millis(u64::from(elapsed));
        if let Some(play) = &mut session {
            play.game
                .input(InputEvent::Tick(ElapsedMillis::new(elapsed)));
        }
        {
            let active = window.is_active();
            let mut keys = keys.borrow_mut();
            if !active {
                keys.held.fill(false);
            }
            for event in keys.events.drain(..) {
                if smoke {
                    continue;
                }
                if let Some(play) = &mut session {
                    let was_camera = play.game.in_camera();
                    if let Some(shot) = VisualFrame::shutter(&play.game, event, presented) {
                        if let Err(error) = play.capture(&menu, &shot) {
                            eprintln!("Photo capture failed: {error}");
                            window.set_title("TamaOS — не удалось сохранить снимок");
                        } else {
                            window.set_title("TamaOS");
                        }
                    }
                    match input_game(&mut session, &mut menu, event, now) {
                        Ok(true) => {
                            window.set_title("TamaOS");
                            menu_dirty = true;
                            presented = None;
                            photos = None;
                            photo_displayed = None;
                        }
                        Ok(false) => {
                            if session.as_ref().is_some_and(|play| play.game.in_camera())
                                != was_camera
                            {
                                presented = None;
                            }
                        }
                        Err(error) => {
                            eprintln!("Save failed: {error}");
                            window.set_title("TamaOS — ошибка сохранения");
                        }
                    }
                } else {
                    menu_dirty = true;
                    match menu.input(event, now) {
                        Ok(play) => {
                            if let Some(play) = &play {
                                window.set_title(if play.selection_saved {
                                    "TamaOS"
                                } else {
                                    "TamaOS — выбор слота не запомнен"
                                });
                            }
                            session = play;
                        }
                        Err(error) => {
                            eprintln!("Save operation failed: {error}");
                            menu.storage_error();
                        }
                    }
                }
            }
        }
        let next = if let Some(play) = &mut session {
            if let Err(error) = play.persist(&menu, now, false) {
                eprintln!("Autosave failed: {error}");
            }
            let shot = if play.game.album_index().is_some() {
                let photos = photos.get_or_insert_with(|| match play.photos(&menu) {
                    Ok(photos) => photos,
                    Err(error) => {
                        eprintln!("Photo album unavailable: {error}");
                        Vec::new()
                    }
                });
                play.game.set_album_count(photos.len() as u8);
                play.game
                    .album_index()
                    .and_then(|index| photos.get(index).map(|shot| (index, shot)))
            } else {
                photos = None;
                None
            };
            if let Some((index, shot)) = shot {
                if photo_displayed != Some(index) {
                    for (dst, color) in frame.0.iter_mut().zip(shot.pixels()) {
                        *dst = rgb888(color);
                    }
                    photo_displayed = Some(index);
                }
                None
            } else {
                photo_displayed = None;
                let visual = VisualFrame::capture(&play.game);
                if let Some(damage) = visual.damage_since(presented.as_ref()) {
                    visual.draw_region(&mut frame, damage)?;
                }
                Some(visual)
            }
        } else {
            if menu_dirty {
                menu.draw(&mut frame)?;
                menu_dirty = false;
            }
            None
        };
        // minifb uses the framebuffer submission to poll input and refresh the native window.
        window.update_with_buffer(&frame.0, WIDTH.into(), HEIGHT.into())?;
        presented = next;
        if smoke {
            frames += 1;
            if frames == 3 {
                return Ok(());
            }
        }
    }
    if let Some(play) = &mut session {
        play.persist(&menu, Instant::now(), true)?;
    }
    Ok(())
}

fn input_game(
    session: &mut Option<Session>,
    menu: &mut Menu,
    event: InputEvent,
    now: Instant,
) -> io::Result<bool> {
    let Some(play) = session else {
        return Ok(false);
    };
    if event != InputEvent::Back || !play.game.back_returns_to_title() {
        play.game.input(event);
        return Ok(false);
    }
    if let Err(error) = play.persist(menu, now, true) {
        play.game.set_save_warning(true);
        return Err(error);
    }
    menu.title();
    *session = None;
    Ok(true)
}

fn lock_save(path: &Path) -> io::Result<File> {
    if let Some(parent) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    // Lock a stable sidecar because saving replaces the data file's inode.
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path.with_extension("lock"))?;
    lock.try_lock().map_err(|error| match error {
        TryLockError::WouldBlock => io::Error::new(
            io::ErrorKind::WouldBlock,
            "TamaOS is already using this save",
        ),
        TryLockError::Error(error) => error,
    })?;
    Ok(lock)
}

fn save(path: &Path, data: &[u8]) -> io::Result<()> {
    let pending = path.with_extension(format!("{}.tmp", std::process::id()));
    write_atomic(path, &pending, data)
}

fn write_atomic(path: &Path, pending: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(pending)?;
    let result = file.write_all(data).and_then(|()| file.sync_all());
    drop(file);
    let result = result.and_then(|()| fs::rename(pending, path));
    if result.is_err() {
        let _ = fs::remove_file(pending);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_can_render_the_first_screen() {
        let mut frame = Frame::new();
        Menu::new(Path::new(SAVE_PATH), false)
            .draw(&mut frame)
            .unwrap();
        assert!(frame.0.iter().any(|pixel| *pixel != frame.0[0]));
        assert!(frame.0.iter().all(|pixel| *pixel != 0));
    }

    #[test]
    fn save_lock_covers_both_slots() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("tamaos-save-test-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let path = dir.join("pet.save");
        let result = (|| {
            let lock = lock_save(&path)?;
            assert_eq!(
                lock_save(&path).unwrap_err().kind(),
                io::ErrorKind::WouldBlock
            );
            drop(lock);
            lock_save(&path)?;
            Ok(())
        })();
        if path.exists() {
            fs::remove_file(&path)?;
        }
        if path.with_extension("lock").exists() {
            fs::remove_file(path.with_extension("lock"))?;
        }
        fs::remove_dir(dir)?;
        result
    }

    #[test]
    fn quick_taps_keep_event_order_and_held_repeats_are_ignored() {
        let queue = Rc::new(RefCell::new(Keys::default()));
        let mut keyboard = Keyboard(Rc::clone(&queue));
        for (key, down) in [
            (Key::Enter, true),
            (Key::Enter, true),
            (Key::Enter, false),
            (Key::Right, true),
            (Key::Right, false),
        ] {
            keyboard.set_key_state(key, down);
        }
        assert_eq!(
            queue.borrow().events,
            [InputEvent::Confirm, InputEvent::RotateRight]
        );
    }
}
