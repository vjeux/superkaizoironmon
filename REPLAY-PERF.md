# Single-replay experiments

These are opt-in experiments on the same private, pinned, headless mGBA checkout as [FAST.md](FAST.md). Stock remains the independent verifier. The software display is **already off**: no 240×160 framebuffer is attached. The blind policy decodes a 48-pixel bar only at menu edges. Display timing is not optional: it drives scanline interrupts, transfers and the guest's frame loop. The guest program still runs its own graphics preparation and sound mixer.

## Reproduce

Follow FAST.md with the same profiles and compiler flags. For each variant substitute the mode for `aot` in `native-core aot scratch-mgba 1200 lab.bin game.bin`, rebuild and copy the resulting shared object to a separate private path. Use an isolated disposable worktree; the generator resets seven files from the pinned commit. Use a fresh compiler-profile directory per PGO variant. Keep the exact same inputs for each comparison, including held-out finished runs. Never train on a live game.

| Mode | CPU | DMA | Extra |
|---|---|---|---|
| `aot` | original | stock | baseline |
| `burst` | guarded blocks | stock | stay on cold page until exit or event |
| `bus` | burst | stock | guarded work RAM and ROM access (negative control) |
| `dma` | original | coalesced | DMA isolation |
| `stream` | burst | coalesced | no bus specialization |
| `pipeline` | burst | coalesced | with bus specialization |
| `phase` | burst | coalesced | event-aligned wait-loop translation |
| `loops` | phase | coalesced | guarded IWRAM ARM control-flow regions |
| `wide` | loops | coalesced | bound cycle cost on entry and backedges; keep the working registers local |
| `thread` | wide | coalesced | computed-goto dispatch in cold Thumb regions (GCC/Clang) |
| `turbo` | thread | coalesced | lower supported ROM Thumb loops with work-RAM access |
| `regions` | turbo | coalesced | expand to guarded Thumb instruction regions (negative result) |
| `sprint` | turbo | coalesced | specialize same-bank Thumb jumps and aligned IWRAM stack frames |
| `channels` | sprint | coalesced | reuse stable PSG stereo mixes while preserving every sample |

`native-core coverage game.bin` reports approximate instruction class and backward-edge coverage **excluding the previously recognized poll**; it emits no guest addresses or opcodes. These are retired instruction shares, not wall-clock fractions. The report attributes each site to the first containing backward edge in profile order; an internal branch may execute fewer times than the rest of the loop. On the completed-run profile, 17–32-instruction complex IWRAM loops accounted for 34.34% of non-poll instructions. Another 9.45% were 7–16-instruction linear IWRAM loops. The top 1,200 sites across both modes covered 85%, the top 4,800 covered 95%. That ranking is not the same thing as the compiler's separate per-mode budgets.

The ARM compiler verifies the incoming instructions, the whole code interval in RAM, the board mapping, callbacks and idle-detection mode. It rejects stores overlapping code or the two pipeline successors. It directly handles ordinary aligned memory operations and internal branches, otherwise reconstructing the PC and both prefetched instructions for the original implementation. `loops` checks each instruction deadline. `wide` bounds every possible straight-line path by charging for *all* sites, including both sides of forward branches, taking the larger applicable memory wait. Every backward jump checks this bound again. The reference path executes the tail. The Thumb loop compiler additionally requires ROM execution with one-cycle sequential prefetch and rejects any possible write outside work RAM. The threaded fallback uses the pinned emitter table, preserving instruction-level dispatch at hot entries, hardware deadlines and page crossings.

Use `skim speed ./stock.so GAME.gba TAPE.route stock.check 20000 120` and a separate file for every other core, then `cmp` the files. Repeat with stride 1 for frame-level testing. Time fresh processes with `- 20000 0` in alternating order. No restores, input generation, alternative inputs, or changes to the normal verification path. The sample checks below do **not** establish equivalence on arbitrary cartridges.

On Linux/glibc, `SKIM_HOST_SAMPLE=1 skim speed ./native.so GAME.gba TAPE.route - 20000 0` gives an approximate host profile without kernel perf events. Requires a trusted unstripped build, `nm`, a conventional ELF shared object mapping and a single-threaded replay. It temporarily uses the process-wide profiling timer; do not combine with another profiler or use the run as a timing sample. Percentages are of samples inside the core, not total wall time. Hot page names are grouped without disclosing guest programs.

