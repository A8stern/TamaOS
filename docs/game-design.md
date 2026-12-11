# TamaOS game design

A personal pocket toy with pet care, cozy rooms, short games, and strange discoveries. The [visual design](design.md) describes the look and sprites.

## Initial prototype

- The first pet is Tung Tung Sahur. The simulator also has Mimi, Bass, and Bob, each with separate progress. A typical session starts in the pet's room. The player can feed the pet, switch rooms, or start a mini-game.
- The prototype already has a bedroom with a night-light, a kitchen, a garden, a workshop, an arcade, and a secret attic. There are seven mini-games, including vibe coding, memory, catching, reaction, and rhythm. Stickers, hats, and some room actions are saved.
- Current balance: for every 15 minutes the device is powered on, satiety drops by 2 and mood by 1. Feeding adds 20 satiety. At zero, the pet waits for care. After shutdown the device resumes tracking time at the next power-on.
- Audio comes after the hardware check. The current games use visual cues. The ESP32-S3 target is 30 FPS in active scenes.

## Decisions for the next version

- **G01 / G25 / G32.** The pet's antics, caring for it, and furnishing its room should make players want to return. The humor is cozy and absurd. The next version should bring Sahur to life, make the room feel lived in, and give players a reason for another round.
- **G04.** A hungry pet can grumble and refuse to play a mini-game. For the trial, use a disgruntled expression and gesture at satiety of 20 or below. Care and other actions stay available. Feeding restores access to games once satiety exceeds the threshold. Tune the threshold in play.
- **G10.** New characters first arrive as guests and unlock through a visit. After Sahur, the initial roster is Hello Kitty, Bass the Freddy-inspired stage bear, Minion, Cartman, and Butters. Kitty and Minion take Mimi's and Bob's former slots. In the simulator, V triggers a visit and the arrow keys cycle through unlocked residents. Natural triggers for visits can come later.
- **First-wave visitors.** The eleven new guests remain visitors after any visit. The original resident unlock keeps its separate door and simulator shortcut. Optional invitations are available under Guests. Spontaneous visits wait for a free home scene and give ready resident invitations priority.
- **G15.** The first rooms are the bedroom, bathroom, and kitchen. The player chooses the room, and the pet acts out short scenes on its own, such as sleeping, washing, or having a snack. Props are decorative. The kitchen scene shows a snack. Changes to satiety follow the care rules.
- **G19 / G20.** Each mini-game offers a different short activity, with no main game. Start with familiar mechanics presented playfully, such as an original Snake variant where the wooden tail grows as the player collects wood chips. The current simulator's command terminal is an experiment. A simple mini-game takes its place in the new design.
- **Game controls.** The encoder controls the action directly. For the paper-plane prototype, turning left or right moves the plane to dodge incoming projectiles. Start with a few lanes, a short round, and a small fixed number of projectiles. The game must read without sound.

### Life at home and MVP scope

- **Autonomy.** In an idle scene, about once a minute the pet does something brief, such as a flip, a funny frozen pose, or a variation on a familiar scene. A rarer variant sometimes plays, such as the pet falling asleep in its slippers. The interval is a prototype target. Any encoder turn or button press immediately interrupts the ambient scene for player input.
- **Pet communication.** Facial expressions, poses, and gestures communicate emotions and requests. Short, funny sounds may accompany them later. Scenes make sense without sound or dialogue.
- **Shared home.** Unlocked pets live in one house. Start with Sahur's scene and add interactions between residents as guests arrive. Shared housing does not require drawing every resident in every frame.
- **Availability.** Basic rooms and care are available immediately. Guests, outfits, and rare scenes unlock gradually through play. The toy is open-ended and has no mandatory ending.
- **Care stats.** Feeding raises satiety, bathroom care raises cleanliness, and mini-games raise mood. These are the three MVP stats. Ambient scenes are for watching. The bathroom care action changes cleanliness. In the initial balance, cleanliness starts at 80, drops by 1 per 15 minutes of powered-on play, and rises by 30 after washing.
- **Rewards.** In the MVP, mini-games raise mood. Item rewards come later.
- **Furnishing after MVP.** Players choose from ready-made items. Achievements add a trophy or new item to the furniture catalog, where it becomes available for room placement. Decide exactly how placement works alongside the room editor.
- **Excluded mechanics.** No absence penalties, daily obligations, long dialogue, or timers that make the player wait for actions or rewards. The approximate interval between ambient antics and the mini-game runtimes set the pace.

### Cooking

- Care always offers a snack worth 20 satiety and access to the stove. Egg, milk, rice, and mushrooms are always available. Choose two different ingredients and confirm when the stove indicator enters the green zone.
- The serving window opens at 1.4 seconds and closes at 2.4 seconds. Removing a dish early leaves it undercooked. Leaving it past the window burns it. A failed attempt uses up no ingredients.
- Egg and milk make an omelet, milk and rice make rice porridge, and rice and mushrooms make mushroom rice. Ingredient order is interchangeable. A successful attempt reveals the dish by name and serves it to the resident for up to 50 satiety, capped at 100 total.

