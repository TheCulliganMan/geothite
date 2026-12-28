# Native ordinary trainer ecology, Dec 27

Audit baseline: deployed effective 2603 Guide's first-party species, classes, locations and actual min/max journey levels; native CBOR pack's rod and timed fish groups for each water-bearing map; actual reciprocal Guide exits and same-route sections. Includes the 280 authored timed habitat rows in `cc574d04`, and all 225 updated species profiles/learnsets from `d071187b` when comparing strength and moves. No claim of a full gameplay traversal.

Reviewed 292 ordinary battle identities with 617 party slots. Local ecology means the same map, another chunk of the same route/district, or a geographically adjoining catchable habitat; evolutions only move forward down an actual local line. Before the team pass, but after the new wild-habitat rows: 397 locally sourced family slots (64.3%); 260 exact-map families (42.1%); 47 teams with no local family at all. After the planned 204 substitutions (164 trainers): 601 local-family slots (97.4%); 420 exact-map families (68.1%); no completely nonlocal ordinary team. `metrics.json` reports conditional/first-visit distinctions, not an assertion every opponent is obtainable on the player's first walk into the area. `teams.json` retains the exact source map/species, observed phase(s) and native acquisition method. Old Rod can be acquired on Route 1; Headbutt/Surf/Good Rod are explicitly tool-conditioned. No Super Rod-only substitutions are included.

Gym leaders/students, Team ICE/LODE/basin/radio, rivals, elite/champion, specific narrative practice (Minneapolis Battle Club), and traveling State Fair exhibits retain specialty or imported stock. Five existing specially authored battle-quality lessons remain untouched. Sixteen otherwise nonlocal ordinary members remain deliberate exceptions because no local catch met both class and challenge bounds. A region can have imported partners, but a local trainer should not be wholly unrelated to its local ecology. The exact cases appear at the end of `audit.txt`.

Changes are species/moves of the effective prepared first-journey battle only. No new trainers, positions, flags, prizes, levels, DVs, held items or battle count. Revised effective base-stat total difference per member is bounded by ±50; mean +3.84 points. Species must have a natural attack within the old level-appropriate damage ceiling (+10, min 40), valid native learnset, no surprise selfdestruct/fixed OHKO from this overlay, valid current source encounter, legitimate evolution stage and no new starter/legendary import. New team uses local legal moves with STAB/coverage and one natural tactical move when available. Original authored trainer and previous battle-quality party remain independently accepted in save validation; a mixture is rejected. Guide's native low/high party snapshots use the exact same battle entry path.

The focused `northstar_local_trainer_ecology_native_receipt` checks both native Guide level endpoints, every planned member, encounter source, level/item/DV retention, learned moves, old and revised whole-party saves, and a mixed old/new rejection. Native execution is required by integration; this source receipt and the offline preflight are not a native test result.

## Exact late review: winter anglers, duplicate coastal party and Boat Club

A second source review uses the actual hosted-pack effective Guide native
export (a6703662, pack SHA256 dd083bf8db3812f941e6205b7c1d7f0770875f405f1a317a0901e709fb326a04,
411 trainer records) and c01b6603 source. Intervening changes alter scripted
presentation, Dex learnsets and two explicit battle moves, but not these
native party lineups. Every candidate includes an actual catchable native
source slot at or below the fixed trainer level, plus level-legal species
growth; no imported or starter/legendary exceptions. Eight additional
members across six trainers:

| Trainer | Previous native party member(s) | Reviewed local member(s) | Actual catch |
| --- | --- | --- | --- |
| Leech Lake Inez | Reedraft Lv35 | Trollure | Trollure Lv32 night swimming; positive rate 5 |
| Itasca Nora | Reedraft Lv35 | Yodeloon | Loobit Lv35 night walking; evolve Lv22 |
| Boundary Ruth | Clinklaw Lv45 / Riceling Lv46 | Keypout / Loobit | Keypout Lv45 night water / Loobit Lv41 morning water |
| Detroit Owen | Jiglet Lv33 / Trollure Lv35 | Loobit / Hatchrush | Loobit Lv32 Headbutt common (tool-conditioned) / Hatchrush Lv32-35 walking |
| Duluth Boat Club Sulo | Aurorill Lv41 | Yodeloon | Loobit Lv41 night water; evolve Lv22 |
| Route 11 Greta | Bankwing Lv39 | Gloamowl | Gloamowl Lv39 walking |

The actual Ice Angler class's Water/Ice members rise from 16/22 to 20/22.
The two intentionally non-Water/Ice stage companions are retained because
the real in-game dialogue names Inez's Clinklaw and Nora's shallow-water
Tapduck. Ruth's dialogue still names Mudnip; Owen's favorite Crappeller
remains, but his former three members were one evolution family. Now he
has three distinct families. Sulo was a named Boat Club casting fisherman
with zero Water partners. He retains Jotlet and its explicit 55-lesson
tactical moves; his second member is a real Duluth loon. Greta's party
was identical to nearby Route 11 rock hound despite a different class.
Exact same-view duplicate multimon parties fall from five to four. Two
Fair duplicates are intentional traveling exhibits; the remaining Route
8 and Route 12 duplicates were not changed merely to inflate counts.
The prior 204-member receipt and all its exact slots are unchanged.

Source-aware new swaps have +0 to +40 BST differences and remain within
the existing damage ceiling/learnability rules. No new trainer, collision,
quest, battle trigger, event flag, party count, held item, DV or level;
all original explicit tactical/narrative lessons remain. Runtime prepares
a second reviewed native overlay; save validation independently accepts
the complete original, lesson, prior ecology or refined ecology parties
without accepting mixtures. The expanded focused native receipt covers all
212 members at both endpoint fixtures, retains an actual complete prior
ecology version for Greta, and rejects Ruth's mixed old/new team. Native
integration must run the fixture; this audit is source/data evidence only.

Native receipt correction: Leech Lake has a disabled base grass table (all three rates are zero). Pasquib is not an eligible local catch there. This refinement uses the actual active night-water Trollure slot instead, and the strict source-level guard binds the grass encounter slot to its own positively rated phase. The preceding 204 reviewed members are unchanged.

## Seasonal ecology follow-up (Dec 28)
The actual source-3e84 native Guide contains 412 trainer identities, 385 field
entries and eight uses of Tesslarv. Keep the opening practice partner, cave
rookie and legitimate insect specialists. The reduced fair-weather stream
nurseries and sheltered caves remain reachable; ordinary trainers can keep
a partner they caught in another season. The new seasonal receipt selects
ten additional ordinary partners, with no overlap in trainer identity with
the earlier two receipts. Each has an authenticated map, exact seasonal
ground state, positive encounter rate, time, catch species and level at or
below the prepared opponent level. Its natural attacks are constrained by
the original damage cap, its evolution must be legal at that level, and
its base-stat total remains within the existing challenge bound. The source
review also deliberately preserves named dialogue partners: Niko's Bristub,
June's Tapacitor, Basalt's Fortigard, and the prior ice fishers' named
companions. Map geometry, class, ray, flags, scripted events and rewards
are unchanged. No new seasonal battle version is rolled on each rematch;
partner ownership is stable. Preserve all complete predecessor parties in
suspended-battle validation. A separate native receipt test checks both
journey endpoints, natural moves, positive source rates and exact prior
party saves. Native test execution and Guide re-export are integration work.
