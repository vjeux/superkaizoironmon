# Faster blind play without changing the emulated clock

The search core is a **local, headless, profile-guided native build**. It does not replace the verifier. Use stock mGBA to watch a movie or verify a claim. Treat the generated C, profiles, ROMs, saves and libraries as private: they can contain cartridge instructions. Only the Rust generator, setup instructions, input tapes, outcome logs and measurements belong in this repository.

## What runs

* The [generator](tools/tas/src/bin/native-core.rs) starts from pinned mGBA 0.10.5. The frontend never attaches a framebuffer, never presents frames and doesn't resample audio for the host. The dummy renderer keeps hardware events running. The blind policy needs just 48 pixels on a stable singles battle menu. [Core::hud](tools/tas/src/core.rs) reads that one row directly on stock; without a renderer it decodes overlapping 4-bit sprites from OAM, tile memory and palettes on demand. No numerical enemy HP. This is not a general screenshot implementation.
* In a separate profiling build, count only addresses, instruction words and execution frequencies on **finished** runs. The Vaporeon tape executed 21.18 billion instructions. Five addresses in the VBlank wait accounted for 52.03%; the top 500 accounted for 88.76%. The game also runs its audio mixer on the guest CPU. Muting a host speaker does not remove that workload.
* The [translator](tools/tas/src/bin/native-core/translate.rs) specializes hot ARM and Thumb pages ahead of time. It emits direct successors, calls the pinned ISA implementations with constant instruction arguments, and lets the host compiler emit machine code. Cold and mismatched instructions fall back to normal decode. This is not a static rewrite of the whole game. Self-modifying RAM is checked against the live prefetch and, for fused register-only sequences, the actual instruction bytes. Fusion requires enough time before the next hardware event even at worst-case multiply latency.
* The VBlank poll is recognized by control flow, register dependencies and operation classes. Execute a real iteration, check the RAM base and mask and use the observed cycle cost to advance **whole** identical iterations only up to the next event. Execute the remainder normally. Do not jump to the next frame. Keep the guest mixer, interrupts, timers, DMA, FIFO, VRAM stalls, HBlank/VBlank, inputs, guest animation code and memory the CPU can read. Removing those changes what the game does or when it draws random numbers. There is no direct RNG or AI interface for the policy.
* The [player](tools/tas/src/player.rs) uses a bounded, allocation-free per-opponent record (at most 128 bytes on the tested target), a slot mask, exact fixed-width move keys, precomputed scenario weights, one streamed hypothesis and four action scores. It borrows move names instead of cloning them in the scoring loop, skips unavailable damage calculations and doesn't score a follow-up after a predicted KO. The [walker](tools/tas/src/walk.rs) packs cost, first destination and direction into four bytes per tile, with eight-byte frontier keys preserving the original tie order. It no longer keeps two hash tables of paths it won't follow after the next NPC movement. This is scratch space, not the total memory of a worker: each worker still has the emulator and cartridge.

## Reproduce on Linux x86-64

