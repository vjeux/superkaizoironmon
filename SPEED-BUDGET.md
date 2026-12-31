# What would a 100× player require?

There are three materially different targets. Frame times below are for a **single** sequential run, not aggregate throughput. The example is the completed, fixed 60,670-frame game 20 input tape. These are budgets, not performance promises.

| Goal | Required time per frame | Basis |
|---|---:|---|
| 100× handheld time | 167.43 µs | 16,777,216 cycles/s, 280,896 cycles/frame |
| 100× the measured stock player | 10.02 µs | 60.805 s for the tape |
| 100× the prior optimized player | 5.30 µs | 32.183 s for the tape |

The `turbo` PGO replay in [the measurements](REPLAY-PERF.md) took 24.8051 s, or 408.85 µs/frame. That is ~41× handheld time and **1.30×** the old PGO run measured alongside it. Stock and `turbo` here were measured in separate rounds. To reach even 100× handheld time would require removing about **59%** of the remaining time. Reaching 100× stock would require removing about **97.5%**.

## What if guest execution cost nothing?

`tools/tas/src/bin/native-core/event-test.rs` is an isolation experiment, **not a playable core**. It instantiates the pinned emulator's hardware scheduler with the dummy renderer and drives the next deadline directly without running any guest instruction. It does not load a game or BIOS file. Each process discards its partial first frame, checks 20,000 subsequent frames against 5,617,920,000 guest cycles, and validates the additional devices actually ran. Three runs per row alternate the scenario order. Each process verifies the shared object selected by the loader. The result measures CPU time, not wall time, so compare orders of magnitude rather than subtracting it from an end-to-end run.

Use a private directory containing `mgba` (the pinned source), `build/include` and a headless library named `mgba_libretro.so` from [FAST.md](FAST.md), with its exact ABI flags. From that directory:

```text
rustc --edition=2024 REPO/tools/tas/src/bin/native-core/event-test.rs -o event-driver
./event-driver ./build/mgba_libretro.so
```

The Rust driver compiles a small temporary host probe as `./event-test` and writes TSV to stdout. It needs Linux, `cc` and the original shared object symbols. Do not use an arbitrary or stripped binary, multiple libraries in the same search path, or a build with a different ABI. The scheduler never consumes an input tape.

| Non-PGO `sprint`, zero guest instructions | Scheduler deadlines/frame | CPU µs/frame, three runs | Median |
|---|---:|---|---:|
| Display clock only, no framebuffer | 456.00 | 6.777, 6.752, 6.809 | 6.777 |
| Add reset-state audio | 730.31 | 17.439, 17.756, 17.489 | 17.489 |
| Enable both outputs and timer 0 at 16,384 Hz | 730.31 | 28.080, 28.280, 28.224 | 28.224 |
| Add repeating DMA into both FIFOs | 867.02 | 37.083, 36.883, 36.977 | 36.977 |
| Add 2 KiB constant video-memory fill every VBlank | 872.08 | 37.385, 38.083, 38.179 | 38.083 |

As a cross-check, the `turbo` and `channels` probes reported identical cycle and deadline counts in all five scenarios. Their respective median times for the last row were 38.010 and 34.733 µs. This is not a recommendation to switch cores: on the real 20,000-frame tape `channels` was slower than `sprint` in the measured pair.

A deadline is one call to `mTimingTick`, which can service multiple simultaneous callbacks. These are controlled fixtures, **not** claims about the cartridge's sound rate or transfer volume, not a lower bound for all emulators, and not timings of the production PGO binary. In this implementation even the synthetic no-guest, reset-state audio scenario took more CPU time than the entire illustrative 100× stock budget. An instruction-only optimization cannot address that cost. Conversely, the full display raster is **already absent**. The video-only row measures clock service, not drawing pixels. Removing clock service changes what the guest can observe and would not constitute a valid speedup.

## Where a larger gain might come from

In a 723-sample profile inside `turbo` PGO, cold Thumb execution (18.8%), hot Thumb pages (16.0%), Thumb dispatcher (6.4%) and residual Thumb handlers (1.9%) accounted for 43.1% of samples. Even reducing all four to zero, holding every other cost fixed, gives a hypothetical **1.76×** in-core speedup. This is an attribution estimate, not a limit on a new architecture: memory work is accounted for separately, compiler inlining moves costs across symbols, and samples exclude time outside the shared object.

The next substantial change would need **both** fewer interpreted guest operations **and** a cheaper hardware timeline. A plausible research direction is to compile complete hot routines into private native functions with typed memory spans, data-dependent cycle formulas and resumable event boundaries. A generated function would have to prove the fetched bytes, register assumptions, aliasing and event horizon at entry; any unmodeled access must rejoin the original interpreter *before* that instruction. For the scheduler, compute a horizon only through intervals where no guest read, IRQ, DMA, timer, FIFO, input boundary or observable store can distinguish the compressed path. The existing guarded wait loop and uncontended DMA optimization are small examples of those two ideas. Extending them to arbitrary routines is a different project from turning off rendering.

A useful acceptance gate is to compare independently built stock and proposed cores on fixed **completed** tapes from blank power-on, in alternating order, recording multiple timing pairs, full stride-1 RAM checks on held-out tapes, the same menu observations, and final digests. For direct routine substitutions, additionally compare CPU registers, flags, prefetch, pending event order, and touched memory at synthetic exits. Never use a shortcut that predicts decisions, chooses inputs, reuses a previously recorded state, drops guest audio work, or alters clock/RNG behavior. A fast result on a microbenchmark alone is not a player speedup.
