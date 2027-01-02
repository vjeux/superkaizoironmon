# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 335875–409602. Recent: 409603–483330. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21165|20974|3495|-25.91|
|First Forest trainer beaten|6365|6363|1054|-0.27|
|First two beaten|2630|2547|405|-11.26|
|Five Forest trainers beaten|1642|1608|263|-4.61|
|Pewter gym menu|1454|1419|232|-4.75|
|Boulder Badge|199|188|23|-1.49|
|Route 25 menu|28|24|4|-0.54|
|Celadon gym menu|0|1|0|+0.14|

Original records only: extensions never add draws or replace original endpoints. Recent window: 828 holds and 27 no-starter records (earlier: 782 and 16). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52714 before the first win, 13833 after one and 3805 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6439|1483|131|
|Elective scout, including failed catches|11760|1028|56|
|Scout without keep offered|566|26|0|
|No classified choice|2209|10|1|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: -11 badges, versus about 19.6 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 13.69% earlier vs 13.25% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5228|4499|0|0|0|729|
|No move forecast|8|0|0|0|0|8|
|One, below 80%|324|266|45|9|0|13|
|One, 80%+|142|72|68|23|0|5|
|Multiple, below 80%|7986|6128|1837|594|22|28|
|Multiple, 80%+|7286|2868|4413|1921|166|32|

Multiple scored moves at entry: 15272/73728 observed starts (20.71%). Among confirmed faints after the lab but before the first trainer win, 8996 had that opportunity and 4837 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.
