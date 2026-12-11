use core::{convert::Infallible, fmt};

use esp_hal::{
    Blocking,
    delay::Delay,
    gpio::Output,
    spi::{Error, Mode, master::Spi},
    time::Instant,
};
use tama_ui::{Region, VisualFrame};

#[path = "stripe.rs"]
mod stripe;
pub use stripe::{BUFFER_BYTES, BUFFER_ROWS, TransferStats};
use stripe::{Stripe, stripes};

#[derive(Clone, Copy)]
pub enum Backlight {
    ModulePowered,
}

#[derive(Clone, Copy)]
pub struct PanelConfig {
    pub width: u16,
    pub height: u16,
    pub x_offset: u16,
    pub y_offset: u16,
    pub madctl: u8,
    pub inverted: bool,
    pub spi_mode: Mode,
    pub spi_hz: u32,
    pub backlight: Backlight,
}

pub const DISPLAY: PanelConfig = PanelConfig {
    width: 240,
    height: 320,
    x_offset: 0,
    y_offset: 0,
    // Portrait, top-left origin, RGB order on the received V1.3 module.
    madctl: 0x00,
    inverted: false,
    spi_mode: Mode::_0,
    // Conservative first hardware-SPI trial; TAM-16 still owns the stable-rate limit.
    spi_hz: 10_000_000,
    backlight: Backlight::ModulePowered,
};

#[derive(Debug)]
pub enum PanelError {
    Spi(Error),
    CanvasSize,
    Album(&'static str),
}

impl From<Error> for PanelError {
    fn from(error: Error) -> Self {
        Self::Spi(error)
    }
}

impl fmt::Display for PanelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spi(error) => write!(formatter, "SPI error: {error:?}"),
            Self::CanvasSize => formatter.write_str("display canvas size does not match the UI"),
            Self::Album(error) => formatter.write_str(error),
        }
    }
}

#[repr(align(4))]
struct Buffer([u8; BUFFER_BYTES]);

pub struct Panel<'a> {
    spi: Spi<'a, Blocking>,
    select: Output<'a>,
    data_command: Output<'a>,
    config: PanelConfig,
    buffer: Buffer,
}

impl<'a> Panel<'a> {
    pub fn new(
        spi: Spi<'a, Blocking>,
        select: Output<'a>,
        data_command: Output<'a>,
        mut reset: Output<'_>,
        delay: &Delay,
        config: PanelConfig,
    ) -> Result<Self, PanelError> {
        if config.width != tama_ui::WIDTH || config.height != tama_ui::HEIGHT {
            return Err(PanelError::CanvasSize);
        }
        match config.backlight {
            Backlight::ModulePowered => {}
        }
        let mut panel = Self {
            spi,
            select,
            data_command,
            config,
            buffer: Buffer([0; BUFFER_BYTES]),
        };
        delay.delay_millis(10);
        reset.set_low();
        delay.delay_millis(20);
        reset.set_high();
        delay.delay_millis(150);
        panel.command(0x11, &[])?;
        delay.delay_millis(150);
        panel.command(0x3a, &[0x55])?;
        panel.command(0x36, &[config.madctl])?;
        panel.command(if config.inverted { 0x21 } else { 0x20 }, &[])?;
        panel.command(0x13, &[])?;
        panel.command(0x29, &[])?;
        delay.delay_millis(20);
        Ok(panel)
    }

    fn command(&mut self, value: u8, data: &[u8]) -> Result<(), Error> {
        command(
            &mut self.spi,
            &mut self.select,
            &mut self.data_command,
            value,
            data,
        )
    }

    pub fn photo_scratch(&mut self) -> &mut [u8; BUFFER_BYTES] {
        &mut self.buffer.0
    }

    pub fn encode_photo_stripe(&mut self, frame: &VisualFrame, region: Region) -> &mut [u8] {
        let bytes = &mut self.buffer.0[..stripe::pixel_bytes(region)];
        frame
            .draw_region(&mut Stripe { region, bytes }, region)
            .unwrap_or_else(|impossible| match impossible {});
        for pixel in bytes.chunks_exact_mut(2) {
            pixel.swap(0, 1);
        }
        bytes
    }

