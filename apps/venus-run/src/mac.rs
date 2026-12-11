use crate::firmware::{self, Board};
use fontdue::{Font, FontSettings};
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use std::{
    env,
    error::Error,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::mpsc,
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const WIDTH: usize = 760;
const HEIGHT: usize = 490;
const BACKGROUND: u32 = 0x190f16;
const INK: u32 = 0xffece1;
const MUTED: u32 = 0xc3a3a1;
const ACCENT: u32 = 0xffb392;
const PANEL: u32 = 0x2d1c26;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn run() -> Result<()> {
    let executable = env::current_exe()?;
    let resources = executable
        .parent()
        .ok_or("Missing app location")?
        .join("../Resources");
    let mut args = env::args_os().skip(1);
    match args.next().as_deref().and_then(std::ffi::OsStr::to_str) {
        Some("--make-icon") => write_icon(Path::new(&args.next().ok_or("Missing icon path")?)),
        Some("--check-main") => {
            println!("{}", firmware::verified_main()?);
            Ok(())
        }
        Some("--simulate-smoke") => {
            let status = simulator(&resources)?.arg("--smoke-test").status()?;
            if status.success() {
                Ok(())
            } else {
                Err("Simulator smoke test failed".into())
            }
        }
        Some("--window-smoke") => window(resources, true),
        Some(_) => Err("Unknown Venus Run option".into()),
        None => window(resources, false),
    }
}

fn simulator(resources: &Path) -> Result<Command> {
    let project = fs::read_to_string(resources.join("checkout.txt"))?;
    let mut child = Command::new(resources.join("tama-sim"));
    child.current_dir(project.trim_end_matches('\n'));
    Ok(child)
}

fn window(resources: PathBuf, smoke: bool) -> Result<()> {
    let mut window = Window::new("Venus Run", WIDTH, HEIGHT, WindowOptions::default())?;
    window.set_target_fps(30);
    let mut surface = Surface::new()?;
    let mut frame = vec![BACKGROUND; WIDTH * HEIGHT];
    let mut art = vec![BACKGROUND; WIDTH * HEIGHT];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            art[y * WIDTH + x] = sky(x, y, 615.0, 130.0, 156.0);
        }
    }

    let (progress_tx, progress_rx) = mpsc::channel();
    let mut worker: Option<JoinHandle<()>> = None;
    let mut desktop: Option<Child> = None;
    let mut status = String::new();
    let mut boards: Vec<Board> = Vec::new();
    let mut selected: Option<Board> = None;
    let mut scan = Instant::now();
    let mut mouse_was_down = false;
    while window.is_open() {
        // Input applies to the board that was visible when the previous frame was drawn.
        let displayed_board = selected.clone();
        if scan <= Instant::now() && worker.is_none() {
            scan = Instant::now() + Duration::from_secs(1);
            match firmware::boards() {
                Ok(found) => {
                    if selected.as_ref().is_none_or(|board| !found.contains(board)) {
                        selected = found.first().cloned();
                    }
                    boards = found;
                }
                Err(error) => {
                    boards.clear();
                    selected = None;
                    status = format!("USB scan failed: {error}");
                }
            }
        }
        while let Ok(message) = progress_rx.try_recv() {
            status = message;
        }
        if worker.as_ref().is_some_and(JoinHandle::is_finished) {
            if let Some(task) = worker.take() {
                if task.join().is_err() {
                    status = "Firmware operation ended unexpectedly.".into();
                }
            }
        }
        if let Some(child) = desktop.as_mut() {
            if let Some(exit) = child.try_wait()? {
                if !exit.success() {
                    status = "The simulator could not start. Check whether TamaOS is already open."
                        .into();
                }
                desktop = None;
            }
        }

        let position = window.get_mouse_pos(MouseMode::Discard);
        let down = window.get_mouse_down(MouseButton::Left);
        let clicks = down && !mouse_was_down;
        mouse_was_down = down;
        let simulate = Rect(36, 319, 250, 42);
        let flash = Rect(312, 319, 412, 42);
        let next_port = Rect(312, 265, 412, 37);
        if clicks && next_port.contains(position) && boards.len() > 1 && worker.is_none() {
            let index = boards
                .iter()
                .position(|board| Some(board) == selected.as_ref())
                .unwrap_or(0);
            selected = Some(boards[(index + 1) % boards.len()].clone());
        }
        if desktop.is_none()
            && (clicks && simulate.contains(position)
                || window.is_key_pressed(Key::S, KeyRepeat::No))
        {
            match simulator(&resources).and_then(|mut command| Ok(command.spawn()?)) {
                Ok(child) => desktop = Some(child),
                Err(error) => status = format!("Could not open TamaOS: {error}"),
            }
        }
        if worker.is_none()
            && selected == displayed_board
            && (clicks && flash.contains(position) || window.is_key_pressed(Key::F, KeyRepeat::No))
        {
            if let Some(board) = selected.clone() {
                status = "Checking GitHub main and CI…".into();
                let resources = resources.clone();
                let tx = progress_tx.clone();
                worker = Some(thread::spawn(move || {
                    let result = firmware::flash(&resources, &board, |message| {
                        let _ = tx.send(message);
                    });
                    let message = result.unwrap_or_else(|error| error.to_string());
                    let _ = tx.send(message);
                }));
            }
        }

        frame.copy_from_slice(&art);
        surface.text(&mut frame, (37, 45), 15.0, ACCENT, "TAMAOS");
        surface.text(&mut frame, (35, 67), 64.0, INK, "Venus Run");
        surface.text(
            &mut frame,
            (39, 142),
            19.0,
            MUTED,
            "Play on Mac. Deploy to ESP32-S3.",
        );

        Rect(22, 208, 716, 172).paint(&mut frame, PANEL);
        Rect(298, 228, 1, 135).paint(&mut frame, 0x5d414c);
        surface.text(&mut frame, (36, 230), 23.0, INK, "Mac simulator");
        surface.text(&mut frame, (312, 230), 23.0, INK, "ESP32-S3");
        let port_name = selected
            .as_ref()
            .map(|board| board.port.as_str())
            .unwrap_or("Connect the board using its native USB port");
        let port_label = if boards.len() > 1 {
            format!("{port_name}  ›")
        } else {
            port_name.into()
        };
        surface.text(
            &mut frame,
            (312, 275),
            15.0,
            if selected.is_some() { ACCENT } else { MUTED },
            &port_label,
        );
        surface.text(&mut frame, (36, 275), 15.0, MUTED, "Local TamaOS saves");

        let simulator_label = if desktop.is_some() {
            "TamaOS is open"
        } else {
            "Open TamaOS   S"
        };
        surface.button(
            &mut frame,
            simulate,
            simulator_label,
            desktop.is_none(),
            position,
        );
        let flash_label = if worker.is_some() {
            "Firmware update in progress"
        } else {
            "Flash and run   F"
        };
        surface.button(
            &mut frame,
            flash,
            flash_label,
            worker.is_none() && selected.is_some(),
            position,
        );
        surface.status(&mut frame, &status);

        window.update_with_buffer(&frame, WIDTH, HEIGHT)?;
        if smoke {
            thread::sleep(Duration::from_secs(2));
            break;
        }
    }
    if let Some(task) = worker {
        let _ = task.join();
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Rect(usize, usize, usize, usize);

impl Rect {
    fn contains(self, point: Option<(f32, f32)>) -> bool {
        point.is_some_and(|(x, y)| {
            (self.0 as f32..(self.0 + self.2) as f32).contains(&x)
                && (self.1 as f32..(self.1 + self.3) as f32).contains(&y)
        })
    }

    fn paint(self, frame: &mut [u32], color: u32) {
        for row in self.1..self.1 + self.3 {
            let start = row * WIDTH + self.0;
            frame[start..start + self.2].fill(color);
        }
    }
}

struct Surface {
    font: Font,
    glyphs: std::collections::HashMap<(char, u32), (fontdue::Metrics, Vec<u8>)>,
}

impl Surface {
    fn new() -> Result<Self> {
        let bytes = fs::read("/System/Library/Fonts/Supplemental/Arial.ttf")?;
        let font = Font::from_bytes(bytes, FontSettings::default())?;
        Ok(Self {
            font,
            glyphs: Default::default(),
        })
    }

    fn text(
        &mut self,
        frame: &mut [u32],
        point: (usize, usize),
        size: f32,
        color: u32,
        text: &str,
    ) {
        let mut x = point.0 as f32;
        let baseline = point.1 as i32 + size.ceil() as i32;
        for character in text.chars() {
            let (metrics, coverage) = self
                .glyphs
                .entry((character, size.to_bits()))
                .or_insert_with(|| self.font.rasterize(character, size));
            let left = x.round() as i32 + metrics.xmin;
            let top = baseline - metrics.height as i32 - metrics.ymin;
            for (index, opacity) in coverage.iter().copied().enumerate() {
                let px = left + (index % metrics.width) as i32;
                let py = top + (index / metrics.width) as i32;
                if opacity > 0
                    && (0..WIDTH as i32).contains(&px)
                    && (0..HEIGHT as i32).contains(&py)
                {
                    let pixel = &mut frame[py as usize * WIDTH + px as usize];
                    *pixel = blend(*pixel, color, f32::from(opacity) / 255.0);
                }
            }
            x += metrics.advance_width;
        }
    }

    fn button(
        &mut self,
        frame: &mut [u32],
        rect: Rect,
        label: &str,
        enabled: bool,
        mouse: Option<(f32, f32)>,
    ) {
        let color = if enabled {
            if rect.contains(mouse) {
                INK
            } else {
                ACCENT
            }
        } else {
            0x482f3b
        };
        rect.paint(frame, color);
        self.text(
            frame,
            (rect.0 + 14, rect.1 + 9),
            17.0,
            if enabled { BACKGROUND } else { MUTED },
            label,
        );
    }

    fn status(&mut self, frame: &mut [u32], status: &str) {
        let mut line = String::new();
        let mut y = 397;
        for word in status.split_whitespace() {
            if !line.is_empty() && line.chars().count() + word.chars().count() > 88 {
                self.text(frame, (36, y), 15.0, ACCENT, &line);
                y += 22;
                line.clear();
                if y >= HEIGHT - 23 {
                    self.text(frame, (36, y), 15.0, ACCENT, "…");
                    return;
                }
            }
            line.push_str(word);
            line.push(' ');
        }
        self.text(frame, (36, y), 15.0, ACCENT, &line);
    }
}

fn blend(a: u32, b: u32, t: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |color, shift| {
        let from = ((a >> shift) & 255) as f32;
        let to = ((b >> shift) & 255) as f32;
        color | (((from + (to - from) * t) as u32) << shift)
    })
}

