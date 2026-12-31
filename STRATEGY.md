# How the run works

The problem is to find **two** solo runs on one cartridge. The first has to unlock the Safari Zone without spending the second one's best resources. The second starts underleveled and has to clear the League without switching. The TAS uses foreknowledge, earlier attempts and frame delays; the actual [input tape](routes/26281796.route) contains no questions, retries, conditional branches or emulator state.

## Selecting the cartridge

The search fixed the middle ball, not the species. Screen 28,000,000 ZX seeds, shortlist per shard, then generate the actual cartridge for **1,760 distinct seeds**. Rank the lab, early gyms, Safari options, legal move pools and League together. [All shortlisted seeds and their scores](routes/shortlist.tsv) are here, including the bad results. `starter_dex` is a National Dex number; `pivot_internal` is a FireRed species index. A zero in the pivot columns means no plan found by this search, not a proof of impossibility. Cost is lower-is-better; it is not a probability of winning.

* 1,713 had a candidate League plan; 1,682 also had an early plan. Only **six** of the shortlists had both an early plan and a projected 30-turn League. That denominator is the biased shortlist, not all seeds.
* The winner, **26281796**, had the lowest combined cost (1,309) but not the highest starter score. For instance, 4049697's Gyarados scored 1,055 against Lapras's 995. Its best projected pivot needed 35 turns, and the model penalized the early fights more, too.
* The search used optimistic levels and favorable damage rolls. In particular, it tried **level 85** for the League. Actual arrival was **69**. No win, hit or damage result in the final trace comes from the planner. `skim bosses` lists the cartridge's trainer teams in storage order, with the first possible ability; real switches and abilities are in the [turn log](routes/26281796.turns.tsv).

## The first four badges

Lapras's randomized **base** stats are 157 HP / 11 Atk / 74 Def / 110 SpA / 77 SpD / 106 Speed. The 11 Attack is good news: the fixed stat budget went elsewhere. In Generation III an attack's type, not its contact flag or its modern category, determines which offensive stat it uses. Even Ice Punch and Crabhammer use Special Attack. The starter has Natural Cure. Use Flamethrower in the lab, learn Crabhammer over Arm Thrust at level 7, and remove the inert Poké Doll before leaving. No need to teach Lapras a TM.

Some battles really are easy once the pieces line up: Brock's entire team goes down in six turns. But Lt. Surge's Rhydon can use priority Fake Out. The first search covered 17 delays per attack, three attacks: no damage to Rhydon on any of those 51 branches. Accept the flinch and win on later turns. This was a bounded timing test, not a proof that all possible leads and timings fail.

The bigger constraint is *where to spend experience and PP*. Do the tower rival on arrival, get Tea and Fly, clear Erika, then get the Silph Scope. Return for the required ghost and Fuji, flee from the Route 12 static, use the northern Cut path toward Fuchsia. Taking too many optional fights on the way south exhausted every usable attack in an earlier attempt. Cutting past them leaves those trainers alive for the second runner.

## The pivot

After four badges, **box the only HM helper before entering the Safari Zone**. Lapras is level 58 and has beaten all four leaders. Collect the Gold Teeth and Surf. Return to the western grass and time a turn in place: the encounter check and the choice of which Pokémon actually appears are not the same random draw. One Safari Ball catches a level 41 **Crawdaunt** with Water Absorb, 77 HP, 136 Speed and 159 Special Attack. Retire, trade the Teeth for Strength, deposit Lapras, withdraw the same Seviper. Crawdaunt is the only combatant for the rest of the game.

Why such a fragile Pokémon? Its base Speed is 133 and its base Special Attack is **173**. Its 22 base HP and 14 base Special Defense make it a terrible tank. But both Water and Dark are special, so both get STAB from that 173. Save Surge's TM34, **Crunch**, until now and teach it over Swift. Keep Flamethrower and Hydro Pump. Don't use Superpower; replace it with Water Spout at 51, during the Silph rival fight. Water Spout is strongest at full HP, so a small injury early can cost a future knockout.

Train on the way back through Route 15, then the entire Fighting Dojo, then Silph Co. The last Giovanni turn in Silph leaves **0 Water Spout, 0 Crunch, 8 Flamethrower and 0 Hydro Pump** on the selected route. A different successful branch had more PP but finished a level lower. Take Sabrina, then Koga, teach Surf and Strength to the helper, fly to Pallet and surf south. Get the Secret Key, clear Blaine and then Viridian Gym. Beat the Route 22 rival and heal before Victory Road. The boulder solver searches pairs of player and boulder positions and verifies the next position from the actual field. Extra trainer fights there make the difference between arriving at level 68 and 69.

## The League: 40 PP for 30 enemies

