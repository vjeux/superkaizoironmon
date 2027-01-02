# Super Kaizo IronMON — a seeded, controller-only TAS

**Current challenge: [blind play with no RNG manipulation](routes/blind/waves/README.md).** [Jolteon, game 508,968](routes/blind/JOLTEON.md), reached **Giovanni’s sixth and final Pokémon** on B4F of the Rocket Hideout. It earned four badges and won 75 trainer battles. At 43/121 HP against Gyarados, Razor Leaf landed a critical hit but didn’t finish the fight. Gyarados answered with Shadow Punch. [Controller tape](routes/blind/waves/507907/508900/508968.route) · [stock replay: badge four at frame 450,246](routes/blind/waves/507907/508900/508968.badges.tsv) · [292 decisions](routes/blind/waves/507907/508900/508968.tsv). No blind win or Safari pivot yet.

[Porygon2, game 141,709](routes/blind/waves/139267/continued-141709/141709.txt), still holds the trainer-win record: **four badges and 80 trainer victories**. It beat all seven trainers in Celadon Gym, defeated Erika with 24 HP left, and reached Giovanni on B4F of the Rocket Hideout. Grumpig used Body Slam before Porygon2 could move. [Controller tape from power-on](routes/blind/waves/139267/continued-141709/141709.route) · [stock replay: badge four at frame 456,832](routes/blind/waves/139267/continued-141709/141709.badges.tsv) · [327 decisions](routes/blind/waves/139267/continued-141709/141709.tsv). [Gyarados](routes/blind/waves/102403/106600/106635.txt) held the previous record: 66 trainer victories and four wins inside Celadon Gym. It cleared Rock Tunnel and beat the Lavender Tower rival. It lost to a delayed Doom Desire in the fifth gym-trainer battle, before fighting Erika. [Swampert](routes/blind/waves/102403/109900/109977.txt) also cleared the tunnel, then lost on Route 10. [Wailord](routes/blind/waves/65539/76700/76790.txt) had the previous record with 61 wins inside the tunnel. [Ampharos](routes/blind/waves/53251/61300/61376.txt) reached the same floor, one ladder farther than [Girafarig](routes/blind/waves/40963/48100/48184.txt) and [Porygon2](routes/blind/waves/40963/53000/53048.txt). Those three earned three badges and won 58 trainer battles each. The earlier [three-badge Snorlax](routes/blind/snorlax-surge.txt) lost on the way there after 48 wins. None reached the mandatory Safari pivot. The seeded movie below is a separate timing-manipulated demonstration, not evidence of a blind clear.

**Seed 26281796: from power-on to the Hall of Fame in 882,221 controller frames** (about 4 h 6 min 11 s at GBA speed). Lapras wins the first four badges. One Safari Ball catches a level 41 Crawdaunt, which takes over and defeats the Champion at level 73 with **30/139 HP and one Crunch PP left**. The other party member on the final screen is Seviper, the field-only HM helper.

