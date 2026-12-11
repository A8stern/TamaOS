#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    main,
    spi::master::{Config as SpiConfig, Spi},
    time::{Instant, Rate},
    usb::usb_serial_jtag::UsbSerialJtag,
};
use esp_println::println;
use esp_storage::FlashStorage;
use tama_domain::{ElapsedMillis, InputEvent};
use tama_ui::{Game, MenuScreen, Region, SLOT_COUNT, VisualFrame, draw_save_warning};

#[path = "../device_menu.rs"]
mod device_menu;
#[path = "../encoder.rs"]
mod encoder;
#[path = "../save_record.rs"]
mod save_record;
#[path = "../slot_flash.rs"]
mod slot_flash;
#[path = "../usb_clock.rs"]
mod usb_clock;
use device_menu::{DeviceMenu, log_slot};
use encoder::{Direction, Encoder};
use slot_flash::Store;
use usb_clock::{Reply, UsbClock};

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
    let mut usb = UsbSerialJtag::new(p.USB_DEVICE);
    let mut clock = UsbClock::default();
    let boot = Instant::now();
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
    let mut encoder = Encoder::new(encoder_state(&clk, &dt));
    let mut game = Game::default();
    let mut device = DeviceMenu::default();
    let mut store = Store::new(FlashStorage::new(p.FLASH));
    if let Some(store) = &store {
        println!("TamaOS save partitions ready: 24576 bytes each");
        for slot in 0..SLOT_COUNT {
            log_slot(store, slot, "boot");
        }
        device.resume_on_boot(store, &mut game);
    } else {
        println!("TamaOS save partition unavailable");
    }
    let mut title_selection = None;
    let mut back_since = None;
    let mut last = Instant::now();
    let mut previous = None;
    let mut photo = None;
    let mut previous_warning = false;
    let mut transfers = 0u32;

    loop {
        let now = Instant::now();
        for _ in 0..32 {
            let Ok(byte) = usb.read_byte() else { break };
            if let Some(reply) = clock.receive(byte, (now - boot).as_millis()) {
                match reply {
                    Reply::Time(Some(unix)) => println!("TAMA_TIME {unix}"),
                    Reply::Time(None) => println!("TAMA_TIME UNSET"),
                    Reply::Invalid => println!("TAMA_TIME INVALID"),
                }
                break;
            }
        }
        let elapsed = (now - last).as_millis();
        if elapsed > 0 {
            if !device.at_title() {
                device.input(
                    InputEvent::Tick(ElapsedMillis::new(
                        u32::try_from(elapsed).unwrap_or(u32::MAX),
                    )),
                    store.as_mut(),
                    &mut game,
                );
            }
            last = now;
        }

        if let Some(direction) = encoder.sample(encoder_state(&clk, &dt)) {
            let event = match direction {
                Direction::Left => InputEvent::RotateLeft,
                Direction::Right => InputEvent::RotateRight,
            };
            device.input(event, store.as_mut(), &mut game);
        }
        if confirm.pressed(sw.is_low(), now) {
            let was_camera = game.in_camera();
            if let Some(shot) = VisualFrame::shutter(&game, InputEvent::Confirm, previous) {
                photo = Some(shot);
            }
            device.input(InputEvent::Confirm, store.as_mut(), &mut game);
            if game.in_camera() != was_camera {
                previous = None;
            }
        }
        let was_pressed = back_button.settled;
        if back_button.pressed(back.is_low(), now) {
            back_since = Some(now);
        } else if was_pressed && !back_button.settled {
            let held = back_since
                .take()
                .is_some_and(|start| (now - start).as_millis() >= 700);
            let event = if held && !device.at_title() && game.at_home() {
                InputEvent::Visit
            } else {
                InputEvent::Back
            };
            device.input(event, store.as_mut(), &mut game);
        }

        if device.at_title() {
            previous = None;
            photo = None;
            previous_warning = false;
            let visual = device.visual();
            if title_selection != Some(visual) {
                let region = match (title_selection, visual) {
                    (Some((MenuScreen::Title, old, "")), (MenuScreen::Title, selected, "")) => {
                        let first = selected.min(old) as u16;
                        let last = selected.max(old) as u16;
                        Region::new(0, 181 + first * 28, DISPLAY.width, (last - first) * 28 + 26)
                            .unwrap_or(Region::FULL)
                    }
                    _ => Region::FULL,
                };
                match panel.draw_stripes(region, |out, _| device.draw(out, store.as_ref())) {
                    Ok(_) => title_selection = Some(visual),
                    Err(error) => println!("TamaOS menu draw failed: {}", error),
                }
            }
            delay.delay_millis(1);
            continue;
        }
        title_selection = None;
        let frame = VisualFrame::for_display(&game, photo);
        let warning = device.save_pending() && !game.in_camera() && !frame.is_clean_photo();
        let damage = if warning != previous_warning {
            Some(Region::FULL)
        } else {
            frame.damage_since(previous.as_ref())
        };
        if let Some(region) = damage {
            let result = if warning {
                panel.draw_stripes(region, |out, stripe| {
                    frame.draw_region(out, stripe)?;
                    draw_save_warning(out)
                })
            } else {
                panel.draw_frame(&frame, region)
            };
            match result {
                Ok(stats) => {
                    previous = Some(frame);
                    previous_warning = warning;
                    transfers = transfers.wrapping_add(1);
                    if transfers == 1 || transfers.is_multiple_of(120) {
                        println!(
                            "display: {} pixels, {} bytes, {} us",
                            stats.pixels, stats.bytes, stats.micros
                        );
                    }
                }
                Err(error) => {
                    previous = None;
                    println!("display transfer failed: {}", error);
                }
            }
        }
        delay.delay_millis(1);
    }
}
