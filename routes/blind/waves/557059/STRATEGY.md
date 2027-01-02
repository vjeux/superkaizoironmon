# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 421891–495618. Recent: 495619–569346. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|20960|21095|3595|+18.31|
|First Forest trainer beaten|6393|6191|1086|-27.40|
|First two beaten|2524|2484|430|-5.43|
|Five Forest trainers beaten|1611|1562|291|-6.65|
|Pewter gym menu|1435|1382|255|-7.19|
|Boulder Badge|200|204|37|+0.54|
|Route 25 menu|25|26|4|+0.14|
|Celadon gym menu|1|1|0|+0.00|

Original records only: extensions never add draws or replace original endpoints. Recent window: 764 holds and 12 no-starter records (earlier: 830 and 30). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52611 before the first win, 14181 after one and 3693 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6224|1440|146|
|Elective scout, including failed catches|11962|1002|56|
|Scout without keep offered|569|36|2|
|No classified choice|2340|6|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +4 badges, versus about 20.1 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 13.94% earlier vs 14.76% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5417|4734|0|0|0|683|
|No move forecast|7|3|1|0|0|4|
|One, below 80%|338|271|51|11|0|19|
|One, 80%+|135|64|71|24|2|4|
|Multiple, below 80%|8088|6239|1829|587|32|27|
|Multiple, 80%+|7110|2870|4239|1862|170|17|

Multiple scored moves at entry: 15198/73728 observed starts (20.61%). Among confirmed faints after the lab but before the first trainer win, 9109 had that opportunity and 5072 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|392|6|386|0|6|
|No decision: other|1566|11|1555|0|264|
|Kept starter|78|2|76|0|9|
|Elective search before a target|1753|44|1709|0|112|
|Elective search after choosing a target|841|621|220|0|130|
|Mandatory search before a target|50|0|50|0|79|
|Mandatory search after choosing a target|44|25|19|0|67|
|Early field partner|10|0|10|0|16|

Of 4734 confirmed pre-menu faints, 1958 had no classified Forest choice or confirmed emergency helper and 2594 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
