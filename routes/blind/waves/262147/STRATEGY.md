# Strategy review: incomplete observation window

[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: 73728 observed of 73728 assigned. Recent: 69632 observed of 73728 assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.

|Observed checkpoint|Earlier|Recent|Latest wave|
|---|---:|---:|---:|
|Draws|73728|69632|8192|
|Lab won|21028|19723|2315|
|First Forest trainer beaten|6280|5915|676|
|First two beaten|2489|2414|259|
|Five Forest trainers beaten|1472|1522|172|
|Pewter gym menu|1308|1363|151|
|Boulder Badge|181|176|18|
|Route 25 menu|21|18|5|
|Celadon gym menu|3|0|0|

Latest wave: 107 holds, 1 no-starter records, 4096 unavailable. Confirmed faints before the first win, after one and after two: [5873, 1538, 415].

**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Evaluate the keep/scout hypothesis in a fresh independent trial before any adoption.

**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.

## Incomplete Forest trial: 262147–274434

**No promotion.** 6144 assigned per arm; 2,048 per arm unavailable. Observed totals only, no replacement draws. The assigned difference in Boulder counts (scout minus control) could be anywhere from -2042 to 2054. See [loss record](../../FOREST-INTERRUPTION.md).

- Control: 4096 observed, 127 through two trainers, 6 Boulder, 2 Route 25, 52 holds. Among 172 observed marginal cases, 25 through two trainers, 0 Boulder.
- Scout more: 4096 observed, 132 through two trainers, 12 Boulder, 3 Route 25, 55 holds. Among 175 observed marginal cases, 21 through two trainers, 2 Boulder.
