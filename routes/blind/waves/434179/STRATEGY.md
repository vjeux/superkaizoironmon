# Strategy review: incomplete observation window

[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: 72488 observed of 73728 assigned. Recent: 73728 observed of 73728 assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.

|Observed checkpoint|Earlier|Recent|Latest wave|
|---|---:|---:|---:|
|Draws|72488|73728|12288|
|Lab won|20555|21050|3493|
|First Forest trainer beaten|6194|6288|1063|
|First two beaten|2513|2591|430|
|Five Forest trainers beaten|1545|1621|281|
|Pewter gym menu|1363|1433|249|
|Boulder Badge|208|177|39|
|Route 25 menu|27|29|7|
|Celadon gym menu|0|1|1|

Latest wave: 130 holds, 4 no-starter records, 0 unavailable. Confirmed faints before the first win, after one and after two: [8790, 2308, 630].

**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Keep the original scouting rule. The interrupted study did not justify changing it.

**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5262|4544|0|0|0|718|
|No move forecast|11|2|0|0|0|9|
|One, below 80%|323|268|44|9|0|13|
|One, 80%+|162|79|79|29|0|6|
|Multiple, below 80%|7986|6140|1827|625|28|29|
|Multiple, 80%+|7306|2961|4338|1928|149|31|

Multiple scored moves at entry: 15292/73728 observed starts (20.74%). Among confirmed faints after the lab but before the first trainer win, 9101 had that opportunity and 4893 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.
