# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 507907–581634. Recent: 581635–655362. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21171|20999|3500|-23.33|
|First Forest trainer beaten|6224|6257|1065|+4.48|
|First two beaten|2510|2507|431|-0.41|
|Five Forest trainers beaten|1583|1578|272|-0.68|
|Pewter gym menu|1403|1384|245|-2.58|
|Boulder Badge|214|175|30|-5.29|
|Route 25 menu|36|18|5|-2.44|
|Celadon gym menu|2|0|0|-0.27|

Original records only: extensions never add draws or replace original endpoints. Recent window: 772 holds and 24 no-starter records (earlier: 769 and 16). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52690 before the first win, 14021 after one and 3737 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6356|1464|118|
|Elective scout, including failed catches|11835|996|56|
|Scout without keep offered|590|35|1|
|No classified choice|2218|12|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**Investigate a possible Boulder regression.** Difference: -39 badges, versus about 19.7 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 15.25% earlier vs 12.64% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5295|4635|0|0|0|660|
|No move forecast|9|0|0|0|0|9|
|One, below 80%|334|271|45|12|0|19|
|One, 80%+|149|81|59|20|1|13|
|Multiple, below 80%|8089|6213|1857|580|25|26|
|Multiple, 80%+|7123|2821|4296|1895|149|30|

Multiple scored moves at entry: 15212/73728 observed starts (20.63%). Among confirmed faints after the lab but before the first trainer win, 9034 had that opportunity and 4987 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|366|13|353|0|7|
|No decision: other|1481|10|1471|0|247|
|Kept starter|81|1|80|0|10|
|Elective search before a target|1716|36|1680|0|92|
|Elective search after choosing a target|878|644|234|0|144|
|Mandatory search before a target|46|0|46|0|93|
|Mandatory search after choosing a target|58|41|17|0|55|
|Early field partner|9|0|9|0|12|

Of 4635 confirmed pre-menu faints, 1847 had no classified Forest choice or confirmed emergency helper and 2594 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
