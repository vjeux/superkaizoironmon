# Super Kaizo IronMON — a seeded, controller-only TAS

**In progress. This is not a completed run.** The target is a single uninterrupted US FireRed 1.1 replay from blank save through the Champion and Hall of Fame, with the [Super Kaizo](https://github.com/PyroMikeGit/SuperKaizoIronMON/tree/9b547782744e7b8bde5cf7051ae07caa41c95667) gameplay restrictions, including [inherited rules](https://gist.github.com/valiant-code/adb18d248fa0fae7da6b639e2ee8f9c1). This is intentionally **not** a blind competitive attempt. We select the seed, inspect data, branch from emulator states while authoring and manipulate luck by delaying inputs. The published movie format contains only buttons, durations, identities and read-only desync checks. No save files, cheats or memory writes during playback. A replay matching its checkpoints does not by itself certify the rules or prove a win.

## Replay progress

`routes/parcel.route` is the first 21,684 frames. It sets Fast/Off/Set, talks to Mom, picks the middle ball, wins the lab battle, learns Crabhammer and delivers the parcel. Lapras's Poké Doll is removed in the lab before leaving. The older exploratory opening at a0e5f72 left this inert item attached and is superseded. Expected final work-RAM SHA-256: `54fd517a2208420dce238bedc4a76e3793050801c3fce24f111b9cdd10cf3652`. `opening.route` is a cross-seed timing experiment, not the selected run.

`routes/brock.route` continues from power-on to Route 3, **65,914 frames**, eight trainer wins including all six of Brock's Pokémon in six turns. The replay log is [brock.tsv](routes/brock.tsv). Final WRAM `5798a00d36506822287cc8deb784c5b84078cdf0dee6f0d10b3ed5309bcb926f`.

```text
target/release/skim build BUILD/mgba_libretro.so PRIVATE/run/game.gba routes/brock.route PRIVATE/brock.movie
target/release/skim audit BUILD/mgba_libretro.so PRIVATE/run/game.gba PRIVATE/brock.movie PRIVATE/brock.tsv
```

The separate `audit` pass checks the checkpoint stream and samples RAM at action boundaries, recording map changes, trainer IDs, choices and badges. It rejects a repeated trainer, a loss, an unexpected held item in a trainer battle after the lab, and moves outside this route's attack list. It is a partial check, not an adjudicator.

`routes/misty.route` (163,272 frames) and `routes/anne.route` (214,453 frames) are longer input-only prefixes from power-on. The first has 34 verified trainer wins and both badges. Lapras fought the bridge trainers and the Rocket, went straight back to Misty's gym and finished before visiting Bill. The second has 46 trainer wins and HM01. The only battle on the ship was rival 427. Use `build` then `audit` as for Brock and compare [Misty's trace](routes/misty.tsv) or the [ship trace](routes/anne.tsv).

Subsequent independently replayed prefixes, each with a matching TSV trace in `routes/`:

* `surge.route`: 236,125 frames; 50 trainers. The only helper is a Route 6 Seviper. It learns Cut; Lapras remains the sole fighter. Both switches are pressed in order before challenging Surge.
* `lavender.route`: 308,465 frames; 68 trainers. Rock Tunnel without Flash. Defeat the Tower rival on arrival, then leave to get the Scope.
* `erika.route`: 360,154 frames; 78 trainers. Collect Tea and HM02, clear the gym before Rocket Hideout.
* `flute.route`: 443,463 frames; 98 trainers. Route the spinner maze, collect the Silph Scope, teach Fly to the helper, revisit the Tower for the story, avoid the purified healing area, win the mandatory unveiled ghost fight, get the Flute, and **run** from the Route 12 static encounter. The story ghost is a separate event in the audit, not an optional wild kill or a trainer.
* `safari.route`: 477,961 frames; 103 trainers. Reach Safari West with four badges; collect the Gold Teeth and Surf before going after the pivot. Don't clear Silph Co. or the dojo yet: that experience will be worth much more to the new lead. Final WRAM `c871165c58ff31723a85bb33bcefe884538ac62d3c88f54fee3addd1f08a6c30`.

### What one frame buys

Replaying the same prefix to frame 58,289 against Brock's second opponent, I tested two branches through frame 58,635. Both choose Crabhammer; the only decision changed was when to confirm it.

* Press A immediately: Cyndaquil stays at **57/57**, Lapras falls to **87/98**.
* Wait one frame and press A: Cyndaquil falls to **0/57**, Lapras stays at **98/98**.

