# Does battle search have a choice at the first Forest menu?

`review-round strategy routes/blind/waves 348163` now groups every observed lab winner at the **first** menu against Rick, before the commitment. For the six recent waves ending at 360,450, one worker interruption leaves 72,488 observed originals out of 73,728 assigned. This diagnostic is not a comparison of the missing games, nor a way to reclassify the scouting trial. No action is selected by querying a previous play of the same game.

|Scored move slots and best duel clear fraction|Lab winners|Fainted before Rick win|Rick beaten|First two beaten|Boulder|Holds anywhere|
|---|---:|---:|---:|---:|---:|---:|
|No first menu|5,306|4,603|0|0|0|703|
|No move forecast|4|2|0|0|0|2|
|One, below 80%|347|284|46|17|0|17|
|One, 80% or higher|109|56|50|19|0|7|
|Multiple, below 80%|7,719|5,886|1,821|582|19|15|
|Multiple, 80% or higher|7,074|2,795|4,276|1,906|182|31|

Count move slots with positive visits, including status moves but excluding the bag. The best clear fraction is the largest recorded `clear/n`, **not** necessarily the action selected on value. It refers to the opening opponent, not the trainer's entire team. The 80% split is a diagnostic, not a fitted decision threshold. A hold can occur after a win. Missing, failed and unscored are different states.

* **14,793 of 72,488** observed originals had at least two scored opening moves, 20.41%. This is an upper bound on the reach of changing the comparison between them, not the fraction that would switch or benefit.
* 8,681 of 13,626 confirmed faints between winning the lab and beating Rick had that choice. Another 4,603 occurred without even reaching the first menu. A move selector cannot fix travel deaths.
* The unfavorable multi-move group accounts for more losses, but **182 of 201** observed badges came from the favorable multi-move group. A policy winning more bad matchups could still cost badges by changing good openings. Test both groups and preserve the full starting denominator. The groups differ in runner quality and opposition. Do not treat their rates as causal effects or compare a two-opponent trainer win directly to a single-opponent forecast.

The [reviewer](../../tools/tas/src/bin/review-round/strategy/opening.rs) checks that each group reconciles to its wins, faints and pre-win holds. It includes this analysis automatically in new strategy reviews, even when an interrupted window rules out a rate comparison. Keep study design separate from deployment: the [health-weight screen](FOREST-CARRY.md) changed many actions without showing a badge gain.
