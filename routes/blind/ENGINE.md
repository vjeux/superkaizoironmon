# Search decisions, not worlds

**Game 36 onward:** [Rust reviews and serial rounds](ROUNDS.md) replace the per-game assistant gate. Older single-game instructions below describe the components, which remain available. Each game is still individually sealed, replayed and reviewed.

The first seven individually logged attempts had an AI assistant choose one action per prompt. Starting with [game 8](coach-08.txt), Rust answers modeled prompts. A review is still required before another game. One forward-only emulator, no timing controls, one draw, no peeking and no bulk runs. The engine is experimental; no blind clear yet.

## Why this design

* [Silver & Veness, POMCP](https://proceedings.neurips.cc/paper_files/paper/2010/hash/edfbe1afcf9246bb0d40eb4d8027d90f-Abstract.html): simulate from a belief about hidden state. A different guess about the enemy must not give a simulated player an oracle for the next action. Share search statistics by **public history**, not guessed defense or true numerical enemy HP. This implementation is inspired by that idea, not full Bayesian filtering.
* [PokéAgent Challenge, §5 and Appendix E](https://arxiv.org/html/2603.15563#S5): specialist search and RL won the battle competitions. [Foul Play](https://pmariglia.github.io/posts/foul-play/) won Gen 9 OU. It uses a compact Rust battle engine, inference from observed damage and order, and selective Monte Carlo tree search. It reports a Gen 3 OU peak of fourth. Unlike that two-player setting, we face a scripted opponent, not a rational adversary who sees our move before choosing. Normal competitive move sets are **not** a valid prior in a randomizer.
* [Metamon](https://arxiv.org/abs/2504.04395) reconstructs player-perspective logs for offline learning. Our initial use of logs is diagnosis and testing, not network training. [When Better Models Play Worse](https://arxiv.org/abs/2612.08749) motivates testing search changes in their deployed role, not treating higher iteration count or predictive accuracy as playing strength.
* A [FireRed Kaizo player FAQ](https://pastebin.com/36B03n7C) reports seven clears in 2,106 attempts, prioritizing a strong move matching offense, speed, bulk and high BST; usually taking the available trainer XP; remembering Counter, Mirror Coat, Destiny Bond and Perish Song; and planning when Repel expires before a possible poison cure in a wild battle. These are strategic hypotheses, not universal thresholds. That is **standard Kaizo**: don't adopt the resets, boss setup or late X items for this experiment. [Reimi's Super clear](https://www.gamesradar.com/games/pokemon/pokemons-hardest-challenge-has-finally-been-completed-after-15-months-and-easily-over-100k-collective-attempts-and-it-took-an-absolute-monster-crobat-to-do-it/) illustrates the importance of coverage and preserving the last heal, not proof of a particular policy. The [pinned Super rules](https://github.com/PyroMikeGit/SuperKaizoIronMON/tree/9b547782744e7b8bde5cf7051ae07caa41c95667) take precedence over player advice.

## What actually runs

[Planner](../../tools/tas/src/player/tree.rs) · [observation adapter](../../tools/tas/src/coach/engine.rs) · [decision gate](../../tools/tas/src/coach.rs)

At each battle prompt, build 48 hypothetical spreads using the public base-stat total and level. Track displayed move order at matching priority, prior net losses, immunities, defensive changes and visible status. Compare actions using the same independent synthetic rolls. The root progressively drops weak candidates; follow-up moves compete within a tree keyed by previous actions and coarse visible results. Explore up to nine turns, including charge/recharge, priority, status, drain and a healing action. Rebuild on actual observations. More weight goes to survival, then remaining HP, PP, medicine, recharge and stat drops where they matter for the next foe. There is no simulated full cartridge, seed or emulator in the search. The model cannot pick a new game or delay an action.

The `Tree:` line records hypothetical transitions and per-action visits, integer value and outcome buckets. Action numbers 1–4 denote moves, 5 the selected HP medicine and (after game 14) 6 an available status cure. Postgame work has also added weather changes, changes to speed and evasion, a reply window to help untangle recoil, and multiple strikes. The following arena results refer to the initial implementation, not a claim about every later revision. These are model scores, **not** calibrated win probabilities. `Alternative:` is the second finalist when available, otherwise another option from the menu (or `forced`). An unmodeled choice pauses for the coach instead of changing cartridges. Level-up coverage, recovery trips and catching are separate heuristics; these do not yet have their own search trees. Scout before committing only on species and level. The [post-Erika route](LATE.md) is under test on ineligible fixtures. No complete blind run has validated it.

Limitations: the reply is usually a mixture of attack pressure and lost turns. From game 27 the first two Forest trainers use a [partial Smart AI reply model](SMART.md) instead. Neither is a complete model of Smart AI v2. The search only knows a subset of moves and effects. It cannot always distinguish speed ties, residual damage, a changed defense or multiple actions between prompts. It approximates screen duration, criticals and variable power. We need to test better priors on observations, not read more game internals.

## Checkpoint tests

The [paired Forest and Pewter study](CHECKPOINTS.md) compares keeping the starter, scouting, reserving a Potion and taking a risky optional XP detour. It follows each line beyond the immediate fight. These are synthetic tests rather than real runs.

See also the [learned keep-or-scout experiment](REFLEX.md) for a small offline model fitted to the advantage of one strategy over the other.

## Public Smart AI rules

See the [patch audit and early-game Smart AI comparison](SMART.md). This tests the trainer's scoring rules on hypothesized moves, separately from the older damage-based four-move heuristic below.

## Four-move challenger: do not promote

Game 15 exposed an interaction the pressure model misses. The [offline challenger](../../tools/tas/src/player/tree/opponent.rs) samples distinct moves from the public stock catalog, retains revealed moves, and selects a likely reply before seeing the pending player action. Its Facade power resolves at impact, so poison on that same turn can double damage. This is a coarse hypothesis generator, not the actual trainer AI or a fitted distribution over randomized sets. It does not look at a candidate game. The old `arena` evaluator has only damaging attacks, so this benchmark tests the general impact of changing the reply model, **not** the particular poison decision. There is a separate conditional-power test.

`skim opponents STOCK.gba 48000 12288 104180000`: equal search budget and synthetic inputs. Current tree 10,215 clears (3,975 / 3,950 / 860 / 1,430); challenger 10,163 (3,999 / 3,907 / 838 / 1,419). 568 gains, 620 regressions. No evidence to promote. In a separate comparison at offset 92,000,000 the current tree cleared 10,237 vs the older pre-tree policy's 10,041 cases. Scoring new changes should prioritize survival through a forced stretch and resources remaining for the next, not raw duel wins.

## Single-round driver

Build `one-game` alongside the three binaries below. From a private directory with `stock.gba` and stock `./core.so`, run `one-game play REPO ZX_DIR NATIVE_CORE NUMBER`. The native library needs a sibling `core.so` link to it. This invokes the existing one-draw review gate, plays one game, checks the prefix and journal, and replays that tape on both cores in parallel. It requires byte-identical checks, then stops for review. It never picks the next draw. Numbering follows `coached.tsv`; the local private ledger and game directory use `coachedNN`. Manual choices still use the ordinary `turn` interface for a pending prompt. Commit each completed review using the commands below before `coach-log NEW_DIR file REPO/routes/blind NUMBER`.

Starting with game 25, after manually writing `REPO/routes/blind/what-if-NN.tsv`, the reviewer can instead run `one-game sign REPO NUMBER 'Title — outcome.' 'Evidence' 'Change or reason not to change' 'Check'` from the private directory. It runs the same `reflect`, `review` and `file` checks in sequence and adds the supplied note to the public index. It neither generates assessments nor starts a new game. A failed step requires inspection, not a new draw.

## Evidence and reproduction

Run `skim arena STOCK.gba 48000 12288 65097000` with the clean stock reference only. This compares old and new policies on identical synthetic sequences. Four bands have 12,000 scenarios each: two foes, three foes, six at player level 20, six at player level 36. The evaluator samples four attacks for each synthetic foe independently of the tree and usually chooses the strongest. It is not the actual ROM, does not model every effect, and does not test route play or lab success. These are **not** attempts at the challenge.

* Baseline: 10,053 sequences cleared, by band 3,919 / 3,828 / 948 / 1,358.
* Search budget 384: 10,002; 1,087 gains vs 1,138 regressions.
* 1,536: 10,243; 1,128 gains vs 938 regressions.
* 12,288: 10,328; 1,127 gains vs 852 regressions. By band 4,026 / 3,983 / 919 / 1,400. Net improvement 275/48,000 (+0.57 percentage points), **including a loss of 29 in the first six-foe band**. More simulations did not fix that weakness.

Game 6: 10,393 frames; 106.7 seconds with manual turn choices, 12.13 seconds for an exact stock replay, 5.89 seconds for a native replay. Game 7: 13,348 frames; 268.3, 14.59 and 7.08 seconds respectively. Game 8: 10,410 frames; 5.5 seconds live engine play, 7.62 seconds including generation and launch, and 12.99 seconds for a separate stock replay. These are different games and workloads, not an apples-to-apples emulator speedup. Postgame review and publication are separate. No lab save is shared: sampled memory already diverged at frame 800 on three opening tapes. See [core benchmarks](../../FAST.md).

From a private directory with `core.so` pointing to your locally generated [native core](../../FAST.md) or stock mGBA, run `blind-deal engine ZX_DIR STOCK.gba NEW_DIR PRIOR_LEDGER...` as for [manual play](COACH.md). Use `skim turn NEW_DIR` only when an unsupported action needs manual intervention. After termination use `skim speed STOCK_CORE NEW_DIR/adapter/game.gba NEW_DIR/000001.route NEW_DIR/reference.check all 120` and the same command with the native core and `native.check`. Follow the [per-decision review](COACH.md#review-before-another-draw). `coach-log NEW_DIR file REPO/routes/blind NUMBER` checks the journal, matching replays, terminal record and review, and exports compact player-safe witnesses. Never commit a game image or emulator state.
