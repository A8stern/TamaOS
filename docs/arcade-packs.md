# Compiled-in arcade packs

The catalog presents a seven-row window at the current selection. Turning
the dial visits every entry in order and wraps at the ends. Confirm starts the
selected game after the existing satiety check. The first seven entries keep
their original order and IDs.

The integration owner maintains `crates/tama-ui/src/arcade/{mod,catalog}.rs`
and the connections in `lib.rs`, `game.rs`, and `art.rs`. Each pack owns one
subtree under `crates/tama-ui/src/arcade/`.

| Pack | Subtree | Rule ownership |
| --- | --- | --- |
| TAM-61 | `tactics/` | Opponents, tactical choices, and probability |
| TAM-62 | `investigation/` | Hidden information, clues, and communication |
| TAM-63 | `motion/` | Timing windows and moving targets |
| TAM-65 | `spatial/` | Visible grids, connectivity, and transformations |
| TAM-66 | `resources/` | Materials, construction, and process optimization |

Replace the pack's empty declarations with typed `Id`, static `GAMES:
&[Entry<Id>]`, and a concrete `Round`. Catalog order follows the static slice.
Use separate modules for mechanics that need substantial code. Keep one
`Round` variant per distinct state shape and implement these pack-local
methods:

```rust
pub(super) fn start(id: Id, seed: u32) -> Self;
pub(super) fn step(&mut self, input: Input) -> Option<Outcome>;
pub(super) fn visible(self) -> Self;
pub(super) fn draw<D: PixelOutput>(&self, out: &mut D) -> Result<(), D::Error>;
```

Use the existing label and number drawing primitives and fallible
`PixelOutput` rectangle output. The shared heading uses a title of at most
16 glyphs and up to two objective lines of at most 20 glyphs each. Use
uppercase Cyrillic, ASCII A–Z and a–z (drawn in uppercase), 0–9, spaces,
or the punctuation and symbols `! ? < > _ : , . - + / & ♥ ★`. Place the
playfield and state indicators within x=16..224 and y=100..300. State and
input handling live in the pack. The visible projection clears hidden timers and counters when they have no effect on pixels.
Use the seed and explicit elapsed input for deterministic scenarios.
Returning `Outcome { won, score }` sends the round through the existing
reward and result flow. Only one selected round is active.

In each pack PR, include one review row per entry with its stable ID, decision
or action, rule/result condition, progress cue, and reproducible success and
failure or recovery case. Example review row for an illustrative puzzle:

| ID | Action and result condition | Visible progress | Scenario |
| --- | --- | --- | --- |
| `BridgeSwitch` | Select a junction with the dial, rotate it with Confirm, win when the endpoints connect | Junction orientations and the energized route | Break the test route, repair it through a different junction, assert result |

Run the full catalog check after assembling the packs. It covers distinct
IDs, ordered reachability in both directions, render bounds, and the shared
result. Compare release Xtensa ELF sections on a common base and report the
sizes of `Screen`, `Game`, and `VisualFrame`. The catalog fixture exercises
107 slots with the navigation used by the game. It does not represent the
size or behavior of the complete roster.