The last Center visit is in the Indigo Plateau lobby. The actual [League turn log](routes/26281796.turns.tsv#L499-L532) shows **12 critical hits**, including four in the eight Champion choices. Compare that with **zero** criticals in Brock's six turns: the one-frame difference there was about connecting, not forcing a crit. Across the entire run the tracker saw critical damage on 119 of 531 attack choices; these are selected outcomes, not a sample of the game's natural crit rate. No player healing, PP restoration, battle items, held item, setup or switch in the five fights. A separate branch tried a visible PP Max from Victory Road; **the published run doesn't need it**. The 34 attack selections spend all five Water Spouts, all five Hydro Pumps, ten Flamethrowers and fourteen Crunches. Four opponents take two selections each: Shiftry, Azumarill, Ho-Oh and Slowbro. Everyone else gets one.

* **Lorelei — 7 turns.** Shiftry survives Flamethrower and Crawdaunt takes 8 damage. Finish it, use Water Spout on Venomoth, Crunch on Swalot and Starmie, Hydro Pump on Sandslash and Crunch on Espeon. Leave at 124/132.
* **Bruno — 6.** Spend three Water Spouts on the two Swellow and Ursaring. Ursaring's base Speed is 235 and it knows Frenzy Plant. A slow, fragile lead can't assume that higher damage solves move order. Take Banette with Crunch, Sceptile and the Destiny Bond Tropius with Flamethrower. Leave at 126/134.
* **Agatha — 6.** Nidoqueen and Aggron get Hydro Pump. Use the last Water Spout on Shuckle, which has both Sheer Cold and Frenzy Plant. Crunch Chimecho and the Drought Moltres rather than depend on Water in sun. Leave at 128/136.
* **Lance — 7.** Crunch beats the level 90 Kingdra, which resists Water twice. The last two Hydro Pumps go to Magcargo and Donphan. Flamethrower beats Heracross and Hariyama. Azumarill takes Flamethrower and Crunch; the 29 damage in between matters. Enter the final room at 99/136 with **only seven Crunch and seven Flamethrower**.
* **Champion — 8.** Flamethrower beats Dustox, then a level-up brings Crawdaunt to 102/139. Crunch beats Noctowl, but only some knockouts avoid Static. One such timing lets Flamethrower take level 95 Ariados before it can use Silver Wind. Two Crunches on Rough Skin Ho-Oh leave **30 HP**. Crunch is special but *still makes contact*. A stronger hit can leave Ho-Oh low enough to draw a Full Restore; the winning first hit does 173/232. Slowbro has 283 HP, very high Special Defense, Horn Drill and Destiny Bond. The winning first Crunch deals 134. Slowbro uses **Transform**: it retains 149 HP but copies Crawdaunt's poor Special Defense. The next Crunch finishes it even through the new Dark resistance. That's why the next logged opponent is a level 92 Crawdaunt, not a seventh team member. A final Crunch knocks out Kingler. **One Crunch and five Flamethrowers remain.**

## Two counterfactuals you can reproduce

Use the [setup](README.md#reproduce) and a private working directory with the core linked as `./core.so`. Here `SKIM`, `ROM` and `TAPE` stand for paths to the built executable, the randomized cartridge and `routes/26281796.route`. Output prefixes must be new. These tests start at power-on and then branch **only for comparison**. `clip` frame ranges are zero-based and exclude the end.

```text
SKIM drive ROM - brock clip:TAPE:0:58289
SKIM drive ROM brock now A - '*B:344'
SKIM drive ROM brock later - A - '*B:343'
```

At frame 58,635, choosing Crabhammer immediately leaves Cyndaquil at 57/57 and Lapras at 87/98. Waiting **one frame** leaves Cyndaquil at 0/57 and Lapras at 98/98. `clip:TAPE:58289:58635` gives the second result.

```text
SKIM drive ROM - owl clip:TAPE:0:874995
SKIM drive ROM owl early Right - Up - -:19 A - '*B:806' @2023c30:4
SKIM drive ROM owl late -:49 Right - Up - -:36 A - '*B:740' @2023c30:4
```

At 875,826, both attacks have **knocked out Noctowl without losing HP** and left the same PP and the same next foe. The early one shows `40 00 00 00` (paralysis); the later one `00 00 00 00`. The first one was a losing line in testing. Starting from `early`, `A -:8 Left - Down - -:13 A - '*B:450'` let Ariados move first: Silver Wind knocked out Crawdaunt from 102 HP without taking damage. In the tape, Flamethrower knocked out Ariados from 221 HP while Crawdaunt still had 102. The winning tape confirms Crunch at 875,084, **66 frames later** than the early choice. The comparison holds B on alternating frames after the hit to compare both branches at the action menu; the winning tape starts selecting Flamethrower as soon as it can.

## Why changing an earlier menu is expensive

An early route left the field-only helper in the party when walking into the Safari Zone. Rather than rely on an exception, the final tape puts Seviper in storage first. That changed the approach, party cursor, capture timing, walking counter and future battles. The running laps in Fuchsia and seemingly unnecessary menu visits are deliberate. We matched the encounter and individual stats, realigned the 128-step friendship counter and gameplay RNG, and searched for compatible audio timing at the Route 15 gate. Matching just the RNG there didn't guarantee the same future inputs would work. We rechecked later rooms, retimed the Silph teleporter, changed text advance around Koga and moved one HM confirmation by one frame. The result takes 330 more frames than the earlier experiment. Joining two lists of controller inputs is not joining emulator states: the final list still has to play uninterrupted from a blank boot.
