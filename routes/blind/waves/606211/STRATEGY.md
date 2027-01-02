# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 471043–544770. Recent: 544771–618498. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|20936|21227|3538|+39.47|
|First Forest trainer beaten|6187|6312|1058|+16.95|
|First two beaten|2449|2524|414|+10.17|
|Five Forest trainers beaten|1528|1602|270|+10.04|
|Pewter gym menu|1360|1404|239|+5.97|
|Boulder Badge|189|212|29|+3.12|
|Route 25 menu|28|26|2|-0.27|
|Celadon gym menu|1|1|0|+0.00|

Original records only: extensions never add draws or replace original endpoints. Recent window: 762 holds and 25 no-starter records (earlier: 784 and 19). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52463 before the first win, 14197 after one and 3774 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6363|1470|155|
|Elective scout, including failed catches|12079|1004|54|
|Scout without keep offered|576|41|3|
|No classified choice|2209|9|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +23 badges, versus about 20.0 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 13.90% earlier vs 15.10% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5249|4583|0|0|0|666|
|No move forecast|4|0|0|0|0|4|
|One, below 80%|300|244|39|8|0|19|
|One, 80%+|140|76|59|17|1|7|
|Multiple, below 80%|8235|6335|1879|587|33|29|
|Multiple, 80%+|7299|2959|4335|1912|178|24|

Multiple scored moves at entry: 15534/73728 observed starts (21.07%). Among confirmed faints after the lab but before the first trainer win, 9294 had that opportunity and 4903 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|360|7|353|0|8|
|No decision: other|1472|11|1461|0|254|
|Kept starter|78|0|78|0|12|
|Elective search before a target|1748|36|1712|0|99|
|Elective search after choosing a target|822|619|203|0|134|
|Mandatory search before a target|48|0|48|0|87|
|Mandatory search after choosing a target|46|28|18|0|57|
|Early field partner|9|0|9|0|15|

Of 4583 confirmed pre-menu faints, 1832 had no classified Forest choice or confirmed emergency helper and 2570 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
