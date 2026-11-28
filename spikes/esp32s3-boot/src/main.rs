#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    main,
    time::{Duration, Instant},
};
use esp_println::println;
use tama_ui::{Game, PixelOutput, draw};

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    println!("TamaOS ESP32-S3 boot probe started");
    let mut scene = SceneProbe(0);
    if draw(&Game::default(), &mut scene).is_ok() {
        println!("TamaOS home scene: {} drawing commands", scene.0);
    }
    loop {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(1_000) {
            core::hint::spin_loop();
        }
        println!("TamaOS ESP32-S3 alive");
    }
}

struct SceneProbe(u32);

impl PixelOutput for SceneProbe {
    type Error = core::convert::Infallible;

    fn fill(&mut self, _: u16, _: u16, _: u16, _: u16, _: u16) -> Result<(), Self::Error> {
        self.0 += 1;
        Ok(())
    }
}
