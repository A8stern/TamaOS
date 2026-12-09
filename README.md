# TamaOS

<p align="center">
  <strong>A tiny world that lives on your desk.</strong>
</p>

<p align="center">
  Virtual pet · 6 residents · 3 rooms · 107 mini-games · 3 save slots
</p>

<p align="center">
  <img src="docs/assets/readme-home.png" width="180" alt="Tung Tung Sahur in the bedroom">
  <img src="docs/assets/readme-care.png" width="180" alt="TamaOS care screen">
  <img src="docs/assets/readme-kitty-bath.png" width="180" alt="Hello Kitty in the bathroom">
  <img src="docs/assets/readme-snake.png" width="180" alt="The wood-chip Snake mini-game">
</p>

<p align="center"><sub>Actual TamaOS frames at the display's native 240 × 320 resolution.</sub></p>

TamaOS is a cozy, slightly strange virtual-pet game and pocket mini-console
built in Rust. Hang out with Tung Tung Sahur and the rest of the household,
look after their needs, move between rooms, catch their little reactions, and
drop into a mini-game whenever the house gets too quiet.

It plays in a macOS simulator and is designed for a physical ESP32-S3 device
with a portrait ST7789V screen, a rotary encoder, and buttons. Both versions
share the same small pixel world and the same game rules.

## One little loop, a lot of personality

| 👀 Hang out | ❤️ Take care | 🏠 Explore | 🎮 Play |
| :---: | :---: | :---: | :---: |
| Watch residents blink, react, get hungry, and surprise you. | Feed them, wash them, and keep an eye on satiety, cleanliness, and mood. | Move through the bedroom, kitchen, and bathroom or greet a guest at the door. | Choose from 107 mini-games, earn a mood boost, and come home. |

There is no daily punishment and no mandatory finish line. TamaOS is meant to
be easy to check for thirty seconds and just as easy to leave running while a
resident quietly does something odd in the background.

## Meet the household

Tung Tung Sahur shares the house with Hello Kitty, Freddy Bear, Minion,
Cartman, and Butters. Every resident keeps their own care state, animations,
and progress. The visit flow lets you discover familiar faces and switch the
active resident without leaving the shared home. After a bath, an eligible
guest can show up at the bedroom door. You can greet them or decline.

The current toy includes:

- three persistent needs: satiety, cleanliness, and mood;
- feeding and washing scenes with resident-specific animation;
- ambient reactions, blinking, hunger cues, and room activity;
- three save slots with autosave, integrity checks, and save migration;
- 107 mini-games with encoder-friendly controls.

## Mini-games

The original seven games are still in the picker:

| Mini-game | The idea |
| --- | --- |
| **Reaction** | Wait for the signal and press at the right moment. |
| **Catch Food** | Move the basket and catch falling snacks. |
| **Snake** | Grow a wooden tail by collecting chips. |
| **Rhythm** | Follow a visual beat and hit the timing. |
| **Sneak** | Move carefully without waking the bear. |
| **Paper Plane** | Change lanes and dodge incoming obstacles. |
| **Chef Sahur** | Remember the recipe and choose the ingredients. |

The [100 additional arcade games](docs/arcade-packs.md) span timing and motion,
investigation, tactics, spatial puzzles, and resource management. Play with
encoder rotation and Confirm. The result screen returns you to your resident
automatically.

## Play on macOS

From the repository root:

```sh
cargo run --locked -p tama-sim
```

Progress is saved automatically under `.tamaos/`.

| Input | Action |
| --- | --- |
| Left / Right | Turn the encoder |
| Enter | Press the encoder |
| `1` or Escape | Back |
| `2` | Open Care |
| `3` | Open Rooms |
| `V` | Invite or switch residents |

For save-slot behavior, replacement confirmation, and recovery rules, see
[Simulator title screen and saves](docs/simulator-saves.md).

## Made for a tiny screen

The interface is drawn for a vertical 240 × 320 RGB565 canvas. Pet rules and
time live in `tama-domain`; navigation, mini-games, view state, and pixel art
live in the portable `no_std` crate `tama-ui`. The macOS simulator supplies a
window, keyboard input, and file saves, while the ESP32-S3 build connects the
same portable code to the display and physical controls.

This keeps the important parts of TamaOS — care rules, rooms, games, saves,
and rendering — playable and testable without changing the personality of the
device version.

<details>
<summary><strong>Development commands</strong></summary>

```sh
make setup
make check
make test
make build
make ci
```

Run a smoke test without reading or writing saves:

```sh
cargo run --locked -p tama-sim -- --smoke-test
```

</details>

## Read more

- [Game design and creative direction](docs/game-design.md)
- [Legacy mini-game design brief](docs/legacy-mini-games.md)
- [Visual design](docs/design.md)
- [Project architecture](docs/architecture.md)
- [ESP32-S3 firmware build](docs/firmware-build.md)
- [Simulator release verification](docs/simulator-release-acceptance.md)
