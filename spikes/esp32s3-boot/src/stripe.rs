use core::convert::Infallible;
use tama_ui::{PixelOutput, Region, WIDTH};

pub const BUFFER_ROWS: u16 = 8;
pub const BUFFER_BYTES: usize = WIDTH as usize * BUFFER_ROWS as usize * 2;

pub fn stripes(region: Region) -> impl Iterator<Item = Region> {
    let (x, y, width, height) = region.bounds();
    let bottom = y + height;
    (y..bottom)
        .step_by(usize::from(BUFFER_ROWS))
        .filter_map(move |row| Region::new(x, row, width, (bottom - row).min(BUFFER_ROWS)))
}

pub fn pixel_bytes(region: Region) -> usize {
    let (_, _, width, height) = region.bounds();
    usize::from(width) * usize::from(height) * 2
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TransferStats {
    pub pixels: u32,
    pub bytes: u32,
    pub micros: u64,
}

impl TransferStats {
    pub fn record(&mut self, stripe: Region) {
        let (_, _, width, height) = stripe.bounds();
        let pixels = u32::from(width) * u32::from(height);
        self.pixels += pixels;
        // Two address commands with four-byte arguments, then one RAM write command.
        self.bytes += pixels * 2 + 11;
    }
}

pub struct Stripe<'a> {
    pub region: Region,
    pub bytes: &'a mut [u8],
}

impl PixelOutput for Stripe<'_> {
    type Error = Infallible;

    fn fill(
        &mut self,
        x: u16,
        y: u16,
        width: u16,
        height: u16,
        color: u16,
    ) -> Result<(), Self::Error> {
        let (left, top, stripe_width, stripe_height) = self.region.bounds();
        let right = x.saturating_add(width).min(left + stripe_width);
        let bottom = y.saturating_add(height).min(top + stripe_height);
        let x = x.max(left);
        let y = y.max(top);
        if x >= right || y >= bottom {
            return Ok(());
        }

        let [high, low] = color.to_be_bytes();
        for row in y..bottom {
            let start =
                (usize::from(row - top) * usize::from(stripe_width) + usize::from(x - left)) * 2;
            let end = start + usize::from(right - x) * 2;
            for pixel in self.bytes[start..end].chunks_exact_mut(2) {
                pixel.copy_from_slice(&[high, low]);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_region_composes_rgb565_in_two_stripes_and_counts_wire_bytes() {
        let region = Region::new(9, 17, 3, 10).unwrap();
        let mut stats = TransferStats::default();
        let mut buffer = [0; BUFFER_BYTES];
        let mut output = Vec::new();
        let mut windows = Vec::new();
        for stripe in stripes(region) {
            windows.push(stripe.bounds());
            let bytes = &mut buffer[..pixel_bytes(stripe)];
            let mut out = Stripe {
                region: stripe,
                bytes,
            };
            out.fill(0, 0, WIDTH, tama_ui::HEIGHT, 0xf800).unwrap();
            out.fill(10, 24, 6, 8, 0x07e0).unwrap();
            out.fill(9, 25, 2, 1, 0x001f).unwrap();
            output.extend_from_slice(bytes);
            stats.record(stripe);
        }

        assert_eq!(windows, [(9, 17, 3, 8), (9, 25, 3, 2)]);
        let mut expected = [0; 60];
        for (row, pixels) in expected.chunks_exact_mut(6).enumerate() {
            pixels.copy_from_slice(match row {
                0..=6 => &[0xf8, 0, 0xf8, 0, 0xf8, 0],
                7 | 9 => &[0xf8, 0, 0x07, 0xe0, 0x07, 0xe0],
                _ => &[0, 0x1f, 0, 0x1f, 0x07, 0xe0],
            });
        }
        assert_eq!(output, expected);
        assert_eq!((stats.pixels, stats.bytes), (30, 82));
    }
}

#[cfg(test)]
mod scene_tests {
    use super::*;
    use tama_domain::{ElapsedMillis, InputEvent::*};
    use tama_ui::{Game, VisualFrame, draw_menu, draw_save_warning};

    fn assert_stripe(
        region: Region,
        full: &[u8],
        mut draw: impl FnMut(&mut Stripe<'_>, Region) -> Result<(), Infallible>,
    ) {
        let (x, y, width, height) = region.bounds();
        let stride = usize::from(WIDTH) * 2;
        let mut buffer = [0; BUFFER_BYTES];
        for initial in [0x00, 0xff] {
            buffer.fill(initial);
            let bytes = &mut buffer[..pixel_bytes(region)];
            draw(&mut Stripe { region, bytes }, region).unwrap();
            let row_bytes = usize::from(width) * 2;
            for (row, actual) in (y..y + height).zip(bytes.chunks_exact(row_bytes)) {
                let start = usize::from(row) * stride + usize::from(x) * 2;
                assert_eq!(actual, &full[start..start + row_bytes]);
            }
        }
    }

    #[test]
    fn scene_stripes_overwrite_reused_buffers_with_full_and_partial_damage() {
        let room = Game::default();
        let mut menu = Game::default();
        let mut catch = Game::default();
        for event in [Confirm, RotateRight, Confirm] {
            menu.input(event);
            catch.input(event);
        }
        for event in [RotateRight, Confirm] {
            catch.input(event);
        }
        for (mut game, screen) in [(room, "home"), (menu, "games"), (catch, "catch")] {
            assert_eq!(game.screen_name(), screen);
            let mut last = None;
            let mut cleared_bytes = 0;
            let mut updates = 0;
            for tick in 0..180 {
                if screen == "games" && tick % 45 == 1 {
                    game.input(RotateRight);
                }
                game.input(Tick(ElapsedMillis::new(33)));
                let frame = VisualFrame::capture(&game);
                if let Some(damage) = frame.damage_since(last.as_ref()) {
                    let mut full = vec![0; pixel_bytes(Region::FULL)];
                    frame
                        .draw_region(
                            &mut Stripe {
                                region: Region::FULL,
                                bytes: &mut full,
                            },
                            Region::FULL,
                        )
                        .unwrap();
                    for stripe in stripes(damage) {
                        assert_stripe(stripe, &full, |out, region| frame.draw_region(out, region));
                        cleared_bytes += pixel_bytes(stripe);
                    }
                    updates += 1;
                    last = Some(frame);
                }
            }
            println!(
                "{screen}: {updates}/180 updates, {cleared_bytes} clear bytes before, 0 after"
            );
        }
    }

    #[test]
    fn title_and_save_warning_overwrite_reused_buffers() {
        let draw_title =
            |out: &mut Stripe<'_>, _| draw_menu(out, "TAMAOS", 0, &[("PLAY", true)], 0, "");
        let frame = VisualFrame::capture(&Game::default());
        let draw_warning = |out: &mut Stripe<'_>, region| {
            frame.draw_region(out, region)?;
            draw_save_warning(out)
        };
        let mut full = vec![0; pixel_bytes(Region::FULL)];
        for draw in [
            &draw_title as &dyn Fn(&mut Stripe<'_>, Region) -> Result<(), Infallible>,
            &draw_warning,
        ] {
            draw(
                &mut Stripe {
                    region: Region::FULL,
                    bytes: &mut full,
                },
                Region::FULL,
            )
            .unwrap();
            for region in [
                Region::FULL,
                Region::new(0, 181, WIDTH, 26).unwrap(),
                Region::new(10, 4, 80, 20).unwrap(),
            ] {
                for stripe in stripes(region) {
                    assert_stripe(stripe, &full, draw);
                }
            }
        }
    }
}
