# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 397315–471042. Recent: 471043–544770. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21028|20936|3543|-12.48|
|First Forest trainer beaten|6366|6187|1039|-24.28|
|First two beaten|2577|2449|440|-17.36|
|Five Forest trainers beaten|1627|1528|266|-13.43|
|Pewter gym menu|1431|1360|238|-9.63|
|Boulder Badge|198|189|34|-1.22|
|Route 25 menu|25|28|10|+0.41|
|Celadon gym menu|1|1|0|+0.00|

Original records only: extensions never add draws or replace original endpoints. Recent window: 784 holds and 19 no-starter records (earlier: 832 and 27). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52761 before the first win, 14009 after one and 3724 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6274|1432|126|
|Elective scout, including failed catches|11769|982|62|
|Scout without keep offered|575|31|1|
|No classified choice|2318|4|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: -9 badges, versus about 19.6 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 13.84% earlier vs 13.90% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5363|4673|0|0|0|690|
|No move forecast|11|4|1|0|0|7|
|One, below 80%|337|263|58|12|0|18|
|One, 80%+|126|59|64|20|1|8|
|Multiple, below 80%|7956|6139|1795|573|29|29|
|Multiple, 80%+|7143|2871|4269|1844|159|20|

Multiple scored moves at entry: 15099/73728 observed starts (20.48%). Among confirmed faints after the lab but before the first trainer win, 9010 had that opportunity and 4999 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|424|8|416|0|7|
|No decision: other|1518|15|1503|0|267|
|Kept starter|70|2|68|0|7|
|Elective search before a target|1739|40|1699|0|111|
|Elective search after choosing a target|808|605|203|0|123|
|Mandatory search before a target|58|1|57|0|90|
|Mandatory search after choosing a target|47|32|15|0|70|
|Early field partner|9|0|9|0|15|

Of 4673 confirmed pre-menu faints, 1942 had no classified Forest choice or confirmed emergency helper and 2547 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
