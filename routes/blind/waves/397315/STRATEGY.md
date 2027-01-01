# Strategy review: incomplete observation window

[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: 68392 observed of 73728 assigned. Recent: 73728 observed of 73728 assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.

|Observed checkpoint|Earlier|Recent|Latest wave|
|---|---:|---:|---:|
|Draws|68392|73728|12288|
|Lab won|19368|21165|3549|
|First Forest trainer beaten|5712|6365|1057|
|First two beaten|2274|2630|435|
|Five Forest trainers beaten|1423|1642|282|
|Pewter gym menu|1263|1454|244|
|Boulder Badge|174|199|33|
|Route 25 menu|30|28|5|
|Celadon gym menu|1|0|0|

Latest wave: 139 holds, 4 no-starter records, 0 unavailable. Confirmed faints before the first win, after one and after two: [8733, 2366, 618].

**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Keep the original scouting rule. The interrupted study did not justify changing it.

**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5227|4550|0|0|0|677|
|No move forecast|11|5|0|0|0|6|
|One, below 80%|341|275|54|10|0|14|
|One, 80%+|146|71|72|24|0|6|
|Multiple, below 80%|8032|6146|1870|623|27|26|
|Multiple, 80%+|7408|3034|4369|1973|172|39|

Multiple scored moves at entry: 15440/73728 observed starts (20.94%). Among confirmed faints after the lab but before the first trainer win, 9180 had that opportunity and 4901 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.
