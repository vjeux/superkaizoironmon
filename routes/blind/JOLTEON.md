# Jolteon at the last opponent of the Rocket Hideout boss

[Game 508,968](waves/507907/508900/508968.txt) reached a new point in the story without beating a fifth gym. Both this run and [Porygon2](waves/139267/continued-141709/141709.txt) defeated Erika. Porygon2 won more trainer battles (80 vs 75), but Jolteon beat the fifth opponent in the Hideout boss battle and reached the sixth. Trainer counts vary with optional battles. Neither run obtained the Silph Scope or reached the required Safari change of runner.

[Controller tape](waves/507907/508900/508968.route) · [292 decisions and alternatives](waves/507907/508900/508968.tsv) · [stock badge audit](waves/507907/508900/508968.badges.tsv)

## Why this runner got there

The starter was **Ledian**, level 6, outside the learned crossing comparison. Its original score was 11,220, below the 20,000 keep threshold. The first eligible encounter in the Forest was level 8 Jolteon, public base total 525. Decision 5 committed before inspecting the catch. One ball worked. Only later did the planner see Effect Spore and 51 Special Attack at level 8. At level 52 the effective Special Attack was 313, against just 45 Attack. Fury Attack had plenty of uses but was a poor substitute for an exhausted special move.

The Hideout fight began with 93/118 HP, three Luster Purges and six Blaze Kicks. Trainer names are randomized; the boss here appeared as Cyclist Veronica. Dodrio went down to Blaze Kick. Jolteon passed on Bone Club after leveling up. It spent one Luster Purge on Camerupt. Against Poliwrath, Fake Out and Blizzard dropped Jolteon from 96 to 43 HP. It finished Poliwrath and Nidoking with the other two Luster Purges. Nidoking brought rain. Blaze Kick still knocked out Venomoth, but that left the sixth opponent: a level 44 Gyarados at a full bar.

**Decision 292:** Razor Leaf hit first and crit. Gyarados survived and Shadow Punch ended the run. There was still one kind of HP medicine offered, Energy Powder (+50). We know neither Gyarados's exact remaining HP nor how much damage that Shadow Punch could have done against a healed runner.

## Would using the medicine have been better?

The [isolated test](../../tools/tas/src/player/tree/jolteon.rs) rebuilds the displayed menu using public base stats and type matchups. The original budget reproduces the journal's forecasts exactly. It changes the simulated cost of consuming the heal, not the recorded game. A 16× search uses many more samples from the same model, not 16× as many independent opponents.

```
cargo test --bin skim jolteon_prices -- --nocapture
```

|Search budget|Base item cost|Razor Leaf: clears, utility|Energy Powder: clears, utility|Choice|
|---:|---:|---:|---:|---|
|12,288|380|3,261/4,608; 9,473|3,286/4,608; 9,344|Attack|
|12,288|190|3,283/4,608; 9,654|3,291/4,608; 9,651|Attack|
|12,288|0|3,273/4,608; 9,748|3,298/4,608; 9,933|Heal|
|196,608|380|53,122/73,728; 9,638|53,113/73,728; 9,448|Attack|
|196,608|190|53,138/73,728; 9,754|53,110/73,728; 9,723|Attack|
|196,608|0|53,187/73,728; 9,899|53,180/73,728; 10,015|Heal|

The planner ranks utility, not just clears. It doubles the base item charge in long fights, but also values surviving HP and usable attacks. The cost affects later actions in the simulated duel too. At the original price the apparent 25-clear advantage of healing **reverses** at the higher budget: attacking leads by just nine in 73,728 visits. Pricing the medicine at zero changes the chosen move at both budgets without a reliable survival advantage. The exit route still has a trainer before the planned Center. There is no evidence that simply removing the charge would have beaten Giovanni. Keep the live price unchanged and test a continuation that includes the exit, not just this duel.
