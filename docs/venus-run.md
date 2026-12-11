# Venus Run

Venus Run is the macOS launcher for the TamaOS simulator and the ESP32-S3.
Install the pinned espflash from the [toolchain guide](step-6-toolchain.md),
then run this from your TamaOS checkout:

```sh
sh apps/venus-run/install.sh "$PWD" "$HOME/Applications"
```

Open Venus Run from Applications and choose **Open TamaOS** to play. The
simulator uses the checkout's existing `.tamaos` save directory. To keep the
launcher in the Dock, open its Dock menu and choose **Options → Keep in Dock**.

To update the board, connect the native USB data port and choose **Flash and
run**. If multiple boards are shown, click the port name to select the board.
Venus Run checks GitHub's current main commit and its CI result, downloads that
commit's playable ESP32-S3 firmware and partition table, verifies both, then
flashes and resets the device. Wait until CI succeeds if main is still building.
The update uses the same partition layout and flash parameters as the firmware
harness.

For the host checks, run `make ci PROJECT=venus-run`. On macOS, the installed
bundle executable accepts `--simulate-smoke` to open and check the bundled
simulator and `--check-main` to verify the current GitHub CI selection without
using USB. Physical acceptance requires a board with an existing save, a
successful flash, a visible TamaOS boot, and the original save after reboot.
