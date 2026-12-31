# Playing one game at a time

The player is now outside the emulator. `blind-deal coach` draws one new world and one independent ball order, records them before randomization, and runs exactly one game. It never launches another on a loss. The player running `skim turn` doesn't have to see the seed, the randomized game, a randomizer log or the emulator's address space. The [coach](../../tools/tas/src/coach.rs) is a Rust interface, **not** an embedded language model or a trained autonomous policy. In these attempts an AI assistant played the strategy role one decision at a time. The controller still performs routine walking, dialogue and menu navigation.

## Engine mode (from game 8)

See [search, evidence, sources and limitations](ENGINE.md). `blind-deal engine` uses the same one-game launcher, review gate and locked input path as `blind-deal coach`. The difference is who answers: the Rust planner handles modeled decisions; a missing plan pauses on the original socket. The reviewer checks finished tapes and decisions, not every routine turn in real time. No game is launched by a review command.

## Campaign commitments

* **Lab and first trip.** Win the mandatory rival fight. Use only the predetermined starter, falling through to another ball only on a ban. No stat-based retirement. Plan how to cross Route 1 *before* the Route 1 clerk or the first shop is accessible. Starting with attempt 3, collect the bedroom PC item without previewing it; a random item need not be useful or even permitted. Only legal battle medicine can be spent. Avoid grass on the way to the first Center. Never attack a wild Pokémon for XP.
* **Forest and Pewter.** Compare the runner's usable offense, coverage, speed, escape risk and growth with a one-catch pivot. A candidate offers only visible species and level before commitment. Reserve a ball for an HM partner. Weigh the risk of crossing grass to heal between trainers against carrying damage or poor PP into the next fight. The Route 22 rival is optional XP before the Pewter commitment. An extra fight that weakens the run is not free XP.
* **Locked segments.** Budget the mandatory gym trainers and six leader opponents as one sequence. Avoid spending the only healthy finishing move on a weak opponent. Extra time in Moon has a cost because the Center is no longer available. Take the last legal recovery before the Nugget, then finish the Cerulean gym immediately. On the ship fight only the required rival. Catch just one HM friend; never inspect its stats. Clear Vermilion, fight the Tower rival on the first Lavender visit, and clear Erika before Rocket Hideout.
* **Beyond the current driver.** The intended next commitment is to box the helper, take only the gym winner into Safari and compare up to three legal new catches. The first runner's job ends there. Save resources and permitted TM opportunities for the second runner. That runner must be different, and must carry the rest of the game. The coached route does **not** yet implement this segment or the League. Reaching the route limit is not a win.

## Decision boundary

`skim turn` shows the current runner's battle stats, moves and PP, the displayed opponent's species, level, public types, original BST, 48-column HP bar, usable medicine and recent battle messages. An action is a single menu choice, not a script. Give a short objective for the action; for example, record an intended finisher and the HP-bar threshold at which to change moves. The next turn includes how much HP changed, what actually happened and the newly available choices. Reconsider the plan after a miss, a speed surprise, an immunity, a critical hit, a status change or a new opponent. A new move offer can be declined or assigned a replacement slot. These are public observations and decision summaries, not engine predictions about the next roll.

A blocking local socket pauses the game **without advancing any frames**. The controller writes the input prefix and syncs the decision journal before applying each choice. Stale sequence numbers, arbitrary inputs and delays are rejected. If a client disconnects, read the current prompt instead of submitting the same decision again. There is no undo, waiting action, seed selector, restart action or preview of alternatives. No damage-based heuristic silently picks a move on timeout. The normal emulator cannot be used for an alternative branch of a live attempt. The existing `blind` command and older experiments remain for reproducibility; they are not the coach.

The field route is **partly scripted**: the coach decides at implemented branches (runner replacement, capture commitment, optional rival, Center trips and battle actions), not at every map coordinate. Running away from a wild encounter with no available alternative, selecting the precommitted ball, collecting the free sample and solving the cans in order remain mechanical. There is no general-purpose recovery for every unrecognized screen. The game can still reject a displayed candidate action; this is not an oracle for move legality.

## Running locally

