# Strategy review: incomplete observation window

[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: 73728 observed of 73728 assigned. Recent: 69632 observed of 73728 assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.

|Observed checkpoint|Earlier|Recent|Latest wave|
|---|---:|---:|---:|
|Draws|73728|69632|12288|
|Lab won|21011|19749|3456|
|First Forest trainer beaten|6279|5834|1055|
|First two beaten|2534|2338|420|
|Five Forest trainers beaten|1539|1477|265|
|Pewter gym menu|1393|1313|231|
|Boulder Badge|187|169|35|
|Route 25 menu|19|24|7|
|Celadon gym menu|1|1|0|

Latest wave: 150 holds, 3 no-starter records, 0 unavailable. Confirmed faints before the first win, after one and after two: [8827, 2258, 635].

**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Evaluate the keep/scout hypothesis in a fresh independent trial before any adoption.

**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.

## Incomplete Forest trial: 262147–311298

**No promotion.** 24576 assigned per arm; 2,048 per arm unavailable. Observed totals only, no replacement draws. The assigned difference in Boulder counts (scout minus control) could be anywhere from -2038 to 2058. See [loss record](../../FOREST-INTERRUPTION.md).

- Control: 22528 observed, 754 through two trainers, 51 Boulder, 9 Route 25, 256 holds. Among 967 observed marginal cases, 176 through two trainers, 10 Boulder.
- Scout more: 22528 observed, 734 through two trainers, 61 Boulder, 12 Route 25, 287 holds. Among 962 observed marginal cases, 134 through two trainers, 6 Boulder.
