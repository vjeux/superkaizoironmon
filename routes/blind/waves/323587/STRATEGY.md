# Strategy review: incomplete observation window

[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: 73728 observed of 73728 assigned. Recent: 68392 observed of 73728 assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.

|Observed checkpoint|Earlier|Recent|Latest wave|
|---|---:|---:|---:|
|Draws|73728|68392|12288|
|Lab won|20906|19368|3458|
|First Forest trainer beaten|6290|5712|1026|
|First two beaten|2581|2274|414|
|Five Forest trainers beaten|1614|1423|252|
|Pewter gym menu|1452|1263|222|
|Boulder Badge|195|174|34|
|Route 25 menu|16|30|5|
|Celadon gym menu|0|1|0|

Latest wave: 105 holds, 2 no-starter records, 0 unavailable. Confirmed faints before the first win, after one and after two: [8827, 2334, 609].

**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Evaluate the keep/scout hypothesis in a fresh independent trial before any adoption.

**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.

## Incomplete Forest trial: 262147–335874

**No promotion.** 36864 assigned per arm; 2,663 control and 2,673 scout assignments unavailable. Observed totals only, no replacement draws. The assigned difference in Boulder counts (scout minus control) could be anywhere from -2663 to 2673. See [loss record](../../FOREST-INTERRUPTION.md).

- Control: 34201 observed, 1166 through two trainers, 87 Boulder, 13 Route 25, 353 holds. Among 1467 observed marginal cases, 253 through two trainers, 12 Boulder.
- Scout more: 34191 observed, 1108 through two trainers, 87 Boulder, 17 Route 25, 413 holds. Among 1481 observed marginal cases, 220 through two trainers, 7 Boulder.
