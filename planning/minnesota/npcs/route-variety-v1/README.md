# Northstar road and school wardrobe

The December 26 cast review used the deployed 2307 Guide from one release
identity (`b13b467db371dbdea6ae1f7e530ac047c216fd69`), rather than counting art
files. There were 396 documented trainers, including 38 Bird Keepers,
37 Campers, 37 Hikers, 39 Picnickers, and 18 Bug Catchers. The original 105 explicit
reassignments cover all 20 numbered roads, both Mississippi woods, and the
ore cave. They are based on each trainer's actual regional party and area.
Twenty distinct occupational roles have their own pose, equipment and colors;
ordinary Bug Catchers and Bird Keepers remain where the role makes sense.
Four existing double battles are specifically excluded from class changes.

The 61 wardrobe banks have 56Ã—56 battle art and six 16Ã—16 walking drawings.
Thirty-two are regional specialties (e.g. canoe guides, beekeepers, foresters,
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

## Second visual review: December 26

The initial occupation set was rejected for inconsistent proportions, small flat
faces, and stiff silhouettes. The twenty regional portraits were redrawn into
the existing Northstar anime pixel vocabulary with distinct original Northstar
pose studies, individually authored equipment silhouettes, headwear, face and
body shading, varied ages, and skin and hair colors. The same role's 16×16
six-direction art was re-inked in its matching material palette, and the native
four-ink fallback regenerated from the new art. The schoolchildren now have
actual distinct crown/hairline shapes and school cap/headband in addition to
colors. The 23 ordinary-class wardrobe banks retain the accepted expressive
poses with color alternatives, and were reviewed at actual 56×56 and 16×16
scale as well as 3× nearest-neighbor.

Two additional specialty roles are `MN_VAR_ICE_ANGLER` and
`MN_VAR_ICE_ANGLER_F`, with `SPRITE_MN_VAR_ICE_ANGLER` and
`SPRITE_MN_VAR_ICE_ANGLER_F` field banks. They have compact ice-jig rods,
insulated coats, mittens, warm boots, distinct complexions and poses, and
matching palettes. Seasonal appearance and authored encounters are owned
by the seasonal lake map work; the role bank supplies the presentation and
will bind directly authored classes without changing their encounter data.

## Iron Range and wilderness trainer expansion

Ten additional battle classes have their own native 56×56 and six-frame
16×16 banks, distinct shaded anime poses, outfit/equipment silhouettes and
matching complexions. Existing roles remain in circulation. ORE SURVEYOR,
QUARRY WORKER, TUNNEL ENGINEER, PROSPECTOR and SMELTER populate the two
Iron Range roads and their survey cave. WILDLIFE RANGER, FIRE LOOKOUT, PARK
RANGER, BACKCOUNTRY GUIDE and RIVER WARDEN provide meaningful woodland
patrols and water-area opponents. The class decisions use the opponents'
actual regional species and types, and exclude existing double fights.
The 118 assignment rows retain coverage of all the earlier 20 roads and
30 specialty battle roles (the two winter roles are installed separately).

Six additional optional, talk-to-battle opponents have independent victory
flags and map-specific dialogue. They append actor slots without touching
resident, story, gate, or existing battle state. On the native room grid
reviewed in the local candidate Guide, these exact floor tiles were clear
of existing actors, sight lanes and entries and did not disconnect any
entry-accessible walking component when blocked by the new sprite:

| New trainer | Native room | Tile | Regional team |
|---|---|---|---|
| Prospector Beck | MnR09C00R01 | 12,8 | Agatot 30, Taconib 32 |
| Quarry Worker Marta | MnR09C01R00 | 44,36 | Millimp 32, Rumblehide 33 |
| Tunnel Engineer Ivan | MnR10Cave1F | 17,20 | Cartick 39, Canalarm 40 |
| Park Ranger Rosa | MnR12C00R01 | 10,8 | Burroot 38, Shedstag 39 |
| Wildlife Ranger Ash | MnR17C00R00 | 8,16 | Greytag 35, Hareskift 36 |
| River Warden Noah | MnR20C00R00 | 27,42 | Rondive 41, Bankmaw 42 |

`materialize_miner_ranger_trainers` validates loaded collision, object
capacity, optional approach and event identity before appending battles.
The runtime calls it after previous story/event additions and before
`materialize_trainer_variety`, which binds these exact trainer IDs to
matching field and battle banks. The first-time battle levels sit within
the ordinary local trainer bands; no route's main progression changed.

## Individual fossil researchers

The native 398-view Guide showed Marlow, Birk, Sel, Dane, Beau and Kip all
sharing one exact Fossil Researcher battle/talking/field identity. Birk and
Beau now use the dark-haired copper field researcher (slate trilobite,
utility vest and survey satchel); Sel and Kip use the silver-haired researcher
(notebook, spectacles and ammonite). Marlow and Dane intentionally retain the
original. The two hand-authored source grids retain all six walk poses, the
native four-ink alpha silhouette, full color companions and an exact talking
crop. The canonical `MN_VAR_FOSSIL_RESEARCHER` battle class, six stable IDs,
all original party/dialogue/reward/flag records remain unchanged. The 3D field
wardrobe registry also recognises both exact selected identities and colors
rather than falling back to a generic human. Source provenance and palette
construction are reproducible with `tools/build-northstar-fossil-researcher-variants.py`.
