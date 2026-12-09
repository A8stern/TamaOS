# TamaOS visual design

This document records decisions about appearance, the interface, and assets. See the [game design](game-design.md) for rules, characters, and content, and the [plan](plan.md) for development status.

## Decisions so far

- **D01 / D04.** The primary color is pink-peach. The game should feel like a cozy toy with the visual language of a Japanese pixel-art RPG.
- Treat the screen as a single scene. Remove decorative frames, tiles, and separate panels around the room, name, stats, and dialogue. Keep outlines on buttons.
- **D06 / D07.** The reference matters for its detail, proportions, anime-style face, and soft shadows. The first Sahur remains recognizable as a wooden character without equipment. Each pet is designed to wear outfits and has its own base pose and silhouette. Outfit compatibility and any base-form groups, such as boys, girls, and robots, will be decided alongside the wardrobe.
- **D10 / D17.** The pet takes up almost half the screen height. The idle view shows the room and pet. The name, meters, and actions appear when controls are active.
- **D13–D16.** Show rooms in three-quarter view. Sahur is large in the foreground, with clear reactions such as a broad smile, surprise, or an angry squint. Furniture, patterns, and household details fill the remaining space. Keep contrast softer behind the face so the pet catches the eye first. Props in the first mockup are temporary. The owner can choose the furnishings later.
- **Shared accent.** Each room has its own palette and character. Pink-peach recurs in details and controls to tie the home together. Initial options are a warm bedroom, a mint bathroom, and a sunny kitchen.
- **Expression.** The pet's reactions read through its face, silhouette, and gestures. For hunger, joy, fright, and the occasional antic, first check whether each reaction reads at native size without a speech bubble.
- **Short reactions.** When the player starts feeding, ambient blinking gives way to the action animation. A hungry pet signals it with its expression and gestures before another ambient scene starts. The [game design](game-design.md#short-pet-reactions) describes priorities and the interval between repeated requests.
- **D28.** The physical controls are a rotary encoder with a built-in push switch and three separate buttons in a row. Pressing the encoder issues a distinct command. Rotation moves focus in menus and can move a character or object directly in a mini-game. Keep outlines on on-screen buttons and remove the persistent six-action grid and top header from the room.
- Check the design at its native resolution of 240 × 320. An enlarged Mac window helps inspect details. Judge readability at native size.

## Next-release art handoff

The [next-release creative brief](game-design.md#next-release-creative-brief) defines the care loop. Review each pack at 240 × 320 and supply a preview, the palette and dimensions, the layer or frame inventory, and estimated asset bytes for firmware integration.

| Owner | Deliverable |
| --- | --- |
| [TAM-6](https://linear.app/tamaos/issue/TAM-6) | Shared pink-peach bedroom with fixed daylight, an offset window, a bed, a bedside table, a wardrobe, a round rug, and a small chandelier. A bird perches outside during idle. |
| [TAM-8](https://linear.app/tamaos/issue/TAM-8) | Warm light-blue bathroom with a freestanding tub, pink curtain and mat, and recessed lighting. A bubble drifts up and pops. The cream-yellow kitchen has a stove, sink, refrigerator, and a two-seat table beneath a pendant light. The resident catches a falling crumb during idle. |
| [TAM-9](https://linear.app/tamaos/issue/TAM-9) | Finish all six residents: Sahur, Hello Kitty, Freddy, Minion, Cartman, and Butters. Review each at native size in motion. Give Hello Kitty a lighter contour, keep Freddy as the stable third resident while using a brown stage-bear silhouette with a top hat and bow tie, and make Butters read as shy rather than sad. Supply a subtle idle loop, a readable hunger cue, and at least five distinct frames each for feeding and washing per resident, plus a short bedroom gag with Sahur. Include playback timing, sprite bounds, anchors, transparency, and fallbacks for optional poses. Coordinate placement and palette with the room artists. |

Use the existing reaction priority in the previews: care action, then care cue, then ambient motion. Check facial contrast and action readability after RGB565 conversion. [TAM-30](https://linear.app/tamaos/issue/TAM-30) owns the runtime room transitions and asset integration.

The three room backgrounds are compiled RGB565 drawing primitives with a shared daylight window and no bitmap files. Room props sit behind the resident, and the short ambient effects sit above the scene. When care changes rooms, show the destination for 300 ms before drawing the care pose.

## First proposal for discussion

| Role | Trial color |
| --- | --- |
| Main background | `#F8D2C8`, pink-peach |
| Light surface | `#FFF0E8`, pink-tinted cream |
| Selected button | `#EDA296`, warm peach |
| Text and button outlines | `#493446`, dark plum |
| Secondary accent | `#BBCBAA`, sage |

### First-screen brief

1. Open on a three-quarter view of the bedroom without persistent controls. Sahur stands about 145–160 pixels tall out of 320. Use a wooden silhouette with a detailed face, colored shadows, and visible texture. For the first mockup, use a bed with a patchwork quilt, a curtained window, a bedside table with a night-light and mug, a stack of books, slippers, and a plant. A paper plane on the rug is a small nod to the mini-game.
2. The first turn of the encoder reveals a contextual row of three on-screen buttons. The working mockup labels are “Care,” “Games,” and “Rooms.” Rotation moves focus along the row. A marker and border show the selected action. In Care, show satiety, cleanliness, and mood. Refine the on-screen labels, automatic dismissal, and assignments for the three separate physical buttons during scenario testing.
3. Back closes the controls and returns to the room with the pet. One pose, a blink, and a short feeding reaction suffice for the first mockup.
4. Check the composition at 240 × 320 and compare focus and contrast after conversion to RGB565. In the idle view, check whether the silhouette and facial expression read against the bedroom.

This mockup tests the main visual direction. The remaining rooms, wardrobe, and additional poses follow.

## Visual design questionnaire

This is the original questionnaire. Decisions above record the answers to D01, D04, D06, D07, D10, D15, D16, D17, and D28. The colors in the table and the button labels are provisional.

1. **D01 ⭐** Which soft orange feels closest: creamy apricot, pink-peach, or warm caramel?
2. **D02** Should orange fill the whole screen or serve as the base for rooms and menus, with lighter skies and walls?
3. **D03** Should sage and plum stay as secondary colors? Are there any shades to avoid?
4. **D04 ⭐** Should it feel like a cozy toy, a Japanese pixel-art RPG, an early-2000s handheld console, or a strange cartoon?
5. **D05** Should the whole game share a palette, or should the kitchen, workshop, and attic have their own colors?
6. **D06 ⭐** What matters most in the reference: the detail, proportions, anime-style face, soft shadows, or all of them?
7. **D07 ⭐** Should Sahur look like the wooden meme character with arms and legs, a cuter chibi, or a full character with clothing and accessories?
8. **D08** What should Sahur evoke at first glance: affection, awkward laughter, a slight sense of unease, or something else?
9. **D09** Which angle works best: front-facing, three-quarter, or slightly to the side?
10. **D10 ⭐** Should the pet take up nearly half the screen, or be a bit smaller to show more of the room?
11. **D11** Which outline works best: dark around the entire silhouette, colored, or omitted in places?
12. **D12** Should detail come from large pixel clusters or small highlights, textures, and patterns?
13. **D13** Which three animations come first: blinking, breathing, walking, feeding, sleeping, joy, or irritation?
14. **D14** Should an idle pet stand still, walk around the room, or occasionally change pose?
15. **D15** Should rooms use a side view, a cozy dollhouse view, or three-quarter dioramas?
16. **D16** Should the room background be almost empty, moderately furnished, or full of details that hide secrets?
17. **D17 ⭐** Should the name and stats always be visible or appear on selection so the idle screen looks like a small living picture?
18. **D18** Should stats use numbers, hearts and icons, thin bars, or facial expressions?
19. **D19** Should buttons appear in one row, two rows, or a carousel with one large selected action?
20. **D20** Should buttons use text, icons, or both? Do the controls need a persistent hint?
21. **D21** Should all text use a pixel font, or should headings use a large expressive font and small dialogue use a simpler one?
22. **D22** Should the interface be Russian-only or offer Russian and English throughout? Should the on-screen name be “Тунг Тунг Сахур” or “Tung Tung Sahur”?
23. **D23** Should dialogue appear in a bubble above the pet, in a short line at the bottom, or in either place depending on the scene?
24. **D24** How should rooms change: an instant cut, a wipe, an opening door, or a short animation?
25. **D25** Which visual effects are appealing: hearts, stars, dust, shaking, or funny icons? Which are annoying?
26. **D26** Should there be a muted nighttime palette? Is a higher-contrast text mode needed?
27. **D27** Should the home screen keep “TAMA OS,” use a small emblem, or show the title only at startup?
28. **D28** What already works in the current window apart from color? What should be removed or redone?

## Graphics and performance

- Test the large pose at a provisional 88 × 144. At 4 bits per pixel, it takes 6,336 bytes per frame before metadata. This is a mockup estimate. For future outfits, try updating small regions and storing accessories separately from the base pose. Settle the format after checking compatibility and cost on the board.
- Furniture, fabric, and decor details are part of the static background. Draw the pet and its expressions separately. For idle, start with occasional full-pose changes or updates to a small facial region. The 30 FPS target applies to active motion and interface response. For blinking and idle, update the screen when the scene changes.
- On Mac, check appearance, glyphs, focus, and sprite bounds. On the ESP32-S3, measure Flash use, peak internal RAM, update area, frame time, and input latency. Verify PSRAM availability and sustained operation on the received board. Check power, backlight, and wiring separately against the [component document](tamagotchi-components.md). Mac performance tests provide no evidence about device heat or stability.

### ST7789 output and diagnostics

- **Stripe rendering.** Keep `VisualFrame` and `Region` for the first hardware version. The ST7789 adapter divides the update region into horizontal stripes, renders each into an RGB565 buffer, and sends it over SPI. Update both the old and new positions of a moving object. The first frame and scene changes use the same path across the full screen.
- **Buffer budget.** The trial stripe height is 20–40 rows, or 9,600–19,200 bytes per buffer at 240 pixels wide. A full frame takes 153,600 bytes. Start with one buffer and use board measurements to assess whether a second buffer helps overlap rendering with DMA transfers. Verify PSRAM availability separately.
- **USB diagnostics.** Stages 7–8 plan to test the board over a serial console. `status` shows the current screen and available memory. `key confirm` sends the same confirmation event as pressing the encoder. `render-stats` shows actual FPS, frame time, and the amount of pixel data sent over SPI. The commands and response fields are a draft contract for repeatable hardware checks. Agree on the format and measurement method before implementation. See the [hardware stages](plan.md#stages).
