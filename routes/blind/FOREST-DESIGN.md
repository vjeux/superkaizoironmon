# Does the experiment reach enough games?

Design diagnostic, not an outcome analysis. Only pre-trial originals 114,691–262,146. All 12 waves are complete. No continuations or results from the interrupted experiment. Scores are observed before any new runner is seen. A positive score favors scouting; the proposed change acts only just below zero.

|Score at voluntary choice|Draws|Faint before first Forest menu|First menu|Hurt or status at entry|Two wins|Pewter|Boulder|Route 25|Holds|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|Below −0.04|5581|49|5519|949|1675|1051|186|24|48|
|Between −0.04 and 0|6537|96|6423|1085|1089|570|62|6|49|
|Above 0 to 0.04|10594|1942|8448|1056|1087|507|61|5|260|
|Above 0.04|4800|945|3766|363|392|199|20|3|116|
|Rounded boundary|0|0|0|0|0|0|0|0|0|
|Other lab winners|14430|6119|7193|1173|819|423|54|5|1154|

The table covers 41942 lab winners; the denominator for policy reach is all 147456 assignments. Faints before the first trainer menu exclude holds. Entry condition uses only displayed HP and status. Rounded endpoint scores are separated because historical journals have only six decimal places. Groups are selected by runner strength, **not randomized arms**. Do not subtract one row's rate from another to decide whether to scout.

## Dilution at the original size

Only 6537 of 147456 games (4.43%) reached the interior of the proposed band. At 36864 draws per arm that would mean about 1634 affected games and 15.5 control badges among them, against 95.8 badges across the entire arm.

For scale, **assume**, without claiming, that scouting increases the chance of a badge by this many percentage points inside the band and has zero effect outside it. The last two columns estimate total fresh assignments, both arms combined, for a single two-sided 5% test at 80% power.

|Conditional change|Expected extra badges at original size|All-draw test|Predeclared affected-group test|
|---|---:|---:|---:|
|+0.25 pp|4.1|6764488|1203580|
|+0.50 pp|8.2|1726352|335472|
|+1.00 pp|16.3|449198|101070|

Normal approximation for planning only, using the historical proportions, independent draws and no losses. Sparse-event tests, guardrails or attrition may need more. The score is measured before treatment: a new study could predeclare a test among eligible runners, still counting unsuccessful catches and travel losses, and report reach and all-draw outcomes. It must not filter by whether a catch succeeded. No retrospective change to the [original decision rule](FOREST-TRIAL.md), no substitution for missing assignments, no policy promotion.

Reproduce with `review-round forest-design routes/blind/waves`. The command fixes the final pre-trial wave; it never looks at active games.

## Reach check: spending more balls

Only 1740 of 147456 starts (1.18%) recorded a voluntary scout followed by an unblocked Forest capture menu with one ordinary throw remaining. That is an upper bound on the opportunities for extending the budget **at that menu**. Count each game once even if medicine reopens the choice. Do not include compulsory scouting or emergency and HM-partner catches. Of these starts, 273 fainted before the first Forest trainer menu, 160 beat the first two trainers, 70 entered Pewter Gym, 8 beat Brock, 0 reached Route 25 and 59 were holds.

At this incidence a six-wave comparison would touch about 435 opportunities per arm. Even a one percentage point gain conditional on this opportunity would imply only 4.3 extra badges at the original size. Do not start another short all-draw test on this mechanism alone.
