# Rust architecture

Status: initial language architecture and clearance for the portable domain scaffold.

## Language and runtime

- Rust is the implementation language.
- Portable domain code is `no_std` and does not allocate by default.
- The ESP32-S3 v1 firmware uses bare-metal `esp-hal` and a cooperative event loop as specified in [ADR-0001](../../decisions/0001-esp32s3-runtime-and-persistence.md).

## Ownership and dependency direction

```text
apps/firmware -> portable domain/UI + service contracts <- board/driver adapters
```

The initial `tama-domain` crate owns deterministic types and rules only. It cannot depend on board, driver, rendering, storage, or runtime crates. Firmware and additional crates are created only when a real vertical slice needs them.

## Contracts and failures

- Semantic events cross the input boundary; GPIO edges and debounce state stay in adapters.
- Elapsed time is passed explicitly.
- Expected runtime failures use explicit result/error types once fallible behavior exists.
- Panics, unchecked unsafe code, and hidden global mutable state are not application contracts.

## Dependencies and verification

The initial domain crate has no third-party dependencies. Host formatting, Clippy, tests, and build are required through its `.harness` adapter. Hardware evidence remains separate and pending.

## Current architecture clearance

Architecture status: `aligned`.

The minimal workspace, portable `tama-domain` crate, and semantic input event types implement boundaries already accepted in `docs/architecture.md`. This clearance does not decide the ESP platform/runtime or authorize hardware-specific code.

The approved Mac-first slice adds `tama-ui` for deterministic navigation, mini-games and RGB565 rendering, and `tama-sim` for framebuffer presentation, keyboard, monotonic clock and a local file. `tama-ui` is `no_std`, has bounded state, and sends rectangles to a caller-provided fallible pixel output. Window dependencies stay in `tama-sim`. Portable snapshots use a versioned fixed-size encoding with range and integrity checks. Storage adapters own write policy and failures. The ESP boot spike remains separate until physical validation.

### Design MVP clearance

`aligned` via `$tamaos-architecture` and `$tamaos-rust-architect` against the existing project architecture and the accepted gameplay in [game design](../../game-design.md) and [visual design](../../design.md). `tama-domain` owns cleanliness, feeding and time. `tama-ui` owns hidden navigation, autonomous visual poses, room and guest selection, and bounded mini-games. Version 3 of the existing snapshot envelope adds cleanliness and guest unlocks while validating and migrating both earlier formats. Input stays semantic; native keyboard and physical mapping stay in adapters. Assets and composition remain allocation-free on the portable path. No new platform or storage backend is selected. Verify input transitions, old-save migration, three-room care loop, bounded games, host presentation and Xtensa compilation.

### Six-resident clearance

`aligned` via `$tamaos-architecture` and `$tamaos-rust-architect`. Extend the fixed portable roster and its existing guest selector. Save v4 appends two pet slots while keeping the first four IDs and migrating v1–v3 without granting extra unlocks. Sprites use the existing rectangle output and bounded rendering. Test every ID in the host and guest positions, select each resident, and round-trip legacy and current saves. No dependency, hardware contract, or storage backend change.

### Render invalidation clearance

`aligned` via `$tamaos-architecture` and `$tamaos-rust-architect` against the existing elapsed-time, scene/output and bounded-resource rules in [project architecture](../../architecture.md). The UI can capture a fixed-size visual frame and compare it with the last successfully rendered frame. It may produce no damage, a clipped rectangle, or the full canvas. Adapters own the previous-frame cache, pixel storage and submission. Retain a full-draw path and verify pixel equality after partial rendering. Device framebuffer strategy, SPI calls, panel timing and power measurements remain separate.

### Short pet reactions clearance

`aligned` via `$tamaos-architecture` and `$tamaos-rust-architect` against the design MVP and render invalidation clearances above. `tama-ui` uses elapsed time and existing semantic input to prioritize reactions and pace hunger reminders. Reaction state stays transient and bounded. The domain rules, save format, and pixel output contract remain unchanged. Verify priority, navigation, reminder timing, and full/partial frame equality on the host. The production USB and ST7789 adapters depend on the platform decision and physical bring-up.

### Single-save device persistence clearance

`aligned` via `$tamaos-architecture` and `$tamaos-rust-architect` against [ADR-0001](../../decisions/0001-esp32s3-runtime-and-persistence.md). The firmware composition root calls the storage adapter at bounded checkpoints. The adapter owns partition bounds, record ordering, and explicit error handling, and exposes a flash seam for host recovery tests. The portable game retains its versioned snapshot and gains no ESP dependency. Verify interrupted-update recovery, write bounds, snapshot compatibility, and the ESP32-S3 build.

### Venus Run clearance

`aligned` via `$tamaos-architecture` and `$tamaos-rust-architect` against
[ADR-0003](../../decisions/0003-venus-run-main-firmware.md). Venus Run owns
GitHub reads, temporary downloads, serial discovery and child processes in a
host-only app. Use one background flash operation to keep the window responsive.
The install command packages the separate simulator and pinned flashing tool.
Review exact-SHA and digest validation, explicit port selection, save partition
compatibility, error reporting, and host and hardware evidence.

### Cooking clearance

`aligned` via `$tamaos-architecture` and `$tamaos-rust-architect` against the design MVP clearance and [project architecture](../../architecture.md) §§3–6. `tama-domain` owns the ingredient pairs, stove window and satiety gains. `tama-ui` owns Care navigation and the transient cooking attempt, driven by semantic input and elapsed ticks. The existing pixel output and save envelope cover rendering and the resulting change in satiety. Verify recipe discovery, stove timing boundaries, snack availability, save/restore and full/partial frame equality on the host.

### Furniture placement clearance

`aligned` via `$tamaos-architecture` and `$tamaos-rust-architect` against
the design MVP, render invalidation and
[expanded save journal](../../decisions/0005-expanded-save-journal.md).
The portable UI owns fixed layouts for the three original rooms. All
residents in a save share them. The editor uses the existing encoder and
Back events, and preview state has no effect on persistence. Each of the
three catalog slots stores zero for absent or a one-based floor cell.
Validate range and occupancy on load. A placement or removal updates the
existing save checkpoint. Verify both axes, cancellation, room and resident
switching, reload, legacy migration and incremental drawing on the host.

### Ornamental garden clearance

`aligned` via TamaOS Architecture and Rust Architect against the
cooperative loop, portable game rules, existing pixel output and
[ADR-0005](../../decisions/0005-expanded-save-journal.md). The domain owns
two fixed plots, deterministic growth on elapsed ticks and validation of
plot values. The UI owns input, scene rendering and the plot stages in
the save checkpoint. The game snapshot codec uses the existing garden
reservation. Verify exact growth boundaries, checkpoint writes, restart,
legacy saves and full/partial rendering including camera mode.

### Autonomous furniture use clearance

`aligned` via `$tamaos-architecture` and `$tamaos-rust-architect` against
the furniture placement, short reaction and render invalidation clearances
above. The portable UI derives a transient scene from the current room
layout and existing elapsed-time window. Activities use no saved state.
Care reactions and navigation retain priority. The camera captures the
same visible furniture and resident activity. Verify deterministic item
selection, moved and removed objects, interruption and dirty/full rendering.

### Guest-only visits clearance

`aligned` via TamaOS Architecture and Rust Architect against the guest-only decision in [game design](../../game-design.md). The portable UI owns the fixed-size guest selector, current visitor, and elapsed-time cooldown. The resident doorstep and save schema retain their existing behavior. The same renderer and semantic controls serve simulator and firmware.
