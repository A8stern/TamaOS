#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
    spi::master::{Config as SpiConfig, Spi},
    time::Rate,
};
use esp_println::println;
use tama_domain::InputEvent;
use tama_ui::{Game, Region, VisualFrame};

esp_bootloader_esp_idf::esp_app_desc!();

#[path = "../panel.rs"]
mod panel;
use panel::{DISPLAY, Panel};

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
    let mut game = Game::default();
    game.input(InputEvent::Confirm);
    let text_frame = VisualFrame::capture(&game);

    loop {
        for (label, color) in [("red", 0xf800), ("green", 0x07e0), ("blue", 0x001f)] {
            match panel.fill_solid(Region::FULL, color) {
                Ok(stats) => println!(
                    "TFT probe: {} frame, {} bytes, {} us",
                    label, stats.bytes, stats.micros
                ),
                Err(error) => println!("TFT probe: {} failed: {}", label, error),
            }
            delay.delay_millis(1_500);
        }

        if let Err(error) = panel.fill_solid(Region::FULL, 0x0000) {
            println!("TFT probe: marker background failed: {}", error);
        }
        for (region, color) in [
            (Region::new(0, 0, 24, 24), 0xf800),
            (Region::new(216, 0, 24, 24), 0x07e0),
            (Region::new(0, 296, 24, 24), 0x001f),
            (Region::new(216, 296, 24, 24), 0xffff),
        ] {
            if let Some(region) = region
                && let Err(error) = panel.fill_solid(region, color)
            {
                println!("TFT probe: corner marker failed: {}", error);
            }
        }
        println!("TFT probe: corner markers sent");
        delay.delay_millis(1_500);

        match panel.draw_frame(&text_frame, Region::FULL) {
            Ok(stats) => println!(
                "TFT probe: UI text frame, {} bytes, {} us",
                stats.bytes, stats.micros
            ),
            Err(error) => println!("TFT probe: UI text frame failed: {}", error),
        }
        delay.delay_millis(1_500);
    }
}
