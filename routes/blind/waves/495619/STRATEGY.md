# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 360451–434178. Recent: 434179–507906. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21063|21005|3469|-7.87|
|First Forest trainer beaten|6265|6422|1047|+21.29|
|First two beaten|2562|2522|419|-5.43|
|Five Forest trainers beaten|1580|1600|255|+2.71|
|Pewter gym menu|1394|1419|226|+3.39|
|Boulder Badge|176|206|39|+4.07|
|Route 25 menu|26|24|1|-0.27|
|Celadon gym menu|0|1|0|+0.14|

Original records only: extensions never add draws or replace original endpoints. Recent window: 800 holds and 24 no-starter records (earlier: 795 and 24). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52687 before the first win, 13832 after one and 3887 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6458|1455|138|
|Elective scout, including failed catches|11747|1030|68|
|Scout without keep offered|582|29|0|
|No classified choice|2218|8|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +30 badges, versus about 19.5 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 12.63% earlier vs 14.52% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5274|4578|0|0|0|696|
|No move forecast|10|2|0|0|0|8|
|One, below 80%|316|245|53|10|0|18|
|One, 80%+|130|62|64|18|0|9|
|Multiple, below 80%|7998|6110|1868|575|24|28|
|Multiple, 80%+|7277|2835|4437|1919|182|29|

Multiple scored moves at entry: 15275/73728 observed starts (20.72%). Among confirmed faints after the lab but before the first trainer win, 8945 had that opportunity and 4887 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|393|7|386|0|8|
|No decision: other|1469|11|1458|0|269|
|Kept starter|71|2|69|0|10|
|Elective search before a target|1741|36|1705|0|122|
|Elective search after choosing a target|778|592|186|0|116|
|Mandatory search before a target|69|1|68|0|95|
|Mandatory search after choosing a target|52|33|19|0|64|
|Early field partner|5|0|5|0|12|

Of 4578 confirmed pre-menu faints, 1862 had no classified Forest choice or confirmed emergency helper and 2519 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