The second is the actual [movie input](routes/brock.tsv#L58). No RNG state was written. These were equal-horizon checks using `A - *B:344` and `- A - *B:343` respectively, where `-` is a neutral frame, starting with frame 58,289 (zero-based).

## Seed 26281796

The middle ball was fixed *before* searching. In FireRed this is Squirtle's slot, **third** in ZX, with rival branch 327 in the lab and 439 in the final battle. Screened 28,000,000 seeds, built 1,760 complete randomizations from the shortlists, and scored both halves together. [Reproduction hashes and settings](routes/26281796.txt).

* **Lapras** has 157 HP, 110 Special Attack and 106 Speed as base stats and only 11 Attack. That apparent weakness leaves almost the whole budget available for the stats we use. Fire, Ice and Water all use Special Attack in Gen III. Keep Flamethrower and Ice Punch, aim to take Crabhammer at level 7. Don't spend Lt. Surge's TM34 on this half.
* **Crawdaunt** in Safari West (1.66, grass slot 3 zero-based, L41) has 173 Special Attack and 133 Speed, but only 22 HP and 14 Special Defense. Both Water and Dark are special in this generation. It already knows Flamethrower and Hydro Pump, can take Crunch from Surge, and gets Water Spout at 51. One hit could ruin Water Spout or end the run; the plan is to avoid giving foes a turn, not to tank the League.
* At a **hypothetical L85**, the model finds a one-hit allocation for all 30 League opponents with favorable rolls, spending 11 Flamethrower, 5 Hydro Pump, 5 Water Spout and 9 Crunch PP. It flags Speed risks against Ursaring and Moltres. This is a search target, **not** 30 battle results. Level, IVs, nature, badge boosts, actual AI moves, accuracy, items, effects, current HP and legal resources all need in-game verification. The planner uses neutral natures, 24 IVs on the player, zero EVs, a static type chart and simplified weather/damage. It considers a bounded set of four-move loadouts and a 400-state PP beam; it cannot rule out a seed.

## Reproduce

Linux, Rust 1.91+, OpenSSL development library (`libcrypto`), JDK 11, CMake, C compiler, FFmpeg for private inspection. The workspace has no third-party Cargo dependencies. Keep your own cartridge and all derived files in a private directory **outside** this checkout. Do not upload them.

```text
cargo test --workspace
cargo build --release --workspace
target/release/skim-seed inspect 26281796
```

In a separate `TOOLS` directory place:

* `PokeRandoZX.jar` from the [ZX 4.6.0 release ZIP](https://github.com/Ajarmar/universal-pokemon-randomizer-zx/releases/download/v4.6.0/PokeRandoZX-v4_6_0.zip).
* [CliRandomizer.java](https://raw.githubusercontent.com/Ajarmar/universal-pokemon-randomizer-zx/bd4e3967ae1e59d80f084ea4c458c6cd023c0d80/src/com/dabomstew/pkrandom/cli/CliRandomizer.java) unmodified, preserving line endings. ZX's CLI normally picks a fresh seed; `roll` compiles a private one-call-site change to invoke ZX's existing explicit-seed overload. No randomization algorithms or game rules are changed.
* Both US FireRed [Smart AI v2](https://github.com/tom-overton/pokefirered/releases/tag/smart-ai-v2) IPS patches named `smart-1.0.ips` and `smart-1.1.ips`. `roll` uses the one corresponding to the input revision. Use 1.1 for the TAS.

`doctor` and `roll` each require a **new** output directory. `doctor` checks the toolchain without a cartridge. `roll` verifies the base SHA-1, the tool/patch SHA-256s, applies the patch, writes the [official preset](https://gist.github.com/UTDZac/a147c497424dfbd537d8c4b0c22b5621), and checks the logged seed and normalized settings. The last four bytes of the settings string are the custom-name-list checksum: the stock jar writes `e3c3388a` rather than the preset author's `5e752bb5`; the settings payload and its CRC are unchanged.

```text
target/release/skim doctor TOOLS PRIVATE/doctor
target/release/skim roll TOOLS CLEAN.gba 26281796 PRIVATE/run
target/release/skim scout 47 85 PRIVATE/run/game.gba
```

The two `scout` numbers are lead level at Safari and projected League level. `sweep` partitions the range and keeps the top K starters **per shard** before running ZX; the sharding matters. Full reproduction uses tens of GiB of scratch space. The two batches were:

```text
target/release/sweep TOOLS CLEAN.gba PRIVATE/batch1 0 250000 16 20
target/release/sweep TOOLS CLEAN.gba PRIVATE/batch2 4000000 1000000 24 60
```

## Emulator and movies

Build [mGBA 0.10.5](https://github.com/mgba-emu/mgba/tree/26b7884bc25a5933960f3cdcd98bac1ae14d42e2) as a native libretro core. Only use a trusted build: it runs inside `skim`. No BIOS or save path is provided to the core.

```text
cmake -S MGBA -B BUILD -DCMAKE_BUILD_TYPE=Release -DBUILD_LIBRETRO=ON -DM_CORE_GB=OFF -DBUILD_QT=OFF -DBUILD_SDL=OFF -DBUILD_GL=OFF -DBUILD_GLES2=OFF -DBUILD_GLES3=OFF -DBUILD_SHARED=OFF -DBUILD_STATIC=OFF -DUSE_FFMPEG=OFF -DUSE_LIBZIP=OFF -DUSE_LZMA=OFF -DUSE_LUA=OFF -DENABLE_SCRIPTING=OFF -DUSE_DISCORD_RPC=OFF -DUSE_MINIZIP=OFF -DUSE_ZLIB=OFF -DUSE_PNG=OFF -DUSE_SQLITE3=OFF
cmake --build BUILD --target mgba_libretro -j 8
target/release/skim probe PRIVATE/pad.gba
target/release/skim build BUILD/mgba_libretro.so PRIVATE/pad.gba routes/probe.route PRIVATE/pad.movie
target/release/skim replay BUILD/mgba_libretro.so PRIVATE/pad.gba PRIVATE/pad.movie
```

`probe` generates a tiny original ARM keypad test, not a game. It checks all ten buttons, combined input, a failed branch and a successful rewind. `build` always performs a second pass from power-on in a fresh process **before** writing its output. `replay` accepts no initial state. SKIM1 binds SHA-256 of both the cartridge and the exact local core binary. Rebuild from `.route` for your core and compare the checkpoint lines if the binary hash differs. Checkpoints cover EWRAM followed by IWRAM, at most 600 frames apart.

`hold N KEY` and `mash N KEY` use frames, `-` means neutral, `+` combines buttons. `check ADDRESS:WIDTH OP VALUE`, `guard` (every following frame), `until N KEY ADDRESS:WIDTH OP VALUE`, `mark LABEL`, and `search MAX_DELAY KEY...` through `end` are authoring commands. A search tries its choices with increasing idle frames, taking the first that passes the block. It emits no branching commands into the movie.

For interactive authoring in a **private** scratch directory, copy or link the core as `./core.so`. `skim drive ROM FROM TO STEPS...` continues a locally generated checkpoint prefix (`-` for cold boot; `+NAME` replays NAME's inputs only). `TO` is a new scratch prefix. Examples: `Right:16`, `*B:80`, `-:10`, `?`, `grid`, `g9,5` (go), `t9,4` (face and talk), `v6,12` (warp), `n` (north edge), `done`/`yes` (dialog), `fight:24` (timing window). Inspect progress before continuing: the driver saves partial diagnostic states even on failure. Never load untrusted savestates. Only the resulting text route, verified from scratch, is portable.

## References and scope

* [Seed search and validation against ZX methods](tools/seed/README.md); [waypoint compiler and route hints](tools/waypoints/README.md). These targets are not proof of traversal.
* [Ironmon Tracker](https://github.com/besteon/Ironmon-Tracker/tree/41e671124fbc1e944480adfe62fc62dac26fd5b8), [Gen III symbols](https://github.com/40Cakes/pokebot-gen3/tree/ff8602f225c95ae268bc7951aae89d83c11e7fd0/modules/data/symbols), [FireRed structures](https://github.com/pret/pokefirered), [ZX ROM layouts](https://github.com/Ajarmar/universal-pokemon-randomizer-zx/blob/v4.6.0/src/com/dabomstew/pkrandom/config/gen3_offsets.ini).
* [Player strategy notes](https://pastebin.com/36B03n7C) highlight Perish Song, Destiny Bond, Counter and Mirror Coat. [Reimi's reported clear](https://www.gamesradar.com/games/pokemon/pokemons-hardest-challenge-has-finally-been-completed-after-15-months-and-easily-over-100k-collective-attempts-and-it-took-an-absolute-monster-crobat-to-do-it/) is prior art. This project makes no first-clear claim.
