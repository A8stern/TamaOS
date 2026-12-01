# Проверка запуска TamaOS на ESP32-S3

Отдельный эксперимент с `esp-hal`. Инициализирует ESP32-S3, пишет строку запуска, считает команды отрисовки общего домашнего экрана и затем раз в секунду подтверждает работу в последовательной консоли. Сборка включает `tama-ui` и `tama-domain` без оконной зависимости. Вывод на ST7789 и физические GPIO будут подключены после сверки платы.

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
