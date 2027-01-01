# Twin Cities sticky notes

The Basin runtime installs eight loose notes in Minneapolis and eight in
St. Paul after the street layouts, existing actors and event IDs are settled.
They use the same small paper sprite whether they contain a handwritten
reminder or a wild Pokémon. Walk across one freely or face it and press A.

Each city has six scraps to recycle and two encounters. Reading a scrap
shows its reminder, removes the note and confirms recycling. Nothing goes
into the Bag. The notes have no connection to the Dispatch Office quest.

| City | Workplace or landmark | Walking square | Contents |
| --- | --- | --- | --- |
| Minneapolis | Millstone Exchange | 20, 11 | Reminder |
| Minneapolis | Rail Dispatch | 28, 34 | Reminder |
| Minneapolis | Print Shop | 45, 10 | Reminder |
| Minneapolis | Community Library | 64, 10 | Reminder |
| Minneapolis | Bookbinder | 75, 18 | Reminder |
| Minneapolis | Pulse Lab | 23, 50 | Jotlet |
| Minneapolis | Flour Mill | 45, 37 | Memofold |
| Minneapolis | Courier's Desk | 74, 60 | Reminder |
| St. Paul | Capitol Archive | 36, 11 | Reminder |
| St. Paul | Capitol Hall | 38, 12 | Jotlet |
| St. Paul | Capitol Library | 52, 12 | Reminder |
| St. Paul | Summit Press House | 57, 18 | Reminder |
| St. Paul | Lowertown Exchange | 34, 40 | Reminder |
| St. Paul | Freight Office | 62, 40 | Recallisk |
| St. Paul | River Archive | 69, 40 | Reminder |
| St. Paul | South Landing Survey | 58, 63 | Reminder |

Jotlet stays at level 6. Memofold and Recallisk use the usual challenge
scaling with floors of 24 and 44. A player without a partner can come back
later. As with the Agatot stones, catching or defeating the Pokémon clears
its spot. Running away or blacking out leaves it available.

## Authoring and saves

[The city list](city-note-mimics.json) supplies positions, a fixed seed and
an encounter list. Each paper's number determines its object and script
identity. Keep the order stable. The seed selects two numbers in each city
without using gameplay RNG. The positions are local walking squares.
[Scene dialogue](story.json) supplies the reminders and reveal.

[The installer](../../crates/crystal-assets/src/city_note_mimics.rs) skips
squares already claimed by another event or patrol. Skipping a site leaves
the other encounters unchanged. It appends actors and per-note event flags.
Continue can add a new paper to a previously saved street without moving
the player. Packs that already contain paper actors keep their saved scripts.
The separate pack authoring command also supports Duluth. Its papers retain
their original read and reveal rules.

The focused controller fixtures use a Basin pack in `CRYSTAL_CITY_NOTE_TEST_PACK`
and an isolated `CRYSTAL_CITY_NOTE_SAVE_DIR`. They cover native wild battles,
retries, recycling, partyless reads and Continue. The offline authoring tests
use `CRYSTAL_CITY_NOTE_BASE_PACK` before installation.

## Ordinary wild level scaling

Ordinary Minnesota wild scaling also preserves native levels. Grass, caves,
Surf and rod fishing reuse the existing rate/bite byte: residues divisible by
four retain the selected table slot's authored level; the other residues use
ordinary challenge scaling. This reserves one quarter of the byte values
(successful-hit proportions depend on the discrete rate cutoff).
The species-slot draw, encounter rate, rarity, ecology, time/zone/swarm table,
and RNG consumption are unchanged. Early routes retain genuinely low levels
even with eight badges and a level-80 party. Late habitats retain their own
native levels rather than acquiring artificial level-2 creatures. Repel may
intentionally filter these low levels. Wild species never auto-evolve merely
because their level increases.

This broader policy is Minnesota-only. Johto/Kanto, roaming creatures, contest
rules, special script-driven field habitats and authored static/story battles
retain their existing behavior. The city-note native slots use their separate
exact script exemption. No daycare custody or save fields change. Actual-table
and paired-production-roll tests use the `wild_level_refuges` filter in the assets
library, with the same explicit base-pack prerequisite.
