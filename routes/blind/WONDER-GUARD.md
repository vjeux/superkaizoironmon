# Keeping one answer to Wonder Guard

**What if we had kept Shadow Ball?** Jolteon 442,747 took the known starter into Viridian Forest, reached Celadon Gym with 160/160 HP, and won four ordinary gym battles. During the second one, Groudon survived Ice Beam, used Thunder Wave, and recovered with a Sitrus Berry. Jolteon's displayed Speed fell from 141 to 35. In the fifth fight, Magcargo used Memento. The next opponents included a Shedinja that explicitly blocked Ice Beam and Confusion with Wonder Guard. All four remaining attacks lacked super-effective coverage against Bug/Ghost. After the announcement the model gave every available attack zero simulated clears. Jolteon stopped at 68 trainer wins. The tape was not retried.

The decision worth examining was far earlier. On Route 25, at level 36, **decision 135** accepted Needle Arm over Shadow Ball. Special Attack was much higher than Attack. Needle Arm was useful: the log shows nine uses before Shedinja. The relevant alternative was to learn the same move over Confusion. This would have kept a direct answer at that point, not necessarily all the way to Celadon. The later opponents, damage, PP, and even the decision to learn another move could have changed. There is no proof of an alternate victory.

The [stock-only check](../../tools/tas/src/school/route/insurance.rs) uses the four recorded attack names, the displayed level-36 stat line and the ordinary public chart. The baseline score is 6,710,350 for declining. Replacing Confusion scores 6,796,677, Ice Beam 5,859,968, Shadow Ball 6,803,318 and Thunderbolt 4,679,265. The difference between the best two choices is only 6,641, or **0.098%** of the higher score. The scorer considers 17 single types and doesn't explicitly price coverage for a dual-type immunity.

## Matched stress test

The [alternative lesson rule](../../tools/tas/src/player/insurance.rs) protects an existing, immediate, legal attack with at least 90% adjusted accuracy that hits Bug/Ghost super effectively. Only consider changing a normal replacement that would lose the last such attack. Compare declining and all other replacements. Exclude HM loadouts and levels below 30. Do not assume a future encounter or read an enemy's moves or ability.

Synthetic level 40–48 runners, minimum 430 BST, start with four attacks, get four further offers and a 50% chance of one Potion. Compare the resulting sets in a six-opponent fight. All offers are resolved **before** selecting the stress position. Equal final sets cancel exactly, so report their count through the full denominator but simulate only discordant sets. Each pair faces the same hypothetical stats, opposing attacks and indexed battle rolls. The ordinary fixture uses the regular simplified opponent pool. The separate stress case substitutes a one-HP Wonder Guard Shedinja at one uniformly selected slot, and only reveals the ability on a blocked hit. This is a sensitivity test, not an encounter-rate model. It omits many status effects, incidental ways through an immunity, exact opponent selection and the cost of carrying the set through earlier fights.

```
skim insurance-smart STOCK.gba 98304 12288 2739180000
skim insurance-shift STOCK.gba 98304 12288 2759180000
```

|3% cap|Smart|Shifted|
|---|---:|---:|
|Different final sets|10,007|10,149|
|Ordinary clears among those sets|4,279 → 4,165 (+238/−352)|4,525 → 4,408 (+210/−327)|
|One guaranteed wall|1,506 → 4,725 (+3,303/−84)|1,629 → 4,970 (+3,429/−88)|

**Reject the 3% rule.** Both selectors lost ordinary fights. In a simple mixture of these two artificial environments, the break-even shares of forced-wall blocks would be 114/(114+3,219) = 3.42% and 117/(117+3,341) = 3.38%. Neither the stress sample nor the one real loss tells us the frequency in actual runs. Test a much smaller tie-break on fresh data instead of assuming the worst case is routine.

```
skim insurance-close-smart STOCK.gba 294912 12288 2781180000
skim insurance-close-shift STOCK.gba 294912 12288 2801180000
```

|0.2% cap, fresh cases|Smart|Shifted|
|---|---:|---:|
|Different final sets|8,815 / 294,912|8,931 / 294,912|
|Ordinary clears among those sets|3,849 → 3,851 (+126/−124)|4,113 → 4,092 (+119/−140)|
|One guaranteed wall|1,434 → 3,491 (+2,098/−41)|1,439 → 3,604 (+2,199/−34)|

The narrower tie-break still picks Confusion rather than Shadow Ball in the example. It changes about 3% of the synthetic final sets. Ordinary differences (+2 and −21) are small relative to the 250 and 259 discordant pairs, but this is not evidence of zero cost. Under the shifted selector, break-even requires about 0.96% of blocks in the forced-wall condition (21 / 2,186). Under the first selector both point estimates are positive. Neither estimate is a measured real encounter rate. Keep the ordinary policy for now. A useful next check is how often a relevant lesson and a subsequent immunity actually coexist, not how well the policy does when every six-opponent fight is guaranteed to contain the exact threat that motivated the change.
