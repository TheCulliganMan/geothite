# Northstar regional Dex review — 2026-12-27

## Scope and benchmark

Audited all 225 active original species / 99 families against the verified 2603 native-to-web parity export (`northstar-92b0948efcafa81b9898/pokedex.json`) and the previously integrated 6075a9b5 first-form gain / natural lesson overlay. No archived creature was reactivated. No species ID, type, evolution method, catch rate, habitat, growth rate, egg move, machine compatibility, signature identity, or previously earned move is removed from a saved individual. All 16 previously corrected first forms retain their gained BST. Stats and lessons apply with explicit identity/preimage guards; all 225 records are checked natively and share one web projection.

Historical design reference: the primary ROM-data disassembly of Pokémon Crystal ([base data](https://github.com/pret/pokecrystal/tree/master/data/pokemon/base_stats), [level-up/evolution tables](https://github.com/pret/pokecrystal/blob/master/data/pokemon/evos_attacks.asm)) and Emerald ([species records](https://github.com/pret/pokeemerald/blob/master/src/data/pokemon/species_info.h), [learnsets](https://github.com/pret/pokeemerald/blob/master/src/data/pokemon/level_up_learnsets.h)). Downloaded and inspected upstream source entries, not contemporary fan tier lists. Reference numbers are illustrative game-design facts, not copied native Northstar stat spreads or learnsets.

| Role | Crystal reference BST | Emerald reference BST | Northstar consequence |
|---|---|---|---|
| Starter | Chikorita 318 → Bayleef 405 → Meganium 525 | Treecko 310 → Grovyle 405 → Sceptile 530 | Existing original starter lines retain 318/405/530. |
| Early common | Sentret 215 → Furret 415 | Zigzagoon 240 → Linoone 420; Taillow 270 → Swellow 430 | Nibbin 250/350/445, Tapduck 265/365/460, Pipboom 255/350/460. Useful early, not equal late all-rounders. |
| Early bug | Caterpie 195 → Metapod 205 → Butterfree 385 | Wurmple 195 → Silcoon 205 → Beautifly 385 | Tussnip 230/310/420; Rustlebee 255/350/465 (steel specialist remains stronger), unlike the generic late 475–500. |
| Role-driven evolution | Poliwhirl 385 → Poliwrath 500; Attack +20, Defense +30, Speed -20 | Trapinch 290 → Vibrava 340 → Flygon 520; evolving role changes | Porter remains 405 with 72 Speed, adult Water/Fighting Voyagear remains 530 but becomes 125 Attack/105 Defense/60 Speed. |
| Extreme specialist | Shuckle 505 with extremely high defenses / low offense | Torkoal 470; Absol 465; Sableye/Mawile 380; substantially different niches | Cloisterra becomes an original slow sanctuary tank (145 Defense, 120 Sp. Def, 25 Speed), others retain distinct modest ceilings. |
| Pseudo / legendary | Dratini 300 → Dragonair 420 → Dragonite 600 | Bagon 300 → Shelgon 420 → Salamence 600; Regirock 580 | Wrigglet 300/Pupump 420/Mosquitan 600 and existing 580/600 legends remain intentional rare tier. |

Historical learnset examples: Crystal Chikorita progresses from low-level basic attacks and status to Razor Leaf/Synthesis and much later SolarBeam; Caterpie/Metapod have very short natural lists, unlike stronger Butterfree. Emerald starter evolution learns more advanced attacks progressively. These are the pacing principles used here, not imported learnsets. Existing native move split and regional signature moves remain authoritative.

## Quantified changes

- 61 species have explicit stat changes; 34 species have deliberate natural learnset changes. The reviewed manifest records all 225 (including unchanged profiles), exact previous and new stat values, and reasons for every lesson edit. 16 previous first-form buffs are unchanged.
- Before: 72 of 99 final/single forms were crowded into BST 475–524; afterwards 52 are. Before: zero below 450; now seven have intentional early/common ceilings below 450, including Dakotaskip 420, Stackajack 430, Curdlet's family final 440, and Furrowbank 445. The highest-tier bands are unchanged: 13 at 525–549, two at 550–574, two at 575–599, four at 600. No evolution loses a typing or lowers total BST.
- Only two individual-stat dips remain, both role-specific Speed sacrifices: Wrigglet→Pupump (existing larval pump stage) and Portabeau→Voyagear (new bulky physical hauler). The former 1 duplicate natural move (Rimepelt learned Ember twice) becomes zero. Three 3+/single-level clusters above level one become zero (Voyagear, Torrout, Latchusk); other weak/strong same-type pairs were staggered where it matters.
- Real thematic fixes include Normal/Flying corn birds losing old Ground-type Magnitude/Earthquake, Water/Steel pike losing residual Fighting role moves while retaining Iron Head/Metal Claw and Waterfall, Fire/Water turtle forms retaining early Water Gun and Water Pulse, Ghost/Fairy Shawlter losing obsolete Flying finishers, Steel/Ghost hauling spirit acquiring Iron Head instead of obsolete Poison finishers, and the Ice/Psychic bonnet family receiving Blizzard instead of an unrelated Grass nuke. Pinit's level-37 Giga Drain, starter signatures, regional move identity, and Curdlet exclusive squeak remain unchanged.
- Keep existing deliberate foreshadowing and useful coverage: early fire on Pinit before its Grass/Fire evolution, ice on Rimepelt before Fire/Ice Borealynx, water on shoreline rocks, and strong late move choices. This is not a rule forbidding off-type moves.

## Follow-up: caught-move identity, 3bfe2fc0 candidate

The native constructor deliberately installs the last four eligible unique
level-up moves. That can erase every damaging move of the creature's own type
on a later catch, despite earlier appropriate lessons. Audit all 225 effective
learnsets and the verified 2603 raw morning/day/night grass, cave, water and
zone tables, without changing a single encounter slot, stat, type, number,
growth rate or explicit trainer team.

| Species | Authored slots with no damaging same-type move | Targeted natural lesson |
|---|---:|---|
| Tesslarv | 62 / 123 → 0 | Leech Life 7→1; Hatch Cloud 33, reconnects late Bug identity |
| Crispip | 36 / 39 → 0 | Mega Drain 27→18, appropriate weak Grass attack for fair orchard fruit |
| Pothollow | 35 / 74 → 0 | Water Pulse 32, retains a Water attack amid filter-pool defensive lessons |
| Pikeling | 31 / 78 → 0 | Water Pulse 36, before late Hydro Pump |
| Loobit | 7 / 24 → 0 | Water Pulse 39, keeps a lake creature's actual Water identity |
| Clinklaw | 6 / 56 → 0 | Fury Cutter 30→1, modest Bug attack precedes X-Scissor |
| Knotlet | 3 / 3 → 0 | Twister 9→7, appropriate Level 8 Dragon capture |
| Hushbat | 3 / 9 → 0 | Gust 9→1, basic Flying attack for early cave bats |

In addition, all three actual Level 39 Deepulse cave slots retain both Psychic
and Flying damage: replace late two-turn Normal Razor Wind with special
Flying Gale Arc at 31. Its generated four are Light Screen, Agility, Gale
Arc and Psychic. It has 90 Special Attack versus 45 Attack, so this supports
its existing role rather than inflating stats.

9 targeted species / 10 lesson edits; 183 selected authored slots lacking
any damaging same-type move become zero. These are raw source slots, not
claims about every dynamically scaled wild level or every possible party
composition. The removed Razor Wind lesson was absent from all authored
trainer teams and previously owned moves remain untouched. All 225 stable IDs
and the 1–225 display numbering receipt are unchanged. The 34 original
learnset corrections remain exact; the complete manifest now records 43
changed learnsets and the same 61 stat changes.

Reproduce via `python tools/audit_northstar_caught_moves.py <verified 2603 pack>
<prior effective f1a5268d... Pokédex JSON>`. Native regression
`dex_caught_moves_cover_real_authored_wild_slots_without_battle_rewrites`
uses the actual create_pokemon constructor at the authored slot levels.

## Reproducibility / proof

`node tools/audit_northstar_dex_balance.mjs <verified older 2603 pokedex.json>` generates the exact reviewed data, with historical source hash and commit. `dex_balance_covers_every_original_species_and_real_role_tiers` validates all records/idempotence/role examples; `dex_balance_all_225_native_stats_learnsets_and_installed_types` checks actual pack-derived native species at levels 8, 30, 50, 65, all runtime moves and types, and idempotence. Save migration recomputes idle base-derived stats while preserving earned moves/PP, existing damage, fainted state, DVs, and suspended-combat calculated turns; dedicated fixture verifies Voyagear. Full game campaigns are not part of verification.
