# ESP32-S3 firmware build

Set up the [pinned ESP toolchain](step-6-toolchain.md) and source `.espup/export-esp.sh` from the repository root. The firmware target builds the playable ESP32-S3 binary.

```sh
make firmware PROJECT=firmware
make size PROJECT=firmware
```

The size action reports application size and packages an offline image under the embedded project's `target/` directory. Host CI uses the host projects and repository checks. It does not need the ESP toolchain or an attached board.

Select the exact serial port in `TAMAOS_ESP_PORT` before using `make flash PROJECT=firmware` or `make monitor PROJECT=firmware`. The build and size actions never access a device.
