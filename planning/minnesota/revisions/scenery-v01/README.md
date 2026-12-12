# Northstar Mothlight

Mothlight adds native scenery to all 358 Minnesota maps in Keepsakes.
Look for the gold moth above the lodge doors, on the dining room runner and
in the loft rug. In town, the signs over the doors show what is inside.
On the river, willow tips hang over the banks. Cattails mark the edges of
the Boundary Waters and patches of blue spruce break up the winter woods.

## The trails

All twenty routes have new terrain. A flower meadow wraps around a pond
west of the Driftless ridge. Across the prairie, strips of yellow stubble
separate the wheat from the road. On Gunflint Trail, a snowy glade branches
off the lake walk before the ice. On Route 19, a trail winds between two
ponds before the pines give way to oak and prairie.

[Trails](trails.json) draws the numbered routes in 49 map sections.
[Backwaters](backwaters.json) covers 34 more maps including the fen,
the Mississippi riverbanks and all six sections of the Boundary Waters
preserve. In the four open-water sections of Route 11, broken bands of
whitecaps mark the swells. Three rows of each wave block keep the original
water animation. The full channel stays open to swimmers.

[Galleries](galleries.json) adds alcoves, rock shelves and passages to 19
caves, mines and ice rooms. The cave edges use separate permissions for
each quarter of a block. Along the Voyageurs ice floors the new chambers
open onto dry land, leaving the slides and their stops intact.

Each row in a drawing is `[x, y, expected_block, [new_blocks...]]`.
Coordinates start at the top left and count 32-pixel blocks. A row runs
east. Every block in the run must match the expected source ID. Leave the
perimeter, objects, event tiles, scripted replacements and the fixed
motifs in `landscapes.json` clear. A new opening must connect to the old
trail without crossing water, ice, ledges or an event barrier. Each block
contains four movement squares. The builder checks the footpaths on their
own, then checks them again with the new ponds open to Surf. Each of the
25 ponds must stay separate from older waterways and retain a reachable
bank. Keep the paid portage and its lake expansion in the separate
[shore drawing](../rescue-v01/shore.json).

## Where to edit the art

Scenes share materials and furnishings. Each map has its own selection or
placement of that art. The Rust builder assembles four-shade 8×8 tiles into
the existing north-up map format.

| Maps | Area | Source |
| ---: | --- | --- |
| 3 | Cedar Approach, dining hall and loft | [Mothlight Lodge](../../landmarks/mothlight-lodge/README.md) |
| 20 | Town streets and park entrances | [Sites](../streets-v01/sites.json), [facades](../streets-v01/facades.json), [panels](../streets-v01/panels.json) and [pigments](../streets-v01/pigments.json) |
| 111 | Homes, inns, studios and meeting rooms | [Rooms, furniture and eight palettes](../rooms-v01/homes.json) |
| 61 | 19 clinics and 42 shops | [Service interiors](../../landmarks/service-interiors/art.json) and [pigments](../../landmarks/service-interiors/service.pal) |
| 87 | Routes, waterways, farms and woods | [Landscapes](landscapes.json) |
| 76 | Gyms, caves, stations and other landmarks | [Landscapes](landscapes.json) and [display panels](landmarks.json) |

The street plan anchors 130 designs to 172 doorways and four park markers.
The room collection has 945 furniture, floor and trim tiles. Each clinic has
a view of the surrounding region behind its counter. Along the routes,
look for diving loons, chanterelles, trout and ore carts. The five station
arches use the same brass and window tiles as the platforms.

The last row of each street drawing places the door on its existing warp.
Each 16-pixel panel uses four native glyphs. A dot retains the source
drawing, including readable signs. The street pigments supply three RGB5
colors per panel. The builder expands them to eight bits per channel for
the archive, preserving the ground color and the time-of-day palette.

In `landscapes.json`, each room names its source tileset. A `surfaces` key
is the decimal ID of an existing 32×32 block. The pattern lists weight
tree varieties and mineral seams. The builder groups trees in stands,
mixes crowns at clearings and exposes more minerals at the edges of caves.
Architectural patterns still repeat in strips. Each `layers` entry gives
an x coordinate, a y coordinate and a motif name. These coordinates count
8×8 tiles from the upper left. Numeric inks follow the native palette.
Lettered inks specify three foreground colors and keep the ground color.
The builder preserves script replacements and the perimeter of the thaw
maps so the camera can continue the right forest beyond the map edge.
The builder adds the wall details in `landmarks.json` to the base layers
before assigning tile numbers, so a shared display tile uses one slot.

The [surface pass](../../../../crates/crystal-assets/src/northstar_natural_edges.rs)
then varies the canopy, breaks up the exposed stone and softens trail
shoulders. It allocates the remaining block slots to the most common
drawings on each sheet. Fixed landmarks, animated water, scripts and
the winter map edges retain their reserved tiles.

## How 3D uses the drawings

The graphical client starts in 3D in Minnesota. F3 switches to classic art.
The [landscape renderer](../../../../crates/crystal-voxel-view/src/mesh/minnesota_landscape.rs)
uses each route's soil, water and vegetation colors. The preserve blends
pine, reed beds, granite and sheltered water across map boundaries. Winter
snow thins on trails so the rock and soil still show through.
White pines lean over the Superior shore, tamaracks grow in the fen and
willows follow the river. Blue flags, cattails and fractured stone occupy
the banks. Flowers grow along the exposed edges of tree stands.