## Guards

* The block compiler accepts only register operations whose cycle upper bound is known, stops before hardware events, verifies both prefetched instructions and the remaining backing bytes, and leaves CPU flags and shifter effects to the pinned ISA except for non-flag-setting internal-RAM multiply and accumulate. Cold pages still test the next event every instruction.
* The DMA path recognizes one uncontended channel already blocking the CPU. It batches only aligned sequential work RAM or in-bounds ROM copies and fixed work RAM fills to distinct video memory, with the no-cache dummy renderer. It retains the nonsequential first beat, stops strictly before the next competing event and executes the final beat through the original service routine so that bus, transfer register, completion, IRQ, repeat and reload handling stay intact. No FIFO, I/O, mirrored access, competing DMA or overlap shortcut.
* The phase translator recognizes the same five-stage loop as `aot`. It checks the live code, prefetch, register predicate, RAM bit, idle detection and wait states on each entry. With at least two periods left it calculates the first instruction boundary meeting the event deadline, including the partial last iteration's registers, status, PC and cartridge prefetch. Otherwise it takes the normal path. It never advances to a different hardware event or assumes RAM remains stable across one.

## What was measured

For a 20,000-frame prefix of completed game 20, the existing PGO core produced 1,073 in-core host samples. Thumb hot pages, ISA and dispatch accounted for 15.2%, 12.8% and 8.2%; ARM equivalents 9.0%, 1.6% and 6.0%. Other costs included active-region changes (4.7%), DMA events (4.7%), 8/16/32-bit reads (4.6/3.0/3.3%), audio sample and PSG execution (4.0/3.3%). Removing any one of these cannot explain a 100× speedup. At the earlier 850 fps stock rate, 100× stock means 85,000 fps (11.8 µs/frame); 100× the handheld's wall clock is a different target, about 5,973 fps.

Early paired non-PGO results on this shared host: `aot` 13.722 s vs `burst` 13.142 s (1.044×); in another pair `aot` 12.834 s vs `bus` 13.156 s (0.976×). `stream` 12.272 s vs its paired `aot` 13.102 s, and `phase` 10.521 s vs 11.181 s. Do **not** infer a win over the existing PGO core from those results. The 120-frame-stride output including 15 menu checks matched stock for those trials.

For an initial PGO check I trained `phase` on only the first 20,000 frames of game 20. The full 60,670-frame game (including that training prefix) measured 60.805 s stock, 31.681 s previous PGO, 27.877 s phase PGO. That is 1.136× the previous optimized build on one shared-host run, not a 100× result or a stable throughput estimate. The every-120-frame checks, 41 menu observations and final fingerprints matched across all three. On held-out game 32, every frame of the 10,215-frame input and both menu observations matched stock under `phase` PGO. These were passive tests on previously finished runs, not new attempts or a change of live core.

A later three-way comparison on the same 20,000 frames measured `phase` 10.341 s, `loops` 9.226 s, `wide` 9.344 s. Nine ARM loop entries were compiled. These are single trials under different host loads, so do not multiply the ratios. All three modes have passed the 20,000-frame stride-120 comparison against stock. Neither the private register file nor synthetic loop speed alone predicts end-to-end performance.

An unprofiled budget comparison on the game 20 prefix gave 8.719 / 8.857 / 8.968 s for `turbo` at 1,200 / 2,400 / 4,800 sites versus 9.780 s for `phase` and 8.144 s for `phase` PGO. All three budgets matched stock checks. Training `turbo` 1,200 on the same 20,000-frame prefix as `phase` and running the full 60,670-frame tape in a fresh three-way comparison gave **32.183 s original PGO, 27.326 s phase PGO, 24.805 s turbo PGO**. That is about 1.30× original PGO on this tape. The 120-frame checks, menu bars and end fingerprint agreed with stock. On held-out games 24 and 32, `turbo` PGO matched stock on every frame and menu edge (10,661 and 10,215 frames). This is still a small sample. Training/replay frames are never counted as additional game attempts.

In 812 in-core samples of `phase` PGO, `_dmaEvent` fell to 0.7%. Thumb hot pages, ISA handlers and `skimThumb` remained 17.7%, 15.6% and 11.5% respectively. This motivated optimizing cold as well as hot instruction dispatch.

## Whole-loop and subroutine measurements

