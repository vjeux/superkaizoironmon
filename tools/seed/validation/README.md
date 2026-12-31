# Optional offline checks

Nothing here is built by Cargo. The search binary needs none of this tooling.

## Rebuild the fact tables

[pret/pokefirered](https://github.com/pret/pokefirered/tree/ce6406d8c2eaf46d543c8a2606de0c3cb1951982) text metadata only: `include/constants/{pokedex,moves,abilities}.h`, `src/data/battle_moves.h`, `src/data/pokemon/{species_info,evolution,level_up_learnsets,level_up_learnset_pointers}.h`. Keep the directory layout under FACT_ROOT. No binaries, game assets or full project build needed. Build `rustc --edition=2021 validation/harvest.rs -o /tmp/harvest`. From an **empty scratch directory**, run `/tmp/harvest /absolute/path/to/FACT_ROOT`. Compare its three text outputs against `src/`.

`species.txt`: national ID, label, original total, types (repeated for a monotype), guaranteed-item bit, ordered evolution targets, and the profile-padded level schedule, not original moves. `moves.txt`: ID, label, type, power, accuracy, PP. `abilities.txt`: one label per index including zero. FireRed select branches, 386 species, ten nonempty guaranteed pairs, 221 tutorial candidates and 184 edges. The parser is specific to the referenced source layout. The first 251 use the same internal and national IDs; later IDs do not meet the tutorial bound.

## Source comparison

Tested on 64-bit little-endian Linux with JDK 11. Use only trusted upstream code and an isolated, empty output directory. Obtain only `.java` files beneath `src/` and `src/com/dabomstew/pkrandom/config/gen3_offsets.ini` from [ZX tag v4.6.0](https://github.com/Ajarmar/universal-pokemon-randomizer-zx/tree/v4.6.0). No third-party Java sources, bytecode, game files or original custom names are included here. From the upstream source root:

```text
javac -encoding UTF-8 -d /tmp/zx-classes -sourcepath src src/com/dabomstew/pkrandom/romhandlers/Gen3RomHandler.java src/com/dabomstew/pkrandom/RandomSource.java
mkdir -p /tmp/zx-classes/com/dabomstew/pkrandom/config
cp src/com/dabomstew/pkrandom/config/gen3_offsets.ini /tmp/zx-classes/com/dabomstew/pkrandom/config/
touch /tmp/zx-classes/com/dabomstew/pkrandom/config/customnames.rncn
```

From this crate root, with `JAVA_HOME` pointing at the JDK:

```text
rustc --edition=2021 validation/oracle.rs -L "$JAVA_HOME/lib/server" -l jvm -C "link-arg=-Wl,-rpath,$JAVA_HOME/lib/server" -o /tmp/zx-oracle
cd /tmp/zx-classes
/tmp/zx-oracle 0 83462 266107 625680 911585
```

Compare the output to `src/tests.rs` or `inspect`. The extra checkpoint after the tweaks is EXP standardization (zero calls). Source `Settings.fromString` verifies the supplied settings checksum. The empty names placeholder causes `toString()` to replace the trailing custom names CRC `5e752bb5` with `00000000` (suffix `LjHjmp2iAAAAAA==`); all settings bytes and the settings CRC `e39a9da2` round-trip. Do not use that placeholder as your game preset.

The separate Rust driver calls original Java methods through the JDK JNI ABI. It writes one temporary class (`Facts.class`) in the scratch directory. This in-memory data adapter forwards construction and substitutes only the learnset getter and setter, so there are no game reads or writes. Run just a few seeds per process; it retains local references until exit. Raw JNI is intentionally isolated from the safe Rust search. The driver supplies facts from the same text tables and reconstructs the non-bad item pool using ZX's own constants. It calls `randomNonTM`, the tutorial's `nextInt(221)`, `standardizeEXPCurves`, `randomizeWildHeldItems`, `randomizeEvolutions`, `randomizePokemonStats`, `randomizeAbilities`, distinct `randomPokemon` calls, `randomItem`, and `randomizeMovesLearnt`. It does not run unrelated UI or patch functions. Only stat totals and Shedinja's fixed HP matter to these methods, and only evolution endpoints and their order matter, not methods or levels. The driver supplies the already padded level schedule and expected Gen III categories/hit counts. Thus this checks draw order, rerolls, resulting middle stats and abilities and complete learned move IDs, **not** the independent correctness of all inputs, file loading, game-side L5 behavior or the rest of a seed.
