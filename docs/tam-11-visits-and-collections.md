# TAM-11 · Doorstep visits, a scarf and a small collection

After the room-and-reaction release described in [TAM-7](https://linear.app/tamaos/issue/TAM-7), give the existing resident household a repeatable doorstep encounter. One wearable and two new paper keepsakes provide visible reasons to repeat familiar actions. The slice works with existing resident saves independently of Nookling raising.

## Natural visit

Finish a normal wash in the bathroom, then return to the bedroom. When the bedroom is idle and the visit cooldown has elapsed, a folded-paper envelope appears by the door. The lightweight **Door** action appears when controls are revealed. Turn to Door and confirm. The next still-locked resident in the current roster order appears in a short doorway scene. Confirm **Greet** to complete the encounter and unlock the resident, then return home. **Back** from the offer or scene returns to the bedroom without counting a greeting. Once all six residents are unlocked, the same offer rotates through the unlocked roster in stable order, skipping the active resident. Repeats have a visual greeting and confer no further resident unlocks.

- Playtest default is 10 minutes of active-slot powered time from slot open and after each completed greeting. Each session starts with this grace period. A wash before the interval completes may make one visit eligible. Show its cue once the interval has elapsed and the player is in a safe bedroom. One offer can be held at a time. Further washes create no backlog. Leaving the room hides the offer until the player is back in a safe bedroom.
- Keep an offer pending through care cues, room transitions and games. It draws no attention during care, games, menus, save warnings or foreground reactions. An idle gag yields to ordinary input. The player chooses when to greet, and can dismiss an offer via **Later**. Dismissal clears the pending offer and a fresh wash can qualify after the same 10-minute cooldown.
- A reset or slot switch drops the transient invitation and restarts the grace interval on slot open. An acknowledged resident unlock persists with that slot. Wall-clock time, powering off and activity in other slots cannot generate a visit. Keep the explicit simulator visit route for diagnostics. A diagnostic visit never creates a natural-visit offer or qualifies for the scarf.

Use an original envelope, doorway beat and gesture. Use the existing resident roster, identities and slots for compatibility. No new roster art or character identity is required for this slice.

## One wardrobe accessory

**Patch Scarf** is a short diagonal two-tone fold with one square stitch. The first confirmed natural greeting in the slot after Wardrobe is available grants it once. Choose **Wardrobe → Patch Scarf → Wear or Remove** using turn plus Confirm and a visible Back row. It is off by default. Ownership belongs to the slot. Choose Wear on a supported active resident. The scarf follows that resident, remaining owned when removed. The wearer can be reassigned with an explicit Wear selection on another resident, without disturbing that resident's legacy hat. One scarf can be worn in a slot at a time.

| Pose | Scarf behavior |
| --- | --- |
| Bedroom idle and hunger cue | Front neck anchor. Keep the mouth and care cue clear. |
| Feeding | Shift the fold away from the mouth along the neck/shoulder anchor. Keep the bite readable. |
| Washing | Draw at the shoulder behind the hand and water. |
| Doorway greeting | Show on the supported wearer only. A guest without fitted art uses the base pose. |

Use the same silhouette and two tones in all fitted poses. Where an anchor is missing or the fold obscures the face, omit the scarf for that frame and restore it on the next supported pose. Fit the proof on the default resident first. Expose Wear only for residents whose required poses have been fitted and reviewed. Existing hats remain available.

## A bounded collection

Add two keepsakes and keep the existing legacy reward entries and equipment intact. Each new trigger is action-based and grants one permanent unlock per slot. **Keepsakes** is a read-only list opened from the ordinary room menu, with a visible Back row. No separate journal in this release. The list provides a place to reread the single hint, view discovered items and see newly found marks without imposing a completion count. The current build keeps legacy sticker flags; it has no sticker list.

| Entry | Visibility before discovery | Grant |
| --- | --- | --- |
| Legacy sticker flags | No new list rows for legacy flags in this slice. | Carry forward prior unlocks and preserve existing behavior. |
| **Clean Fold** | Hinted with a gray silhouette and **A good rinse leaves a neat fold.** | Finish a wash. |
| **First Catch** | Hidden until earned. No empty row or completion counter gives it away. | Finish an existing Catch round with at least one successful catch. A win is unnecessary. |

Show the paper mark once on discovery, then list it as found. Repeats never add a duplicate or spend a prior reward. Missing a game or backing out of a scene leaves each trigger available. There is no calendar, currency, shop, placement editor or journal history. Clean Fold and First Catch work without the scarf or visits.

## Progression walkthrough

| Starting point and action | Observable result |
| --- | --- |
| Wash, return while visit is due, then immediately start Care or a game | Care or game gets focus. Door is available on returning to an idle bedroom. Decline with Later, then qualify again after cooldown and a new wash. |
| Greet a locked resident, equip the scarf, and greet again after all residents are unlocked | The real visit unlocks the correct resident and grants one scarf. Later visits and the diagnostic path grant no extra scarf. Test idle, feeding, wash and greeting poses at native size, plus the missing-anchor fallback. |
| Wash twice, then finish a Catch round with zero catches and subsequently one catch | One Clean Fold. First Catch stays hidden through the zero-catch round, appears after one catch, and stays unique on repeat. Both routes remain open after leaving the room, powering off, or backing out. |
| Reopen a legacy or current slot and switch slots after earning rewards | Legacy roster unlocks, needs, stickers and equipment survive. New ownership, discoveries and scarf assignment belong to the earning slot and recover from its last valid checkpoint. Other slots remain independent. |

These are progression-map walkthroughs, not executed runtime tests. Architecture must decide how to represent new ownership and cooldown, version and migrate saves, and write durable unlocks safely. A saved resident discovered by any valid existing route remains discovered. A legacy save starts with no new rewards and can earn all three without revisiting a locked resident. A corrupt or unsupported slot follows the existing recovery and explicit confirmation behavior.

## Ownership and open decisions

[TAM-31](https://linear.app/tamaos/issue/TAM-31) owns natural-visit eligibility, cooldown, safe presentation, resident unlocks and the one scarf. It depends on this brief and the resident pose set in [TAM-9](https://linear.app/tamaos/issue/TAM-9). [TAM-37](https://linear.app/tamaos/issue/TAM-37) owns the two keepsakes, visibility rules and small list, with the journal deferred. Its triggers use existing care and play, so it can ship independently of TAM-31. [TAM-56](https://linear.app/tamaos/issue/TAM-56) owns raising and supplies no trigger, item or persistence contract for this brief.

TAM-31 can deliver the natural visit first. Its offer, cooldown and repeat-visitor position can be session state. Greeting can reuse the existing resident unlock and its save checkpoint. The visits-only increment ends when a naturally greeted resident is still unlocked after Continue. The scarf remains reachable on the next natural greeting once Wardrobe is available, even in a fully unlocked household.

Before the scarf or keepsakes are implemented, decide whether the snapshot version must change, where durable ownership and the scarf wearer belong, how every supported legacy input and older reader behaves, and which actions must commit together at one checkpoint. A shared version sequence can be coordinated across issues while the product slices stay independent.

Choose release placement separately from TAM-7. The 10-minute interval, Door cue and scarf fit are playtest defaults. Validate that all required fitted poses remain readable and decide whether to fit more than the default resident before release. Architecture clearance for navigation, powered timing and save compatibility remains pending for each implementation issue.
