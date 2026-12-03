# ADR-0002: macOS simulator test session

Status: accepted on 2026-12-03 (TAM-47).

## Decision

The macOS test executable owns a separate, in-memory game session and exposes
local MCP tools over stdio. The interactive tools and batch CLI drive the same
portable game through semantic input and explicit elapsed time. Each batch case
starts from a fresh game. Frame capture uses the portable renderer on demand.
JSON and image encoding stay at the macOS adapter boundary.

The maintainer chose isolated sessions over connecting to the open simulator
window. This keeps the test process independent of window focus, wall-clock
timing, and player saves. Coverage starts at the in-game screen and does not
exercise native keyboard, window presentation, or the save-slot menu.

## Validation and revisit triggers

Verify repeatability, CLI/MCP parity, game-state assertions, and save isolation.
Revisit the process boundary if a future test needs to cover the native window
or real persistence. ESP32 firmware stays outside this adapter.
