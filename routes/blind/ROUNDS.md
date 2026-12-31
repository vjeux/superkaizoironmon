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

## How much is automatic?

The normal launcher still seals one draw at a time, syncs each decision and its input prefix, and runs separate native and stock replays from power-on. Every ordinary loss gets a six-column reflection using only the journal through the corresponding commitment. The reviewer compares the best scored alternative with the selected action, includes sample denominators, and flags close decisions, zero sampled clears, healing opportunities and unscored alternatives. Fixed-policy model comparisons can share the same mistakes as the planner. A positive value gap isn't a proven advantage. Field and learning prompts get a qualitative trade-off, not made-up rollout numbers. The automatic review is triage, not a claim that a particular alternate history happened. Outcome evidence is added separately after the game. Failures and uncertainty stay in the record.

The `round-NNNN.tsv` summary includes all filed games in order. Each game has a route, sanitized decision log and what-if worksheet. At a round boundary inspect aggregate failure patterns and high-leverage examples, test proposed changes on held-out synthetic scenarios, then start the next round. No instruction to retire on stats, no retries of losses and no change to the independent Champion proof requirement.
