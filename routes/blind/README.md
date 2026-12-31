# Blind Super Kaizo IronMON — in progress

The earlier [movie](../../README.md) uses timing manipulation. The [intermediate experiment](../natural/README.md) stopped manipulating in-game rolls but still screened worlds and consulted hidden information. **Neither counts here.** No blind victory yet.

## Current single-game protocol

The batch results below are historical. We now play **one** fresh world at a time, no voluntary stat retirement, with a [decision journal and review](COACH.md) before each next draw. The latest [search engine](ENGINE.md) runs counterfactuals on synthetic models only, never on the live game.

## What counts

The [Super rules](https://github.com/PyroMikeGit/SuperKaizoIronMON/tree/9b547782744e7b8bde5cf7051ae07caa41c95667) inherit the [standard rules](https://gist.github.com/valiant-code/adb18d248fa0fae7da6b639e2ee8f9c1#standard-ironmon-ruleset), including *Don't Give Up Without a Fight*. Pick before looking. If the chosen ball is banned, take the next in the predetermined order. Play the lab before deciding to retire. Lose a run, get a different randomization. No favorites, nemesis or shiny exceptions in this policy.

* `blind-deal deal` draws 48-bit ZX worlds and independent, uniform permutations of the three balls from the OS. It rejects duplicates and the entire low-numbered region used by earlier research, not any species or matchup. All draws are written and synced **before** generation. The first digit is the ball to take, from left to right. Further digits are only for prohibited starters. There is no seed scorer, no picking from an inspected set and no holding a winning prefix to try another outcome. A bug or invalid attempt must be reported as such, not silently replaced.
* Runs may execute concurrently, but one run cannot learn from another during play. Each starts with a blank save. The emulator gets the world; the strategy gets neither its bytes nor its seed, its log, or future opponents. The launcher uses the normal adapter to build the first world (only the seed/settings checks inspect its ZX log); later worlds don't request logs. `blind` cannot accept a checkpoint or an external input program. The emulator's restore function is dropped before input. Delays are fixed UI conventions, never selected by a roll. No alternate moves are tried on the cartridge.
* This is a TAS, not a claim of manual play or of playing from pixels alone. The controller uses tracker-style read-only access to navigate the map, handle UI prompts and read information available in play, such as the runner's own stats, moves, status and PP. The visible opponent's species and level are the only opposing battle fields allowed. The opponent's health is read from the **48 pixels of the displayed bar**, not numerical HP. The decision code has no opponent move list, ability, IVs, current stats, exact HP, held item, reserves, AI choice or RNG. The clean, hash-checked stock game is the reference for type matchups, original base-stat totals, maps and move properties. The first pilot preceded the runtime address allowlist, so its log also included the trainer's ID after a win; that ID wasn't passed to the player.
* The player compares plausible spreads based on public species totals, rather than looking up the actual spread. It estimates two-turn sequences, adjusts for priority, accuracy, recoil, drain and drops in power, and records which hits actually moved the bar. A level-up offer is considered only when it appears: compare replacing each slot on coverage and PP over the full type chart. Retreat to a Center when needed where the rules allow it. Those are predictions under uncertainty, not a solver for every battle effect. The fixed early route targets Forest experience before the optional Route 22 rival and deals with the Nugget and Misty as a single commitment.

## Evidence and reproducibility

[First draws](draws-001.tsv), SHA-256 `9b4feac1c3ca6848675f1f60ce7097a31781833d3d4659e7df21c0db4a96afd8`, and [all 96 outcomes](pilot.tsv). 64 lab losses, 32 lab wins, 24 voluntary retirements after a win, eight later losses. None beat Brock. [Draw 6's log](pilot-006.txt) and [controller inputs](pilot-006.route) follow Miltank through the lab and all five Forest trainers. The run ended before reaching the next Center. It wasn't retried. [Next 960 draws](draws-002.tsv) were fixed before starting the next batch, SHA-256 `2570ec7df54a02718bfa2351fd785ad122ed1318ad5c2db06028c2efd460e6f0`.

The [second batch's raw results](results-002.tsv) have five unfinished lab menus: the policy had no modeled action. For each we reconstructed the open menu by playing the recorded prefix verbatim from blank boot, then [finished that fight](lab-completions-002.tsv) with a broader legal fallback, without changing any prior input. No faint or completed battle was retried. Four lost and one won and retired. After the lab, one field timeout and one unsupported Forest turn count as controller stops, not gameplay wins or deaths. Two runners reached Brock but neither beat him. Including the first pilot, that makes 1,056 lab fights, 289 lab wins, no Boulder Badge. The [next 4,800 draws](draws-003.tsv) were fixed before launch, SHA-256 `7ca5a9a9e066fa44843a82938b2a93d6df9f9daba0a4d8e1febf52274f136fee`.

## First blind Boulder Badges

[Batch 3](results-003.tsv), using the policy at `03b5697`, had 1,320 lab wins from 4,800 draws. [Six exceptions](lab-completions-003.tsv): one had three banned balls, three used up everything except prohibited healing moves and two exceeded the safety cap. The last two continued from the exact recorded inputs and lost. No further input on any dead run. Two later field timeouts and three unsupported non-lab turns are controller stops, not wins.

* [Weezing, draw 1999](weezing.txt) — [controller tape](weezing.route), seed `82570731955767`, ball order `123`. Beat Brock, got through Mt Moon, then lost to the Cerulean rival in 187,609 frames. Dragon Rage dealt fixed damage early but failed to keep pace. Relicanth survived, paralyzed Weezing with Thunder and moved first.
* [Arcanine, draw 2870](arcanine.txt) — [controller tape](arcanine.route), seed `186713302445071`, ball order `312`. Won 27 trainer battles and reached the fifth trainer on Nugget Bridge. At frame 217,267 the visible text disclosed Levitate. The old policy kept using Ground moves against Magnemite anyway. After 13 such choices it lost to Explosion. This is a **loss**, not a point to branch. Both badge runs were regenerated from the clean cartridge with the original policy; their tapes and decision logs matched byte for byte.

The next policy records battle messages after attacks, distinguishes a miss from an immunity, and applies a revealed immunity to **all** attacks it covers. It follows Color Change and defensive stages, visits the Route 1 clerk for the free Potion and collects early items before seeing their contents. It weighs an in-battle heal against damage just seen. `skim dialogue ROM ROUTE START_FRAME` passively reads displayed text on a completed tape. The [next 3,200 draws](draws-004.tsv) were committed before running that policy, SHA-256 `3fc7310c9b4db32c2efe40a7ab20ccf175fcc80bccf6c3b05704e33d9a74bc12`.

## First blind Misty battle

[Batch 4](results-004.tsv) used `209cce1`. Of 3,200 draws, 843 won the lab including [one of six interrupted fights](lab-completions-004.tsv) completed from the exact existing inputs. The interruptions were repeated invalid menu actions, **not** 320 executed attacks. The controller now recognizes the game's Choice Band and Imprison messages instead of trying the rejected move again. Draw 2324 ran out of everything except Heal Bell, which is banned. Three bag stops, two field timeouts and two unsupported post-lab turns are not claimed as deaths. Seven runs beat Brock; six ended in Mt Moon. That's nine Boulder Badges in the first 9,056 draws, counting all outcomes. No Cascade Badge yet.

[Draw 174](vaporeon.txt), seed `16489083396121`, order `312`: Vaporeon took the Route 1 sample and used it against Registeel in the Forest after Super Fang. It beat Brock, crossed Mt Moon and cleared Nugget Bridge. Giga Drain on the Rocket's Starmie left just 18/84 HP, with no permitted Center visit before Misty. Vaporeon beat both gym trainers; Thunder paralyzed Misty's lead Gardevoir but didn't knock it out. Earthquake ended the run. The [213,650-frame tape](vaporeon.route) and its decision log regenerated byte-for-byte. This fight wasn't retried.

[Batch 5](draws-005.tsv) was drawn independently before launching, SHA-256 `69b3b5ec50b4b5728e793666635b88f82398b0cdfe12e40e0cf28f600e25dd32`. The route adds nonrenewable pickups before entering Moon and goes directly for the ladder instead of seeking each optional first-floor fight. That's a tradeoff: less XP against the rival but more HP and PP for the fossil stretch. The controller also has an experimental route through the next two gyms. These are plans, not claimed wins.

## First two blind Cascade Badges

[Batch 5 results](results-005.tsv) at `e5f3fb8`: 9,600 unscreened draws, 2,457 lab wins, 12 Brock wins. Four draws had three banned starters. Two lab fights halted with no modeled move (7758 and 8487); these are **not** wins or deaths. Two different blind starts, both Milotic, beat Misty, the Anne rival and finished the ship segment with 42 trainer wins. The route checks the badge mask before leaving Cerulean. No Surge win yet.

* [Draw 5647, order 123](milotic.txt), seed `25431264225738`: [290,761 frames](milotic.route). Sharpedo survived ThunderPunch with one column on its bar; Giga Drain finished the Misty fight. After getting Cut and catching the field partner, Milotic entered the Vermilion gym. Granbull used Leech Seed, Magical Leaf and Milk Drink. The controller rotated attacks but could not overcome the healing. This run is dead.
* [Draw 9544, order 321](milotic-teleport.txt), seed `126668409446416`: [323,764 frames](milotic-teleport.route). Milotic had 26/162 HP before its last Earthquake against Misty's Magmar. On Route 6, both balls failed and the wild Bellossom used Teleport. The helper routine expected another battle prompt; this is a **controller stop**, not a death. Both Milotic decision logs and input files reproduced exactly with the [native search core](../../FAST.md).

[Batch 6](draws-006.tsv), fixed before launch, SHA-256 `8691132fe9fb55b7ca6a488a20bc0c619bcf360b22070f1d7e32b61ca41ffeb3`: [640 outcomes](results-006.tsv), 178 lab wins, one three-banned draw, one more Brock win. A fast but weak starter can now look for a new runner on a fixed Forest walk. The first eligible candidate meeting the level and species thresholds is committed to **before** seeing its stats. Nine such commitments; none of those attempts earned a badge. No checking multiple candidates after capture. The old starter goes to storage. This is distinct from the mandatory later Safari pivot.

Across the first six ledgers: **19,296 draws, 5,087 lab wins, 22 Boulder Badges, two Cascade Badges**, no blind win. All timeouts, unmodeled turns and other controller stops remain in the raw ledgers. Performance tests of historical runs are never new attempts.

## First native batch

[Batch 7](draws-007.tsv), SHA-256 `011521881a5782e778b1e6791255c1ed72a1209c6fb2958a7f9665b08bc8cbf1`, ran at `493f4fd` on the [headless engine](../../FAST.md). All [4,800 results](results-007.tsv) are in draw order. The 160-worker pool took 555.9 seconds including ZX generation after the first cartridge. Four draws had no legal starter and two lab menus had only Heal Bell or Slack Off left; neither move was used. 1,273 lab wins and four Boulder Badges. All four badge runs regenerated on **unmodified stock mGBA** with identical decisions and inputs: draws 57 (Mt Moon), 792 (lost in Misty's gym), 2979 and 4452 (Cerulean rival). The first seven ledgers total 24,096 draws, 6,360 lab wins, 26 Boulder and three Cascade Badges.

[Draw 2979](snorlax.txt), order 213, seed `142304718709331`: Snorlax beat Misty after taking two Dragon Rages from Blastoise. The route cleared the S.S. Anne and caught a field partner. At the tree outside the Vermilion gym the route stopped: the bag macro had opened Teachy TV instead of the TM Case. The [original 305,221 frames](snorlax.route) are frozen. `skim menus` can show the visible bag selections during a passive stock replay. The repaired route locates the TM Case in the player's own Key Items, checks the selected disc and selects the second party slot without inspecting the partner.

## The first Thunder Badge

`finish-field` accepted only the two specific unfinished field stops above, checking the exact tape, cartridge digest, status, location, live lead, badge mask and party size. It replayed every existing button from boot before adding any input. No loss or completed fight was retried and neither continuation counts as a new draw.

* [Snorlax continuation](snorlax-surge.txt) and [complete tape](snorlax-surge.route): the TM Case was first, not second. Snorlax stayed in the gym through all three trainers and Surge. Jirachi showed Counter; Bonemerang finished it. The team beat all six, checked badge mask `07` and left the gym. On the way to Rock Tunnel a Clefable hit hard with Take Down. At 30/158 HP against a newly sent Latios the controller spent a small heal; Brick Break ended the run at frame 340,025 after 48 trainer wins. This was a **loss**, not a checkpoint to improve.
* [Milotic continuation](milotic-balls.txt) and [complete tape](milotic-balls.route): resumed the Route 6 walk after Teleport with only three balls remaining. All failed. The five-ball budget ended the attempt, not a faint.

## Training on synthetic battles instead of searching live games

Before the change, [the last 4,800 attempts](results-007.tsv) produced 1,273 lab wins. Of these, 776 retired immediately. Only 364 made a move choice against the first Forest trainer, 128 beat that trainer, 45 beat the second, 16 logged eight wins and four beat Brock. `funnel ATTEMPT_DIR...` reads completed public-information logs, not world data. Counting what fails **per draw** matters: allowing many more runs to start the Forest will probably lower the conversion percentage *among those starts*.

We now keep slow starters and those that failed a single attack/HP cutoff. A fast weak starter can still seek a legal Forest pivot. We still retire conservatively for certain abilities. No changing the ball, restarting a lab, changing an earlier input or scouting an upcoming trainer.

`skim school STOCK.gba 160000` compares 12 sets of resource prices on the same 160,000 independently generated synthetic battle blocks. It only accepts the clean reference file. It cannot open an emulator, game log or candidate world through that command. The opponent generator samples species, stat allocations and moves using a separate deterministic sequence. The decision function is handed just the public [View](../../tools/tas/src/player.rs), not the synthetic opponent's hidden information. Randomness is paired by opponent and turn, so a slower strategy doesn't get a different team. Every block carries remaining HP, PP, one heal and stat drops. Training selects most blocks cleared, breaking ties by total opponents beaten. Testing uses different challenge IDs.

The [turn planner](../../tools/tas/src/player/race.rs) scores an attack or a heal against 48 hypothetical opponents over up to six turns, then commits **one** decision. The policy updates on the next real observation. Early fights still use the previous micro policy: our first experiment applying the change at every level regressed on the earliest synthetic fights. Status cures have their own rule. For levels 15+ this version values remaining health, preserving a heal, avoiding misses and surviving hard replies with weights `500, 40, 80, 135` respectively.

The [simulator](../../tools/tas/src/school.rs) is deliberately approximate: offensive moves, a simplified damage-based opponent, no full AI scripts, no general ability/status engine, fixed levels within a block and no map or XP simulation. Its baseline uses the earlier attack selector with a simplified healing threshold. It is a way to practice infrequent situations, **not** an estimator of the probability of beating the game. Of 320,000 held-out blocks the two unchanged early groups were tied. On the two six-opponent groups alone, the baseline cleared 14,745/160,000 versus 15,259/160,000 for the new policy (2,946 gains and 2,432 regressions). That is a modest improvement in this model, not evidence of a blind in-game improvement.

[Batch 8](draws-008.tsv) has 4,800 fresh unscreened draws, SHA-256 `37a25ecafa85c32123dc443bed96c0b37b124fb6cce71f64b6af8c8dbeea3c23`. Compare early trainer wins and badge progress per draw as well as per hour. This is a new cohort, not a replay of the baseline's seeds. The two frozen field continuations above were verified on stock at `76dfbc5` with identical logs and tapes; use that revision to reproduce them.

## Last automatic cohort and switch to individual play

[Batch 8 results](results-008.tsv): 4,800 draws in 705.9 seconds. There were 1,245 lab wins, 95 immediate retirements, 895 attempts that made a first Forest move choice, 320 first Forest trainer wins, 128 second trainer wins, 73 through the Forest, 56 with eight wins and 11 Boulder Badges. No one beat Misty. The 4,800 endpoints were 4,596 faints, 95 post-lab and five capture retirements, 47 equipment/ability safeguards, 13 unresolved move menus, 42 other controller stops and two invalid starters. The controller hit its input cap on draw 191 after repeatedly offering Helping Hand under Taunt. These are **not** 320 real turns. Different worlds, different decisions and a modest sample of deep runs prevent attributing the change in badge counts to a specific intervention.

**Next: [one game, one live decision at a time](COACH.md).** No new bulk search. The first three individual games, including losses, have separate input and decision records.

## Replaying old controllers

For the first pilot, check out `3d08183` to regenerate the old decisions, not the current strategy. For the two badge tapes use `03b5697`. Watching any of the old tapes requires no policy at all.

Build as in the [main README](../../README.md). Work outside the checkout; use your own US 1.1 clean game and a `core.so` symlink to the specified mGBA build. Use new output prefixes. `BIN` below denotes the release binaries directory. Reproduce a past tape as a check, never as an opportunity to branch.

```text
BIN/skim roll ZX_DIR STOCK.gba 237233872540304 witness
BIN/skim watch ./core.so witness/game.gba REPO/routes/blind/pilot-006.route
BIN/skim blind STOCK.gba witness/game.gba 123 reproduction
cmp reproduction.route REPO/routes/blind/pilot-006.route
```

To start independent new attempts:

```text
BIN/blind-deal deal 100 draws.tsv REPO/routes/blind/draws-*.tsv
BIN/blind-deal ZX_DIR STOCK.gba draws.tsv attempts 8
```

`stage complete` means the end of the currently authored section, **not** a win. Use the recorded controller version to reproduce decisions. No game, save, game graphics, credentials or BIOS are distributed.