### Short pet reactions

- Show one short reaction at a time in the room. A response to a player action comes first, then a care request, then an ambient scene or blink. Sahur reacts to food immediately when fed. If hunger starts to show during an ambient scene, the care request takes priority.
- While satiety is at or below the G04 threshold, the pet may show a hungry grimace in the room. The simulator's initial interval between cues is 30 seconds, and the grimace lasts 1.75 seconds. Trying to start a game while hungry gets an immediate response and restarts the interval. Care and navigation remain available during any reaction.
- Check three cases in the simulator: input during a blink immediately changes the screen or starts an action, a hungry grimace interrupts an ambient scene, and without feeding the request reappears only after the interval. On the board, the same scenario can be repeated through [USB diagnostics](design.md#st7789-output-and-diagnostics), with the physical buttons and encoder checked separately.

### Room furniture

Open Furniture from the room actions and select a pouf, floor lamp, or side table. Select the horizontal or vertical axis and turn the encoder to move the preview. Confirm the axis position, then choose Place to keep the item in the room. Choose Remove to clear the item or Back to discard the preview.

Each indoor room has its own five-column, two-row floor grid shared by its residents. Each item occupies one cell and each room can hold one of each item. An occupied cell is marked in the editor and cannot be confirmed. Confirmed furniture stays in its room when you change residents or reopen a save.

During a quiet room scene a resident can nap on a placed pouf, turn on a floor lamp, or wipe a side table. Each scene uses the item's current floor cell. Residents cycle through the items present in that room. Care reactions and player input interrupt the activity.

### Ornamental garden

- Open the garden through Rooms, then select Garden in the room controls. Choose the flower or tree plot. Confirm once to plant and again to water. One watering starts the full growth cycle.
- The flower sprouts after 15 seconds and blooms after 45 seconds. The tree sprouts after 30 seconds and matures after 90 seconds. Time advances in any room while the game is running. On restart, growth resumes from the last saved progress.

## Next-release creative brief

The first playable MVP proved that TamaOS works. The next release improves that working experience by finishing animations for all six residents and refining the bedroom, kitchen, and bathroom around the existing care loop. Keep the cozy, absurd tone. Face, silhouette, and gesture carry humor and care cues in silence.

### Player loop and acceptance

1. **Notice the resident.** Enter the bedroom with the controls tucked away. At native size, watch the resident's idle loop and rotate or press during an ambient reaction to confirm that controls respond immediately. Check all six residents, including their idle motion, feeding, and washing. Check the bedroom gag with Sahur.
2. **Care for him.** Open Care and check satiety, cleanliness, and mood. Start feeding from outside the kitchen, then start washing from outside the bathroom. In each case the destination must be visible before the care animation starts. Each action has at least five distinct frames. The care animation takes priority over an ambient gag or a hunger cue.
3. **Play and return.** Complete one short round of an existing mini-game and return to the room. Keep the existing hunger gate, mood reward, and Back behavior. Use the existing save flow, restart, and resume the same resident and saved care progress.

Use the simulator for this walkthrough, including native-size playback. [TAM-30](https://linear.app/tamaos/issue/TAM-30) owns integration and the firmware build, asset footprint, and display checks. [TAM-36](https://linear.app/tamaos/issue/TAM-36) owns simulator acceptance and save recovery.

### Questionnaire decisions for this release

The questionnaire below is historical. Each group records the disposition of those questions for this release.

| Questions | Release decision |
| --- | --- |
| G01–G03, G32 | The first MVP succeeded by working as a playable toy. For this follow-up, preserve the working care, game, and save loop and improve animation across the roster. A player can stop after a glance or one care action. |
| G04–G05, G07–G08 | Retain the three care stats, current balance and hunger gate, and time progression while powered. Absence carries no penalty. Revisit balance and offline time later. |
| G06, G09 | Defer food variety, recipes, and scheduled sleep or time-of-day events. A sleepy pose can remain an ambient animation. |
| G10–G12, G14, G26 | Keep shared-home play and existing visit behavior. Finish the animation pass for all six residents. Defer natural visit timing, scene replay, and deeper resident-specific rules or relationship progression. |
| G13, G25, G31 | Show Sahur as expressive, domestic, and a little odd through nonverbal reactions. Use the existing visual direction and original household gags. Defer dialogue style, further references, and broader humor experiments. |
| G15–G18 | Finish the bedroom, kitchen, and bathroom. Keep the open-ended care loop. Defer room editing, placeable trophies, outside locations, and scheduled story events. |
| G19–G21 | Keep the current games and controls. A short existing round proves the loop. Defer new games and changes to individual games, difficulty, and records. |
| G22–G24, G27 | Keep mood as the existing gameplay reward. Defer currency, shop, wardrobe, new collectibles and secrets, and a collection journal. |
| G28–G29 | Retain the current save and navigation flows. In the simulator, use the existing three slots and title menu. Defer guest mode, export, and new control gestures. [Simulator saves](simulator-saves.md) |
| G30 | Keep the loop readable in silence. Defer audio. |

Networking is also deferred. The sticker and expanded odd reactions in [TAM-32](https://linear.app/tamaos/issue/TAM-32) are outside this release's walkthrough. The ambient gag uses the existing short-reaction direction.

## Game design questionnaire

This is the original questionnaire. The later decisions above take precedence. Shared housing, nonverbal communication, choosing ready-made furniture after MVP, open-ended play, and trophies have already been agreed.

1. **G01 ⭐** What should be central: caring for the pet, watching its odd behavior, collecting items, chasing high scores, or furnishing rooms?
2. **G02** What does the ideal first minute look like? Which action should players want to try immediately?
3. **G03** Should a session last 30 seconds, 3–5 minutes, or as long as the player feels like staying?
4. **G04 ⭐** Should care be entirely relaxed, or should low mood and hunger have consequences such as refusing to play or getting sleepy?
5. **G05** Are satiety and mood enough, or should the game add sleep, cleanliness, friendship, or boredom?
6. **G06** Should pets have different foods and favorite dishes? Is food free, cooked, or found?
7. **G07** Should the stats change at a different rate? How often during the day should the pet come to mind?
8. **G08** Should the game eventually account for time while the device is off if a reliable clock becomes available? What may change in that time?
9. **G09** Should there be sleep, waking, and day or night events? Should they follow the actual hour or the game state?
10. **G10 ⭐** Should other pets be available immediately, arrive during events, or unlock through achievements? Who should arrive next?
11. **G11** Should pets appear one at a time in a shared room, have separate rooms, or sometimes meet in pairs?
12. **G12** What should distinguish each pet: food, animations, personality, abilities, its own mini-game, or story?
13. **G13** What three traits define Sahur? Should his speech be brief, absurd, kind, or mildly sarcastic?
14. **G14** Should long-term play bring friendship, development, or new habits for the pet?
15. **G15 ⭐** Which two rooms should be developed first, and what should be obvious in each?
16. **G16** Should players be able to place furniture and hang trophies, or should objects have fixed positions and respond to player interaction?
17. **G17** Should there be places outside the home, such as the building entrance, a shop, a small street, or someone else's apartment?
18. **G18** Should there be a short overall story with daily events or an open sandbox?
19. **G19 ⭐** Which of the seven games matter most? Should one become the main game, and which could be simplified?
20. **G20** Should vibe coding be about funny commands, finding a bug, building a project against the clock, or a short sequence of tasks with its own story?
21. **G21** Should mini-games be easy and funny, offer difficulty levels, or have records and a serious challenge?
22. **G22** Should there be coins and a shop, or should actions and secrets unlock items directly?
23. **G23** Which rewards would be fun to collect: outfits, stickers, recipes, wallpaper, new rooms, or invitations from neighbors?
24. **G24** Should dialogue and decor hint at secrets, or should they remain genuinely rare chance discoveries?
25. **G25** Which humor fits: pure absurdity, memes, odd silent jump scares, or light horror? What is out of place?
26. **G26** Should random guests and events be rare or occur in almost every session? Should players be able to replay scenes?
27. **G27** Should there be a collection journal with discoveries and silhouettes of unknown items? What may it spoil?
28. **G28** Should there be multiple saves, a guest mode, or one personal home with progress export?
29. **G29** Should many actions be visible, or should some require a long press or a menu? Where should Back always work?
30. **G30** When sound is added, what matters most: soft clicks, short pet tunes, event sounds, or background themes?
31. **G31** Which other games, memes, shows, or toys set the right mood? Which elements should be original?
32. **G32 ⭐** What would make the next release feel successful: one very lively pet, a fully lived-in room, a new main game, or a combination?

## Original prototype sequence

These were the steps for the earlier prototype. The [next-release creative brief](#next-release-creative-brief) defines the current scope.

1. Prototype the bedroom with a large Sahur in an idle scene, hidden controls, a separate Care mode, and one autonomous antic.
2. Test the sequence “Sahur grumbles → feed → play a short game → return to the room” and check short-reaction priorities. Then add the bathroom and kitchen backgrounds and the first simple scenes.
3. Prototype a separate control to trigger a visit and unlock a resident. Then check the clothing format with one accessory and one pose. Introduce character groups as assets arrive.
4. Check changes to input, rules, and the save format against the [architecture](architecture.md) before implementation. Verify loading existing progress, rendering on Mac, cross-compilation, and resource use on ESP32-S3.