Build `skim`, `blind-deal` and `coach-log` as in the [repository README](../../README.md). Use your own game and a private working directory with `./core.so` pointing at stock mGBA. Run the first command in one terminal and the others in a second in the same directory. Include all earlier private ledgers as well as the public ones. Each game needs a new directory name. Do not read the new ledger or the generated cartridge during play.

```text
blind-deal coach ZX_DIR STOCK.gba run01 REPO/routes/blind/draws-*.tsv REPO/routes/blind/coached.tsv
skim turn run01
skim turn run01 NUMBER ACTION 'short objective'
coach-log run01 public.txt
```

`coach-log` is for a finished game. It checks that the input stream recorded through the last prompt is an exact prefix of the final route and that every prompt has one numbered commitment. It exports the menu summaries, actions and objectives without raw game dialogue. Keep the game, socket directory and other private files out of Git. An input movie is the witness; code evolves between attempts and rerunning today's policy is not how to reproduce a historical tape.

## Review before another draw

For a completed run, `coach-log run01` checks the committed input prefix and reports what the screen actually announced, separately from what was selected. Displayed move lines are evidence, not a full turn counter: e.g. Nature Power can announce a second move, and some early journals did not include wild moves. A missing message isn't proof on its own. Review the first decision at risk, compare it to what was known then, implement and test a correction if indicated, then write the local receipt:

```text
coach-log run01 what-if
coach-log run01 reflect run01-review.tsv
coach-log run01 review 'What was visible and what happened' 'Specific corrective action or why no tactical change' 'How the correction was checked'
blind-deal coach ZX_DIR STOCK.gba run02 REPO/routes/blind/draws-*.tsv REPO/routes/blind/coached.tsv run01.tsv
```

`what-if` lists alternatives using only the journal prefix through each prompt. `reflect` checks a headerless TSV with six columns: decision number, action taken, alternative, verdict (`keep`, `change`, `uncertain`, or `forced`), conditional consequence, and next-time check or adjustment. One row per commitment in order. `forced` is for a singleton menu. A `missing:Potion` alternative is allowed only when the old capture prompt showed a Potion in the bag and missing HP but no item command. It flags a controller gap, not an input already available. See the [worked example](what-if-05.tsv). The writer checks coverage and menu membership, not the quality of an assessment. Human or agent judgment is still needed; there is no automatic rewriting of the policy. Compare proposed changes on separate scenarios. Never branch the original cartridge.

Always include earlier local ledgers. For each supplied local coach ledger the launcher checks the sibling directory for a matching review **before drawing**. This is a process check, not proof of the judgment in the review. A new game may test a change, but it never rewrites an old result. The earliest reviews were backfilled. The [review notes](REVIEWS.md) distinguish tested fixes from hypotheses.

## First three coached attempts

[All draws and outcomes](coached.tsv). These were separate games, not a parallel batch, selected worlds or replays of previous losses. All three ended in actual faints. No claim that this tiny sample outperforms the prior policy.

* [Hypno](coach-01.txt) · [10,234 inputs](coach-01.route). The predetermined first ball showed a banned Jirachi. The next was Hypno. Brick Break only took five columns from Torkoal; Shadow Punch left one HP. Barrage didn't rescue it. The lab loss stood.
* [Gulpin](coach-02.txt) · [15,330 inputs](coach-02.route). Two Hi Jump Kicks took Snorunt's bar from 48 to 30 to 13. Calm Mind made special attacks less attractive. Switched to the more accurate Jump Kick; it landed a critical hit. Replaced the redundant kick with Hyper Beam for emergency coverage. The old walking driver then failed to escape a wild Ampharos three times, got away, and lost to another Ampharos's Luster Purge. The next implementation gives grass a higher travel cost and stops for a flee-versus-medicine decision when there is one.
* [Azumarill](coach-03.txt) · [10,778 inputs](coach-03.route). The bedroom PC yielded Sacred Ash, which was not used. Sky Attack was the only direct attack and needed a charging turn. Supersonic confused Mr. Mime, but it attacked through confusion and knocked out Azumarill before the hit landed.

Across these games there were ten explicit commitments. The final tapes replayed on stock and native cores with identical 120-frame WRAM checks, battle menu observations and final hashes. The first two predate the PC and grass changes. None reached a later field decision; the early pivot, long gym sequence and late-game plan have **not** been validated in coached play.
