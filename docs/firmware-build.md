# ESP32-S3 firmware build

Set up the [pinned ESP toolchain](step-6-toolchain.md) and source `.espup/export-esp.sh` from the repository root. The firmware target builds the playable ESP32-S3 binary.

```sh
make firmware PROJECT=firmware
make size PROJECT=firmware
```

The size action reports application size and packages an offline image under the embedded project's `target/` directory. Host CI uses the host projects and repository checks. It does not need the ESP toolchain or an attached board.

Select the exact serial port in `TAMAOS_ESP_PORT` before using `make flash PROJECT=firmware` or `make monitor PROJECT=firmware`. The build and size actions never access a device.

## Set the device clock over USB

Connect the ESP32-S3 native USB Serial/JTAG port to the Mac and select its
`/dev/cu.*` endpoint as `TAMAOS_ESP_PORT`. Close any serial monitor that has the
port open. With the playable firmware running, open a raw serial session in
Terminal:

```sh
: "${TAMAOS_ESP_PORT:?set the native USB serial port}"
exec 3<>"$TAMAOS_ESP_PORT"
stty raw -echo <&3
printf 'TIME %s\n' "$(date -u +%s)" >&3
cat <&3
```

The device replies with `TAMA_TIME` followed by the accepted Unix timestamp in
seconds. After stopping `cat` with Ctrl+C, send `printf 'TIME?\n' >&3` and run
`cat <&3` again to read the current timestamp. Close the session with
`exec 3>&-`. The clock runs while the firmware is active. After reboot, a query
returns `TAMA_TIME UNSET` until the Mac sends time again.

## Save checkpoints

The playable firmware uses the checked-in partition table with a 24 KiB `tama_saves` region beginning at `0xfb0000`. The app and service partition offsets retain their original bounds. Use the root flash command so the firmware and its partition table stay together. The adapter rejects a missing, overlapping, encrypted, or mismatched save partition.

The three slots each have two 4 KiB sectors. The existing snapshot is wrapped in a 72-byte record with a slot ID, sequence, CRC, and a commit marker. Records alternate between sectors. A sector holds 56 records, so after both sectors fill, the same sector is erased at most once per 112 commits to that slot in normal operation. This describes the write policy, not a measured flash lifetime.

The firmware writes when the game checkpoint changes and when returning to the title with unsaved state. Clock ticks that only update the timer remainder do not trigger writes. Checkpoint frequency during play depends on player activity, so the erase rate per hour still needs workload and device-specific endurance measurements. The firmware shows a warning after a failed in-game write and retries at five-second intervals. Selecting a starting hero alone does not write. The device resumes the latest valid save at startup. In the room, tap Back to return to the title or hold Back and release to trigger a visit.