    pub fn draw_photo(
        &mut self,
        mut read: impl FnMut(usize, &mut [u8]) -> Result<(), &'static str>,
    ) -> Result<(), PanelError> {
        let mut offset = 0;
        for region in stripes(Region::FULL) {
            let bytes = &mut self.buffer.0[..stripe::pixel_bytes(region)];
            read(offset, bytes).map_err(PanelError::Album)?;
            offset += bytes.len();
            for pixel in bytes.chunks_exact_mut(2) {
                pixel.swap(0, 1);
            }
            write_window(
                &mut self.spi,
                &mut self.select,
                &mut self.data_command,
                self.config,
                region,
                bytes,
            )?;
        }
        Ok(())
    }

    pub fn draw_frame(
        &mut self,
        frame: &VisualFrame,
        region: Region,
    ) -> Result<TransferStats, PanelError> {
        self.draw_stripes(region, |out, stripe| frame.draw_region(out, stripe))
    }

    /// The renderer must paint every pixel in each stripe, including its background.
    pub fn draw_stripes(
        &mut self,
        region: Region,
        mut render: impl FnMut(&mut Stripe<'_>, Region) -> Result<(), Infallible>,
    ) -> Result<TransferStats, PanelError> {
        let started = Instant::now();
        let mut stats = TransferStats::default();

        for stripe in stripes(region) {
            let byte_len = stripe::pixel_bytes(stripe);
            render(
                &mut Stripe {
                    region: stripe,
                    bytes: &mut self.buffer.0[..byte_len],
                },
                stripe,
            )
            .unwrap_or_else(|impossible| match impossible {});

            write_window(
                &mut self.spi,
                &mut self.select,
                &mut self.data_command,
                self.config,
                stripe,
                &self.buffer.0[..byte_len],
            )?;
            stats.record(stripe);
        }
        stats.micros = (Instant::now() - started).as_micros();
        Ok(stats)
    }

    #[allow(dead_code)] // Used by the tft diagnostic binary; this module is also built into playable.
    pub fn fill_solid(&mut self, region: Region, color: u16) -> Result<TransferStats, PanelError> {
        let started = Instant::now();
        let [high, low] = color.to_be_bytes();
        let mut stats = TransferStats::default();

        for stripe in stripes(region) {
            let byte_len = stripe::pixel_bytes(stripe);
            for pixel in self.buffer.0[..byte_len].chunks_exact_mut(2) {
                pixel.copy_from_slice(&[high, low]);
            }
            write_window(
                &mut self.spi,
                &mut self.select,
                &mut self.data_command,
                self.config,
                stripe,
                &self.buffer.0[..byte_len],
            )?;
            stats.record(stripe);
        }
        stats.micros = (Instant::now() - started).as_micros();
        Ok(stats)
    }
}

fn command(
    spi: &mut Spi<'_, Blocking>,
    select: &mut Output<'_>,
    data_command: &mut Output<'_>,
    value: u8,
    data: &[u8],
) -> Result<(), Error> {
    data_command.set_low();
    select.set_low();
    let result = spi.write(&[value]).and_then(|()| {
        if data.is_empty() {
            Ok(())
        } else {
            data_command.set_high();
            spi.write(data)
        }
    });
    select.set_high();
    result
}

fn write_window(
    spi: &mut Spi<'_, Blocking>,
    select: &mut Output<'_>,
    data_command: &mut Output<'_>,
    config: PanelConfig,
    region: Region,
    pixels: &[u8],
) -> Result<(), Error> {
    let (x, y, width, height) = region.bounds();
    command(
        spi,
        select,
        data_command,
        0x2a,
        &window(x + config.x_offset, width),
    )?;
    command(
        spi,
        select,
        data_command,
        0x2b,
        &window(y + config.y_offset, height),
    )?;

    data_command.set_low();
    select.set_low();
    let result = spi.write(&[0x2c]);
    if result.is_ok() {
        data_command.set_high();
    }
    let result = result.and_then(|()| spi.write(pixels));
    select.set_high();
    result
}

fn window(start: u16, size: u16) -> [u8; 4] {
    let [a, b] = start.to_be_bytes();
    let [c, d] = (start + size - 1).to_be_bytes();
    [a, b, c, d]
}
