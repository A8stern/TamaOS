# macOS simulator test runner

From the repository root on macOS:

```sh
cargo build --locked -p tama-sim --bin tama-test
target/debug/tama-test run apps/tama-sim/scenarios/smoke.json
```

Pass one or more batch JSON files to `run`. Each file contains a
`scenarios` array. The command prints one JSON summary and exits with 0 for
all passed, 1 for an assertion failure, or 2 for invalid input or an I/O error.
Failures include the case and step (both one-based), expected fields, and actual
state. The [smoke batch](../apps/tama-sim/scenarios/smoke.json) shows the format.

Each scenario starts at home with a fresh resident (default index 0). Steps
press a semantic key, advance the game explicitly by milliseconds, or assert
any subset of `screen`, `resident`, `room`, `satiety`, `mood`, and
`cleanliness`. A failed assertion ends that scenario and the batch continues.
The limits are 64 scenarios, 1,024 steps per scenario, and 1 MiB per input file
or MCP message.

## Codex connection

Register the built binary as a local stdio server from the repository root:

```sh
codex mcp add tamaos -- "$PWD/target/debug/tama-test" mcp
```

Open a new Codex session with the server enabled. Rebuild the binary after
changing the game or tools.

- `run_batch` accepts the same object as the CLI fixture and returns a compact
  summary. Batch cases are independent of the interactive session.
- `reset` starts a fresh interactive session, optionally with a selected resident.
- `step` takes an array of scenario steps and returns the resulting game state.
  An empty array reads current state. On an assertion failure, earlier steps
  have already taken effect.
- `frame` returns the interactive session's current frame as a PNG. Use it when
  checking visual behavior.

The test process runs in memory and works independently of the visible simulator
window and save slots. It covers shared gameplay and rendering. Native window
input, the save menu, and physical hardware need their own checks. See
[ADR-0002](decisions/0002-macos-test-runner.md) for the process boundary.
