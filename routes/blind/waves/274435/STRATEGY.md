# Strategy review: incomplete observation window

[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: 73728 observed of 73728 assigned. Recent: 69632 observed of 73728 assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.

|Observed checkpoint|Earlier|Recent|Latest wave|
|---|---:|---:|---:|
|Draws|73728|69632|12288|
|Lab won|21101|19659|3535|
|First Forest trainer beaten|6357|5805|993|
|First two beaten|2540|2355|397|
|Five Forest trainers beaten|1524|1472|249|
|Pewter gym menu|1369|1312|224|
|Boulder Badge|190|166|28|
|Route 25 menu|22|18|4|
|Celadon gym menu|3|1|1|

Latest wave: 139 holds, 3 no-starter records, 0 unavailable. Confirmed faints before the first win, after one and after two: [8749, 2409, 594].

**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Evaluate the keep/scout hypothesis in a fresh independent trial before any adoption.

**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.

## Incomplete Forest trial: 262147–286722

**No promotion.** 12288 assigned per arm; 2,048 per arm unavailable. Observed totals only, no replacement draws. The assigned difference in Boulder counts (scout minus control) could be anywhere from -2044 to 2052. See [loss record](../../FOREST-INTERRUPTION.md).

- Control: 10240 observed, 328 through two trainers, 21 Boulder, 5 Route 25, 116 holds. Among 434 observed marginal cases, 73 through two trainers, 4 Boulder.
- Scout more: 10240 observed, 328 through two trainers, 25 Boulder, 4 Route 25, 130 holds. Among 438 observed marginal cases, 64 through two trainers, 2 Boulder.
