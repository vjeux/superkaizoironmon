# How much should the player pay to carry HP into the next fight?

**Keep the current scoring.** A larger health penalty changed roughly one quarter of the synthetic runners' opening battles. Neither opponent model produced more Boulder Badges. The small paired differences do not establish that the change is harmful, either.

## What changed

The current planner prices the result of a duel, including HP, PP, stat changes, recharge and medicine. In a trainer battle a new opponent can arrive before a Center trip is possible. In [this probe](../../tools/tas/src/school/route/reflex/crossing/badge/carry.rs), discount a projected knockout by the fraction of HP missing times 4,800 when one opponent remains, or 6,400 when two remain. These weights are a deliberately strong sensitivity test, not fitted odds. The discount is zero at full health or on the final opponent. Apply it only during the first two Forest trainers, and keep medicine eligibility, stat boosts and search budgets identical. The live controller has this flag off.

Count every synthetic starting scenario, including travel deaths. Both sides make the original keep/scout choice and share its outcome. A pair uses the same synthetic enemies and turn-indexed draws for both opening policies. Log the sequence of chosen actions, not just final HP. If both sequences are identical, check that the terminal score of the opening, HP, PP and medicine agree before using the same continuation. Otherwise, continue each survivor separately under the unchanged policy through the rest of the Forest, the optional rival and Pewter. Nothing reads a randomized game or replays a real decision differently.

## Paired results

Control → extra HP weight. Two separate sets of 32,768 synthetic starts, 3,072 simulations per decision. The first faces a partial Smart selector, the second a shifted attack selector and move mix. Run from the private stock reference:

```
skim forest-carry-smart STOCK.gba 32768 3072 2574180000
skim forest-carry-shift STOCK.gba 32768 3072 2594180000
```

|Checkpoint|Smart|Shifted|
|---|---:|---:|
|Reached the opening battle|29,167|28,339|
|Changed at least one choice|7,048|6,798|
|First trainer cleared|10,100 → 10,095|9,726 → 9,695|
|First two cleared|3,588 → 3,609|3,496 → 3,486|
|First two cleared with Potion|2,062 → 2,068|1,913 → 1,906|
|Reached gym|2,258 → 2,263|2,216 → 2,209|
|Boulder Badge|383 → 380|309 → 307|
|Badge gains / losses|8 / 11|5 / 7|

Only 19 and 12 pairs respectively changed the badge outcome. Judging the first selector only on the first two trainers would have favored the change. The downstream result does not. More search on this one weight is not justified. The synthetic model has simplified XP, status, opposing move sets, move learning and travel, so these are diagnostics, not estimates of real victory probabilities. The next useful comparison should test a different mechanism rather than retune this penalty on these cases.
