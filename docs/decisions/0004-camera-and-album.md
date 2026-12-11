# Camera and photo album

The maintainer approved simulator and ESP32-S3 delivery on 2026-12-11. The TamaOS architecture and Rust architect clear TAM-64 followed by TAM-65 against the existing portable renderer and ADR-0001.

## TAM-64 camera

Camera is a gameplay control. It renders the live room and residents while suppressing interface, including door prompts and save warnings. Confirm captures the most recently presented clean frame. A shutter before the first successful camera presentation or after a failed transfer produces no shot. Back returns to normal gameplay.

The screenshot freezes the immutable RGB565 visual at the shutter. A temporary in-game photo viewer can render the latest captured frame from its descriptor. The cooperative runtime uses the existing render buffers. No device framebuffer or PSRAM is needed. A slot switch discards the temporary photo.

## TAM-65 album

The separately openable album browses up to three exact native 240 × 320 RGB565 little-endian images per save slot, newest first. Show an empty album and reject new captures when full. A confirmed deletion or replacement retires the prior album. Changing resident or resuming preserves the album. Existing saves begin with empty albums.

Each adapter binds the album records to the committed save-slot generation. The game snapshot remains independent of photo storage. On ESP32-S3, use a separate 1.5 MiB partition with nine 152 KiB record regions. Keep the existing game save partition in place. Reuse the display stripe buffer, verify an entire record before publishing its commit marker and recover only valid committed photos. The host writes through synced temporary files under the existing save lock.

Check the device partition against the packaged firmware and measure peak RAM, shutter latency and erase/write wear. Verify clean frame identity and animation on the host. Exercise full capacity, ordering, restart, slot ownership, interrupted writes and recovery in deterministic tests. Confirm reset and interruption separately on the device.
