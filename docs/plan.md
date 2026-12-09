# TamaOS plan

The design MVP runs on Mac with hidden controls, three rooms, three care stats, seven mini-games, and a test visit. The shared code builds as part of the ESP32-S3 firmware spike. Board verification is still pending.

## Expected behavior

On power-up, the home screen shows one pet, Tung Tung Sahur. He has his own graphics and animations. Players can feed him, play mini-games, and return to him from a mini-game. The state is restored after a restart. The first version runs without audio or networking. Audio is planned at the audio adapter boundary. If Wi‑Fi or Bluetooth is needed later, networking code stays in the firmware, separate from the game rules.

## Time and care rules

- For every 15 real minutes that the board is powered on, satiety drops by 2 and mood by 1. Time also counts in menus and mini-games. Both stats range from 0 to 100 and start at 80.
- Feeding adds 20 satiety. Mini-games will increase mood. At zero, the pet shows that it needs attention and remains available for care.
- After power loss, restore the last saved state and resume counting from power-on. Once a reliable time source is available, account for time while the device is off. A separate stage verifies storage, write frequency, and behavior when a write is interrupted.

These figures are the initial balance. Tune them after the first play session on the device.

## Agreed direction

- **Layout and style.** Use a 240 × 320 portrait canvas and scale it on Mac with sharp pixels. The next iteration has a pink-peach bedroom, a large pixel-art Sahur, and controls hidden at idle. Keep button outlines. The [visual design](design.md) records the layout and the [game design](game-design.md) covers rules and development of the world.
- **Running on Mac.** Use a separate Rust app with a [`minifb`](https://github.com/emoon/rust_minifb) window and keyboard input. Left and Right correspond to rotating the encoder, Enter to pressing it, and Esc to Back. Run `cargo run --locked -p tama-sim` from the repository root.
- **Shared code.** Rules live in `tama-domain`, navigation and screens in shared `no_std` code, and RGB565 rendering uses a shared output interface. Mac shows pixels in a window and firmware sends them to the display. Adapters provide time, input, and saves. This lets Mac verify the same behavior and visuals intended for the board.
- **Firmware.** Agree on a trial `esp-hal` build with one event loop and no allocator for game code. The first result is a build targeting ESP32-S3 and a binary with a startup log. Record the final stack after successful board startup in accordance with the [project architecture](architecture.md). See the [Espressif toolchain documentation](https://docs.espressif.com/projects/rust/book/getting-started/toolchain.html).

Architecture is `aligned` for the Mac app, shared rendering, and portable save format under the [Rust architecture](languages/rust/architecture.md). The board platform and Flash driver choices are finalized after hardware verification.

## Stages

- [x] **1. Pet rules.** Satiety, mood, feeding, and elapsed-time tracking are implemented in `tama-domain`. `make ci` passed on Mac, including three rule tests. Local commit `96dadc0` passed three independent reviews and `make prepush`. Architecture is `aligned` for this stage under the [project architecture](architecture.md) and [Rust architecture](languages/rust/architecture.md).
- [x] **2. First screen on Mac.** Open a window showing the name and a static pixel-art Sahur with one command. Prepare the initial palette and name glyphs. Verify that the window starts without a board, the art fits in 240 × 320, the name reads clearly, and the window closes normally. Leave a working launch path before proceeding.
- [x] **3. Home screen and controls.** Add satiety and mood meters, Feed and Play selections, and return via Esc. Connect the existing domain code, Mac clock, and idle and feeding animations. Cover menu transitions and state changes with tests. Check long labels and held keys in the window.
- [x] **4. Two mini-games.** In the reaction game, confirm the signal after it appears, handle an early response, and show the result. In the falling-object game, rotate to move the basket, and limit the number of active objects and the round duration. The player can leave either game, a successful round grants its reward once, and pet time keeps running. Check a win, a miss, cancellation, and replay.
- [x] **5. Save and restore.** Create a compact versioned format with integrity checks. On Mac, use a local file and replace it once the write succeeds. Restore state after restart and handle missing, damaged, and unknown formats. Set checkpoints after actions and a periodic interval. Verify that saves work without writing every frame. Finish the Flash driver and test power-loss resilience on the board.
- [ ] **6. Firmware preparation alongside stages 2–5.** Prepare the toolchain and an explicit cross-build command. Build a startup log for ESP32-S3, then integrate the portable modules and prepare the display and input code with a configuration to check against the markings. Record versions and reproduce the build from scratch. For the display, GPIO, and Flash, track what compiles and what still needs verification. Firmware code and builds should remain available during normal Mac work. See the [macOS toolchain setup and verification guide](step-6-toolchain.md).
- [ ] **7. First hardware startup.** Check the board, USB labels, display connector, display power, and backlight power. After connecting the board, explicitly select the port, flash the minimal logging program, and confirm startup, memory, and the chosen stack. Then check display colors and orientation, the encoder, and the buttons. Connect the save driver and go through the full scenario. Buzzer verification awaits a separate check of the 5 V supply.
- [ ] **8. v1 acceptance.** Start the Mac window and run through “open → feed → play → return → restart.” Repeat on ESP32-S3, verify recovery after an interrupted write, and measure resources. Document commands for launch, build, and flashing with an explicit port. `make ci` checks the host without a board. Check cross-compilation separately and flash only by explicit command. Publication uses the local three-lane review and `make prepush`.

Stages 2–5 are implemented on Mac. Checks cover the startup screen, care triggers, all seven games, the attic secret, the save format, and reading the file after writing it. Stage 6 reached cross-compilation of the startup log with portable rendering. The Mac simulator caps rendering at 30 FPS. The physical display's frame rate has yet to be measured. Pin mapping, ST7789 output, and the Flash save driver move to hardware stages 7–8.

## ESP32-S3 resources

- **Rendering on change.** The portable renderer compares visible state with the last displayed frame. It skips unchanged idle frames, updates the eye region for blinks, and updates the old and new positions of moving objects in mini-games. Full rendering is available for the first frame and scene changes. A Mac comparison over 180 ticks of 33 ms went from 37,078,476 to 234,225 pixel writes in the bedroom and from 22,043,788 to 555,696 in the paper-plane game. The counts include overlapping layers. They provide no measurement of SPI speed, power consumption, or board FPS. The simulator still sends the full window through minifb to keep window refresh and input polling working normally.
- For the first frames, try sprites up to 48 × 48 with a 4-bit-per-pixel indexed palette. One such frame takes 1,152 bytes before metadata. Aim to reuse poses and simple movements. The font includes the glyphs required by the interface. Measure asset sizes in the build.
- A full-screen buffer is acceptable on Mac. Begin with rectangles or stripes and a bounded buffer on the board. A full RGB565 frame takes 153,600 bytes. Plan to fit the first screen into internal RAM and verify PSRAM availability and benefit separately.
- State and timers have fixed sizes. The ESP32-S3 target is 30 FPS for animation and both mini-games, with visible input response within 100 ms. The frame budget is 33.3 ms for game logic, rendering, and pixel transfer. A full RGB565 screen at 30 FPS would require 36.9 Mbps for pixels alone. Measure the full frame at the first display bring-up and focus on regions that changed since the previous frame in active scenes. Update an object's former position when it moves. Track game time and player actions independently of render frequency.
- During board acceptance, check feeding animation and active rounds of both mini-games. Record actual frame rate, 95th-percentile frame time, input latency, and SPI data volume. If an active scene exceeds the budget, use measurements to reduce the update region or combine transfers, then check again.
- In final verification, record the firmware and asset sizes in Flash, internal RAM use, PSRAM presence and capacity, frame time, and response latency. Audio and networking stay outside the game code and get separate budgets when added.

## The world after first startup

TamaOS is a personal toy where players can linger over strange discoveries. The first screen belongs to Sahur. Add rooms, neighbors, activities, and secrets in complete sets. Surprises can appear during v1 development. Room transitions and new pets build on working care and saves.

The earlier prototype had a garden, workshop, attic, and reward shelf. The design MVP uses three basic rooms and the Care menu in their place. Stickers and equipment from old saves remain in the data. New item rewards and the room editor are deferred.

- [ ] **First oddities in v1.** Sahur puffs up his cheeks when overfed. If the player selects Feed three times in a row at full satiety, he hides the food behind his back. During a long idle period, a bubble sometimes shows a short thought such as “Am I wooden, or did I just not get enough sleep?” Award an “It launched” sticker after the first game round. Add rare reactions as short lines and poses. Verify that effects end on their own, controls work during animation, and the sticker is awarded once.
- [x] **Rooms.** The player chooses the bedroom, bathroom, or kitchen. The pet acts out scenes on its own and sometimes performs a short, unexpected antic. Furniture and the room editor come after MVP.
- [x] **Visits and characters on Mac.** Sahur, Hello Kitty, Bass the bear, Minion, Cartman, and Butters live in one house. V triggers a visit and unlocks a new resident. Arrow keys select a familiar resident in the visit window. Save version 4 carries over the previous slots and adds two new ones. Natural visits and an expanded wardrobe remain follow-up work.
- [x] **Short mini-games.** Familiar mechanics with original presentation: a Snake variant with wood chips and a paper-plane game where the player dodges projectiles with the encoder. No mini-game is primary.
- [x] **Four additional legacy games are in the compiled-in catalog.** The [legacy mini-games brief](legacy-mini-games.md) covers Rhythm, Recipe, Delivery (Paper Plane), and Sneak, including their behavior and pending acceptance checks.
- [x] **Care in the new version.** There are three stats: satiety from feeding, cleanliness from bathroom care, and mood from mini-games. Stats are hidden in the idle scene. Initial cleanliness balance is −1 every 15 minutes and +30 for washing.
- [ ] **Collectibles and secrets after MVP.** Achievements add trophies and ready-made items to the furniture catalog. Mini-games can eventually award items. Use props, poses, and short scenes to hint at secrets. Save discoveries.
- [ ] **Small things players notice by chance.** The cat changes expression at the mirror, the helpers take turns arguing about whose mug it is, and the bear rehearses in front of an empty hall. Sometimes Sahur falls asleep at the terminal or a carrot with eyes grows in the garden. Add room scenes as they are ready, using compact poses, short lines, and local redraws.

The next iteration proceeds from the bedroom and large Sahur to hidden controls and care, a short mini-game, the bathroom and kitchen, a player-triggered visit, and the first wardrobe item. Check boundaries through `$tamaos-architecture` and `$tamaos-rust-architect` before implementing new capabilities. Verify loading the previous version before extending saves. For each set, check the scenario on Mac first, then cross-compilation and board operation. Measure new asset sizes on ESP32-S3 and retain the 30 FPS target in active scenes.
