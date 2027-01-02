# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 532483–606210. Recent: 606211–679938. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21232|20949|3473|-38.38|
|First Forest trainer beaten|6293|6365|1061|+9.77|
|First two beaten|2550|2545|437|-0.68|
|Five Forest trainers beaten|1598|1594|267|-0.54|
|Pewter gym menu|1403|1409|232|+0.81|
|Boulder Badge|217|182|37|-4.75|
|Route 25 menu|34|26|8|-1.09|
|Celadon gym menu|1|1|0|+0.00|

Original records only: extensions never add draws or replace original endpoints. Recent window: 769 holds and 18 no-starter records (earlier: 744 and 25). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52748 before the first win, 13865 after one and 3806 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6378|1472|120|
|Elective scout, including failed catches|11764|1021|59|
|Scout without keep offered|562|43|3|
|No classified choice|2245|9|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: -35 badges, versus about 19.9 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 15.47% earlier vs 12.92% recent. Those are different survivors, not a controlled comparison.

Next experiment: **getting stronger runners through Pewter**: more gym arrivals did not yield more badges. Compare carrying scarce coverage and medicine across the two Pewter battles rather than optimizing just the camper. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5270|4605|0|0|0|665|
|No move forecast|10|2|0|0|0|8|
|One, below 80%|335|267|50|14|0|20|
|One, 80%+|145|74|63|22|1|12|
|Multiple, below 80%|8023|6130|1878|582|25|22|
|Multiple, 80%+|7166|2787|4374|1927|156|29|

Multiple scored moves at entry: 15189/73728 observed starts (20.60%). Among confirmed faints after the lab but before the first trainer win, 8917 had that opportunity and 4948 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|372|12|360|0|6|
|No decision: other|1488|9|1479|0|269|
|Kept starter|82|3|79|0|10|
|Elective search before a target|1662|37|1625|0|96|
|Elective search after choosing a target|895|658|237|0|136|
|Mandatory search before a target|40|0|40|0|85|
|Mandatory search after choosing a target|58|38|20|0|51|
|Early field partner|8|0|8|0|12|

Of 4605 confirmed pre-menu faints, 1860 had no classified Forest choice or confirmed emergency helper and 2557 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
