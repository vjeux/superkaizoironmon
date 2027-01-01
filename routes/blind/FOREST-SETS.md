# Varying the move sets, not the number of rollouts

The ordinary search assigns one hypothetical enemy move set to each of 48 hypothetical stat spreads. Even thousands of simulations revisit those same pairings. Does relying less on any particular pairing improve the decisions of the first two Forest battles?

The [offline challenger](../../tools/tas/src/player/tree.rs) cycles through eight move-set draws per spread, preserving the original set as the first of the eight. Retain already observed moves, the same 48 spreads in each block, the same total rollout budget and prior, the same action-independent draws for each root choice and the same move set throughout a rollout. Use only the clean public stock move catalog and player observations. This has no connection to cartridge randomness.

The [paired harness](../../tools/tas/src/school/route/reflex/crossing/badge/carry.rs) changes this factor only. In particular, the stronger [HP penalty](FOREST-CARRY.md) stays off. As before, count failed travel, use matching synthetic dice, and play the same policy after the first two trainers. The diagnostic bands are set by the *control's* first menu, never the challenger's: fewer than two scored moves, or multiple scored moves with a best immediate duel score below or at least 80%. See [historical exposure](FOREST-OPENING.md). These are not actual win probabilities. The badge count includes all starting scenarios, not just those that reach the menu.

## Exploration

```
skim forest-sets-smart STOCK.gba 32768 3072 2617180000
skim forest-sets-shift STOCK.gba 32768 3072 2637180000
```

|Metric|Smart|Shifted|
|---|---:|---:|
|Reached first battle|29,181|28,274|
|Changed a choice|10,938|10,708|
|First trainer|9,999 → 10,011|9,687 → 9,631|
|First two|3,542 → 3,564|3,515 → 3,509|
|First two with Potion|2,070 → 2,102|1,906 → 1,908|
|Gym|2,236 → 2,250|2,207 → 2,202|
|Boulder|319 → 324|303 → 305|
|Gains / losses|15 / 10|10 / 8|
|Boulder, below 80%|21 → 20|16 → 14|
|Boulder, at least 80%|297 → 303|286 → 290|
|Boulder, fewer than two|1 → 1|1 → 1|

Both tiny positive differences came from the stronger opening group. Neither is conclusive. The challenger did not improve the weaker group in this screen, and the two-trainer result changed sign under the second evaluator. Do not adopt or restrict to a favorable subgroup based on these results. Check fresh pairs at the deployed search budget, still offline and with no change to the live policy:

```
skim forest-sets-smart STOCK.gba 98304 12288 2677180000
skim forest-sets-shift STOCK.gba 98304 12288 2697180000
```

## Fresh full-budget comparison

|Metric|Smart|Shifted|
|---|---:|---:|
|Reached first battle|87,534|84,837|
|Changed at least one choice|28,661|27,892|
|First trainer|30,393 → 30,401|29,262 → 29,156|
|First two|10,865 → 10,957|10,774 → 10,806|
|First two with Potion|6,160 → 6,235|5,993 → 5,955|
|Gym|6,843 → 6,910|6,723 → 6,727|
|Boulder|1,072 → 1,078|1,002 → 1,016|
|Gains / losses|29 / 23|38 / 24|
|Boulder, below 80%|62 → 64 (+3/−1)|49 → 47 (+1/−3)|
|Boulder, at least 80%|1,008 → 1,012 (+26/−22)|949 → 965 (+37/−21)|
|Boulder, fewer than two|2 → 2|4 → 4|

Both selectors again yielded a small positive badge difference. Only 52 and 62 pairs respectively disagreed on the badge. Under a symmetric sign reference the differences of six and fourteen are about 0.83 and 1.78 standard deviations (difference divided by the square root of discordant pairs). The absolute changes were about **0.006 and 0.014 percentage points per synthetic start**, not per real draw. Neither supports a confident change by itself. The shifted case lost first-trainer clears and clears carrying a Potion despite the higher badge total. Do not promote. The weaker opening group still disagreed across evaluators. Simply breaking the spurious pairing of stat spreads and guessed move sets does not address the main losses on the approach or the limitations of the move catalog and battle model.
