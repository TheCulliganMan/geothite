# Centered League courts and regional gym architecture

The Ely League now consists of a direct sequence of purpose-built courts.
Each room has a two-tile centered south entry, a straight northbound
processional path, a central court and a real locked exit on the same axis.
The player prepares in the foyer and walks north toward the member on
their own. There is no scripted walking, lateral escort, annex or
abandoned previous area.

| Room | Walk-square dimensions | Center lanes | Existing actor |
|---|---:|---:|---|
| Fern Conservatory | 22 x 18 | 10/11 | Fern (11,7) |
| Flint Forge | 22 x 18 | 10/11 | Flint (11,7) |
| Veil Observatory | 26 x 18 | 12/13 | Veil (13,7) |
| Halden Water Court | 26 x 18 | 12/13 | Halden (13,7) |
| Champion | 26 x 24 | 12/13 | Casey (13,8) |
| Hall of Fame | 22 x 14 | 10/11 | Recorder (11,5) |
| Lake School | 18 x 14 | unchanged | All retained |
| Pine House | 18 x 20 | unchanged | All retained |

The courts feature a conservatory with varied foliage and edged beds,
a forge with brick hearths, iron fittings and coherent ore bays, a
moon observatory with telescope and armillary stations, broad pools
with continuous ripples and true stone borders, and a ceremonial
Champion court with a broad compass-rose inlay, Lake Superior stained-glass vistas, and wall-supported bronze-lit alcoves. The six isolated pillar metatiles are walkable floor, rather than disguised obstacles; the existing south approach and north locked gate retain their exact position. The Hall of Fame is one cedar
archive with a ledger focus and preserved family-photo interaction.
Original Northstar/Ely architectural source art supplies the detailed
arch, cornice, pilasters and windows. All player-scale new art uses
original 16 x 16 indexed four-ink cells, 8-pixel quadrants, and room-specific
native 5-bit palettes. Every solid landmark corresponds to real collision.
The two scenic gyms retain original forest, flowers, pool, shoreline,
buoys, cuttable hedges, all programmed puzzle states, and existing
actor coordinates; only pavilion/boardwalk and local direction hints
are installed.

All previously linked warp indices and target IDs remain unchanged.
Only their x coordinate moves to the center lane; the existing gate
and entrance y coordinates remain. Exactly the matching native
changeblock coordinate operands and the registrar's one warpfacing
arrival are moved; original flags, trainer/team IDs, victory and
defeat/recovery scripts, rematches and command indices are retained.
The Hall's three read points and existing photo actor are relocated
to accessible genuine archive stations. Dynamic gate block alternatives
use the same indexed palette artwork on the real relocated native tiles.

The member's walk-up triggers are on the immediate front/left/right
standing squares, not the passive arrival. They check the existing
active-run flag and exact preceding win count, face the player toward
the member, set the original talking-object identifier and jump to the
unchanged native Challenge label. Already-beaten and inactive members
remain silent at the trigger, and manual interaction still works.

Restore logic for these exact resized room/warp layouts moves only known
former gate override values to the new gate block and removes an
obsolete fixed-actor viewport roster. An old blocked standing tile or
known pre-layout save returns to the centered passive arrival, or the
new battle stance when resuming an active trainer battle. No persistent
League run state, party, battle, badge, reward flag or warp index resets.

Static authorship from the selected 2601 external pack: eight straight
manual northbound tiles to each ordinary member, thirteen to Casey,
closed gate prevents the next active warp and its existing open block
restores all eight endpoints. All four Hall endpoints and all three
read points are reachable. All gym source/collision cells remain the
same. Preview images are source-design projections, with the exact
2601 actor atlas at the proposed positions; not a compiled runtime
capture or campaign playthrough. The integration owner invokes
`data.materialize_grand_arenas()?` before snapshot export.



The Champion's six existing wall alcoves have been refined as recessed
ceremonial fixtures: stone jambs, chamfered faceted bronze arches, deeper
cast shadows, cool prismatic crystal housings, warm glazed lanterns, and
northern-star relief lamps. These are exactly the old blocked rows 4/5,
10/11, 16/17 at columns 1–3 and 22–24 (36 visual cells), not freestanding
pillars. The broad axial compass, walk-up Casey approach, north gate/dynamic
art, all 156 native blocks, and every other room including the expressly
restored Hall of Fame remain unchanged. `champion-wall-sconces.py` produces
the checked-in original native cells and before/after source proof.
