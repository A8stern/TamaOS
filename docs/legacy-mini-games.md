# Legacy mini-games

Rhythm, Recipe, Delivery, and Sneak are four of the seven legacy entries in the compiled-in catalog. They are outside the 100-game expansion. The original implementation tickets use the working titles Beat the Rhythm, Chef Sahur, Night Delivery, and Don't Wake the Bear, respectively. Delivery appears as Paper Plane in the English README.

## Shared rules

- From the resident's room, open the action menu, select Games, rotate to a game, and confirm. Satiety must be above 20. Rotation, Confirm, and Back are the shared semantic controls. The Mac simulator maps them to Left/Right, Enter, and Escape.
- Round timers use elapsed milliseconds. Pet time continues for all unlocked residents during play and during results. The fixed-size round state belongs to the portable UI and is discarded on exit. All four games are silent and use the 240 × 320 screen for their cues.
- The result shows victory or loss and a numeric score. The shared result returns to the same resident and room automatically after three seconds. Confirm or Back dismisses it early. During an active round, Back returns to that room immediately without a result or reward. To replay, open Games and select the game again. Each start resets round progress.
- Completion awards the active resident 15 mood for a win, 5 for a loss with a positive score, or 0 for a zero-score loss. Mood is capped at 100. The mood award happens once when the result is created. The first completed mini-game in a save also awards the “IT LAUNCHED” sticker, including a loss. The sticker appears on that result. Dismissing a result gives no further reward.

## Rhythm — TAM-33

Tap Confirm on the visual beat. There are eight 750 ms beats over six seconds. In each beat, phases 540 through 749 ms accept a hit. The first Confirm in each beat uses the attempt, even before the window. Hits score one point each. Score 4 or higher to win. Rotation has no effect during the round.

The progress bar fills across each beat. The status panel changes from “Wait” to “Press” during the window, and the score is always visible. The panel still says “Press” on a beat spent by an early input. The smallest correction is to show a distinct spent-beat cue while preserving the one-attempt rule. Round state is an elapsed clock, an eight-bit attempt mask, and a score. The playable slice is one visual rhythm at a fixed tempo. Music, audio cues, and a chart engine are outside this design.

## Recipe — TAM-34

Memorize the order of cheese, onion, and rice during a 1.6 s preview. Then rotate through the three named rows and confirm one ingredient at a time. Each answer resets the selection to cheese. Three answers finish the round, with one point for each correct position and a win at 3. Wrong answers consume their position and do not end the round early. The answer phase has no timer.

The preview shows the three labels in order. The answer screen shows the step number and the selected row's fill. Ingredient names distinguish the options, but selection itself is encoded only by the fill. Add a visible pointer or outline to the active row to meet the non-color criterion. Round state is fixed-size. The starting offset is the game's elapsed clock modulo three at entry. The three permutations are cheese–rice–onion, onion–cheese–rice, and rice–onion–cheese. Replay can repeat a recipe if it starts at the same clock offset. The playable slice is a single three-item memory challenge. Inventory, crafting, free-form recipes, extra difficulty levels, and a deadline for answers are outside this design.

## Delivery — TAM-35

Steer the paper plane out of the falling obstacle's lane. Rotate left or right to move immediately, wrapping across five lanes. The plane starts in the centre. Eight obstacles pass in 7.2 s, one every 900 ms. At each interval boundary, the obstacle scores a collision if its lane matches the plane's lane. The result score is 8 minus collisions. Zero or one collision wins. Confirm has no effect during the round.

Four dividers mark the lanes, an exclamation mark identifies the obstacle, and the plane has its own shape. The live counter starts at eight and counts down only on collision. The clock drives the obstacle's vertical position and its deterministic lane sequence. At most one obstacle is active. The renderer recomposes the old and new obstacle and plane bounds and refreshes the score when needed. The playable slice is one fixed eight-obstacle course. Scrolling levels, cargo mechanics, a night scene, and dynamic loading are outside this design.

## Sneak — TAM-38

Take four quiet steps while the bear sleeps. Confirm during the safe first 750 ms of a 1.3 s cycle. A second safe press in the same cycle gives no additional step. Confirm at phases 750 through 1,299 ms to get caught immediately. The fourth quiet step wins, and reaching eight seconds without four steps loses. The score is the number of quiet steps. Rotation has no effect during the round.

The bear's eyes, background fill, and the words “Asleep” and “Watching” mark the two phases. Four boxes show quiet-step progress. The clock, step count, and last-step cycle are the entire round state. Timing is fixed on each replay. The playable slice is four successful reads of the sleep cue. Randomized patterns, additional action types, and narrative or AI frameworks are outside this design.

## Host walkthroughs

Run `make ci` at the repository root. The current Rust tests cover round outcomes, reward application, and full-frame versus incremental rendering, including Delivery motion and result transitions. For manual simulation or [scripted ticks](macos-test-runner.md), start each row from a fresh resident with no elapsed time unless specified. Times are measured from entry into the round. The numbers after “score” are the expected result display.

| Game | Normal play and replay | Failure and boundary |
| --- | --- | --- |
| Rhythm | Confirm at 540, 1,290, 2,040, and 2,790 ms. Reach 6,000 ms for a win, score 4. Replay and use the same timing. | Confirm at 539 and 540 ms in the same beat, then hit the next three beats. Reach 6,000 ms for a loss, score 3. With no valid hit, score 0. |
| Recipe | At 1,599 ms, rotation and Confirm have no effect. Advance to 1,600 ms. For a clock-zero start, confirm cheese, rotate left and confirm rice, then rotate right and confirm onion. Win, score 3. Replay with a clock offset of 1 ms modulo 3 to get onion–cheese–rice. | Confirm cheese three times after the preview for a loss, score 1. A long pause after the preview leaves the answer phase open and advances pet time. |
| Delivery | At the start, rotate left twice and stay in the leftmost lane. Win, score 7 at 7,200 ms. Eight 900 ms ticks give the same result as one 7,200 ms tick with the lane held fixed. Repeat the same route on replay. | Stay in the centre for a loss, score 6. The game is still active at 7,199 ms. Rotating left from the leftmost lane wraps right and rotating right reverses the wrap. |
| Sneak | Confirm at 0, 1,300, 2,600, and 3,900 ms to win, score 4. Replay with the same timing. Repeated presses in the first safe phase count once. | Confirm at 749 ms for one step, then at 750 ms to get caught with score 1. With no input, lose at 8,000 ms with score 0. |

For each row, use Back during play and verify return to the same room without a mood award. Start again, win, and verify that the result remains at 2,999 ms and returns to the same room at 3,000 ms. On a subsequent result, Confirm or Back returns early. At a starting mood of 80, the win yields 95 both before and after dismissal. Start any game after advancing a fresh session to 899,999 ms, then tick 1 ms in play. Satiety changes from 80 to 78, and mood and cleanliness from 80 to 79, before the game finishes.

If implementation order were needed for the original brief, start with Rhythm (one timed control), then Sneak (the same timed input plus distinct phases and progress), Recipe (preview and selection), and Delivery (movement and dirty-region coverage). All four already exist. The walkthroughs cover host behavior. Device timing, frame time, and native-screen readability remain separate acceptance evidence.

The rules are implemented in [game.rs](../crates/tama-ui/src/game.rs) and their visuals in [art.rs](../crates/tama-ui/src/art.rs).
