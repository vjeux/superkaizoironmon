# Strategy review: incomplete observation window

[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: 69632 observed of 73728 assigned. Recent: 72488 observed of 73728 assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.

|Observed checkpoint|Earlier|Recent|Latest wave|
|---|---:|---:|---:|
|Draws|69632|72488|12288|
|Lab won|19749|20617|3518|
|First Forest trainer beaten|5834|6210|1071|
|First two beaten|2338|2545|452|
|Five Forest trainers beaten|1477|1569|289|
|Pewter gym menu|1313|1393|261|
|Boulder Badge|169|205|32|
|Route 25 menu|24|26|6|
|Celadon gym menu|1|0|0|

Latest wave: 140 holds, 4 no-starter records, 0 unavailable. Confirmed faints before the first win, after one and after two: [8762, 2316, 617].

**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Keep the original scouting rule. The interrupted study did not justify changing it.

**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5189|4544|0|0|0|645|
|No move forecast|10|4|0|0|0|6|
|One, below 80%|335|276|48|13|0|11|
|One, 80%+|123|61|60|20|0|5|
|Multiple, below 80%|7750|5901|1838|620|27|17|
|Multiple, 80%+|7210|2942|4264|1892|178|36|

Multiple scored moves at entry: 14960/72488 observed starts (20.64%). Among confirmed faints after the lab but before the first trainer win, 8843 had that opportunity and 4885 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.
