# skim-seed

Offline, fixed-profile seed search for **UPR ZX v4.6.0 / Fire Red (U) 1.1**. The ball was fixed to **middle** before any seed inspection. This is a **seeded practice** analysis, not a blind IronMON attempt, a rules certification, a game, or a randomizer. No ROM input, game resources, network, Java or dependencies required for the search.

```text
cargo test --offline
cargo run --release --offline -- search 0 1000000 10
cargo run --release --offline -- inspect 266107
```

`search START COUNT [TOP]` scans exactly `[START, START+COUNT)` within the 48-bit seed domain and sorts by descending heuristic score, then ascending seed. `inspect SEED` shows the middle starter even if excluded from search, the randomized *base* stats (HP, Attack, Defense, Special Attack, Special Defense, Speed), both possible ability slots if present, the last four moves learned through level 5, the full level schedule, and RNG checkpoints. Checkpoints count Java `nextInt`/`nextDouble` calls; raw LCG steps include rejections and both halves of a double. No prediction of IVs, nature, personality, ability-slot choice, actual battle stats or run outcome.

Only the following settings are modeled (version prefix `321` plus Base64). Do not use different settings or versions, even if the GUI looks similar:

```text
321WRIEEjIBAAQABwCRAAKeBhsECQEAFAACCQAuEgAAAAAABRi45ATkAYoICTIGBAIyHwUYEEZpcmUgUmVkIChVKSAxLjHjmp2iXnUrtQ==
```

## Selection

The **third** ZX entry is the **middle** ball. [Gen3RomHandler.setStarters](https://github.com/Ajarmar/universal-pokemon-randomizer-zx/blob/v4.6.0/src/com/dabomstew/pkrandom/romhandlers/Gen3RomHandler.java#L1554-L1556) maps indices 0,1,2 to Bulbasaur, Charmander, Squirtle. [Oak's lab object coordinates](https://github.com/pret/pokefirered/blob/ce6406d8c2eaf46d543c8a2606de0c3cb1951982/data/maps/PalletTown_ProfessorOaksLab/map.json#L76-L118) place these at x=8,10,9 respectively. No selection among balls or rival filtering.

`eligible` is a deliberately conservative species and ability screen: no legendary/mythical, original and randomized BST <599, neither slot Battle Armor, Shell Armor, Wonder Guard, Huge Power, Pure Power or Truant. Search additionally requires no outgoing evolution, HP ≥65, both defenses ≥50, Speed ≥85 and at least one offense ≥105. It ranks attacks by distinct type, corresponding Gen III offensive stat, STAB, accuracy, PP, and a few risk adjustments, then adds speed, bulk and the worse ability bonus. The heuristic does not authorize using every rolled move/item, account for every restriction, or model encounters, matchups or special effects. Review current rules before playing.

Among seeds 0–999999 the highest score was **266107**: middle Charizard, Compound Eyes, 127/19/85/123/59/122, Magical Leaf, Thunder, Yawn, Fire Blast. Yawn's presence is not a recommendation to use it. The fifth move at level 1–5 displaces the earliest one. Other candidates include 424799 (Snorlax) and 625680 (Vaporeon). These are predictions checked against the source-method oracle, not claims of completed games.

## Reproduction notes

Source: [ZX v4.6.0](https://github.com/Ajarmar/universal-pokemon-randomizer-zx/tree/v4.6.0/src/com/dabomstew/pkrandom), especially `Settings.fromString`, `Randomizer.randomize`, `RandomSource`, `MiscTweak`, `romhandlers/{AbstractRomHandler,Gen3RomHandler}`, `constants/{GlobalConstants,Gen3Constants,Gen3Items,Abilities}`, `pokemon/{Pokemon,ItemList,Type,Move}` and `config/gen3_offsets.ini`. Data inputs are reduced public facts, not game bytes; see [validation](validation/README.md).

* Tweak mask `0x518b8`: exclude Lucky Egg before the non-TM PC draw, then one tutorial opponent among 221 eligible species. Wild held-item decisions and duplicate rejection in dex order; all item attempts use the full 377-entry domain.
* Shuffle all 386, resolve the 184 evolution edges, preserving growth groups, bans, splits, cycles, ten-stage depth and type preference. Same-strength bands keep original order within each expansion. A sole candidate before power filtering costs **zero** calls; a lone in-window choice from a larger set still costs one. Graph depths only increase; only paths crossing a new edge can violate the limit.
* Independently redistribute BST with a five-weight Shedinja exception and overflow retries. Preserve Wonder Guard there; reject trapping, useless and duplicate abilities elsewhere. Roll duplicate variants after the repeat check, so identical final slots are possible. Draw three distinct starters in dex order, then the shared held item.
* Even completely random moves consume type-balancing draws. Exclude HMs and Struggle, pad to at least four level-one slots, force a category-weighted attack, reject duplicate IDs, shuffle and restore the last level-one attacking slot. Stop after the selected species; do not attempt later trainer, wild or item placements.

See [validation/README.md](validation/README.md) for a separately compiled Java-method cross-check and its limits. A later randomizer stage could still reject a seed. The ROM-free model does not check file identity, ROM parsing, script writes, or that a later randomization saved successfully.