Further paired runs (same 20,000-frame prefix, stride 120, each compared to stock):

| Comparison | `skim speed` wall seconds, in listed order |
|---|---|
| `phase`, `loops`, `wide` (non-PGO) | 10.341, 9.226, 9.344 |
| `phase`, `turbo` with budgets 1,200 / 2,400 / 4,800 (non-PGO) | 9.780, 8.719, 8.857, 8.968 |
| `turbo`, `regions` (non-PGO) | 8.958, 9.095 |
| `turbo`, `sprint` (non-PGO) | 9.113, 8.447 |
| `sprint`, `channels` (non-PGO) | 8.937, 9.145 |

Both `sprint` and `channels` matched the prefix. `channels` was not faster on this tape despite the favorable isolated mix benchmark. `sprint` separately matched the full game 20 checks and games 24 and 32 at every frame. `turbo` PGO also matched the original stock checkpoints on the 109,552-frame Brock tape (35, 77 menu edges) and the 46,598-frame bind tape (45, 357 edges including the rejected inputs). Treat single pairs as exploratory, not stable rankings. See [the time budget and a no-guest hardware experiment](SPEED-BUDGET.md) for what remains after removing pixel rendering.

More compiled sites and broader Thumb regions did not help these trials. The stack path in `sprint` iterates only set register bits when all transferred words are aligned and inside internal work RAM. It charges the original bus stall **after** writing any loaded PC. A Thumb jump within the same in-bounds cartridge bank updates the last jump, prefetch and mask directly only when idle detection cannot observe the difference. All other transitions take the original path.

Full 60,670-frame game 20, stride 120, one additional PGO comparison: original native 32.1830 s, `phase` 27.3257 s, `turbo` 24.8051 s. That's **2,446 frames/s, 1.297× original native**. All three matched stock. Held-out games 24 and 32 matched stock at stride 1 with `turbo` PGO. In 723 `turbo` samples, cold Thumb dispatch was 18.8%, Thumb hot pages 16.0%, `skimThumb` 6.4%, whole ARM loops 5.8%. Single-game improvements cannot be extrapolated from the number of guest instructions alone.

On a separate long replay, `turbo` PGO reproduced all stock checkpoints at stride 600, 1,152 menu observations and the final fingerprint on all 882,221 frames of the original **ineligible** seed-selected movie. Its 338.534 s is a timing on a different host from the original stock benchmark; do not divide those results to estimate a speedup. This is not evidence of a blind win.

## ROM-free differential tests

`channels` checks that no square, wave or noise oscillator can step over the whole remaining sample batch, including the stale-channel refresh condition. Only under that guard, without an external mixer callback, can it reuse one stereo PSG mix. Every FIFO sample, bias, clipping operation and serialized output is retained. Run `rustc --edition=2024 PATH_TO_SAMPLE_TEST -o sample-driver` on `tools/tas/src/bin/native-core/sample-test.rs` in the same scratch layout as below, then `./sample-driver ./sprint/mgba_libretro.so ./build/mgba_libretro.so` with `channels` in `build`. Each file is checked against the loaded library's inode. 500,000 synthetic full audio states matched; for two million stable batches median CPU time was 0.0916 vs 0.0597 s. This measures only the favorable case; falling back on an active channel still costs the guard.

The standalone `tools/tas/src/bin/native-core/dma-test.rs` is a source-only synthetic test. In a fresh private directory containing the pinned checkout named `mgba`, a build directory named `build` and an earlier reference `baseline/mgba_libretro.so`, compile with `rustc --edition=2024 PATH_TO_TEST -o dma-driver` and run `./dma-driver baseline build`. It writes a temporary host-ABI probe and executable there. The test compares 5,000 synthetic transfers both at a competing hardware event and after completion (including timestamps wrapping) before timing six interleaved runs. With 100,000 256-beat synthetic transfers per run, median CPU time fell from 0.7253 to 0.1997 s. This is a **subsystem microbenchmark**, not game throughput. The probe checks the device and inode of the loaded library via `dladdr` in *each* process, fails if the wrong object was loaded, and rejects comparisons without a reduction in scheduler ticks. An independent rerun with the load check and positive control matched all snapshots (622,777 vs 269,487 scheduler ticks), median 0.7233 vs 0.1968 s. Use a reference with plain DMA, not another coalescing build.
