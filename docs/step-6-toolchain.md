# Step 6: Set up the ESP32-S3 toolchain on macOS

This procedure prepares a Mac for TamaOS development and builds a flashable boot probe. It requires no connected board or peripherals.

## Install the toolchain

Run `xcode-select -p` to check for Apple Command Line Tools. If they are missing, run `xcode-select --install` and wait for installation. If `rustup` or Cargo is missing, follow the [Rust installation instructions](https://www.rust-lang.org/tools/install).

From the repository root:

```sh
rustup toolchain install stable --profile minimal --component rustfmt,clippy
mkdir -p .espup
cargo install --root .espup espup --version 0.19.0 --locked
cargo install --root .espup espflash --version 4.6.0 --locked
.espup/bin/espup install \
  --targets esp32s3 \
  --toolchain-version 1.97.0.0 \
  --export-file .espup/export-esp.sh
. .espup/export-esp.sh
```

Source `.espup/export-esp.sh` again in each new shell before cross-building. The two tools live in `.espup/bin` and rustup registers Xtensa Rust as `esp`. Check the installed versions and target compiler:

```sh
.espup/bin/espup --version
.espup/bin/espflash --version
rustc +esp --version
xtensa-esp32s3-elf-gcc --version
```

Expected versions are espup 0.19.0, espflash 4.6.0, and Xtensa Rust 1.97.0.0. The target compiler should report Xtensa GCC.

## Verify the host build

```sh
make ci
cargo run --locked -p tama-sim -- --smoke-test
```

Run the window smoke test in a normal macOS desktop session.

## Build and package the boot probe

From the repository root, with the ESP environment loaded:

```sh
cd spikes/esp32s3-boot
cargo +esp build --bin tama-esp32s3-boot --release --locked
../../.espup/bin/espflash save-image --chip esp32s3 --merge --skip-padding \
  target/xtensa-esp32s3-none-elf/release/tama-esp32s3-boot \
  target/esp32s3-boot-probe.bin
test -s target/xtensa-esp32s3-none-elf/release/tama-esp32s3-boot
test -s target/esp32s3-boot-probe.bin
```

The spike linker can warn about a `LOAD` segment with `RWX` permissions. Check the command exit status and confirm both artifacts are present. If tools are missing, verify the working directory and source the ESP environment again. For dependency download failures, check network access and retain `Cargo.lock`.

The host checks verify builds and packaging. See the [boot probe instructions](../spikes/esp32s3-boot/README.md) for board identification, explicit port selection, and on-device verification.
