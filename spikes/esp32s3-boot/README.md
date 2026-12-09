# TamaOS ESP32-S3 boot probe

This isolated `esp-hal` experiment now includes the playable UI and an ST7789V adapter for the received prototype. The adapter composites each damaged area into a fixed 3,840-byte stripe buffer and submits it over hardware SPI. It does not select the production firmware runtime.

## Display configuration

The adapter records the current prototype configuration in `src/panel.rs`:

| Setting | Current value | Evidence status |
|---|---:|---|
| Canvas | 240 × 320, portrait | The playable prototype was observed working; final TAM-16 edge acceptance is pending. |
| Offsets | 0, 0 | Used by the playable prototype; corner-marker verification is pending. |
| Color order | RGB (`MADCTL = 0x00`) | Red/green/blue test was visually accepted on the received V1.3 module. |
| Inversion | Off (`INVOFF`) | Required by the accepted red/green/blue test. |
| SPI mode | Mode 0 | Current ST7789 write configuration. |
| SPI speed | 10 MHz | Conservative hardware-SPI trial value; the stable limit is not yet verified. |
| Backlight | Module-powered, no GPIO control | White backlight was observed with the current 3.3 V connection and open J1. |

The existing verified-prototype signal mapping remains SCK GPIO12, MOSI GPIO11, CS GPIO10, DC GPIO9, and RESET GPIO14. All GPIO signals are 3.3 V logic and the module shares ground with the ESP32-S3. This document does not resolve the module's still-open supply-path measurements from TAM-16.

Build the playable image explicitly:

```sh
cargo +esp build --release --locked --bin playable
```

Build `--bin tft` for the diagnostic sequence: solid red/green/blue, four distinct corner markers, then a UI frame with readable text. Serial output reports transferred bytes and elapsed microseconds for every diagnostic frame. The playable image reports the first transfer and every 120th changed frame.

For a fresh macOS setup, follow the [toolchain setup guide](../../docs/step-6-toolchain.md).

Run from the repository root with [`espup`](https://github.com/esp-rs/espup) installed:

```sh
mkdir -p .espup
espup install --targets esp32s3 --export-file .espup/export-esp.sh
. .espup/export-esp.sh
cd spikes/esp32s3-boot
cargo +esp build --release --locked
```

The build produces the ELF `target/xtensa-esp32s3-none-elf/release/tama-esp32s3-boot` without connecting to any device. To check image packaging without a board, use [`espflash`](https://docs.espressif.com/projects/rust/book/getting-started/tooling/espflash.html):

```sh
espflash save-image --chip esp32s3 --merge --skip-padding \
  target/xtensa-esp32s3-none-elf/release/tama-esp32s3-boot \
  target/esp32s3-boot-probe.bin
```

If `espflash` is in the local `.espup/bin` directory, use `../../.espup/bin/espflash` in place of the command name when running from the spike directory.

Before the first flash, check the board markings and identify its USB port. Set `TAMAOS_ESP_PORT` to the port path. Run from this directory:

```sh
espflash board-info --port "${TAMAOS_ESP_PORT:?specify the exact USB port}"
espflash flash --chip esp32s3 --port "${TAMAOS_ESP_PORT:?specify the exact USB port}" \
  --monitor target/xtensa-esp32s3-none-elf/release/tama-esp32s3-boot
```

The first board boot passes when the log contains `TamaOS ESP32-S3 boot probe started`, `TamaOS home scene: … drawing commands`, and `TamaOS ESP32-S3 alive`. This check requires no external peripherals.

Cross-compilation with Xtensa Rust 1.97.0.0, Clippy, and image packaging with espflash 4.6.0 were checked on Mac. Cross-compilation produces a linker warning about a `LOAD` segment with `RWX` permissions. The `save-image` command prints the application size. Flashing and serial output on the board still need verification.

## Verify stripe composition on the host

Run from the repository root:

```sh
mkdir -p target/st7789-host
rustc --edition 2021 --crate-name tama_domain --crate-type rlib \
  crates/tama-domain/src/lib.rs --out-dir target/st7789-host
rustc --edition 2021 --crate-name tama_ui --crate-type rlib \
  crates/tama-ui/src/lib.rs --extern tama_domain=target/st7789-host/libtama_domain.rlib \
  --out-dir target/st7789-host
rustc --edition 2024 --test spikes/esp32s3-boot/src/stripe.rs \
  --extern tama_domain=target/st7789-host/libtama_domain.rlib \
  --extern tama_ui=target/st7789-host/libtama_ui.rlib \
  -L dependency=target/st7789-host -o target/st7789-host/stripe-test
target/st7789-host/stripe-test
```
