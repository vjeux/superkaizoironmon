# Strategy review: incomplete observation window

[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: 69632 observed of 73728 assigned. Recent: 72488 observed of 73728 assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.

|Observed checkpoint|Earlier|Recent|Latest wave|
|---|---:|---:|---:|
|Draws|69632|72488|12288|
|Lab won|19723|20508|3455|
|First Forest trainer beaten|5915|6103|1067|
|First two beaten|2414|2485|470|
|Five Forest trainers beaten|1522|1559|308|
|Pewter gym menu|1363|1385|273|
|Boulder Badge|176|203|47|
|Route 25 menu|18|30|5|
|Celadon gym menu|0|1|0|

Latest wave: 124 holds, 2 no-starter records, 0 unavailable. Confirmed faints before the first win, after one and after two: [8829, 2270, 596].

**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Evaluate the keep/scout hypothesis in a fresh independent trial before any adoption.

**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.
