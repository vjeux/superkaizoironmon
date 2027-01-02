# Strategy review: progress per independent draw

Two consecutive windows of 73728 draws each. Earlier: 385027–458754. Recent: 458755–532482. The last wave alone is shown for diagnosis, not as a separate sample. These are mixed policies, not a randomized experiment.

|Checkpoint|Earlier|Recent|Latest wave|Change per 10,000 draws|
|---|---:|---:|---:|---:|
|Draws|73728|73728|12288|+0.00|
|Lab won|21002|20970|3454|-4.34|
|First Forest trainer beaten|6313|6248|974|-8.82|
|First two beaten|2589|2433|364|-21.16|
|Five Forest trainers beaten|1625|1529|216|-13.02|
|Pewter gym menu|1432|1357|191|-10.17|
|Boulder Badge|181|195|28|+1.90|
|Route 25 menu|26|23|5|-0.41|
|Celadon gym menu|1|1|0|+0.00|

Original records only: extensions never add draws or replace original endpoints. Recent window: 800 holds and 22 no-starter records (earlier: 828 and 22). Neither is counted as a faint. Menus are witnessed decisions, not badges. The fixed route fights the lab rival, then the first five Forest trainers before the optional rival.

## Where did runs end?

Recent confirmed faints by trainer victories: 52722 before the first win, 13974 after one and 3800 after two. That includes travel and capture losses, not just battles with the next trainer.

|Original choice after lab|Starts|First two Forest wins|Boulder|
|---|---:|---:|---:|
|Elective keep|6344|1420|130|
|Elective scout, including failed catches|11764|978|64|
|Scout without keep offered|584|29|1|
|No classified choice|2278|6|0|

The groups start with different runners. Comparing keep with scout directly would reward selection bias.

## What should change next?

**No clear change in Boulder rate.** Difference: +14 badges, versus about 19.4 for one standard deviation under an equal-rate binomial reference. This is a screening signal only: overlapping reviews, policy changes and repeated looks prevent causal claims. A new record never promotes a policy.

Pewter arrivals converting to Boulder: 12.64% earlier vs 14.37% recent. Those are different survivors, not a controlled comparison.

Next experiment: **the opening route and trainer battles**: use the opening profile below to distinguish decisions with tactical alternatives from losses where only the approach can change. Do not rerun the narrow scouting comparison without a new mechanism and adequate reach. Screen on matched synthetic scenarios, then freeze one challenger and a control. Assign independent games before play. Measure the first two Forest wins per draw for fast feedback, Boulder per draw as the primary early milestone, and Route 25 per draw as a downstream check. Do not ship on a simulated gain, a record, or an underpowered tie. Preserve every draw and every hold.

## Where can the first battle choice matter?

Recent observed lab winners, counted once. The group is frozen before the first Forest trainer commitment. The 80% cutoff refers to the best logged rollout clear fraction against the **first opponent only**, not the chance of beating the trainer or Brock. Positive-visit move slots include modeled status moves but not bag items. A menu can offer other actions the model did not score.

|Modeled moves, best duel score|Starts|Fainted before Rick win|Rick beaten|First two|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5336|4636|0|0|0|700|
|No move forecast|11|3|1|0|0|8|
|One, below 80%|348|269|63|12|0|17|
|One, 80%+|112|51|58|20|1|8|
|Multiple, below 80%|7992|6155|1817|559|25|29|
|Multiple, 80%+|7171|2860|4309|1842|169|24|

Multiple scored moves at entry: 15163/73728 observed starts (20.57%). Among confirmed faints after the lab but before the first trainer win, 9015 had that opportunity and 4959 did not. This is a measure of reach, not avoidable losses. The groups have different runners, and the no-menu group includes travel and failed catches. Holds may occur after wins.

**Diagnostic priority:** Test alternative opening tactics on disadvantaged matchups with multiple scored slots. Include a shifted opponent model. Require progress through Brock, not just favorable opening scores. [Simply increasing the HP penalty](../../FOREST-CARRY.md) did not improve badge totals in either synthetic screen.

## What happened before the first Forest trainer menu?

Only lab winners who never saw that menu. Rows use original keep/scout intent and whether a catch was attempted, not whether it succeeded. The sample walk is the Route 1 clerk leg. Other unclassified travel includes time before the choice. A hold may instead be at the first trainer with no permitted action. Only a terminal reason that explicitly says capture or pivot enters the capture column.

|Last known phase|Faints|Capture|Field or wild|Other|Holds|
|---|---:|---:|---:|---:|---:|
|No decision: sample walk|411|6|405|0|6|
|No decision: other|1502|11|1491|0|263|
|Kept starter|64|0|64|0|9|
|Elective search before a target|1728|41|1687|0|128|
|Elective search after choosing a target|808|607|201|0|124|
|Mandatory search before a target|65|1|64|0|89|
|Mandatory search after choosing a target|50|31|19|0|69|
|Early field partner|8|0|8|0|12|

Of 4636 confirmed pre-menu faints, 1913 had no classified Forest choice or confirmed emergency helper and 2536 followed elective scouting. These are counts, not causal effects. **Route diagnostic:** Do not shorten the search just to save travel lives: [both paired tests](../../FOREST-STOPS.md) lost badges. Test reducing exposure without forgoing late catches, charging for recovery trips and medicine.
