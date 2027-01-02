# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 495619–569346. Recent: 569347–643074. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21095|21044|3401|-6.92|
|First Forest trainer beaten|6191|6272|1001|+10.99|
|First two beaten|2484|2521|409|+5.02|
|Five Forest trainers beaten|1562|1582|267|+2.71|
|Pewter gym menu|1382|1386|235|+0.54|
|Boulder Badge|204|194|26|-1.36|
|Route 25 menu|26|24|2|-0.27|
|Celadon gym menu|1|1|0|+0.00|

Original records only: extensions never add draws or replace original endpoints. Recent window: 774 holds and 26 no-starter records (earlier: 764 and 12). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52645 before the first win, 14048 after one and 3736 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6325|1469|131|
|Elective scout, including failed catches|11934|1014|60|
|Scout without keep offered|566|28|3|
|No classified choice|2219|10|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: -10 badges, versus about 19.9 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 14.76% earlier vs 14.00% recent. Those are different survivors, not a controlled comparison.

Next experiment: **getting stronger runners through Pewter**: more gym arrivals did not yield more badges. Compare carrying scarce coverage and medicine across the two Pewter battles rather than optimizing just the camper. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5272|4612|0|0|0|660|
|No move forecast|8|0|0|0|0|8|
|One, below 80%|318|260|40|9|0|19|
|One, 80%+|150|79|63|19|1|13|
|Multiple, below 80%|8014|6152|1839|585|30|30|
|Multiple, 80%+|7282|2945|4330|1908|163|31|

Multiple scored moves at entry: 15296/73728 observed starts (20.75%). Among confirmed faints after the lab but before the first trainer win, 9097 had that opportunity and 4951 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|374|9|365|0|8|
|No decision: other|1466|16|1450|0|254|
|Kept starter|78|0|78|0|11|
|Elective search before a target|1724|33|1691|0|90|
|Elective search after choosing a target|861|633|228|0|135|
|Mandatory search before a target|47|0|47|0|99|
|Mandatory search after choosing a target|52|37|15|0|50|
|Early field partner|10|0|10|0|13|

Of 4612 confirmed pre-menu faints, 1840 had no classified Forest choice or confirmed emergency helper and 2585 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
