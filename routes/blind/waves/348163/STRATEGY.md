# Strategy review: incomplete observation window

[Worker loss](../../FOREST-INTERRUPTION.md) prevents a valid full-window comparison. Earlier: 69632 observed of 73728 assigned. Recent: 72488 observed of 73728 assigned. Counts below exclude unavailable outcomes. No per-draw improvement or regression inferred.

|Observed checkpoint|Earlier|Recent|Latest wave|
|---|---:|---:|---:|
|Draws|69632|72488|12288|
|Lab won|19659|20559|3586|
|First Forest trainer beaten|5805|6193|1083|
|First two beaten|2355|2524|436|
|Five Forest trainers beaten|1472|1568|258|
|Pewter gym menu|1312|1391|230|
|Boulder Badge|166|201|26|
|Route 25 menu|18|28|2|
|Celadon gym menu|1|0|0|

Latest wave: 139 holds, 1 no-starter records, 0 unavailable. Confirmed faints before the first win, after one and after two: [8699, 2379, 645].

**Review priority:** retain verified evidence as individual games finish. Complete the preassigned draws without replacements. Evaluate the keep/scout hypothesis in a fresh independent trial before any adoption.

**Design check:** [the pre-trial analysis](../../FOREST-DESIGN.md) found that only 4.43% of assignments could change near the cutoff. Another trial of the same size would have little sensitivity. Before testing a new policy, measure how often its first different decision is available, project the number of observable badge events, and count all outcomes from that point. A fourth-throw change alone reaches only 1.18% of historical starts. Prioritize a broader decision, such as the first trainer battle, and verify that a change survives through Brock rather than selecting on opening wins.
