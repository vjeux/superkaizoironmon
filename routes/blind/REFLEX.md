# Can search teach the next decision?

Jiayi Weng's [Beating Neural Nets with Code](https://trinkle23897.github.io/beating-neural-nets/) describes a Go player that learns patterns from search rather than forgetting all of its work. Its ImageNet example uses a directly fitted ridge classifier. This is a small adaptation of both ideas: learn **the value of a decision**, not the identity of a winning seed. It isn't self-play against another runner. There are no live games in this experiment.

## One decision: keep or scout before Rick

`skim reflex STOCK.gba 32000 1536 662700000` (stock US 1.1 only). The [Rust experiment](../../tools/tas/src/school/route/reflex.rs) uses the same synthetic opponent sequences with the same indexed dice to compare keeping the starter and scouting. It estimates the difference between outcomes via two 18-coefficient ridge fits. Winning through both trainers earns one point and having a Potion left on a win earns 0.15 more. That bonus is a design assumption. The only features are known before scouting: level, own stats, move strength/coverage and setup, plus interactions such as speed × offense. The decision sees neither the candidate nor the opponents. Coefficients print on completion.

* Train on 32,000 synthetic pairs. Choose between five rules on **another** 16,000, maximizing the worse of the two changes relative to the deployed cutoff. Rules 0/1 are the 20,000 and 45,000 thresholds. Rules 2/3/4 are positive harsh advantage, positive average advantage and harsh advantage above 0.025. Freeze the selected rule before scoring test cases. Rule 3 won selection.
* With the Smart-style test opponent on 32,000 fresh cases, two-trainer clears were 6,501 → 6,946 (735 gains, 290 losses). Clears with Potion were 3,851 → 4,122. With harsh scouting on those same cases, clears were 4,226 → 4,342 (395 gains, 279 losses) and clears with Potion 2,422 → 2,484. The first fight alone regressed by 23 under harsh scouting. The objective is the whole stretch.
* On a further 32,000 cases with a different attack selector, clears were 7,203 → 7,631 (ordinary) and 4,756 → 4,861 (harsh). Potion wins were 4,132 → 4,411 and 2,687 → 2,757 respectively. Don't add the normal and harsh sample sizes: each pair shares scenarios.

## Full search and a control for scouting more often

`skim reflex STOCK.gba 24000 12288 692580000` refit on a fresh training split and repeated selection on 12,000 development examples. Rule 3 won again. I also froze a plain strength threshold of 25,380 that scouts at about the learned frequency on development data. On 24,000 unseen cases the model scouted 20,448 times and this control 20,415. It gained 355 clears and lost 240 against that control (+115), or 286 vs 163 (+123) under harsh assumptions. That suggests *which* starters it replaces matters, not just how many.

Versus the current 20,000 cutoff: 4,992 → 5,262 clears (20.80% → 21.93%), with Potion 2,968 → 3,161. Harsh: 3,220 → 3,304, with Potion 1,869 → 1,927, despite 50 fewer wins against Rick alone. Alternative attack selector on another 24,000: 5,462 → 5,742, or 3,657 → 3,728 under harsh assumptions. A fitted advantage is a ranking, not a calibrated probability.

**Offline only.** The trained rule scouts more often (27,417 rather than 24,115 times in the first test). It is not yet evidence to scout that often in a real game. The generator gives the runner three attacks and a setup move, fixed XP increments, one potential high-total catch and a stylized mortality/capture model inherited from [checkpoint tests](CHECKPOINTS.md). It omits much of the actual danger of traversing the grass. Before live adoption, check more diverse moves and realistic travel risks. It does not establish a higher Brock success rate.
