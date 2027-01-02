# Where travel losses occur, and why not just scout less?

**Reject both shorter searches.** Reducing the time spent looking for an upgrade saved synthetic runners on the walk but sharply reduced the number who won the first badge. The diagnostic and the test answer different questions: where real games end, and what changing the stopping rule might cost in a simplified model.

## Real observation: 397,315 through 471,042

The [automatic approach review](../../tools/tas/src/bin/review-round/strategy/approach.rs) partitions the 4,548 confirmed faints after a lab win but before the first Forest trainer menu. The sample is 73,728 complete original assignments. Count a decision to attempt a catch whether or not the ball succeeded; the final reason, not the most recent choice, distinguishes a capture loss from a travel loss. Holds stay separate. Run `review-round strategy routes/blind/waves 458755` with the updated reviewer. The original published reports are unchanged.

|Last known phase|Faints|Of which capture or pivot|Holds|
|---|---:|---:|---:|
|No classified Forest choice, Route 1 sample walk|378|8|12|
|No classified Forest choice, other|1,470|8|297|
|Kept starter|79|4|14|
|Elective search, no target chosen|1,666|37|121|
|Elective search, target chosen|834|635|126|
|Mandatory search, no target chosen|67|0|96|
|Mandatory search, target chosen|52|33|50|
|Early field partner without the usual choice|2|0|9|

2,500 of 4,548 (55%) followed voluntary scouting. This does **not** mean 2,500 would have been saved by keeping the starter. The scouting group is disproportionately weak. A rescue throw after a denied Run can account for a capture loss even without an elective target. The remaining 1,848 without a classified choice or helper warrant a separate look at the early route before changing the starter policy again.

## Synthetic stopping test

Keep crossing-v1, candidate requirements, four-ball budget and medicine policy fixed. Only on elective searches, compare 160 steps against 80. Separately, stop after successfully escaping a non-target if below 75% HP instead of below 50%. Neither option lets a trapped player leave without escaping. The simulation allows the same Center detour at low health and includes its hazards. Carry each line through the first two trainers, the remaining Forest block, optional rival and locked Pewter battles. Compare the same starting runner and indexed synthetic encounters; this does not load a randomized game.

```
skim stop-smart STOCK.gba 49152 3072 2829180000
skim stop-shift STOCK.gba 49152 3072 2849180000
```

Only cases reaching the first point where the policy could change appear in that comparison. The others cancel exactly. The two tests can overlap; don't sum them. No earlier catch is possible in an exposed pair, so zero further catches in the stop arm is expected.

|Change and selector|Exposed|Catches given up|Survived travel|First two wins|Pewter|Boulder|Gains / losses|
|---|---:|---:|---:|---:|---:|---:|---:|
|80 steps, Smart|16,662|2,671|14,802 → 16,305|897 → 532|491 → 222|70 → 18|4 / 56|
|80 steps, shifted|16,596|2,606|14,435 → 16,093|887 → 576|504 → 265|58 → 12|2 / 48|
|75% HP, Smart|6,505|957|4,760 → 5,845|229 → 93|129 → 32|18 → 1|0 / 17|
|75% HP, shifted|7,043|957|4,842 → 6,110|229 → 115|130 → 50|16 → 1|0 / 15|

There were 30,689 and 31,973 synthetic scouts respectively. These are screening cases, not observed game rates. The simplified model lacks full status, traps, exact levels and the entire real walk. Its escape approximation caps odds rather than modeling rare late-attempt byte wrap. The next test should reduce exposure **without** giving up late catch opportunities: assess the initial trips, then consider how to return to the same search with a healthy runner, pricing the extra grass crossings and medicine.
