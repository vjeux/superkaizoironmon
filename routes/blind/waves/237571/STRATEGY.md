# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 102403–176130. Recent: 176131–249858. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21041|20948|3486|-12.61|
|First Forest trainer beaten|6346|6245|1021|-13.70|
|First two beaten|2510|2542|426|+4.34|
|Five Forest trainers beaten|1481|1556|245|+10.17|
|Pewter gym menu|1306|1406|217|+13.56|
|Boulder Badge|181|198|26|+2.31|
|Route 25 menu|28|18|1|-1.36|
|Celadon gym menu|3|1|0|-0.27|

Original records only: extensions never add draws or replace original endpoints. Recent window: 825 holds and 25 no-starter records (earlier: 830 and 20). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52740 before the first win, 13936 after one and 3692 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6212|1432|133|
|Elective scout, including failed catches|11855|1061|64|
|Scout without keep offered|548|41|1|
|No classified choice|2333|8|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +17 badges, versus about 19.4 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 13.86% earlier vs 14.08% recent. Those are different survivors, not a controlled comparison.

Next experiment: **starter retention and scouting**: vary only the elective keep/scout decision near its cutoff; count failed scouts, travel deaths and missed catches against the assigned arm. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.
