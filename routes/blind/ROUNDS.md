# Between-round reviews

Starting at game 36 the assistant is **not** the per-game reviewer. Rust plays and reviews one fresh game at a time while the model and executable stay fixed, up to 120 games per round. This borrows the between-round feedback pattern from [Weng's Go experiment](https://trinkle23897.github.io/beating-neural-nets/), not its self-play, evaluation opponents or sample size guarantees. There is no search over cartridge seeds. The next seed is not drawn until the previous game is finished, checked, reviewed and filed. There is exactly one live game. Each proposed rule change is evaluated separately, not tried on a lost cartridge.

## Run

Build `review-round` with `one-game`, `coach-log`, `blind-deal` and `skim` as in [ENGINE.md](ENGINE.md). In the private game directory, after game 35, use two terminals:

```text
review-round dry REPO 8 35
review-round listen round36.sock
review-round play REPO ZX_DIR NATIVE_CORE 36 120 round36.sock
```

`dry` operates only on historical public text, not a game. `listen` blocks for a single exception or round completion. Unsupported actions pause without advancing a frame and notify the listener. For an exception, rearm the listener at the same pathname before answering with `skim turn coachedNN` as described in [COACH.md](COACH.md). Never start another round when one is running. Let the existing process finish. Unexpected results (including a possible victory), missing comparisons or replay mismatches stop before the next draw. A rejected menu selection, manual intervention, or reaching eight trainer victories (the opening rival, five Forest trainers, Route 22 rival and the Pewter camper on the main line) triggers early analysis after the current game. These are **trainer victories**, not badge counts.

## Overlap replay verification without parallel attempts

The one-game driver now runs two passive children on different cores (stock and the frozen native library) **during** play. Both start from blank power-on. Every 128 executed frames the player copies the masks it already used to the pipes, never future inputs. The only other send is the final tail, after the canonical tape and result have been sealed. Neither verifier proposes moves, reads a savestate, nor sends observations back. A slow pipe can block real time but cannot insert a frame. Each verifier waits for EOF and compares its entire input against the expanded `.route` before it can issue a check file. The same fingerprints every 120 frames, menu edges and final fingerprints must match each other before review or a new draw. The ordinary after-the-fact `verify` path remains available for interrupted games. A winning game still needs separate end-to-end stock verification.

Use `skim mirror-test STOCK_CORE NATIVE_CORE GAME TAPE` in an empty private directory on a **finished** game to exercise this without creating new play. On games 24, 20 and 35 it ran 10,661, 60,670 and 109,552 masks through three processes, finishing both checks in 13.00, 79.17 and 135.99 seconds respectively. All three pairs of logs matched the original postgame reference files byte for byte. An intentionally truncated stream for game 24 produced an error and no check file. The timings include all three replays, not randomization, planning or file review; the machines were shared. This is pipeline overlap, not a faster emulated CPU or simultaneous live draws.

## Round 46 through 118

The frozen player ran 73 consecutive games in 3,062 seconds including both replays and 501 reviewed choices. Sixteen survived the lab, twelve reached the first Forest trainer, three reached the second, and one reached Brock. None earned a badge. Ten games had no observed player move announcement. The old audit still counted the tutorial ball as a player action when it appeared; later audits exclude it and collapse repeated denied Run messages without a new action into one episode. Raw journals and existing sealed reviews remain untouched.

Game 118 had an unusually strong start to the gym: a level 8 Typhlosion caught on the second eligible Forest sighting reached Brock at level 20 with 84/84 HP. Pineco's first Hydro Pump was a critical hit for 46. Rock Blast left seven bar columns. Confusion finished on the next turn, but Typhlosion took another hit and began the Tentacruel matchup at 18/88 after the level-up. A Potion left a net gain of just six; Earthquake took 26 of 48 columns and Vital Throw left 10 HP. Going before Vital Throw does **not** establish a speed advantage: that move has negative priority. Mud-Slap came first on the last turn. There was no offered priority move or heal. We can't establish a winning alternative from that tape. The broader issue is getting a strong enough runner to this stretch, not assuming perfect play will save every matchup.

For the next round use the [exposure-aware Forest comparison](REFLEX.md) only at eligible healthy starts. Do not deploy the [broader healing threshold](SMART.md), whose resource-adjusted effect reversed between models. Test overlapping both passive verifiers with play while retaining one game at a time. The controller now requires a displayed binding effect before a denied Run permits a Route 1 rescue ball; an ordinary failed escape alone is insufficient.

## Wild locks and early results, games 119–132

Game 119 was the first lab loss with both verifiers following the controller as it played (13.2 seconds through filing). In 120 a wild Exeggutor used Block during capture. All five balls failed, followed by three legal battle items and no wild attack from our side. Game 132 ran into a different trap: Roselia used Mean Look on the **first** Route 1 crossing, before Oak handed out balls. The replay ended with a healthy, status-free Huntail, only Heal Powder and Paralyze Heal, and no balls. Both are technical locks, not faints. The 394 rejected Run commitments in game 120 do not represent separate battle turns. In 132 only five choices were journaled: with no usable medicine the older walker just kept pressing Run.

`skim audit-lock GAME TAPE` replays a completed tape from blank power-on, never generates an input, and checks only our own public HP, status, party size, map, item and ball IDs at its wild endpoint. The ID allowlist now covers the Balls pocket, with quantity words and adjacent case data still denied. It distinguished game 120's first interruption (a ball present) from its endpoint (empty) and 132 (empty). A displayed trap followed by a rejected escape stops for inspection instead of repeatedly tapping Run when the existing rescue routine cannot handle it. A speed failure by itself is not a trap.

Among 121–132 six beat the lab, four reached the first Forest trainer and two beat that trainer. None reached Pewter. Game 128's Koffing was kept despite strength 12,420: the new area model gave a slightly negative value for scouting. It beat the first trainer. That is an example of the policy changing behavior, not a demonstration of what scouting would have done on the same cartridge.

## Medicine and a lab PP exhaustion case

Games 133–143: three lab wins, one win over the first Forest trainer. Game 143 reached one opposing bar column after all twenty BubbleBeam PP had been spent under Drought against a Water-type target. Fake Out could no longer deal damage, and Spheal was asleep. The last three decisions needed manual input: use an otherwise spent Fake Out PP, Protect against a possible wake-up, then avoid a consecutive Protect by using Fake Out. Spheal woke and used Bite. No rollout numbers are claimed for those commitments. A missing tree on an explicitly unscored intervention now permits `review-round worksheet REPO NUMBER` but still interrupts the round **before** automatic sign-off. The failed attacks were not retries.

A separate check of previously completed games found that a reply could be printed and disappear during the medicine menu animation. `skim audit-medicine GAME TAPE FRAME` reads only the completed masks and checks the entire 301-frame confirmation and return sequence against its original pattern. With game 118 and frame 130607, the shared dialogue reader recovered Tentacruel's first Vital Throw at completed frame 131182. With game 120 and frame 58354, it recovered Exeggutor's BubbleBeam at 58912. These were not new plays. Going forward use the same battle dialogue reader during and after the transition. No pause, delay or menu timing is added.

## How much is automatic?

The normal launcher still seals one draw at a time, syncs each decision and its input prefix, and runs separate native and stock replays from power-on. Every ordinary loss gets a six-column reflection using only the journal through the corresponding commitment. The reviewer compares the best scored alternative with the selected action, includes sample denominators, and flags close decisions, zero sampled clears, healing opportunities and unscored alternatives. Fixed-policy model comparisons can share the same mistakes as the planner. A positive value gap isn't a proven advantage. Field and learning prompts get a qualitative trade-off, not made-up rollout numbers. The automatic review is triage, not a claim that a particular alternate history happened. Outcome evidence is added separately after the game. Failures and uncertainty stay in the record.

The `round-NNNN.tsv` summary includes all filed games in order. Each game has a route, sanitized decision log and what-if worksheet. At a round boundary inspect aggregate failure patterns and high-leverage examples, test proposed changes on held-out synthetic scenarios, then start the next round. No instruction to retire on stats, no retries of losses and no change to the independent Champion proof requirement.
