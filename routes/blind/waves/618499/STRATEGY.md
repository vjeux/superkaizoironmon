# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 483331–557058. Recent: 557059–630786. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21001|21238|3571|+32.15|
|First Forest trainer beaten|6167|6357|1079|+25.77|
|First two beaten|2448|2542|422|+12.75|
|Five Forest trainers beaten|1512|1606|251|+12.75|
|Pewter gym menu|1344|1406|218|+8.41|
|Boulder Badge|196|205|23|+1.22|
|Route 25 menu|26|26|2|+0.00|
|Celadon gym menu|1|1|0|+0.00|

Original records only: extensions never add draws or replace original endpoints. Recent window: 777 holds and 29 no-starter records (earlier: 764 and 15). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52448 before the first win, 14154 after one and 3800 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6377|1496|152|
|Elective scout, including failed catches|12022|1003|51|
|Scout without keep offered|581|35|2|
|No classified choice|2258|8|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +9 badges, versus about 20.0 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 14.58% earlier vs 14.58% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5329|4658|0|0|0|671|
|No move forecast|6|0|0|0|0|6|
|One, below 80%|299|241|42|9|0|18|
|One, 80%+|157|84|67|23|1|10|
|Multiple, below 80%|8157|6262|1873|580|26|30|
|Multiple, 80%+|7290|2909|4375|1930|178|29|

Multiple scored moves at entry: 15447/73728 observed starts (20.95%). Among confirmed faints after the lab but before the first trainer win, 9171 had that opportunity and 4983 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|353|6|347|0|9|
|No decision: other|1519|14|1505|0|259|
|Kept starter|73|0|73|0|13|
|Elective search before a target|1743|34|1709|0|95|
|Elective search after choosing a target|856|639|217|0|134|
|Mandatory search before a target|52|0|52|0|91|
|Mandatory search after choosing a target|50|35|15|0|52|
|Early field partner|12|0|12|0|18|

Of 4658 confirmed pre-menu faints, 1872 had no classified Forest choice or confirmed emergency helper and 2599 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
