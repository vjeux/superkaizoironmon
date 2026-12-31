# Kanto event targets for a first League clear

`waypoints.tsv` is an ordered **planning aid**, not an input replay or a tested walkthrough. Its 513 rows cover 30 stages (the first 99 end at the transition toward Route 5). `catalog.tsv` separately lists 331 trainer, Cut-tree and nurse targets on the included maps, including optional ship cabins and Silph floors. `progress.tsv` gives selected story checks, not instructions to alter state. `maps.tsv` is a headerless ID/name manifest. No ROM, game graphics, tile maps, dialog, binaries or upstream code are included.

## Reading the targets

* Interpret `map` as two zero-based decimal integers separated by a dot, **not** floating point: `3.1` and `3.10` are distinct. Coordinates are zero-based local event coordinates, without an engine border. x increases east, y south. `o`, `b`, `c`, `w`, `e` in notes are zero-based object, background, coordinate-trigger, warp and connection indices. `local` counts object slots from 1. The displayed names identify original events, not randomized species or item results.
* `interact`, `trainer`, `cut`, `xp`, `optional`, `conditional` identify the **target**, not where the player stands. Use the live visible position for moving NPCs, face from a reachable adjacent tile, or across a counter. For a trainer already triggered by sight, use its defeated state instead of starting another interaction. `trainer` is selected for this route, not necessarily forced by the game. `xp` is optional; skip inaccessible targets, route around doubles when solo, and consult the catalog for extra experience. This is not an exhaustive mandatory-fight or challenge-rules classification. `conditional` means only when the relevant obstacle, item or scene still requires it. A `hide=` bit alone is not an acquisition check.
* `walk` is a trigger tile. A parallel lane might have already fired the same scene; check the indicated variable and wait for dialog, movement and battles to finish. `auto` means wait for a scripted transition, not an interaction with the indicated landmark. `warp` is an event tile; doors can require one more directional step. The destination warp coordinates are **event coordinates**, not necessarily the eventual player position. Same-map pads need a step off and back on. Elevator destinations depend on the selected floor.
* `edge` and `surf` are **connection hints**, not guaranteed walkable coordinates. Use the stated inclusive interval on the source edge (x for vertical motion, y for horizontal), find a reachable crossing, then move outward. x,y is merely the midpoint. Destination transverse coordinate = source coordinate minus offset. Start Surf at the actual shoreline when needed. `fly` and `retire` are menu transitions from the current location; ignore their landmark x,y. Fly requires visited destinations and an eligible field user. No healing is implied by visiting a city.
* `trash` is one set of 15 alternatives, not a linear sequence. Numbering is row-major, ID = 1 + (x−1)/2 + 5·(y−10)/2. Try a first switch, then an orthogonal neighbor; a failed second pick resets and rerolls the puzzle. Check for completion after each selection. `push` and `switch` specify a boulder and its destination, not a player route. Plan legal pushes with live obstacle and player positions; no pulling. Route 23 resets Victory Road switch state. For the 3F hole push, use the hole tile instead of a switch. Treat moving platforms, ledges, spinners, and automatic cutscenes as forced transitions.

## Scope and validation

This chooses one order: Misty before Bill, detour for Fly, Tower before Silph, Sabrina before Koga, Route 12 instead of Cycling Road, Fly to Pallet and Surf south, decline Sevii travel. Treat the sequence as goals, not evidence that every requested XP fight is reachable from the immediately preceding one. Do not blindly try to walk through a blocked tile. Obey the current challenge rules for items, HM users, healing, trainers and special encounters. Optional route branches, exact field-move policy, interiors not used by this route, trainer party data, button timing and collision solving are not supplied.

The compiler checks metadata presence, selected event indices, bounds, warp destination indices, TSV shape and successive map IDs including same-map pads. It checks 199 map changes including two dynamic elevator exits (destination only in notes). It cannot establish paths within a map. Verify especially the ladder components in Mt Moon, Rock Tunnel and Victory Road, mansion door polarity, ship entry/exit lanes, Safari step budget and all moving-NPC positions against live state. Item/key/flag checks are necessary before moving on. No gameplay, physical controller or ROM test was performed to create these files.

## Regenerate

Public metadata: [pret/pokefirered](https://github.com/pret/pokefirered/tree/ce6406d8c2eaf46d543c8a2606de0c3cb1951982). In a scratch `FACT_ROOT`, place `data/maps/map_groups.json` as `groups.json`, `data/layouts/layouts.json` as `layouts.json`, and the `data/maps/NAME/map.json` for each second column of `maps.tsv` as `wayfacts/NAME.json`. Only text metadata is required. The narrow Rust parser expects the referenced layout and whitespace. From this directory:

```text
rustc --edition=2021 compile.rs -o /tmp/wp
/tmp/wp FACT_ROOT list PalletTown 1.39
/tmp/wp FACT_ROOT early.plan,middle.plan,late.plan /tmp/route.tsv
/tmp/wp FACT_ROOT catalog /tmp/catalog.tsv
cmp waypoints.tsv /tmp/route.tsv
cmp catalog.tsv /tmp/catalog.tsv
```

The `.plan` selections and `progress.tsv` are hand-curated. Flag/var IDs and state checks reference [constants](https://github.com/pret/pokefirered/tree/ce6406d8c2eaf46d543c8a2606de0c3cb1951982/include/constants) `flags.h`, `vars.h`, and map event conditions (`scripts.inc` in the respective map directories). IDs are not addresses. Additional progression references: [Pikapedia overview](https://pikapedia.com/game-walkthroughs/firered-leafgreen), [Victory Road sequence](https://techstory.in/how-to-get-through-victory-road-in-pokemon-firered/). These describe the original games, not randomized opponents.