[Controller tape](routes/26281796.route) · [Strategy and timing experiments](STRATEGY.md) · [Event log](routes/26281796.tsv) · [Turn by turn](routes/26281796.turns.tsv) · [Reproduce](#reproduce)

The [power-on audit](routes/26281796.tsv#L1148-L1162) records **172 trainer wins**, the Champion victory at frame **880,121**, and the game-clear flag at **881,476**. Of the [34 League attacks](routes/26281796.turns.tsv#L499-L532), **12** show critical damage, including the last hit. A different timing also knocks out Noctowl, but triggers Static and lets the next opponent kill Crawdaunt. [Try both inputs](STRATEGY.md#two-counterfactuals-you-can-reproduce).

This is a **fixed-seed TAS**, not a blind competition entry, a first-clear claim or a speed record. We used the [Super Kaizo rules](https://github.com/PyroMikeGit/SuperKaizoIronMON/tree/9b547782744e7b8bde5cf7051ae07caa41c95667), the [inherited gameplay rules](https://gist.github.com/valiant-code/adb18d248fa0fae7da6b639e2ee8f9c1) and the [FireRed settings](https://gist.github.com/UTDZac/a147c497424dfbd537d8c4b0c22b5621#fire-red--leaf-green). The authoring process is deliberately different from a human attempt: fix the middle ball before searching, inspect seeds, read RAM, retry from private checkpoints and manipulate luck with controller timing. The final tape is **only** `hold` and `mash` commands, no branches, no starting save and no memory patches during play. The game itself runs in mGBA, not the planning model. No cartridge, game art, savestate or BIOS is included.

**Current experiment:** [Blind Super Kaizo](routes/blind/README.md) starts on fresh, unscreened worlds with a random ball order. No hidden opponent information or gameplay RNG search. The [open-book experiment](routes/natural/README.md) is retired and the completed movie above uses timing manipulation. Neither counts as a blind win.

[Single-run play](routes/blind/COACH.md) journals each trainer turn, move offer and supported route choice. From game 8, a [Rust search engine](routes/blind/ENGINE.md) plays routine decisions and the coach reviews the completed game before another draw. No blind clear yet.

[Headless native search](FAST.md) compiles hot ARM and Thumb blocks locally, preserving the emulated clock. Stock mGBA remains the verifier and playback core.

## Watch or check the run

After [building the tools, core and randomized cartridge](#reproduce), run these from the checkout. `PRIVATE` is an existing scratch directory outside the repository. Use a new output prefix. `watch` uses `ffplay` for local, silent playback. An optional starting frame fast-forwards from boot without displaying the prefix; the speed factor drops **display** frames only. For example, start at the Champion's room at 2×:

```text
target/release/skim watch BUILD/mgba_libretro.so PRIVATE/run/game.gba routes/26281796.route 872857 2
target/release/skim prove BUILD/mgba_libretro.so PRIVATE/run/game.gba routes/26281796.route PRIVATE/check routes/26281796.checks
```

Omit `872857 2` to watch from the start at 1×. `prove` verifies the randomized cartridge and the expanded controller masks, boots the core, samples game state every frame and compares all **1,471** [work-RAM checks](routes/26281796.checks). It requires the eight badges, gym and dojo clears, a solo Safari entry and capture, wins against trainers 410–413 and 439 in order, the Champion and game-clear events, and the actual Hall of Fame screen callback. It writes a private final PNG plus `.checks`, `.tsv` and `.turns.tsv`. Compare the latter three to the published files. The [SKIM1 movie](routes/26281796.movie) is an alternative for the exact same core binary. A new build may have a different binary hash; use `prove` on the portable tape rather than disabling the movie's identity checks.

See [verification notes](VERIFICATION.md) for what is and is not checked, the frame convention, how to inspect a turn without running the whole tape, and how to generate a shorter prefix.

## Record a video with game audio

Unlike `watch`, `capture` records the core's stereo output. It plays the same unbranched controller tape from power-on, checks every published WRAM checkpoint, audits the finish and confirms the recorded frame count. Use a fresh private directory outside the checkout and a full FFmpeg/FFprobe build with `libx264rgb`, `libx264`, H.264 4:4:4 decoding and AAC. The master is native 240×160 lossless RGB video plus raw 32,768 Hz stereo PCM. The command below scales each pixel to an 8×8 block and muxes the sound for playback without changing the frame rate or aspect ratio.

```text
target/release/skim capture BUILD/mgba_libretro.so PRIVATE/run/game.gba routes/26281796.route routes/26281796.checks PRIVATE/master
ffmpeg -n -nostdin -v error -threads 4 -i PRIVATE/master/native.mp4 -f s16le -ar 32768 -ac 2 -i PRIVATE/master/audio.s16le -filter_threads 4 -vf scale=1920:1280:flags=neighbor:out_range=tv:out_color_matrix=bt709,format=yuv420p -colorspace bt709 -color_trc bt709 -color_primaries bt709 -color_range tv -c:v libx264 -preset veryfast -crf 17 -threads 32 -g 240 -video_track_timescale 262144 -vsync 0 -c:a aac -ar 48000 -b:a 160k -movflags +faststart -fs 12884901888 PRIVATE/run.mp4
ffprobe -v error -show_entries stream=codec_name,avg_frame_rate,width,height,pix_fmt,color_range,duration,nb_frames,sample_rate -of compact PRIVATE/run.mp4
target/release/chapters routes/26281796.tsv
```

`capture` requires 48 GiB free at start and caps the native video at 16 GiB. The optional final argument is a frame limit for testing; only a full capture requires the Hall of Fame and emits `events.tsv`. Keep `verified.txt` as a completion marker. Check the final MP4 for **882,221 video frames**, `262144/4389` fps, TV-range YUV420p, and 48 kHz audio. The `chapters` command converts observed map and battle markers to timestamps with a one-second lead-in.

## From the lab to the League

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
* `safari.route`: 482,614 frames; 103 trainers. Save Silph and the dojo for later. Box Seviper first, then enter Safari with Lapras alone. Collect the Gold Teeth and Surf and reach the western grass. This replaces the earlier access experiment with the helper still in the party.
* `pivot.route`: 496,910 frames; the one-ball catch, Strength, boxing Lapras, retrieving Seviper and teaching Crawdaunt TM34. The second half starts with Route 15, then the dojo and Silph, Sabrina, Koga, Cinnabar, Viridian, the Route 22 rival and Victory Road.
* `26281796.route`: the full run. The League takes **34 attack choices against 30 opponents**, without a player heal or PP refill between the fights. See [the finish](STRATEGY.md#the-league-40-pp-for-30-enemies) for why even knocking out Noctowl at no HP cost can be a losing move.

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

Linux, Rust 1.91+, OpenSSL development library (`libcrypto`), JDK 11, CMake, a C compiler, FFmpeg (`ffmpeg` for the proof screenshot, `ffplay` for watching). The workspace has no third-party Cargo dependencies. Keep your own cartridge and all derived files in a private directory **outside** this checkout. Do not upload them. Replace `CLEAN.gba` with your own FireRed (U) revision 1.1 dump (SHA-1 `dd5945db9b930750cb39d00c84da8571feebf417`); `TOOLS`, `MGBA`, `BUILD`, and `PRIVATE` are paths, not shell variables. Run from the repository root. If you're only checking the source and input consistency, `cargo test --workspace` needs no game or emulator.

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
target/release/sweep rank PRIVATE/shortlist.tsv PRIVATE/batch1/ranking.tsv PRIVATE/batch2/ranking.tsv
```

Compare the result to [shortlist.tsv](routes/shortlist.tsv). **Skip the sweep to play the TAS**: a single `roll` with the selected seed is sufficient.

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

* [TAS authoring tools](tools/tas/README.md) · [Seed search and validation against ZX methods](tools/seed/README.md) · [Waypoint compiler and route hints](tools/waypoints/README.md). The hints are planning aids; where they differ from the recorded route, the replay is authoritative.
* [Ironmon Tracker](https://github.com/besteon/Ironmon-Tracker/tree/41e671124fbc1e944480adfe62fc62dac26fd5b8), [Gen III symbols](https://github.com/40Cakes/pokebot-gen3/tree/ff8602f225c95ae268bc7951aae89d83c11e7fd0/modules/data/symbols), [FireRed structures](https://github.com/pret/pokefirered), [ZX ROM layouts](https://github.com/Ajarmar/universal-pokemon-randomizer-zx/blob/v4.6.0/src/com/dabomstew/pkrandom/config/gen3_offsets.ini).
* [Player strategy notes](https://pastebin.com/36B03n7C) highlight Perish Song, Destiny Bond, Counter and Mirror Coat. [Reimi's reported clear](https://www.gamesradar.com/games/pokemon/pokemons-hardest-challenge-has-finally-been-completed-after-15-months-and-easily-over-100k-collective-attempts-and-it-took-an-absolute-monster-crobat-to-do-it/) is prior art. This project makes no first-clear claim.
