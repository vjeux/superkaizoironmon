# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 434179–507906. Recent: 507907–581634. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21005|21171|3545|+22.52|
|First Forest trainer beaten|6422|6224|1080|-26.86|
|First two beaten|2522|2510|445|-1.63|
|Five Forest trainers beaten|1600|1583|276|-2.31|
|Pewter gym menu|1419|1403|247|-2.17|
|Boulder Badge|206|214|49|+1.09|
|Route 25 menu|24|36|11|+1.63|
|Celadon gym menu|1|2|1|+0.14|

Original records only: extensions never add draws or replace original endpoints. Recent window: 769 holds and 16 no-starter records (earlier: 800 and 24). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52529 before the first win, 14222 after one and 3700 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6248|1455|155|
|Elective scout, including failed catches|12039|1009|55|
|Scout without keep offered|571|40|4|
|No classified choice|2313|6|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +8 badges, versus about 20.5 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 14.52% earlier vs 15.25% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5337|4658|0|0|0|679|
|No move forecast|6|2|1|0|0|4|
|One, below 80%|329|266|48|9|0|18|
|One, 80%+|139|67|71|21|2|5|
|Multiple, below 80%|8084|6231|1829|596|33|30|
|Multiple, 80%+|7276|2998|4275|1884|179|21|

Multiple scored moves at entry: 15360/73728 observed starts (20.83%). Among confirmed faints after the lab but before the first trainer win, 9229 had that opportunity and 4993 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|385|5|380|0|8|
|No decision: other|1539|14|1525|0|267|
|Kept starter|77|2|75|0|10|
|Elective search before a target|1731|39|1692|0|109|
|Elective search after choosing a target|824|619|205|0|126|
|Mandatory search before a target|49|0|49|0|79|
|Mandatory search after choosing a target|43|26|17|0|67|
|Early field partner|10|0|10|0|13|

Of 4658 confirmed pre-menu faints, 1924 had no classified Forest choice or confirmed emergency helper and 2555 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
