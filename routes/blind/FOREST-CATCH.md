# Does a better catch rate buy more badges?

The [reach check](FOREST-DESIGN.md) showed that only 4.43% of earlier draws reached the narrow keep/scout fork. Before spending another real cohort on a local change, measure **where** it helps and how many games it can reach. These are paired synthetic stress tests only. They do not change the frozen Forest trial.

## Two separate interventions

Keep the voluntary crossing decision fixed. Conditional on scouting, separately compare accepting a level 6 candidate with at least 515 public BST (in addition to the usual level 8+, 470+) and allowing up to eight rather than four throws at the **same** candidate. The latter changes the break-off calculation as early as the fourth throw when a repeat hit would be lethal. Compare both to the original four throws and ordinary candidate rule, never to each other. No attacking wild Pokémon. No hidden stats as decision inputs.

[Implementation](../../tools/tas/src/school/route/reflex/crossing/badge/catch.rs) uses common draws up to the first opportunity for each intervention. Identical cases cancel from the paired difference. Count that opportunity even if a catch fails, the runner dies during travel, or both policies then do the same thing. The synthetic wild and its eventual caught form share the same spread and moves. Both use the same attack/utility mix as the starter. The test continues through all five Forest trainers, the optional rival and the locked Pewter battles. As in the [first study](FOREST-TRIAL.md), simplified growth, encounters, wild behavior and move learning limit transfer to real games. The synthetic area samples eligible species; the actual wild population need not do so. It does not simulate spending the remaining balls on the later Route 6 helper or the cost of another trip to a Mart.

## Screen

`skim catch-smart STOCK.gba 98304 3072 2448180000` and `skim catch-shift STOCK.gba 98304 3072 2468180000`. The first generated 61,563 elective scouts; the shifted selector generated 63,666. The level 6 change increased catches but reduced Boulder wins from 60 to 15 (+15/−60) and 63 to 19 (+16/−60). The longer throw budget changed 32 to 44 (+19/−7) and 24 to 30 (+13/−7). Both variants were retained for a fresh full-budget check to test whether the initial direction survived.

## Fresh full-budget comparisons

`skim catch-smart STOCK.gba 294912 12288 2507180000` (184,825 scouts) and `skim catch-shift STOCK.gba 294912 12288 2537180000` (191,699 scouts). Each count below is **control → alternative** among exposed cases. The alternatives overlap; do not sum their populations.

|Alternative and selector|Exposed|Caught|Survived travel|First two trainers|Pewter|Boulder|Gains / losses at Brock|
|---|---:|---:|---:|---:|---:|---:|---:|
|Level 6, smart|19,911|7,949 → 15,135|16,123 → 18,436|1,776 → 790|1,097 → 427|197 → 51|45 / 191|
|Level 6, shifted|20,546|7,741 → 15,336|15,943 → 18,585|1,690 → 823|1,049 → 435|185 → 41|38 / 182|
|Eight balls, smart|17,338|5,771 → 11,855|14,965 → 14,940|1,158 → 1,698|675 → 1,049|79 → 132|66 / 13|
|Eight balls, shifted|16,259|5,341 → 10,563|13,590 → 13,679|1,077 → 1,436|652 → 886|75 → 111|47 / 11|

**Reject the elective level 6 shortcut.** It looked better at both capture and travel but much worse at the first two trainers and at Brock. This says nothing about a compulsory pivot with a banned starter. **Keep eight balls as a candidate, not a rollout.** It won more badges in both synthetic evaluations. But in the pre-trial archive, only 1,740 of 147,456 games (1.18%) offered the corresponding fourth-throw decision. A model that increases that group's real badge chance by a full percentage point would add only about four badges per 36,864 assigned games. A short all-draw experiment would be noisy, and the later cost of consuming scarce balls is unmeasured. Keep four for now. Prioritize interventions that can change a larger fraction of actual first trainer fights.
