# TAM-55 · Raise a Nookling

A Nookling begins as a dimpled egg in a shallow felt nest. Its juvenile form is a little folded bellows that puffs when pleased. A grown Nookling becomes either a **Quiltback**, with broad padded folds and a slow settling bounce, or a **Kitecrest**, with a springy ridge that lifts when it hops. Both continue the same care loop. One family and two silhouettes are enough for the first slice.

## First session

1. From New Game, select Raise a Nookling and an empty slot. Home shows the egg and its nest in the bedroom. At 30 seconds of active-slot powered time the shell rocks and a fold pokes out. Confirm on **Hatch** to meet the juvenile. The egg waits if the player leaves or powers off.
2. The juvenile curls toward an empty bowl. Home shows the bowl symbol and **Feed**. Turn to Care Close-up, then press to open its actions with Feed selected. Confirm starts the existing trip to the kitchen and feeding reaction. The bowl clears and the juvenile unfolds its collar, a permanent visual change within this run. The first feed teaches the loop and does not count toward the adult form.
3. Return to Home after care. A short existing **Reaction** round counts as Play when a later growth choice is available. The round keeps its normal controls and needs no winning score to count. Existing satiety, cleanliness, mood, room transitions and hunger gate still apply. Feeding remains available if hunger blocks play.

## Dial sketch · 240 × 320 portrait

| Area | Home | Care Close-up |
| --- | --- | --- |
| Top 36 px | Bedroom or current room | Care and the current request |
| Middle 208 px | Full room scene, nest or resident, one short reaction | Larger portrait, bowl cue and the three existing care indicators |
| Bottom 76 px | Focused view and next action, or Hatch when ready | Feed, Wash, Play, Back when the action list is open. A short growth cue replaces the list when it closes. |

Turn one detent left for Home or right for Care while the view selector has focus. Confirm opens the focused view action. In an open list, turn moves focus and Confirm selects. A visible Back row returns to view selection or the parent list. Keep the existing mapped Back input as a shortcut. One confirm button plus the dial covers raising and care navigation. Scripted reactions yield to input. The resting Home can hide its controls as it does today, with the first turn or press revealing them without starting a care action.

## Growth and recovery

Times below are playtest defaults. Count active-slot powered play across sessions, including while in a mini-game. Present milestone cues on return to a safe room or care view. Title and other slots do not advance this run. Power-off time and wall-clock adjustments add no elapsed time.

- At 10, 25 and 45 minutes, make up to three growth choices available in order. A choice opens only after the first feed. Show the player **Settle together** and **Play together**, with the settle and hop symbols that also appear in the juvenile's reaction. Completing the corresponding action records one choice: Wash in the bathroom for Settle or finish a Reaction round for Play. Repeat actions outside a choice still affect ordinary care.
- Only one choice is visible at a time. Completing a delayed choice makes the next due choice available after the player returns to Home or Care. Each choice takes a fresh action. An ignored request stays available and never casts a vote. Multiple due choices do not play a queue of animations.
- After at least 60 active minutes and three completed choices, the next safe return shows a growth preview using the winning symbol and a short reason such as **You often played together**. Confirm on **Grow** shows the adult silhouette and commits the adult outcome. Two or three Settle choices produce Quiltback. Two or three Play choices produce Kitecrest. Both remain available on a future explicitly started run.

A missed request can leave the juvenile briefly hungry or subdued. Feed, wash or play as needed to restore its ordinary needs. Recovery does not undo recorded choices, add a hidden penalty or force a form. Growth waits until the player completes all three choices, and an eligible adult reveal waits for confirmation.

## Storyboard checks

Use the same order and rules with a simulator-only test pace of 3 seconds to hatch, 10/25/45 seconds for choices and 60 seconds for adulthood. Advance elapsed time and finish the selected actions explicitly. For missed care at test pace, start the recovery step from a hungry fixture; the compressed milestone timing does not accelerate ordinary care decay. These are paper walkthroughs for this brief. TAM-56 owns the executable scenarios.

| Walkthrough | Inputs and expected result |
| --- | --- |
| Quiltback | Hatch, feed and see the collar open. At choices 1–3, Wash, Play, Wash. At or after 60 minutes, see the settle reason and confirm Quiltback. Return to ordinary care. |
| Kitecrest | Hatch and feed. At choices 1–3, Play, Wash, Play. See the play reason and confirm Kitecrest. Reopen the slot and see the same adult. |
| Missed care | Complete choice 1 with Wash. Leave choice 2 open until hunger blocks play, then power off and resume. Time off advances nothing. Feed, play for choice 2, then wash for choice 3 when due. Still reach Quiltback. No skipped choice and no duplicated vote. |
| Existing slot | Continue a migrated or current resident slot. Its resident, needs, unlocks, stickers and equipment survive. Start raising in a different empty slot and switch back. With no empty slot, cancel and retain all three saves. |

## Save compatibility and handoff

The first raising run starts in an empty slot under the existing three-slot model. Existing resident saves keep their current Continue flow and are never enrolled in raising. When all slots are occupied, return to slot selection. Anyone who wants to free a slot must use the existing explicit Manage Saves flow. A raising slot should resume the stage, confirmed choices, elapsed powered-time checkpoint and adult form from its last valid save. An interrupted write should recover a valid prior checkpoint. No duplicate choice or adult reward can result from replay. This describes player-visible behavior. Architecture must decide representation, migration, write boundaries, recovery and behavior when an older build encounters a raising save.

[TAM-56](https://linear.app/tamaos/issue/TAM-56) owns lifecycle, powered time, view navigation, save compatibility and simulator/cross-build evidence after architecture clearance. [TAM-43](https://linear.app/tamaos/issue/TAM-43) supplies the slot baseline and [TAM-51](https://linear.app/tamaos/issue/TAM-51) supplies existing save and journey evidence. [TAM-57](https://linear.app/tamaos/issue/TAM-57) owns later board acceptance. The visit, wardrobe and collection work in [TAM-11](https://linear.app/tamaos/issue/TAM-11) is independent.

Original art handoff is one bedroom nest, a rocking shell and hatch beat, a juvenile with folded/open collar and a bowl gesture, settle/play reactions and two adult silhouettes. Use the same silhouette and care cues at both scales. Review pose readability and timings at 240 × 320 before committing to production frames. Pacing and cue legibility are playtest questions. Release selection and any new runtime or save contract require their respective product and architecture decisions before implementation. Inheritance, networking, stores, extra worlds and roster expansion are outside this slice.
