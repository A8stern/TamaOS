#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    main,
    spi::master::{Config as SpiConfig, Spi},
    time::{Instant, Rate},
};
use esp_println::println;
use tama_domain::{ElapsedMillis, InputEvent};
use tama_ui::{Game, VisualFrame};

#[path = "../panel.rs"]
mod panel;
use panel::{DISPLAY, Panel};

esp_bootloader_esp_idf::esp_app_desc!();

struct Button {
    raw: bool,
    settled: bool,
    changed: Instant,
}

impl Button {
    fn new(raw: bool) -> Self {
        Self {
            raw,
            settled: raw,
            changed: Instant::now(),
        }
    }

    fn pressed(&mut self, raw: bool, now: Instant) -> bool {
        if self.raw != raw {
            self.raw = raw;
            self.changed = now;
        }
        if self.settled != raw && (now - self.changed).as_millis() >= 20 {
            self.settled = raw;
            return raw;
        }
        false
    }
}

fn encoder_state(clk: &Input<'_>, dt: &Input<'_>) -> u8 {
    u8::from(clk.is_high()) * 2 + u8::from(dt.is_high())
}

#[main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let config = OutputConfig::default();
    let spi = match Spi::new(
        p.SPI2,
        SpiConfig::default()
            .with_frequency(Rate::from_hz(DISPLAY.spi_hz))
            .with_mode(DISPLAY.spi_mode),
    ) {
        Ok(spi) => spi.with_sck(p.GPIO12).with_mosi(p.GPIO11),
        Err(error) => {
            println!("display SPI configuration failed: {:?}", error);
            loop {
                delay.delay_millis(1_000);
            }
        }
    };
    let mut panel = match Panel::new(
        spi,
        Output::new(p.GPIO10, Level::High, config),
        Output::new(p.GPIO9, Level::Low, config),
        Output::new(p.GPIO14, Level::High, config),
        &delay,
        DISPLAY,
    ) {
        Ok(panel) => panel,
        Err(error) => {
            println!("display initialization failed: {}", error);
            loop {
                delay.delay_millis(1_000);
            }
        }
    };
    let pull = InputConfig::default().with_pull(Pull::Up);
    let clk = Input::new(p.GPIO6, pull);
    let dt = Input::new(p.GPIO5, pull);
    let sw = Input::new(p.GPIO4, pull);
    let back = Input::new(p.GPIO7, pull);
    let mut confirm = Button::new(sw.is_low());
    let mut back_button = Button::new(back.is_low());
    let mut encoder = encoder_state(&clk, &dt);
    let mut steps = 0i8;
    let mut game = Game::default();
    let mut last = Instant::now();
    let mut previous = None;
    let mut transfers = 0u32;

    loop {
        let now = Instant::now();
        let elapsed = (now - last).as_millis();
        if elapsed > 0 {
            game.input(InputEvent::Tick(ElapsedMillis::new(
                u32::try_from(elapsed).unwrap_or(u32::MAX),
            )));
            last = now;
        }

        let next = encoder_state(&clk, &dt);
        if next != encoder {
            match (encoder, next) {
                (3, 1) | (1, 0) | (0, 2) | (2, 3) => steps += 1,
                (3, 2) | (2, 0) | (0, 1) | (1, 3) => steps -= 1,
                _ => steps = 0,
            }
            encoder = next;
            if next == 3 {
                match steps {
                    4 => game.input(InputEvent::RotateRight),
                    -4 => game.input(InputEvent::RotateLeft),
                    _ => {}
                }
                steps = 0;
            }
        }
        if confirm.pressed(sw.is_low(), now) {
            game.input(InputEvent::Confirm);
        }
        if back_button.pressed(back.is_low(), now) {
            game.input(InputEvent::Back);
        }

        let frame = VisualFrame::capture(&game);
        if let Some(region) = frame.damage_since(previous.as_ref()) {
            match panel.draw_frame(&frame, region) {
                Ok(stats) => {
                    previous = Some(frame);
                    transfers = transfers.wrapping_add(1);
                    if transfers == 1 || transfers.is_multiple_of(120) {
                        println!(
                            "display: {} pixels, {} bytes, {} us",
                            stats.pixels, stats.bytes, stats.micros
                        );
                    }
                }
                Err(error) => println!("display transfer failed: {}", error),
            }
        }
        delay.delay_millis(1);
    }
}
