# Strategy review: incomplete observation window

[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: 73728 observed of 73728 assigned. Recent: 68392 observed of 73728 assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.

|Observed checkpoint|Earlier|Recent|Latest wave|
|---|---:|---:|---:|
|Draws|73728|68392|11048|
|Lab won|20948|19357|3094|
|First Forest trainer beaten|6245|5736|923|
|First two beaten|2542|2284|372|
|Five Forest trainers beaten|1556|1454|222|
|Pewter gym menu|1406|1293|197|
|Boulder Badge|198|171|28|
|Route 25 menu|18|27|4|
|Celadon gym menu|1|1|0|

Latest wave: 118 holds, 5 no-starter records, 1240 unavailable. Confirmed faints before the first win, after one and after two: [7948, 2058, 550].

**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Evaluate the keep/scout hypothesis in a fresh independent trial before any adoption.

**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.

## Incomplete Forest trial: 262147–323586

**No promotion.** 30720 assigned per arm; 2,663 control and 2,673 scout assignments unavailable. Observed totals only, no replacement draws. The assigned difference in Boulder counts (scout minus control) could be anywhere from -2655 to 2681. See [loss record](../../FOREST-INTERRUPTION.md).

- Control: 28057 observed, 942 through two trainers, 66 Boulder, 10 Route 25, 313 holds. Among 1211 observed marginal cases, 210 through two trainers, 12 Boulder.
- Scout more: 28047 observed, 918 through two trainers, 74 Boulder, 15 Route 25, 348 holds. Among 1203 observed marginal cases, 179 through two trainers, 6 Boulder.
