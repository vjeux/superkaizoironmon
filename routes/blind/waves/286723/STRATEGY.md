# Strategy review: incomplete observation window

[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: 73728 observed of 73728 assigned. Recent: 69632 observed of 73728 assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.

|Observed checkpoint|Earlier|Recent|Latest wave|
|---|---:|---:|---:|
|Draws|73728|69632|12288|
|Lab won|21022|19740|3510|
|First Forest trainer beaten|6303|5801|1039|
|First two beaten|2509|2356|412|
|Five Forest trainers beaten|1522|1473|263|
|Pewter gym menu|1374|1315|238|
|Boulder Badge|182|174|31|
|Route 25 menu|19|21|5|
|Celadon gym menu|2|1|0|

Latest wave: 147 holds, 1 no-starter records, 0 unavailable. Confirmed faints before the first win, after one and after two: [8777, 2327, 626].

**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Evaluate the keep/scout hypothesis in a fresh independent trial before any adoption.

**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.

## Incomplete Forest trial: 262147–299010

**No promotion.** 18432 assigned per arm; 2,048 per arm unavailable. Observed totals only, no replacement draws. The assigned difference in Boulder counts (scout minus control) could be anywhere from -2041 to 2055. See [loss record](../../FOREST-INTERRUPTION.md).

- Control: 16384 observed, 538 through two trainers, 35 Boulder, 7 Route 25, 183 holds. Among 697 observed marginal cases, 123 through two trainers, 9 Boulder.
- Scout more: 16384 observed, 530 through two trainers, 42 Boulder, 7 Route 25, 210 holds. Among 700 observed marginal cases, 103 through two trainers, 3 Boulder.
