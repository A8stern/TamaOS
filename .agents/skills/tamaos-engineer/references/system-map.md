# TamaOS engineering system map

Use this as an index, not as a substitute for inspecting live state. When this file disagrees with the repository or GitHub, verify the live state and update this map in the same change.

## Sources of truth

| Concern | Canonical source |
|---|---|
| Repository-wide agent rules | `AGENTS.md` |
| Agent roles and routing | `docs/agents.md` |
| Product and firmware boundaries | `docs/architecture.md` |
| Shared architecture principles | `docs/architecture-principles.md` |
| Development and GitHub process | `docs/development-process.md` |
| Harness contract | `harness/README.md` |
| Registered executable projects | `harness/projects` |
| Registered language review profiles | `harness/review-profiles.json` |
| Hardware facts and unknowns | `docs/tamagotchi-components.md` |
| Work scope, dependencies, and temporary status | Gleb Task Tracker, project `TAM` |
| Implementation discussion and verification evidence | GitHub pull request |
| Observed automated verification | local command output and GitHub Actions |

## Current topology

- Repository: public `A8stern/TamaOS` on GitHub.
- Default branch: `main`.
- `main` requires a pull request and the `ci` status check, including for administrators.
- GitHub linear commit history and conversation resolution are required; force-push and branch deletion are disabled.
- Require one approving review and dismiss stale approvals when the pull request diff changes. The rule applies to administrators.
- `.github/workflows/trusted-approval.yml` can approve only an `A8stern` pull request from the same repository when a `tamaos/TAM-*` draft is marked ready and its head still matches the reviewed event SHA. Fork pull requests and later pushes are not auto-approved.
- The Gleb Task Tracker areas for TamaOS are `Creative`, `Game Implementation`, `Core & Performance`, and `Hardware Lab`.
- Branches, commits, and PR titles use local `TAM-*` IDs as described in the [delivery conventions](../../../../docs/development-process.md#3-github-flow).
- Merge convention: squash one task-sized change into one `main` commit and mark the task `Done` only after merge.

Verify live GitHub settings before claiming they still hold.

## Command and CI path

```text
human / agent / CI
        |
        v
    root Makefile
        |
        v
    harness/run
      |       |
      |       `-> registered <project>/.harness adapters
      `-> repository checks and harness unit tests
```

The stable root commands are `make setup`, `make check`, `make test`, `make build`, and `make ci`. `make review` validates three local review reports and `make prepush` combines that gate with `make ci`. Hardware operations require an explicit project. `flash` and `monitor` must never run from CI.

`make setup` enables the tracked local pre-push hook for an approved local Git path. Review evidence for that path is stored under ignored `.harness-state/` and is never produced by CI. Agents use the MCP path: create an unreferenced provider commit, review its exact SHA in three lanes, attach the task branch only after pass, and rely on required GitHub CI for the published provider tree.

The project registry contains the host-buildable `tama-domain` Rust crate. No firmware project or verified embedded toolchain exists yet; the ESP32-S3 firmware follows the toolchain spike.

GitHub Actions runs `make ci` on pushes and pull requests targeting `main`.

## Current agent routing

- `$tamaos-task-strategist`: language-independent task framing, ownership routing, sequencing, and evidence planning.
- `$tamaos-architecture`: shared architecture coordinator; requires one concrete architect skill per affected language.
- `$tamaos-engineer`: engineering system, integration, architecture process, toolchains, CI, and GitHub.
- `$tamaos-hardware-engineer`: component identification, electrical constraints, wiring, GPIO selection, measurements, and physical bring-up.
- `$tamaos-code`: language-independent implementation and test completeness.
- `$tamaos-code-review`: coordinator and common contract for three independent review slots over an exact local or provider commit before publication.
- `$tamaos-rust`: Rust implementation within the accepted TamaOS boundaries.
- `$tamaos-rust-architect`: Rust architecture clearance.
- `$tamaos-rust-review-*`: registered correctness, architecture, and verification-risk review lanes.

Rust architecture and review profiles are registered. Other languages remain blocked until they supply their own architect and all three review skill IDs; they must not fall back to generic prompts.

The primary agent owns integration and user communication. A specialist returns evidence and recommendations; it does not silently expand scope or mutate external systems.
