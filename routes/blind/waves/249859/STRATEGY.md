# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 114691–188418. Recent: 188419–262146. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21036|20906|3447|-17.63|
|First Forest trainer beaten|6283|6290|1050|+0.95|
|First two beaten|2481|2581|424|+13.56|
|Five Forest trainers beaten|1472|1614|283|+19.26|
|Pewter gym menu|1298|1452|252|+20.89|
|Boulder Badge|188|195|31|+0.95|
|Route 25 menu|27|16|2|-1.49|
|Celadon gym menu|3|0|0|-0.41|

Original records only: extensions never add draws or replace original endpoints. Recent window: 841 holds and 26 no-starter records (earlier: 808 and 18). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52786 before the first win, 13829 after one and 3698 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6193|1458|133|
|Elective scout, including failed catches|11805|1073|59|
|Scout without keep offered|568|44|3|
|No classified choice|2340|6|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +7 badges, versus about 19.5 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 14.48% earlier vs 13.43% recent. Those are different survivors, not a controlled comparison.

Next experiment: **starter retention and scouting**: vary only the elective keep/scout decision near its cutoff; count failed scouts, travel deaths and missed catches against the assigned arm. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.
