# Northstar everyday interiors

This revision changes 54 indoor floor plans. It can be applied to a single
compatible local parent. It leaves the original pack, exterior maps, room
dimensions, warps, actors, scripts, items and shop inventories in place.

## Inventory

The guide's Gyms v01 pack has 215 Minnesota maps tagged `INDOOR`. Grouping
them by dimensions and the four collision cells of every block yields 15
repeated layouts. This catches identical rooms even when their signs,
colors or tileset names differ. The same groups occur in Mothlight v01 r4
and the local v01 editions of Biomes, Encounters, Masters, Afterglow,
Keepsakes, Treasures, Journey and Roll Call. The room art
in `rooms-v01` and the service interiors already distinguish many locations
visually. This revision reuses those drawings and changes the floor plans.

| Plans | Rooms | Changes |
| --- | ---: | --- |
| [City](city.json) | 24 | Nineteen of the twenty copies of the small dining room, three garden interiors, the Community Kitchen and the Music Room. The rehearsal stage now has two level approaches around the keyboard. |
| [St. Paul](stalls.json) | 8 | All eight non-Mart copies of the fourteen-room shop layout. The festival businesses here open onto St. Paul. The Route 5 fairgrounds are separate. |
| [Outfitters](outfitters.json) | 8 | Five Duluth supply and outfitting shops and three Minneapolis markets. |
| [Neighbors](neighbors.json) | 14 | Cabins, homes, a warming hut, a ranger hut, the Pattern Studio and Millstone Exchange. |

The five groups that still repeat are the 19 clinics, three groups of real
Marts (6, 6 and 3), and two League rooms. The train interiors, North Shore
Pie Shop and fair grandstand keep their existing plans.

## Reading the plans

Each row of `before` or `after` lists 32-pixel blocks in hexadecimal.
`before` identifies the original map. For a parent with split room artwork,
the builder compares all four collision cells at each position against the
original. Each `paint` entry gives the upper left, upper right, lower left
and lower right 16-pixel drawings for that block. The room has its own
tileset so the same block address can show different equipment in different
buildings. The existing 3D furniture selector uses the tileset family and
the block and quadrant numbers. Classic art and raised furniture therefore
share the same plan.

[Fittings](fittings.json) adds 30 drawings. The Tool Workshop pairs a
blueprint counter with a repair bench and wheel rack. Arrival Info has a
bell, brochure racks and a waiting bench. Mill windows, flour and a desk
mark the foreman's home. The angler keeps tackle and a creel by lake-facing
windows. Across the river, the bakery has an oven and proofing shelves,
the café has separate tables, Festival Mail has sorting cubbies and a scale,
and the Food Hall has a serving line under timber trusses.

## Local verification

These commands are for a checkout with the external parent pack and
sufficient build space. They are pending compilation and native render
verification. Use a fresh ignored output path. The new edition omits the
parent's checkpoint import list because furniture now occupies some former
walking tiles.

```powershell
$env:CRYSTAL_EVERYDAY_PARENT = (Resolve-Path content-packs/minnesota-gyms-v01.crystalpack).Path
cargo test --locked -p crystal-assets --features pack-authoring --lib everyday_ -- --include-ignored
cargo clippy --locked -p crystal-assets --features pack-authoring --all-targets
cargo run --locked -p crystal-assets --features pack-authoring --bin pack_northstar_everyday -- $env:CRYSTAL_EVERYDAY_PARENT content-packs/minnesota-everyday-v01.crystalpack
```

Check maps directly with the static renderer. The customer tile for each
shop is two steps east of the clerk, facing west across a counter. The
Minneapolis workshop, information desk and foreman also keep the original
approach from (2, 5). Check the Community Kitchen from (5, 3) facing east
and the Millstone Exchange from (9, 5) facing west. No player save is needed.
