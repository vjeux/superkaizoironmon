# A duel clear is not a finish before Perish Song

[Crobat #474812, decisions 265–268](waves/471043/474800/474812.txt) reached the Tower rival with three badges. The first opponent landed Kinesis, so nominal 100-accuracy moves were no longer certain. Crobat was also paralyzed. The third foe used Perish Song. Here are the relevant **observed** events, not an alternate playthrough:

- Against Ludicolo, Drill Peck missed on the activation turn and again on the next turn. Crobat's own displayed counts were 3 and 2.
- Drill Peck knocked out Ludicolo. Wigglytuff appeared, rain started and **Crobat's count fell to 1**. The opposing replacement did not remove the effect.
- With 125/133 HP, Crobat missed Drill Peck and its count fell to 0. The run ended at frame 389,915.

The original evaluator gave Drill Peck 4,580 clears in 4,608 visits. That was a forecast about eventually beating **one foe** if the timer did not exist. The regular search can spend nine turns. Here it did not have nine, or even two.

## What the corrected forecast can and can't do

`cargo test --bin skim perish -- --nocapture` runs an isolated public-view example. No cartridge, opposing stats, unseen attacks, actual RNG, controller replays or changes to that game. The old model reproduces every logged action's visit count, utility, clear and KO count at the last prompt. With one tick left, treating Wigglytuff as the **last** opponent, Drill Peck drops to 2,276 clears in 4,608 visits and Hi Jump Kick scores 2,267 in 4,608. In the actual route the rival uses five slots, as also seen [here](waves/176131/180100/180112.txt) and [here](waves/434179/442700/442747.txt). Wigglytuff was only the fourth send-out. Even a knockout would leave another slot. With that reserve modeled, all four moves score **zero** surviving clears. No claim that a different final move would have saved the run.

The [clock](../../tools/tas/src/player/tree/perish.rs) reads only an explicit own-side count, not the cast announcement or an opponent's count. It survives foe replacements and does not infer extra turns from repeated menus. In sampled combat it ticks once per turn including healing, recharge, paralysis and misses, after delayed hits. Finishing the whole battle bypasses that turn-end check. See [FireRed turn-end handling](https://github.com/pret/pokefirered/blob/master/src/battle_util.c#L1064-L1130). Outside known non-final cases the model still approximates the current opponent as the last one. It does not predict an unrevealed Perish Song, simulate simultaneous opponent expiry, or solve the full remaining party.
