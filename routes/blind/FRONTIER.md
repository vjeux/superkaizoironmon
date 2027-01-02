# Practice the parts we almost never reach

A late-game policy that waits to learn from consecutive real visits to Giovanni gets almost no feedback. A synthetic test starting with an average random Pokémon asks the wrong question too: the runner reaching a locked segment is not an average draw. Use actual, publicly observed **entry builds** and give them new hypothetical challenges. The original games are over. None of their inputs or outcomes change.

## First measure the funnel

`review-round frontier routes/blind/waves entries.tsv` uses the same strict ordered-journal reader as the strategy review. The cohorts are the 16 full waves from 65,539 through 262,146 and the 15 from 335,875 through 520,194. Exclude the interrupted six-wave pilot as a whole. These are fixed cohorts of originals, not the totals for all play. An extension does not replace an original ending: for example, Porygon2's original hold was in Celadon Gym, so its extension is not a second Hideout entry in the table.

|Milestone|Original draws reaching it|
|---|---:|
|Assignment|380,928|
|First Forest trainer decision|81,126|
|Pewter gym|7,166|
|Boulder Badge|1,002|
|Mt Moon|818|
|Cerulean rival|600|
|Bridge|443|
|Cerulean gym|379|
|Route 25|127|
|S.S. Anne|89|
|Vermilion gym|83|
|Route 9|34|
|Rock Tunnel|30|
|Lavender Tower rival|7|
|Celadon gym|6|
|Hideout guard|1|

Other than the explicit badge and assignment, these are **trainer menu sightings**, not claims that a whole map was cleared. Attrition between milestones includes wild battles, other trainers, field losses and holds. The relevant unit is passing a block with enough resources to continue, not winning a single matchup. As an illustration, doubling the chance at seven distinct bottlenecks would compound to 128× if none of those gains came at the expense of the others. That arithmetic is not a forecast or a measured gain.

## What the bank contains

[Extractor](../../tools/tas/src/bin/review-round/strategy/frontier.rs) · [synthetic practice](../../tools/tas/src/school/route/frontier.rs). Exactly 7,665 first menus at six checkpoints, including runners that immediately lost. Fields: checkpoint, own species, level, HP, ability, displayed effective stats, public status, four move names and PP. The file contains no encountered opponent, actual next move, outcome, world identifier, controller input or saved state. SHA-256 `d81705a16c0b3e259d75c67faff3804c32f15a7e2e6442c2e130be63ba4a9765`. Training rejects any other bank and any cartridge other than the unmodified stock reference. Twelve status-affected Misty entries remain in the bank but are excluded from this first exercise, whose simulator does not handle starting status. No other entry was dropped.

## First exercise: how much can resources change survival?

**Two extra levels had a bigger effect than the larger heal at every gate in both screens.** This is a reason to measure the XP opportunities and the danger of actually earning them. It is not a reason to blindly fight more trainers. There are only so many legal fights before Pewter, and taking a risky fight to earn a level can be worse than going straight to the gym.

Paired segment clears out of 4,096 per row, Smart-style / shifted opponent policies. The two outer runs took 202.05 and 202.49 seconds respectively. The four arms within each run share the same cases.

|Segment|20 HP|50 HP|20 HP and +2 levels|50 HP and +2 levels|
|---|---:|---:|---:|---:|
|Pewter|80 / 106|167 / 215|324 / 350|556 / 615|
|Misty|1,041 / 1,125|1,413 / 1,551|1,607 / 1,721|1,983 / 2,132|
|Surge|1,922 / 1,983|2,273 / 2,314|2,428 / 2,480|2,753 / 2,788|
|Rock Tunnel|1,121 / 1,227|1,469 / 1,562|1,618 / 1,723|1,959 / 2,057|
|Erika|1,031 / 1,046|1,190 / 1,223|1,468 / 1,502|1,634 / 1,659|
|Hideout including exit|3,528 / 3,588|3,678 / 3,729|3,764 / 3,805|3,853 / 3,879|

**Calibration warning:** only 80/4,096 (2%) passed Pewter in the first synthetic baseline, while 1,002/7,166 (14%) of the real Pewter entrants got the badge. These are not the same conditions. The exercise gives everyone a single 20-HP item, an approximate level schedule, and opponents with a damage-heavy move pool. In particular it misses in-fight growth at Pewter. Do not trust these absolute win rates or promote a route based on them. The entire Hideout row describes just one entry build, and some of the fourth-badge winners' best features are not representative. Use this as a stress test and check sensitivity to more realistic moves and growth before betting actual games on any change.

## How much of that result was an artifact of missing XP?

