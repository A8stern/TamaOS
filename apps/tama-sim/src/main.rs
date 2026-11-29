use std::{
    cell::RefCell,
    convert::Infallible,
    error::Error,
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Read, Write},
    path::Path,
    rc::Rc,
    time::{Duration, Instant},
};

use minifb::{InputCallback, Key, Scale, Window, WindowOptions};
use tama_domain::{ElapsedMillis, InputEvent};
use tama_ui::{Game, PixelOutput, VisualFrame, HEIGHT, SAVE_LEN, WIDTH};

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

struct Frame(Vec<u32>);

impl Frame {
    fn new() -> Self {
        Self(vec![0; usize::from(WIDTH) * usize::from(HEIGHT)])
    }
}

impl PixelOutput for Frame {
    type Error = Infallible;

    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
        let r = u32::from((color >> 11) & 31) * 255 / 31;
        let g = u32::from((color >> 5) & 63) * 255 / 63;
        let b = u32::from(color & 31) * 255 / 31;
        let right = x.saturating_add(w).min(WIDTH);
        if x < right {
            for row in y..y.saturating_add(h).min(HEIGHT) {
                let start = usize::from(row) * usize::from(WIDTH);
                self.0[start + usize::from(x)..start + usize::from(right)]
                    .fill((r << 16) | (g << 8) | b);
            }
        }
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let smoke = std::env::args().nth(1).as_deref() == Some("--smoke-test");
    let path = Path::new(SAVE_PATH);
    let _save_lock = if smoke { None } else { Some(lock_save(path)?) };
    let (mut game, can_save) = if smoke {
        (Game::default(), false)
    } else {
        match load(path) {
            Ok(game) => (game, true),
            Err(error) => {
                eprintln!("{SAVE_PATH}: {error}. This session will run with a fresh pet and preserve the existing save.");
                (Game::default(), false)
            }
        }
    };
    let mut saved = game.snapshot();
    let mut attempted_checkpoint = game.save_checkpoint();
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
    let mut last_tick = Instant::now();
    let mut last_save = last_tick;
    let mut frames = 0;

    while window.is_open() {
        let now = Instant::now();
        let elapsed = now
            .duration_since(last_tick)
            .as_millis()
            .min(u128::from(u32::MAX)) as u32;
        last_tick += Duration::from_millis(u64::from(elapsed));
        game.input(InputEvent::Tick(ElapsedMillis::new(elapsed)));
        {
            let active = window.is_active();
            let mut keys = keys.borrow_mut();
            if !active {
                keys.held.fill(false);
            }
            for event in keys.events.drain(..) {
                game.input(event);
            }
        }
        let checkpoint = game.save_checkpoint();
        if can_save
            && (checkpoint != attempted_checkpoint
                || now.duration_since(last_save) >= SAVE_INTERVAL)
        {
            // An unavailable filesystem should not freeze the game or trigger retries each frame.
            last_save = now;
            attempted_checkpoint = checkpoint;
            let snapshot = game.snapshot();
            if snapshot != saved {
                match save(path, &snapshot) {
                    Ok(()) => saved = snapshot,
                    Err(error) => eprintln!("{SAVE_PATH}: {error}"),
                }
            }
        }
        let visual = VisualFrame::capture(&game);
        if let Some(damage) = visual.damage_since(presented.as_ref()) {
            visual.draw_region(&mut frame, damage)?;
        }
        // minifb uses the framebuffer submission to poll input and refresh the native window.
        window.update_with_buffer(&frame.0, WIDTH.into(), HEIGHT.into())?;
        presented = Some(visual);
        if smoke {
            frames += 1;
            if frames == 3 {
                return Ok(());
            }
        }
    }
    if can_save && game.snapshot() != saved {
        save(path, &game.snapshot())?;
    }
    Ok(())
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

fn load(path: &Path) -> io::Result<Game> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Game::default()),
        Err(error) => return Err(error),
    };
    let mut data = Vec::with_capacity(SAVE_LEN + 1);
    file.take((SAVE_LEN + 1) as u64).read_to_end(&mut data)?;
    Game::restore(&data)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid or unsupported save"))
}

fn save(path: &Path, data: &[u8; SAVE_LEN]) -> io::Result<()> {
    if let Some(parent) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let pending = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&pending)?;
    let result = file.write_all(data).and_then(|()| file.sync_all());
    drop(file);
    let result = result.and_then(|()| fs::rename(&pending, path));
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
        let visual = VisualFrame::capture(&Game::default());
        visual
            .draw_region(&mut frame, tama_ui::Region::FULL)
            .unwrap();
        assert_ne!(frame.0[0], frame.0[frame.0.len() - 1]);
        assert!(frame.0.iter().all(|pixel| *pixel != 0));
    }

    #[test]
    fn disk_save_recovers_progress_and_refuses_oversized_data() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("tamaos-save-test-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let path = dir.join("pet.save");
        let result = (|| {
            let lock = lock_save(&path)?;
            assert_eq!(
                lock_save(&path).unwrap_err().kind(),
                io::ErrorKind::WouldBlock
            );
            let mut game = load(&path)?;
            game.input(InputEvent::OpenCare);
            game.input(InputEvent::Confirm);
            save(&path, &game.snapshot())?;
            assert_eq!(load(&path)?.snapshot(), game.snapshot());
            fs::write(&path, [0; SAVE_LEN + 1])?;
            assert_eq!(
                load(&path).err().unwrap().kind(),
                io::ErrorKind::InvalidData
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
