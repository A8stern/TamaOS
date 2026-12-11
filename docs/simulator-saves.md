# Simulator title screen and saves

Run `cargo run --locked -p tama-sim` from the repository root. Use Left and Right to select an action, Enter to confirm, and Escape or 1 to go back. Press Back from the pet's room to return to the title screen.

- **Continue** resumes the last selected valid save. Startup performs the same action automatically. With no valid save, startup opens the title.
- **New Game** lets you choose any of the six residents, then a slot. Replacing an occupied slot requires confirmation after choosing the resident. Back returns to the previous step without writing a save.
- **Saves** shows all three slots and lets you load or delete one. Deletion requires confirmation. Corrupt and unsupported saves remain on disk until you explicitly replace or delete them.

The original `.tamaos/pet.save` is slot 1. Slots 2 and 3 use `.tamaos/pet-2.save` and `.tamaos/pet-3.save`. The simulator stores the last selected slot separately and saves progress automatically at checkpoints, when returning to the title, and when closing the window.

The simulator opens snapshot versions 1–4 and converts them to version 5 at
the next save checkpoint. Opening an older snapshot alone leaves its file intact. If the simulator cannot remember the selected slot, it lets you play and displays a warning in the window title. Use Saves to select a slot explicitly next time.

`cargo run --locked -p tama-sim -- --smoke-test` opens the title briefly without accessing the saves.

## Automated regression journey

Run `make test PROJECT=simulator` for the focused host suite or `make ci` for the same repository-wide checks used by GitHub Actions. The simulator tests drive semantic input through feeding, washing, return to the title, Continue, a forced production save checkpoint, and a fresh-session restore. Test saves use isolated temporary directories and never touch `.tamaos`.

## Camera

Open Photo from the room controls and choose Camera. The room and resident keep moving. Press Enter to capture the displayed image and Back to return to the room. Choose Latest Shot in the Photo menu to view the latest shot from the active session. On ESP32-S3, use the encoder's Confirm and the Back button.

## Camera

Open Photo from the room controls and choose Camera. The room and resident keep moving. Press Enter to capture the displayed image and Back to return to the room. Choose Album in the Photo menu to see the active save's shots newest first. Turn the encoder or use the arrow keys to browse. An album holds three photos and keeps them when full. When replacing or deleting a save, its previous photos are no longer available. On ESP32-S3 a shutter commits in the background between gameplay iterations, so wait for the current capture to commit before taking another.
