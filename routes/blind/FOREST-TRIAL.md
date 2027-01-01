# Forest choice trial v1: locked protocol

Before the first trial game, fix six 12,288-game waves, numbers **262,147 through 335,874** inclusive. The control takes the even offsets from 262,147, and the challenger the odd offsets. Each machine receives 2,048 games of each arm per wave. Fresh random worlds and starter orders are independent of this numbering. The controller receives only the arm label, never the ordinal or seed. There is no alternate play of any game. This is a prospective test, not a rollout of the challenger.

## Why this question

The [first rolling comparison](waves/200707/STRATEGY.md) found 179 more clears of the first two Forest trainers and 81 more Pewter arrivals, but 11 fewer Boulder Badges across equal windows. In the [next window](waves/212995/STRATEGY.md) the same pattern persisted; the windows overlap and are not independent evidence. Runners voluntarily kept are selected for strength, so comparing their raw success with the initial scouting group would be misleading.

## One change

Only healthy level 7–9 runners already eligible for the voluntary comparison with a Potion can change. Control scouts for a positive crossing-v1 score. Challenger also scouts for a score in **[−0.04, 0]**. Same catch rules, same routing, same combat. Do not vary the policy during the six waves. No fishing for a seed, reading wild stats before committing, retries, or counting only successful catches. Preserve both arm labels and the decision on the normal public checkpoint, before seeing any Forest candidate. Return to control after the six waves pending review.

## Screen, then test

`skim badge-smart STOCK.gba 32768 1536 2334190000` and `badge-shift` with offset `2354190000` used paired synthetic encounters through Brock. Among starters whose choice changes, scouting more gave 24 → 84 and 41 → 91 clears. Keeping more instead gave 121 → 7 and 135 → 8. **This first model favored catches:** all four wild slots came from an attack pool, unlike the starter.

On fresh cases `skim badge-equal-smart STOCK.gba 49152 3072 2374190000` and `badge-equal-shift` with offset `2394190000`, both starters and potential catches got the same mixture of attacks and utility. Wild attacks remained linked to the actual catch in each synthetic case. The screen counts unsuccessful searches and travel losses. Against the first selector the marginal group (10,143) went from 1,042 to 1,156 through two trainers and 48 to 111 through Brock (+82/−19); against the second (9,947), **1,164 to 1,159** through two trainers but **60 to 98** through Brock (+62/−24). Keeping more gave 118 → 16 and 127 → 17. Unchanged cases cancel in these paired differences; those totals are **not** rates for all starts. Fixed growth, simplified encounters, omitted moves learned en route and weaker battle search make these results a screen, not real-game evidence.

## Decision rule

Primary endpoint: **Boulder Badge per assigned game**, including lab losses and every hold in the denominator. Secondary: first two Forest victories, Route 25 battle menus, holds, and results among pre-treatment marginal choices. Publish interim totals, never adopt on an early lead. Evaluate only at 36,864 draws per arm: require at least 20 total badges, a positive difference above 1.96 pooled binomial standard deviations, no decline in Route 25 arrivals and no increase in holds to nominate the challenger for independent replication. Otherwise retain control. No automatic promotion. The pilot is underpowered for small effects; a tie does not establish equality.
