# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 446467–520194. Recent: 520195–593922. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|20986|21181|3484|+26.45|
|First Forest trainer beaten|6370|6236|1023|-18.17|
|First two beaten|2519|2506|423|-1.76|
|Five Forest trainers beaten|1606|1559|263|-6.37|
|Pewter gym menu|1426|1368|221|-7.87|
|Boulder Badge|203|212|34|+1.22|
|Route 25 menu|21|37|5|+2.17|
|Celadon gym menu|1|1|0|+0.00|

Original records only: extensions never add draws or replace original endpoints. Recent window: 753 holds and 23 no-starter records (earlier: 806 and 21). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52513 before the first win, 14232 after one and 3719 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6219|1439|154|
|Elective scout, including failed catches|12116|1023|55|
|Scout without keep offered|577|38|3|
|No classified choice|2269|6|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +9 badges, versus about 20.3 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 14.24% earlier vs 15.50% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5284|4622|0|0|0|662|
|No move forecast|7|2|1|0|0|5|
|One, below 80%|330|268|47|8|0|18|
|One, 80%+|151|77|71|20|1|6|
|Multiple, below 80%|8162|6272|1866|614|38|29|
|Multiple, 80%+|7247|2991|4251|1864|173|22|

Multiple scored moves at entry: 15409/73728 observed starts (20.90%). Among confirmed faints after the lab but before the first trainer win, 9263 had that opportunity and 4969 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|373|7|366|0|9|
|No decision: other|1515|14|1501|0|250|
|Kept starter|82|2|80|0|10|
|Elective search before a target|1732|39|1693|0|105|
|Elective search after choosing a target|820|612|208|0|123|
|Mandatory search before a target|43|0|43|0|80|
|Mandatory search after choosing a target|43|24|19|0|71|
|Early field partner|14|0|14|0|14|

Of 4622 confirmed pre-menu faints, 1888 had no classified Forest choice or confirmed emergency helper and 2552 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
