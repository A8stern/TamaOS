# ADR-0003: Venus Run and firmware from main

Status: accepted on 2026-12-11 (TAM-69).

## Decision

Venus Run is a macOS Rust application at the host boundary. It launches the
existing simulator with the selected save directory and drives the pinned
espflash tool over a user-selected USB serial port. Connecting a board makes it
available in the launcher. Writing firmware requires the Flash and Run action.

The CI workflow builds the playable ELF and its matching partition table. For a
push to main in the canonical repository, CI publishes both as download assets
under the commit-specific tag `firmware-<sha>`. This provides public downloads
without requiring a GitHub login on the Mac. The launcher resolves the current
main SHA from GitHub, requires a successful push run of the CI workflow for that
SHA, verifies the asset digests from GitHub, and checks that main still points
to the same commit before flashing. If the current build is unavailable, the
launcher asks the user to retry once CI is green.

Flash arguments match the existing firmware harness. The firmware and its
partition table travel together. Firmware updates must retain the save partition
and the launcher never requests a partition erase. The firmware runtime and the
portable crates have no dependency on the launcher or GitHub.

## Alternatives and validation

A stable-release channel would deliver a manually selected version. Building
source on the Mac would make each installation depend on the Xtensa toolchain.
Both add steps to running the current merged build.

Verify SHA selection, artifact validation, native simulator launch, and an
update that retains a save on the target board. Revisit distribution if the
project adds another hardware target or requires a signed offline installer.
