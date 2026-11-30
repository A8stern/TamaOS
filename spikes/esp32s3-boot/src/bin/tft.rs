#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

struct Panel<'a> {
    clock: Output<'a>,
    data: Output<'a>,
    select: Output<'a>,
    data_command: Output<'a>,
}

impl Panel<'_> {
    fn byte(&mut self, value: u8) {
        for shift in (0..8).rev() {
            self.clock.set_low();
            self.data.set_level(if value & (1 << shift) != 0 {
                Level::High
            } else {
                Level::Low
            });
            self.clock.set_high();
        }
        self.clock.set_low();
    }

    fn command(&mut self, command: u8, data: &[u8]) {
        self.data_command.set_low();
        self.select.set_low();
        self.byte(command);
        self.data_command.set_high();
        for &value in data {
            self.byte(value);
        }
        self.select.set_high();
    }

    fn fill(&mut self, color: u16) {
        self.command(0x2a, &[0, 0, 0, 239]);
        self.command(0x2b, &[0, 0, 1, 63]);
        self.data_command.set_low();
        self.select.set_low();
        self.byte(0x2c);
        self.data_command.set_high();
        let [high, low] = color.to_be_bytes();
        for _ in 0..240 * 320 {
            self.byte(high);
            self.byte(low);
        }
        self.select.set_high();
    }
}

#[main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let config = OutputConfig::default();
    let mut panel = Panel {
        clock: Output::new(p.GPIO12, Level::Low, config),
        data: Output::new(p.GPIO11, Level::Low, config),
        select: Output::new(p.GPIO10, Level::High, config),
        data_command: Output::new(p.GPIO9, Level::Low, config),
    };
    let mut reset = Output::new(p.GPIO14, Level::High, config);
    delay.delay_millis(10);
    reset.set_low();
    delay.delay_millis(20);
    reset.set_high();
    delay.delay_millis(150);
    panel.command(0x11, &[]);
    delay.delay_millis(150);
    panel.command(0x3a, &[0x55]);
    panel.command(0x36, &[0x00]);
    panel.command(0x20, &[]);
    panel.command(0x13, &[]);
    panel.command(0x29, &[]);
    delay.delay_millis(20);
    loop {
        for (label, color) in [("red", 0xf800), ("green", 0x07e0), ("blue", 0x001f)] {
            panel.fill(color);
            println!("TFT probe: {label} frame sent");
            delay.delay_millis(1_500);
        }
    }
}
