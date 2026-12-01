# Проверка запуска TamaOS на ESP32-S3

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

Из корня репозитория, с установленным [`espup`](https://github.com/esp-rs/espup):

```sh
mkdir -p .espup
espup install --targets esp32s3 --export-file .espup/export-esp.sh
. .espup/export-esp.sh
cd spikes/esp32s3-boot
cargo +esp build --release --locked
```

Сборка создаёт ELF `target/xtensa-esp32s3-none-elf/release/tama-esp32s3-boot` и не подключается к устройствам. Для проверки упаковки можно использовать [`espflash`](https://docs.espressif.com/projects/rust/book/getting-started/tooling/espflash.html) без платы:

```sh
espflash save-image --chip esp32s3 --merge --skip-padding \
  target/xtensa-esp32s3-none-elf/release/tama-esp32s3-boot \
  target/esp32s3-boot-probe.bin
```

Если `espflash` находится в локальной папке `.espup/bin`, подставить `../../.espup/bin/espflash` вместо имени команды из папки эксперимента.

Перед первой прошивкой сверить маркировку платы и определить её USB-порт. Указать путь в переменной `TAMAOS_ESP_PORT`. Из этой папки выполнить:

```sh
espflash board-info --port "${TAMAOS_ESP_PORT:?укажи точный USB-порт}"
espflash flash --chip esp32s3 --port "${TAMAOS_ESP_PORT:?укажи точный USB-порт}" \
  --monitor target/xtensa-esp32s3-none-elf/release/tama-esp32s3-boot
```

Первый запуск на плате засчитывается по строкам `TamaOS ESP32-S3 boot probe started`, `TamaOS home scene: … drawing commands` и `TamaOS ESP32-S3 alive`. Внешние устройства для этой проверки не нужны.

На Mac проверены кросс-сборка с Xtensa Rust 1.97.0.0, Clippy и упаковка через espflash 4.6.0. Кросс-сборка выдаёт предупреждение линкера о сегменте `LOAD` с разрешениями `RWX`. Размер приложения выводит команда `save-image`. Прошивку и последовательный вывод на плате ещё нужно проверить.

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
  --extern tama_ui=target/st7789-host/libtama_ui.rlib \
  -L dependency=target/st7789-host -o target/st7789-host/stripe-test
target/st7789-host/stripe-test
```
