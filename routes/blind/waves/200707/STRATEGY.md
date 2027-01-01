# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 65539–139266. Recent: 139267–212994. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|20967|21101|3599|+18.17|
|First Forest trainer beaten|6145|6357|1103|+28.75|
|First two beaten|2361|2540|456|+24.28|
|Five Forest trainers beaten|1455|1524|299|+9.36|
|Pewter gym menu|1288|1369|275|+10.99|
|Boulder Badge|201|190|38|-1.49|
|Route 25 menu|35|22|4|-1.76|
|Celadon gym menu|1|3|0|+0.27|

Original records only: extensions never add draws or replace original endpoints. Recent window: 823 holds and 22 no-starter records (earlier: 827 and 24). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52591 before the first win, 13980 after one and 3800 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6305|1434|122|
|Elective scout, including failed catches|12025|1050|65|
|Scout without keep offered|571|47|3|
|No classified choice|2200|9|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: -11 badges, versus about 19.7 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 15.61% earlier vs 13.88% recent. Those are different survivors, not a controlled comparison.

Next experiment: **getting stronger runners through Pewter**: more gym arrivals did not yield more badges. Compare marginal elective keeps versus scouts through Brock, not just the first two Forest wins. If that fails, test conserving resources across the two Pewter battles. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.
