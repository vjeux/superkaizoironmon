# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 372739–446466. Recent: 446467–520194. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21050|20986|3474|-8.68|
|First Forest trainer beaten|6288|6370|1011|+11.12|
|First two beaten|2591|2519|427|-9.77|
|Five Forest trainers beaten|1621|1606|287|-2.03|
|Pewter gym menu|1433|1426|256|-0.95|
|Boulder Badge|177|203|36|+3.53|
|Route 25 menu|29|21|4|-1.09|
|Celadon gym menu|1|1|1|+0.00|

Original records only: extensions never add draws or replace original endpoints. Recent window: 806 holds and 21 no-starter records (earlier: 819 and 24). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52707 before the first win, 13861 after one and 3837 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6447|1466|135|
|Elective scout, including failed catches|11699|1013|67|
|Scout without keep offered|587|32|1|
|No classified choice|2253|8|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +26 badges, versus about 19.5 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 12.35% earlier vs 14.24% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5337|4635|0|0|0|702|
|No move forecast|10|2|0|0|0|8|
|One, below 80%|329|256|55|10|0|18|
|One, 80%+|117|55|59|21|1|9|
|Multiple, below 80%|7937|6081|1835|558|24|29|
|Multiple, 80%+|7256|2832|4421|1930|178|26|

Multiple scored moves at entry: 15193/73728 observed starts (20.61%). Among confirmed faints after the lab but before the first trainer win, 8913 had that opportunity and 4948 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|411|7|404|0|6|
|No decision: other|1477|10|1467|0|271|
|Kept starter|70|0|70|0|7|
|Elective search before a target|1754|36|1718|0|125|
|Elective search after choosing a target|796|600|196|0|120|
|Mandatory search before a target|71|1|70|0|96|
|Mandatory search after choosing a target|51|34|17|0|65|
|Early field partner|5|0|5|0|12|

Of 4635 confirmed pre-menu faints, 1888 had no classified Forest choice or confirmed emergency helper and 2550 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