Build the Rust workspace in release mode as in the [README](README.md); put the release executables on `PATH`. Use a **dedicated disposable checkout** of [mGBA](https://github.com/mgba-emu/mgba) and a private working directory outside this repository. `REPO` below means the absolute path to this repository. The first preparation requires a clean tree; subsequent calls overwrite the same seven files (including `src/gba/dma.c` and `src/gba/video.c`) from Git, not from the previous generated version. mGBA remains subject to its [MPL 2.0 license](https://github.com/mgba-emu/mgba/blob/26b7884bc25a5933960f3cdcd98bac1ae14d42e2/LICENSE). Do not use this directory for ordinary mGBA development.

```text
git clone https://github.com/mgba-emu/mgba.git scratch-mgba
git -C scratch-mgba checkout --detach 26b7884bc25a5933960f3cdcd98bac1ae14d42e2
native-core profile scratch-mgba
cmake -G Ninja -S scratch-mgba -B build -DCMAKE_BUILD_TYPE=Release -DBUILD_LIBRETRO=ON -DM_CORE_GB=OFF -DBUILD_QT=OFF -DBUILD_SDL=OFF -DBUILD_GL=OFF -DBUILD_GLES2=OFF -DBUILD_GLES3=OFF -DBUILD_SHARED=OFF -DBUILD_STATIC=OFF -DUSE_FFMPEG=OFF -DUSE_LIBZIP=OFF -DUSE_LZMA=OFF -DUSE_LUA=OFF -DENABLE_SCRIPTING=OFF -DUSE_DISCORD_RPC=OFF -DUSE_MINIZIP=OFF -DUSE_ZLIB=OFF -DUSE_PNG=OFF -DUSE_SQLITE3=OFF -DUSE_DEBUGGERS=OFF -DUSE_GDB_STUB=OFF -DUSE_ELF=OFF -DBUILD_LTO=OFF '-DCMAKE_C_FLAGS_RELEASE=-O3 -DNDEBUG -march=native -fno-semantic-interposition -fno-strict-aliasing -fwrapv' -DCMAKE_SHARED_LINKER_FLAGS=-Wl,-Bsymbolic-functions
ninja -C build mgba_libretro
cp build/mgba_libretro.so profile.so
skim roll ZX_DIR STOCK.gba 140692939715227 lab
skim roll ZX_DIR STOCK.gba 16489083396121 vaporeon
SKIM_PC_PROFILE=lab.bin skim speed ./profile.so lab/game.gba REPO/routes/blind/lab-004-300.route - all 0
SKIM_PC_PROFILE=game.bin skim speed ./profile.so vaporeon/game.gba REPO/routes/blind/vaporeon.route - all 0
native-core top lab.bin game.bin
native-core aot scratch-mgba 1200 lab.bin game.bin
ninja -C build mgba_libretro
cp build/mgba_libretro.so aot.so
```

Use fresh profile filenames. The lab tape here is a historical input prefix, not a claim about a completed run. The budget is 1,200 Thumb and at most 420 ARM sites before sparse-page pruning. For an ablation build, `native-core headless scratch-mgba` and rebuild; switch back to `aot` before the next step. Do not run `watch`, `capture` or older screen-only controllers on the headless library.

Optional but measured below: train GCC's host branch and inlining profile in a **fresh absolute directory** `PGO` (replace that token everywhere). Keep the same source, compiler, build directory and object paths across the two passes. Never train on an ongoing attempt.

```text
cmake -S scratch-mgba -B build '-DCMAKE_C_FLAGS_RELEASE=-O3 -DNDEBUG -march=native -fno-semantic-interposition -fno-strict-aliasing -fwrapv -fprofile-generate=PGO -fprofile-update=single' '-DCMAKE_SHARED_LINKER_FLAGS=-Wl,-Bsymbolic-functions -fprofile-generate=PGO'
ninja -C build mgba_libretro
skim speed ./build/mgba_libretro.so vaporeon/game.gba REPO/routes/blind/vaporeon.route - 20000 0
cmake -S scratch-mgba -B build '-DCMAKE_C_FLAGS_RELEASE=-O3 -DNDEBUG -march=native -fno-semantic-interposition -fno-strict-aliasing -fwrapv -fprofile-use=PGO -fprofile-correction' '-DCMAKE_SHARED_LINKER_FLAGS=-Wl,-Bsymbolic-functions -fprofile-use=PGO'
ninja -C build mgba_libretro
cp build/mgba_libretro.so native.so
```

See [single-replay experiments](REPLAY-PERF.md) for optional event-bounded CPU and DMA translations, host sampling, and negative results.

## Acceptance checks and measurements

Run against an independently built, unmodified reference `stock.so`. Each `speed` process starts from blank power-on. A nonzero stride writes SHA-256 over both work RAM banks at that interval, the HP bar on each action/move menu edge, and a final RAM digest. A stride of 1 checks every frame; 0 times replay without intermediate checks. `-` skips the output file. The timing includes any requested comparisons' data collection but excludes ROM loading and the final hash. Use new output paths.

```text
skim speed ./stock.so vaporeon/game.gba REPO/routes/blind/vaporeon.route stock.check all 120
skim speed ./native.so vaporeon/game.gba REPO/routes/blind/vaporeon.route fast.check all 120
cmp stock.check fast.check
speed-pair ./stock.so ./native.so STOCK.gba cases.tsv paired 14 3
```

`cases.tsv` is one historical randomized cartridge path, a tab and the precommitted ball order per line. [speed-pair](tools/tas/src/bin/speed-pair.rs) alternates stock/native and native/stock, includes process startup, policy decisions and file output, and fails if a route, decision log or terminal result differs, including across repetitions. It excludes creating the cartridges. Use the original orders from [batch 4](routes/blind/draws-004.tsv) draws 300, 471, 1112, 1360, 1469, 1784; [batch 3](routes/blind/draws-003.tsv) draws 725, 2912, 3295; then [batch 2](routes/blind/draws-002.tsv) draws 4, 83, 136, 346, 596. These are repeatable stress tests of long lab fights, not a representative random sample or eligible new attempts.

Tested with GCC 14 on a shared AMD EPYC 9D64 (88 physical cores, 176 logical CPUs). The reference library's SHA-256 was `8603e0c957d126e710aa43618e8f79dc678b1e4145a2c20efdf36ec63918dc95`. Timings vary with other load. See [raw checks and timings](routes/blind/native.tsv).

* The 882,221-frame historical Hall of Fame movie took **1,037.54 s stock, 568.20 s native without GCC profiling, 495.94 s with profiling** (850 to 1,779 fps, 2.09×). The earlier manipulated movie is just a regression test, not a blind clear.
* Across six tapes, **1,948,402 frames, 23,167 periodic RAM samples, 2,614 menu observations and six final digests** matched. This includes every frame of the 15,323-frame lab prefix, and three long blind tapes not used for instruction profiling. The two Milotic runs also regenerated the original stock controller inputs and logs byte-for-byte from power-on with the compact policy and native core. This is evidence for these tests, not a proof for every possible cartridge or screen.
* In three alternating 14-worker rounds (188,582 frames per side per round) the packed controller ran in median **58.756 s stock vs 26.075 s native**. One stock round overlapped other load. A separate three-round comparison before packing was 54.897 vs 27.792 s. Logs and tapes agreed across the change. Don't attribute the difference between those two ratios to the packing alone.

* **160 workers:** `speed-pair ./stock.so ./native.so STOCK.gba cases.tsv paired160 160 2 24` repeated the same 14-case verification list 24 times (336 jobs, 4,525,968 frames per side per round). Stock: 89.546 and 88.516 s. Native: 41.189 and 42.194 s. **2.135×** by median, about 108,560 aggregate frames/s instead of 50,836. All logs, inputs and terminal results matched. This is a scaling test, not 336 fresh draws. World generation, which still uses ZX, is not included.

To run new attempts, point `./core.so` in a private working directory at the validated native library and follow the [blind ledger protocol](routes/blind/README.md). The launcher freezes a local copy of the core alongside the controller. The 160-worker cap is a concurrency limit, not a claim of 160 physical cores. No skipping the lab, no branching the emulator, no luck search. Always replay a prospective clear from power-on with the stock core.
