# ADR-0001: ESP32-S3 runtime and persistence

Status: accepted on 2026-12-01.

## Context

The playable prototype boots and runs on the ESP32-S3 with a bare-metal `esp-hal` build. The simulator already uses a versioned, integrity-checked game snapshot. TAM-29 needs to preserve one game across resets, including resets during a write.

## Decision

Use bare-metal `esp-hal` with a cooperative event loop for v1. Keep the portable game and snapshot independent of the ESP32-S3, and keep flash access in the firmware adapter.

Reserve a dedicated persistence partition in the firmware partition table. Keep two recovery records in separate erase sectors. Each record has enough metadata to order and validate it, including a commit marker written after the replacement has been verified. Erase and write only the inactive sector. At boot, restore the newest valid committed record and distinguish an empty partition, corruption, an unsupported version, and an I/O failure. Preserve unsupported data when a firmware downgrade cannot read it.

TAM-43 extends this scheme to three player-visible slots. The maintainer approved a dedicated 24 KiB data partition on 2026-12-02. The existing two slots keep their sector addresses. The third slot uses the last two sectors. Each slot owns two independent 4 KiB erase sectors and alternates between them. The firmware adapter records commit ordering and deletion without changing the portable game snapshot. Startup resumes the same most recently committed valid slot as Continue. If no valid slot exists, startup opens the title.

Persist changes when a meaningful game checkpoint changes, including feeding, care, and game rewards. Retain the checkpoint when returning to the title. Changes to the sub-tick timer alone do not trigger writes. Append compatible records inside the inactive sector and erase it only when full. Recovery scans both sectors for the newest committed record. Set any additional periodic write interval from an explicit flash wear budget and confirm partition bounds and the flash API before flashing.

## Consequences

The existing runtime and snapshot can be reused. TamaOS owns record recovery and checkpoint policy. ESP-IDF with NVS would supply platform-managed storage and require adopting a different runtime and toolchain.

## Validation and revisit triggers

Test boot, migration, interrupted erase/write/commit, and write bounds with a host flash model. Cross-build and check the partition layout against the firmware image. Verify persistence across reset on the device and exercise interrupted writes under TAM-18. Revisit this decision if measured flash wear, save size, or runtime features exceed the design's limits.