fn sky(x: usize, y: usize, cx: f32, cy: f32, radius: f32) -> u32 {
    let x = (x as f32 - cx) / radius;
    let y = (y as f32 - cy) / radius;
    let distance = x.hypot(y);
    let atmosphere = ((1.24 - distance) * 1.8).clamp(0.0, 0.62);
    let outer = blend(BACKGROUND, 0x773436, atmosphere);
    if distance >= 1.0 {
        return outer;
    }
    let z = (1.0 - distance * distance).sqrt();
    let day = (z * 0.58 - x * 0.60 - y * 0.59).clamp(0.0, 1.0);
    let latitude = y + x * 0.36;
    let current = (x * 4.0 + y * 2.0 + z * 3.0).sin();
    let bands = (latitude * 22.0 + current * 2.1).sin() * 0.11;
    let wisps = (latitude * 44.0 + (x * 15.0 + z * 7.0).sin() * 2.0).sin() * 0.045;
    let lit = blend(0xac5542, 0xffe6a8, (0.66 + bands + wisps).clamp(0.0, 1.0));
    let planet = blend(0x331420, lit, day.powf(0.63));
    blend(outer, planet, ((1.0 - distance) * radius).clamp(0.0, 1.0))
}

fn write_icon(path: &Path) -> Result<()> {
    let mut pixels = Vec::with_capacity(512 * 512 * 4);
    for y in 0..512 {
        for x in 0..512 {
            let color = sky(x, y, 256.0, 256.0, 208.0);
            let d = (x as f32 - 256.0).hypot(y as f32 - 256.0);
            let alpha = ((249.0 - d) * 17.0).clamp(0.0, 255.0) as u8;
            pixels.extend_from_slice(&[
                (color >> 16) as u8,
                (color >> 8) as u8,
                color as u8,
                alpha,
            ]);
        }
    }
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, 512, 512);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&pixels)?;

    // An ic09 entry holds a 512 × 512 PNG inside an ICNS container.
    let entry_size = u32::try_from(png.len())? + 8;
    let mut icon = fs::File::create(path)?;
    icon.write_all(b"icns")?;
    icon.write_all(&(entry_size + 8).to_be_bytes())?;
    icon.write_all(b"ic09")?;
    icon.write_all(&entry_size.to_be_bytes())?;
    icon.write_all(&png)?;
    Ok(())
}