The [XP variant](../../tools/tas/src/school/route/frontier.rs) uses the public base EXP of each synthetic opponent from the clean stock reference. The solo, untraded runner receives `floor(1.5 × floor(base × level / 7))` after an enemy faints, before facing the next one. See [FireRed's calculation](https://github.com/pret/pokefirered/blob/master/src/battle_script_commands.c#L3166-L3235). Use the Fluctuating thresholds with a shared, sampled fractional starting bar (not read from any real game). Stats still scale approximately, not including EVs, evolution or new move offers. The implementation checks the displayed EXP rewards from the Dodrio, Nidoking and Venomoth in the [Jolteon run](JOLTEON.md).

```
skim frontier-xp-smart STOCK.gba entries.tsv 4096 1536 2965010000
skim frontier-xp-shift STOCK.gba entries.tsv 4096 1536 2975010000
```

Same cases as above, not an independent replication. The runs took 225 and 227 seconds. Clears out of 4,096 each:

|Segment|20 HP|50 HP|20 HP and +2 levels|50 HP and +2 levels|
|---|---:|---:|---:|---:|
|Pewter|304 / 345|499 / 576|604 / 699|907 / 1,055|
|Misty|1,100 / 1,189|1,486 / 1,599|1,617 / 1,749|2,021 / 2,164|
|Surge|1,966 / 2,017|2,326 / 2,371|2,449 / 2,516|2,787 / 2,828|
|Rock Tunnel|1,106 / 1,199|1,458 / 1,550|1,576 / 1,671|1,916 / 2,028|
|Erika|1,057 / 1,074|1,214 / 1,240|1,468 / 1,502|1,638 / 1,648|
|Hideout including exit|3,538 / 3,594|3,682 / 3,729|3,756 / 3,801|3,843 / 3,877|

Accounting for trainer EXP moved the Pewter baseline to 7.4% / 8.4%, still below 14%. It **halved the apparent level advantage** in the Smart-style Pewter screen, from 324/80 ≈ 4.1× to 604/304 ≈ 2.0×. Two extra levels still beat the medicine upgrade in every row. This isolates the value of arriving stronger; a real detour can lose the runner before it earns that XP. No live policy was changed by this test.

## Is it worth *earning* the extra level?

**Keep taking the Route 22 rival when healthy.** With one Potion and a Smart-style opponent, 2,396 of 16,384 synthetic runners lost the extra battle. Only **47** of those would have beaten Brock going directly. The rival route gained 382 otherwise missed badges and lost 115, counting *every* death. This is a reason to keep the existing choice, not an improvement over the live player.

Use the first trainer menu on Route 22, not the later Pewter survivors. The same 380,928 closed assignments gave 7,963 entries with six previous wins; 7,194 went on to win the seventh fight. There were no incomplete entrant menus, and 64 had holds somewhere after reaching this menu. As before, export only the runner, not the game identifier, opponent, action or result. SHA-256 `0d3e26957be61ea9100119f8817ccd435412554a6acdc8135e69a55bc9ac2546`. Two runners already had a status unsupported by the simulator; 7,961 remained, **including 15 below full HP**. We start at the first menu, not the town exit, so losses before that menu are outside this comparison.

```
review-round rival-bank routes/blind/waves rivals.tsv
skim rival-xp-smart STOCK.gba rivals.tsv 16384 3072 2985010000
skim rival-xp-shift STOCK.gba rivals.tsv 16384 3072 2995010000
```

[Matched route test](../../tools/tas/src/school/route/frontier/rival.rs). The direct route goes to the Center and Pewter Gym. The other route must first beat two synthetic level-14 opponents, then heals at a Center. Give both the same initial EXP progress, gym opponents and turn rolls. The Center restores HP and PP, **not** spent medicine. Each supply assumption is a distinct sensitivity check on the same builds, not another independent sample. No new move lessons, wild travel, EVs or evolution are simulated. For the diagnostic column, remove the rival XP (including partial progress) but keep the deaths and item cost.

|Opponent model, one-use supply|Rival beaten|Direct badges|Detour, XP removed|Detour with XP|Gained / lost|
|---|---:|---:|---:|---:|---:|
|Smart, none|13,669|540|503|782|312 / 70|
|Smart, 20 HP|13,988|680|603|947|382 / 115|
|Smart, 50 HP|14,583|1,277|1,039|1,513|493 / 257|
|Shifted, none|13,924|613|576|906|348 / 55|
|Shifted, 20 HP|14,217|804|718|1,123|427 / 108|
|Shifted, 50 HP|14,742|1,415|1,124|1,683|524 / 256|

The overall advantage survives both opponent models and each supply assumption. There is much less evidence for the smallest subgroup: among 762 Smart-style cases starting at level 16 or below with a Potion, the comparison was 17 vs 19 badges. Do not tune an exception on that margin. **Do not extrapolate to every optional trainer.** The next question is whether taking lower-level outdoor battles near Vermilion helps enough across multiple locked segments to cover the additional risk.

## Reproduce the first exercise

```
review-round frontier routes/blind/waves entries.tsv
skim frontier-smart STOCK.gba entries.tsv 4096 1536 2965010000
skim frontier-shift STOCK.gba entries.tsv 4096 1536 2975010000
```

Sample equal numbers of exercises per gate, with replacement. Compare four hypothetical starting conditions on the same build, opponents and turn-indexed draws: one 20-HP heal, a 50-HP heal instead, two extra levels instead, or both upgrades. Medicine uses a battle turn. HP and PP carry between the fights of a block. These are sensitivity probes, **not** free resources offered in an actual game. For a route change to count we also have to model how to get those resources, including the cost of detours, trainer fights and wild encounters.

Each new opponent has synthetic stats, attacks and choices, none available to the planner except through the simulated public view. This uses a reduced search budget, approximate growth, representative trainer levels and partial mechanics; it does not simulate all abilities, statuses, lessons or the walk between fights. There are only six independent Celadon builds and one Hideout build. A thousand different opponents for one runner are not a thousand different runners. Compare paired outcomes within a gate, never multiply raw clear fractions across these selected cohorts. Only fresh, independent, legal runs can establish improved game progress.
