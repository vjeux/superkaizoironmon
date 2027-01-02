# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 409603–483330. Recent: 483331–557058. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|20974|21001|3560|+3.66|
|First Forest trainer beaten|6363|6167|1034|-26.58|
|First two beaten|2547|2448|404|-13.43|
|Five Forest trainers beaten|1608|1512|247|-13.02|
|Pewter gym menu|1419|1344|216|-10.17|
|Boulder Badge|188|196|30|+1.09|
|Route 25 menu|24|26|2|+0.27|
|Celadon gym menu|1|1|0|+0.00|

Original records only: extensions never add draws or replace original endpoints. Recent window: 764 holds and 15 no-starter records (earlier: 828 and 27). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52701 before the first win, 14109 after one and 3705 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6197|1419|130|
|Elective scout, including failed catches|11902|987|64|
|Scout without keep offered|569|35|2|
|No classified choice|2333|7|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +8 badges, versus about 19.6 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 13.25% earlier vs 14.58% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5398|4720|0|0|0|678|
|No move forecast|10|4|1|0|0|6|
|One, below 80%|347|277|53|12|0|19|
|One, 80%+|130|60|67|20|1|7|
|Multiple, below 80%|8012|6175|1818|583|34|26|
|Multiple, 80%+|7104|2873|4228|1833|161|17|

Multiple scored moves at entry: 15116/73728 observed starts (20.50%). Among confirmed faints after the lab but before the first trainer win, 9048 had that opportunity and 5061 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|422|8|414|0|6|
|No decision: other|1528|15|1513|0|268|
|Kept starter|76|2|74|0|7|
|Elective search before a target|1766|44|1722|0|104|
|Elective search after choosing a target|821|604|217|0|127|
|Mandatory search before a target|51|0|51|0|83|
|Mandatory search after choosing a target|46|26|20|0|71|
|Early field partner|10|0|10|0|12|

Of 4720 confirmed pre-menu faints, 1950 had no classified Forest choice or confirmed emergency helper and 2587 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
