# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 348163–421890. Recent: 421891–495618. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21225|20960|3501|-35.94|
|First Forest trainer beaten|6330|6393|1062|+8.54|
|First two beaten|2577|2524|394|-7.19|
|Five Forest trainers beaten|1572|1611|241|+5.29|
|Pewter gym menu|1382|1435|217|+7.19|
|Boulder Badge|169|200|29|+4.20|
|Route 25 menu|26|25|4|-0.14|
|Celadon gym menu|0|1|0|+0.14|

Original records only: extensions never add draws or replace original endpoints. Recent window: 830 holds and 30 no-starter records (earlier: 792 and 17). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52724 before the first win, 13789 after one and 3856 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6433|1475|138|
|Elective scout, including failed catches|11745|1008|61|
|Scout without keep offered|573|30|0|
|No classified choice|2209|11|1|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +31 badges, versus about 19.2 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 12.23% earlier vs 13.94% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5226|4499|0|0|0|727|
|No move forecast|9|1|0|0|0|8|
|One, below 80%|327|262|51|10|0|14|
|One, 80%+|135|66|65|21|0|8|
|Multiple, below 80%|7977|6116|1842|572|24|28|
|Multiple, 80%+|7286|2845|4435|1921|176|31|

Multiple scored moves at entry: 15263/73728 observed starts (20.70%). Among confirmed faints after the lab but before the first trainer win, 8961 had that opportunity and 4828 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|392|9|383|0|9|
|No decision: other|1434|11|1423|0|295|
|Kept starter|71|4|67|0|13|
|Elective search before a target|1691|34|1657|0|123|
|Elective search after choosing a target|789|612|177|0|122|
|Mandatory search before a target|66|1|65|0|95|
|Mandatory search after choosing a target|51|36|15|0|60|
|Early field partner|5|0|5|0|10|

Of 4499 confirmed pre-menu faints, 1826 had no classified Forest choice or confirmed emergency helper and 2480 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Test a shorter elective search or an earlier retreat, counting the missed upgrades through Brock.