On Cedar Approach, the moth sits above the center of the lodge while the
porch frames the doorway to its right. Four dormers, a stone chimney and a
copper-trimmed roof share the same cutaway as the painted front.
The [street models](../../../../crates/crystal-voxel-view/src/mesh/minnesota_architecture/fronts.rs)
include glass fanlights for clinics, cross gables for markets, projecting
shop windows and roof monitors on the mills.
The [lodge and room models](../../../../crates/crystal-voxel-view/src/mesh/mothlight.rs)
give the painted hearth, place settings, bookcases and beds depth. Tables,
displays and counters in homes and shops use the local art on their faces.
Both views use the same actor positions, interactions and collision.

Each repainted sheet has a `data/tilesets/<name>_repaint.json` entry in the
archive. It records the source sheet and block after trail edits and before
painting. A clearing therefore draws as open ground in both views.
The graphical renderer checks the source and collision before borrowing a
shape. This keeps the nurse’s machine and the doors in the same places when
two copies of a block receive different artwork. The first two Mothlight
editions retain their original shape lookup.

## Build the pair

Use a rebuilt graphical client for the room models and projecting shopfronts.
The `v01-r6` building review combines the 83 trail drawings and Grand Marais
beacon from `v01-r4` with the expanded fronts from `v01-r5`. The integrated
edition uses the newer shoreline, lighthouse and Winona riverfront drawings.
The command below builds the current drawings into fresh files so that
earlier packs stay available for comparison.

Use the two local [Keepsakes v1](../../../../docs/game-content.md#northstar-keepsakes)
archives. Mothlight is a separate schema 17 edition. Grandstand, Trainers,
Battles and Dialogue are separate revisions with the same parent.
The builder checks both input identities, requires two fresh Git-ignored
output paths and reads both archives back for verification.

```sh
cargo run --locked -p crystal-assets --features pack-authoring --bin pack_northstar_mothlight -- \
  content-packs/minnesota-keepsakes-v01.crystalpack \
  content-packs/minnesota-keepsakes-v01.hosted.crystalpack \
  content-packs/minnesota-mothlight-local.crystalpack \
  content-packs/minnesota-mothlight-local.hosted.crystalpack
```

Building the pair leaves player saves, the selected pack and public releases
alone. Use a client built with the Mothlight save migration for Keepsakes
checkpoints. The hosted archive stays local until separately published.

## Check one edition

Set the two archive paths to the matching hosted files to check that edition.
The tests use isolated state. They read no player saves.

```sh
export CRYSTAL_MOTHLIGHT_PARENT="$PWD/content-packs/minnesota-keepsakes-v01.crystalpack"
export CRYSTAL_MOTHLIGHT_PACK="$PWD/content-packs/minnesota-mothlight-local.crystalpack"
export CRYSTAL_SERVICE_PARENT="$CRYSTAL_MOTHLIGHT_PARENT"
export CRYSTAL_WINONA_TEST_PACK="$CRYSTAL_MOTHLIGHT_PACK"
cargo test --locked -p crystal-assets --features pack-authoring --lib -- \
  --include-ignored mothlight_preserves mothlight_landscapes mothlight_home_art \
  regional_trails mixed_stands natural_edges \
  street_panels service_art_covers service_banks_keep healing_in_an_unregistered \
  landmark_tiles_are_complete
cargo test --locked -p crystal-voxel-view --lib -- \
  northwoods minnesota_stands minnesota_banks minnesota_gardens minnesota_landscape
cargo test --locked -p crystal-runtime --lib -- --ignored mothlight_preserves
CRYSTAL_RENDER_TEST_PACK="$CRYSTAL_MOTHLIGHT_PACK" \
  cargo test --locked -p crystal-bevy --lib -- --ignored \
  minnesota_restored_centers_heal_through_native_nurse_input
```

The map check compares all 300,780 movement squares per edition against the
authored layouts. The Wilds pair (`minnesota-mothlight-wilds.crystalpack`
and `minnesota-mothlight-wilds.hosted.crystalpack`) uses the three sets of
drawings below. These counts are relative to Keepsakes, and exclude the
separate town and lodge revisions.

| Drawing | Maps | Changed blocks | New walking squares |
| --- | ---: | ---: | ---: |
| Numbered routes | 49 | 3,770 | 13,404 |
| Backwaters and side trails | 34 | 2,926 | 10,476 |
| Caves, mines and ice rooms | 19 | 352 | 1,042 |
| Total | 102 | 7,048 | 24,922 |

The ponds add 868 water squares. Every previously walkable square remains
passable. All 106 natural maps, including the four open-water sections,
have new tile art. In v01-r4 the 83 original drawings opened 6,252 squares.

The four squares at x 2 through 5 on row 24 of the dining hall also open.
Guests can walk between the chair backs and the cookbook shelf. The save
fixture keeps the cake discovery and an unclaimed café prize.
The nurse fixture starts each clinic with a wounded partner and one move
out of PP. It checks the walk to the counter, dialogue, healing and PP
restoration.
