# Pay for the levels first: Route 11

**Training before Surge nearly doubled simulated Rock Tunnel clears, even counting the runners that died in training.** That is a result on new synthetic matchups, not a claim of more blind wins. We are testing the detour prospectively. It changes nothing until after the Anne rival, the sole field partner and Cut. We still have to cross Rock Tunnel and beat all the gym trainers.

## What changes

The [old itinerary](https://github.com/vjeux/superkaizoironmon/blob/ea03924452fce76b7a5ccba013e242a0d93a8472/routes/blind/erika.inputs) went straight into Vermilion Gym. A typical runner was level 39. Route 11 has ten single-use outdoor trainers with 20 opponents at levels 26–32. These are not wilds and not trainers on the ship. Fighting them **before** entering the gym can pay twice: first against Surge, then through Rock Tunnel. The question is whether that covers ten additional ways to lose.

## Practice: compare all four itineraries on the same entrant

[Simulator](../../tools/tas/src/school/route/frontier/vermilion.rs) · [Frozen bank and assumptions](FRONTIER.md) · [Public trainer levels](https://github.com/pret/pokefirered/blob/master/src/data/trainer_parties.h) · [Route 11 map](https://github.com/pret/pokefirered/blob/master/data/maps/Route11/map.json)

Use all 83 observed Vermilion Gym entry builds in the fixed bank. Sample with replacement, draw a fractional XP bar, and use the same new opponents, parties and per-turn dice across routes. The four near trainers are Eddie, Hugo, Dave and Dillon. The full circuit adds Bernie, Jasper, Braxton, Yasu, Darian and Dirk. Moving a battle later doesn't change its synthetic occupants. The after-Surge comparison must match the direct route exactly through Surge, case by case. Every detour loss stays in the denominator. Carry levels and the same single 20-HP item across the entire exercise. Center healing never restores a spent item. No heals between trainers inside locked blocks. Route 9 is represented by four trainer parties and the tunnel by nine. The endpoint is beating the modeled tunnel trainers, not a verified map exit.

### Independent cases at the normal search budget

Each row counts successes out of **8,192** starts per model, at 12,288 search visits. The order of the columns is fixed, including for the linked route commands below.

|Model and gate|Direct|Four before|Ten before|Ten after|
|---|---:|---:|---:|---:|
|Smart-style: Surge|3,983|4,372|4,973|3,983|
|Surge and optional battles|3,983|4,372|4,973|3,828|
|Through Route 9|3,123|3,548|4,344|3,391|
|Through Rock Tunnel|719|944|1,413|1,183|
|Shifted: Surge|4,212|4,604|5,168|4,212|
|Surge and optional battles|4,212|4,604|5,168|4,082|
|Through Route 9|3,370|3,811|4,541|3,642|
|Through Rock Tunnel|894|1,198|1,712|1,434|

Ten before vs direct gained 740 tunnel clears and lost 46 in the Smart-style run; gained 867 and lost 49 under the shifted model. Ratios 1.97× and 1.91×. The initial cheaper screen (4,096 starts, 1,536 visits) gave 360 / 466 / 706 / 580 and 433 / 541 / 789 / 683. These are new synthetic cases, **not new entrant populations**. Eight thousand samples cannot remove the selection and model error of having just 83 real entrants. In particular, this gives a generous free walk to an outdoor Center between optional battles, ignores travel encounters, status attrition and new move lessons, and uses approximate stat growth. The synthetic effects cannot be multiplied by other proposals as if independent.

```
skim vermilion-xp-smart STOCK.gba entries.tsv 4096 1536 3005010000
skim vermilion-xp-shift STOCK.gba entries.tsv 4096 1536 3015010000
skim vermilion-xp-smart STOCK.gba entries.tsv 8192 12288 3025010000
skim vermilion-xp-shift STOCK.gba entries.tsv 8192 12288 3035010000
```

## Check the actual controller before the pilot

[Walking code](../../tools/tas/src/walk/eleven.rs) · [Guarded UI test](../../tools/tas/src/late.rs). The ineligible fixed movie cartridge was used only to exercise the route. From its two-badge post-Cut field fixture, the direct and unassigned paths each reached Vermilion Gym in 1,187 frames with no extra wins, level 39, 186/186 HP. An unknown arm refused at frame zero. Early training implementations got stuck trying to walk to an occupied tile and chasing a walker from a parallel column. The corrected version approaches from off the patrol lane, steps into the lane and limits exposure instead of circling. The final training case walked the actual input segment, beat ten trainers, healed and arrived at the same Gym door (5,19) in 37,234 frames, level 42, 200/200 HP. That tests the menus, movement, XP and actual cost on **one UI fixture**, not an eligible victory or a comparison on a blind cartridge. No snapshots or extra inputs are available in real attempts.

## Real feasibility test, fixed before launch

[Assignment](../../tools/tas/src/eleven_trial.rs) · [Outdoor controller](../../tools/tas/src/walk/eleven.rs) · [Itinerary](erika.inputs)

Games **679,939–778,242** inclusive, eight waves of 12,288. Every fourth assignment starting with the first is direct; the other three try training. That is exactly 1,024 direct and 3,072 training per worker per wave, with independent predealt games. Only an arm name reaches the player. No choice of assignment by runner quality. No repeat of any draw. The controller logs the assigned route **before** taking it. Both arms use the same later Repel policy. After the window the switch defaults to off.

The training arm attempts each of the ten trainers once in circuit order, taking the visible item near the start. There is no requirement to find a particular opponent or to win the optional fights before they count as exposure. Seek the two walkers by visible position, not by inspecting their movement state. Do not wait for a facing. Come back to the legal Vermilion Center on foot for injury, status or low PP, and always again before the gym. An intervening trainer still has to be fought. Count actual wins, not talks. The detour can lose to a trainer, a wild, or poison; arriving for an optional fight is not itself a success.

Count all assigned draws and keep the separate pre-divergence entry marker. Report trainer wins on Route 11, returns and technical holds, third badges, and **Lavender rival menus per arm entry** (the main downstream check); a runner lost before entering the gym is still a loss for the assigned route. Also give per-assignment counts. Do not compare trainer-win totals as progress: this route can add ten without reaching a new story milestone. Inspect every detour hold. A missing assignment, a mismatch or too few arrivals prevents any superiority claim. Historical reach predicts only about 21 eligible runners across the entire pilot. This is a feasibility check, **not** a powered test of win rate. No automatic permanent promotion.
