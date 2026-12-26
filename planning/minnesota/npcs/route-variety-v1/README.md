# Northstar road and school wardrobe

The December 26 cast review used the deployed 2307 Guide from one release
identity (`b13b467db371dbdea6ae1f7e530ac047c216fd69`), rather than counting art
files. There were 396 documented trainers, including 38 Bird Keepers,
37 Campers, 37 Hikers, 39 Picnickers, and 18 Bug Catchers. The 105 explicit
reassignments cover all 20 numbered roads, both Mississippi woods, and the
ore cave. They are based on each trainer's actual regional party and area.
Twenty distinct occupational roles have their own pose, equipment and colors;
ordinary Bug Catchers and Bird Keepers remain where the role makes sense.
Four existing double battles are specifically excluded from class changes.

The 49 wardrobe banks have 56×56 battle art and six 16×16 walking drawings.
Twenty are regional specialties (e.g. canoe guides, beekeepers, foresters,
photo guides, botanists, ore miners, and ski patrollers). Six different pupils
retain the Schoolboy class and use auburn, dark, brown, or blond hair plus a
range of complexions, sweaters and schoolbags. Another 23 banks are chosen
from the original ordinary classes in a deterministic rotation with the
accepted original art, including fishers, cool trainers and picnickers. Art
is re-inked from Northstar's earlier authored regional pixel grids and
current original portrait revisions, not extracted from a cartridge or a
stock Crystal trainer sheet. The `source` in each wardrobe records the
original native art used as the starting point. Four-ink fallback grids and
full-color companions are kept together in the wardrobe so every client
uses the same selected identity, with the original leg/arm contact poses.

Runtime publication follows the existing regional overlays. Each class
change preserves its exact trainer ID, map actor slot, coordinates, event
flags, training levels, species, moves, payout, AI and battle music. Story
opponents and special-case double battle predicates are not rewritten.
In-map `trainer`/`loadtrainer`/`gettrainername` operands, typed encounters,
contact records and source-backed object/event rows are rebound together.
The same runtime catalog is used by native play and the Guide exporter;
no website-only classifications are introduced. Talk-only schoolchildren
receive different appearances without being turned into trainers.

`assignments.json` is the curated class-change source; `wardrobes.json` is
checked-in pixel source (not compiled PNGs or a generated pack). Rebuilding
and producing Guide receipts is owned by the release integration task. The
source-grid visual review compared all portraits and three directions at
nearest-neighbor game pixel scale; full controller validation is a separate
release step.
