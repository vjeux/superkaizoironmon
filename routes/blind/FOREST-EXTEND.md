# Is it worth looking for a stronger Forest runner for longer?

The [shorter-search screen](FOREST-STOPS.md) saved lives on the walk but lost many more opportunities to upgrade. The reverse policy is not the same experiment: only voluntary searches still open at the 160-step limit could change. Early stops for health, capture attempts, failed attempts, and the mandatory replacement policy stay fixed. One extra segment of at most 160 grass steps does not mean extra balls or an extra catch. Compare with entering the trainer route as usual. Charge both arms the usual recovery detour if needed.

## What can be observed at the limit?

The synthetic area uses repeated species at different levels. A previous sighting of an eligible, high-base-stat species at a low level can be a reason to keep looking without knowing any unseen slot or any individual stats. E.g. [game 495625](waves/495619/495600/495625.txt) passed Gyarados at level 6 and committed to a level 8 Gyarados later. It did so **before** the original cap; that example is not a beneficiary of extra steps.

In the screen, split the results on whether the runner already saw an eligible species below level 8 with base stat total at least 470. Freeze this observation before generating the next encounter. The two rows partition cases reaching the fork, rather than selecting the best endings. Use identical initial rolls, catch rules and indexed opponents. Both reports include the cost of every travel loss and unsuccessful attempt. None of the synthetic scenarios are emulator replays.

## First screen

```
skim extend-smart STOCK.gba 98304 3072 2871180000
skim extend-shift STOCK.gba 98304 3072 2891180000
```

|Selector / prior sighting|Reached cap|New catches|Survived travel|Two trainers|Pewter|Boulder|Gains / losses|
|---|---:|---:|---:|---:|---:|---:|---:|
|Smart / no|14,467|1,263|14,231 → 12,794|518 → 619|235 → 323|11 → 33|25 / 3|
|Smart / yes|5,816|2,103|5,682 → 4,978|205 → 452|101 → 256|4 → 39|39 / 4|
|Shifted / no|14,472|1,234|14,187 → 12,709|558 → 691|252 → 367|11 → 32|23 / 2|
|Shifted / yes|5,554|2,064|5,370 → 4,700|220 → 461|111 → 296|8 → 35|31 / 4|

## Fresh full-budget confirmation

```
skim extend-smart STOCK.gba 196608 12288 2913180000
skim extend-shift STOCK.gba 196608 12288 2933180000
```

|Selector / prior sighting|Reached cap|New catches|Survived travel|Two trainers|Pewter|Boulder|Gains / losses|
|---|---:|---:|---:|---:|---:|---:|---:|
|Smart / no|29,358|2,562|28,877 → 26,150|1,109 → 1,386|544 → 769|33 → 84|52 / 1|
|Smart / yes|11,622|4,443|11,368 → 10,027|412 → 925|199 → 548|6 → 72|67 / 1|
|Shifted / no|28,342|2,431|27,675 → 24,866|1,140 → 1,355|545 → 732|29 → 59|38 / 8|
|Shifted / yes|11,291|4,248|10,956 → 9,650|473 → 939|221 → 568|11 → 83|76 / 4|

The full-budget screens had 123,529 and 128,332 voluntary searches. For all runners reaching the cap, Boulder went from **39 to 156** and **40 to 142**. Travel survival fell by 4,068 and 4,115. There is enough evidence for a prospective experiment, not to assign every future game the extra search. The two independently sampled opponent models agree on the direction, but they share many of the same simplifications.

## Real-game sizing, not an effect estimate

`review-round forest-cap routes/blind/waves` reads twelve fixed complete original waves, games 360,451–507,906. 23,656 of the 147,456 assignments voluntarily scouted. Old public logs **do not record the step limit**. In crossing-v1 voluntary scouts, exclude a catch choice or ball and exclude a return below half health. A subsequent first trainer menu or a recovery offer at half health or higher provides evidence the search reached the limit. A death during the walk without those later markers is ambiguous. This is a sizing proxy only; it cannot be the membership test in an actual trial. In particular, an emergency ball after the search can also exclude an otherwise eligible record.

|Prior sighting|Likely reached limit|Ambiguous additional|First two among likely|Pewter|Boulder|Route 25|Held|
|---|---:|---:|---:|---:|---:|---:|---:|
|No|3,057|1,054|304|123|8|1|15|
|Yes|1,003|479|90|42|6|0|10|

The control badge fraction in real likely-cap games is higher than in the synthetic cases. The latter omit effects including real status and trapping, exact move learning and parts of the walk. A new trial would need to record eligibility prospectively, before any extra step, retain holds and every assigned draw, and report both conditional and all-draw outcomes. No live promotion on these numbers.
