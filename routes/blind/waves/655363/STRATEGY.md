# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 520195–593922. Recent: 593923–667650. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21181|20981|3466|-27.13|
|First Forest trainer beaten|6236|6335|1101|+13.43|
|First two beaten|2506|2516|432|+1.36|
|Five Forest trainers beaten|1559|1582|267|+3.12|
|Pewter gym menu|1368|1403|240|+4.75|
|Boulder Badge|212|178|37|-4.61|
|Route 25 menu|37|20|7|-2.31|
|Celadon gym menu|1|1|1|+0.00|

Original records only: extensions never add draws or replace original endpoints. Recent window: 774 holds and 17 no-starter records (earlier: 753 and 23). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52714 before the first win, 13924 after one and 3803 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6350|1460|118|
|Elective scout, including failed catches|11838|1005|58|
|Scout without keep offered|574|39|2|
|No classified choice|2219|12|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: -34 badges, versus about 19.7 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 15.50% earlier vs 12.69% recent. Those are different survivors, not a controlled comparison.

Next experiment: **getting stronger runners through Pewter**: more gym arrivals did not yield more badges. Compare carrying scarce coverage and medicine across the two Pewter battles rather than optimizing just the camper. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5264|4594|0|0|0|670|
|No move forecast|7|0|0|0|0|7|
|One, below 80%|325|261|48|15|0|17|
|One, 80%+|139|74|57|17|1|12|
|Multiple, below 80%|8092|6194|1883|588|25|23|
|Multiple, 80%+|7154|2801|4347|1896|152|29|

Multiple scored moves at entry: 15246/73728 observed starts (20.68%). Among confirmed faints after the lab but before the first trainer win, 8995 had that opportunity and 4929 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|361|13|348|0|6|
|No decision: other|1477|12|1465|0|258|
|Kept starter|82|2|80|0|10|
|Elective search before a target|1674|34|1640|0|95|
|Elective search after choosing a target|889|657|232|0|144|
|Mandatory search before a target|48|0|48|0|88|
|Mandatory search after choosing a target|56|39|17|0|55|
|Early field partner|7|0|7|0|14|

Of 4594 confirmed pre-menu faints, 1838 had no classified Forest choice or confirmed emergency helper and 2563 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
