# Northstar art

## Seasonal woods

| Editable collection | Planted species |
| --- | --- |
| [Hardwoods](grove-hardwoods.blend) | Paper birch, sugar maple, bur oak |
| [Boulevard](grove-boulevard.blend) | Aspen, elm, crabapple |
| [Wetland](grove-wetland.blend) | Willow, tamarack |

Run `blender -b --factory-startup -P tools/build-northstar-broadleaf.py`
from the repository root to author all three collections. Append
`-- hardwoods`, `-- boulevard` or `-- wetland` to work on one. Each tree
uses a common trunk, separate summer and dormant branches, and a layer of
snow. The crabapple also has blossom and fruit layers. Toggle the layers
in the Outliner to work on a particular season.

The Blender files and the renderer's
[woodland meshes](../../crates/crystal-voxel-view/models/northstar_woodlands)
come from the same routines. Shape limbs in `tools/northstar_hardwoods.py`
or `tools/northstar_wetwoods.py`. Paint and fold leaf clusters in
`tools/northstar_boughs.py`. In `tools/northstar_woodcut.py`, keep the main
silhouette on the outline layer and group a fruit or hanging spray with
its supporting stem. Distant crowns retain the outline and complete groups
at the outermost points. Use the local 3D client to see which species are
planted on the active street and how the wind, season and terrain affect them.

## City walks

The [local location client](../../crates/crystal-bevy/examples/new_bark_3d.rs)
starts the production controller at an isolated map location. Use a compatible
local Minnesota pack and the native location-tester executable. A fresh walk
with `--partner` starts with Birchit. The player can walk, talk and open the
menu from the same point as an in-game frame.

```text
new_bark_3d <pack> --map MnStCloud --x 33 --y 7 --hour 10 --date 2026-12-10 --orbit 0 --partner
new_bark_3d <pack> --map MnGrandMarais --x 28 --y 11 --hour 7 --date 2026-10-15 --orbit -1 --partner
new_bark_3d <pack> --map MnGrandRapids --x 21 --y 34 --hour 13 --date 2026-12-10 --orbit 1 --partner
new_bark_3d <pack> --map MnDuluth --x 46 --y 19 --hour 16 --date 2026-08-13 --orbit 0 --partner
new_bark_3d <pack> --map MnMinneapolis --x 64 --y 36 --hour 14 --date 2026-08-13 --orbit 0 --partner
new_bark_3d <pack> --map MnMoorhead --x 22 --y 19 --hour 16 --date 2026-07-16 --orbit 0 --partner
new_bark_3d <pack> --map MnStateFairgrounds --x 58 --y 14 --hour 14 --date 2026-08-27 --orbit 0 --partner
new_bark_3d <pack> --map MnRochester --random-stop --partner
new_bark_3d <pack> --random-stop --partner
```

Use `--random-stop` alone to draw a city, town or lakeside stop. Add `--map`
to restrict the draw to a single place. The picker gives each Minnesota town,
city and the two lake destinations equal weight. It reads the installed floor,
event and object data, requires a connected patch of at least 30 open tiles
and asks the overworld controller about trainer sight at the candidate stop.
The title bar shows the map and starting coordinates. Use Q and E to turn,
Page Up and Page Down to zoom, and F3 to switch views.

Use explicit coordinates to revisit a stop. Keep random starts separate from
saved games. When a picture is needed, append `--screenshot <path.png>` to
the same location command. Record the date, hour, zoom and orbit alongside
the coordinates. Keep captures outside the source tree.

The southwest corner of a street model is the origin. Author X east, Y north
and Z up in source pixels. The threshold stays at the center of the real door.
Keep the model's `Street`, `StreetSnow` and optional `Garden` and `StreetDial`
parts together. The real-time clock hands use coordinates local to the dial.
For example, [Reading Hall](chartroom.blend) in Duluth and the Grand Marais
[field station](pointstation.blend) have different lot sizes and entrances.

The following Blender sources export geometry for the local game.

| Site | Authoring source |
| --- | --- |
| Minneapolis gym, library and Battle Club | [Generating hall](../../tools/build-northstar-current-gym.py), [civic buildings](../../tools/build-northstar-city-halls.py) |
| Minneapolis workshops, listening room and community kitchen | [Craft row](../../tools/build-northstar-craft-row.py), [river halls](../../tools/build-northstar-river-halls.py) |
| Grand Marais and Ely | [Artist Point](../../tools/build-northstar-artist-point.py), [outfitters](../../tools/build-northstar-harbor-portage.py) |
| Detroit Lakes, St. Cloud and Staples | [Station clocks and shelters](../../tools/build-northstar-departures.py) |
| Sevencap Co-op | [Cabinet, press and moving parts](../../tools/build-northstar-red-river.py) |
| Winona Field Station | [Canal bend](../../tools/build-northstar-canal-bend.py) |
| State Fairgrounds | [Food Hall](../../tools/build-northstar-food-hall.py), [horticulture](../../tools/build-northstar-horticulture.py) |

At the fair, each order belongs on the two ends of its counter. The center
is the service position. At the co-op, the `Flywheel`, `Pinion` and `Die`
use their own model nodes. Keep the crank offset and die travel equal.
The shop interaction still belongs to the existing sign on the west end.

## Rochester Pokémon Hospital

The white cross in northeast Rochester marks the hospital entrance at
`MnRochester (35, 5)`. It leads to `MnRochesterMobilityLab`. The red heart
at (15, 7) marks the separate Pokémon Center (`rochesterclinic`).

The Blender 4.5 model groups a west ward, a glazed link and an admissions
tower on the original 12 × 8 source-cell lot. The local door stays at x = 7.
The 2D elevation spans ten by six walk tiles, extending over solid trees
north and west of the lot.

- `mobility-lab.blend` contains the complete editable building and separate
  studio collection. The GLB contains ONLY model collection geometry.
- `mobility-lab-preview.png` shows the model in Blender Eevee.
- The game loads `crates/crystal-voxel-view/models/northstar_architecture/mobility-lab.glb`.
- Run `blender -b -P tools/build-northstar-mobility-lab.py -- <glb> <preview.png> <editable.blend>` to regenerate all three files.
- Native runtime authenticates the asset bounds and fits its smooth corner
  normals and authored materials to the existing source footprint. Existing
  glass/stone/scenery shader domains and snow roof treatment are used in
  the live field renderer. The GLB retains its full PBR materials for authoring.
  No new gameplay collision, entrance, actor, or warp coordinates are added.

## Minneapolis medical technology family

- Pulse Lab: actual 16x8 source footprint, x=11 south entry, asymmetric
  ground-connected three-tier glass atrium, setback cardiac research wing, copper canopy and
  genuine entrance sash, not a recolor of Rochester.
- Device Works: same 16x8 source footprint, x=11 south entry; two
  physically modeled north-light manufacturing shed roofs, cleanroom
  insulated steel siding, separate two-level glass engineering office, closed calibration bay and actual paired doors.
- `pulse-lab.blend`, `device-lab.blend` and the paired previews are editable
  authoring assets and actual rendered Blender previews. Repeated mullion,
  trim, HVAC and panel primitives share native linked meshes: Pulse 531
  nodes/165 unique GLB meshes; Device 343 nodes/110 unique GLB meshes.
- Rebuild using `blender -b -P tools/build-northstar-minneapolis-campus.py -- pulse|device <glb> <preview.png> <editable.blend>`.
- GLBs are compiled through the same canonical binary model pipeline as
  Mobility. The native decoder authenticates unchanged exact plot and
  entrance dimensions, with independent model caches for all three.
## Southern heritage family

- Mankato Seed House: exact native 12x8 agricultural seed-exchange footprint,
  x=7 south entry. Warm clapboard and masonry exchange with genuine dormer,
  standing seam terracotta roof, connected individually glazed greenhouse
  gables and steel rafters, hand-detailed seedling crates, carved lettering
  and physical brass handles.
- St Paul River Archive: same 12x8 exact native lot with x=7 south entry.
  Architectural bonded brick, dressed sandstone voussoirs, arched fanlight
  sash and leadwork, slate standing-seam roof, projecting entrance
  pediment with carved lettering, chimneys and copper/brass trim.
- Editable seed-house.blend and river-archive.blend, actual paired Blender
  previews and imported GLBs are generated by
  `blender -b -P tools/build-northstar-heritage.py -- seed|archive <glb> <preview.png> <editable.blend>`.
  Shared linked mesh material and relief primitives keep asset sizes small.
  Existing native cutaway/doorway registration applies to each authentic lot;
  no native route, walls, warp or actor changes.
## Neighborhood families

The bungalow carries Winona's sun motif on a projecting gable. Courses of
clay tile meet a glazed dormer at copper-lined valleys. A pair of flower
boxes frames the oak door. The shop has scalloped awnings, parcel displays,
arched fanlights, brick returns and a glazed roof lantern. The plaque above
the door is intentionally blank here. The game adds the native emblem or
the Mankato decoration. The lodge has staggered cedar logs, a glazed timber
truss, a deep porch with two lanterns and a stone chimney.

Each Blender model occupies eight by eight source cells. The south entrance
is centered at X = 3. The renderer fits the model about the original pair of
door cells and mirrors the normals and winding for opposite door bays.
The linked components and studio lighting remain editable in the Blender
files. The preview PNGs are Cycles renders of those files. Only the model
collection goes into the game's GLB.

From the repository root, regenerate a single building with Blender 4.5.
Substitute `store` or `lodge` for `bungalow` in all four arguments as needed.

```sh
blender --background --factory-startup --python-exit-code 1 \
  --python tools/build-northstar-neighborhood.py -- bungalow \
  crates/crystal-voxel-view/models/northstar_architecture/bungalow.glb \
  art/northstar-authored/bungalow-preview.png art/northstar-authored/bungalow.blend
```

Keep the first UV layer on materials named `timber …`. It records distance
across and along each member in source cells before the instance rotates.
`glass shaded` and `glass skylight…` catch reflections without lighting up
at dusk. The field renderer reads metallic and roughness factors directly
from the GLB hardware materials.

## Gate Five

- Original Blender-authored arched fair entry with brick-and-stone pylons,
  real copper hipped caps, curved iron/bronze trusses, physical letters,
  large brass/enamel five badge and warm lamps. Front reads STATE FAIR,
  reverse reads ST PAUL. Not a replica of an actual branded gate.
- The exact three-block native entrance profile is the only match: city
  [52,0] and Fair [180,140] in 8px source coordinates. Only the two side
  blocks are claimed. Central four source columns and all native warp
  collision are untouched; the arch has no low geometry in passage.
  The retired Route 5 entrance is explicitly excluded.
- Actual native gate landing and directory-side walk fixture, plus exact
  existing fair attractions' collision-connectivity checks. No campaign
  required. Canonical Blender preview, asset and source generator are kept
  beside the other neighborhood models.

## Regional icons

- Spoon-inspired park sculpture: original polished, tapered sculptural
  handle, closed double-wall concave bowl with rolled elliptical lip,
  smoothly contoured lacquer cherry with subtle stem recess and swept
  bronze stem. Exact existing Route 4 native pond source and rail layout;
  the model stays within the former sculpture bounds and winter dusts
  only the silver surface. No new pond claim or movement changes.
- Fair Giant Wheel: actual authored twin circular rims, radial and
  triangulated steel trusses, rear mechanical supports, central bearing,
  sixteen independently level suspended gondolas with seats and safety
  rails, and marquee/emissive lighting without consuming point-light
  allocation. The existing 8-cell native midway counter [8,24] retains its
  booth and service lane; the wheel is entirely above the rear mounting.
- Editable spoon/wheel.blend and actual Blender previews, imported
  native binary models, shared material-aware source generator
  tools/build-northstar-icons.py; model bounds independently validated.

## Civic skyline

- St Paul Union Depot authentic 28x12 course, original x13 local
  threshold: dressed limestone base, individually carved voussoirs,
  fluted pilasters, tall divided glazing, projecting entablature and
  pediment with real hour/minute clock, deep paired access doors, actual
  roof concourse skylights and end pavilions.
- Minneapolis Foundry Museum authentic 20x16 course, original x9 local
  threshold: three levels of bonded brick/arched reading and gallery
  windows, individually formed sandstone trim, huge physically modeled
  brass industrial gear, tall central circulation glazing and four
  raised north-light sawtooth manufacturing roofs. Most tiny masonry
  bricks deliberately share economical profiles (44,346 total tris,
  versus the initial 67k), without flattening the physical mortar bond.
- Rochester Fossil Lab authentic 8x8 course, original x3 local door:
  compact stepped limestone research gallery, actual physical ammonite
  spiral with raised fossil ribs, arch windows, copper standing seams
  and rear skylight. No enormous pasted bitmap sign.
- Only the existing whole native source family/course and actual room
  address qualifies. Door thresholds and native cutaway/footprint are
  unchanged. Actual Blender preview, editable .blend and binary source
  assets built by tools/build-northstar-civic.py. Independent model
  parser checked exact plot bounds, finite normals and triangle budget.

## River-city civic landmarks

- Minneapolis Millstone Exchange: authentic 20x16 source lot with x9
  entrance. Its existing grain-exchange visual identity is reconstructed
  as actual paired stone grain silos, circular copper roofs and steel
  reinforcing bands, Art Deco brick trading tower with bronze vertical
  rails, tall glazing, individual gilded wheat sprig and actual entry
  arcade and raised dimensional letters. Not a recolor of Foundry.
- St Paul Capitol Hall: authentic 16x8 lot and x5 native door, centrally
  positioned large smoothly curved stone dome and independently modeled
  ribs, continuous circular window drum, lantern cupola, gilded finial
  and bronze crest, flanking copper-pitched roofs, sculpted real columns,
  portico and entrance. Existing off-center threshold is preserved.
- Original source art informs both authored models; no new path, plot or
  collision. Complete existing native course + address selects each.
  Editable Blender assets, rendered previews and canonical binary GLBs
  generated by tools/build-northstar-urban.py.

## Smooth native field motion

The Fair wheel's own Blender-exported node names define 15 fixed
support/bearing nodes, 134 rotor nodes, and sixteen distinct ten-part
gondolas. GPU vertex motion rotates the authored rim/spokes around their
real axle and translates each car by its own suspension point, without
tilting its body or normals. Forward, shadow, normal and motion-vector
passes use the same 60-second real-time turn, outdoor reduced-motion gate
and hour-dividing phase. Emissive lenses travel with their real gondolas,
without fixed false area lights. The existing small Grandstand wheel
uses the same motion domain; the existing rooftop pennant cloth uses map-
registered wind with its pole and stitched attachment edge fixed.
Actual source-model geometry samples at 0, .25, 7.5, 15, 22.5, 30, 45,
60, and 3600 seconds remain inside the exact authorized rear mount.
No source collision, trigger, journey, or per-frame terrain rebuild.

## Occupational equipment and skinning

Four source-authenticated Blender models replace generic field props for native
miners/quarry engineers, seven ranger roles, camp cook, and five ice/lake
angler roles. The molded helmet, headlamp hardware, binocular optics, utility
pouches, sewn canvas apron and concave skillet, latched tackle box and flask
are actual geometry with distinct surface materials, not face decals. The
existing native role's costume palette remains authoritative. The assets bind
to the shared head/chest/hip and blended torso bones before the existing
proportions fitter, so both walking and battle animations retain their own
rig and shape. The headlamp is added only for native lamp-bearing roles.
A missing/invalid asset falls back to the equivalent pre-existing equipment;
the named cast and player wardrobe are untouched. Original editable sources
and composed authoring previews are generated by
`tools/build-northstar-occupations.py`. Independent GLB inspection verified
finite normals, bounded bind-space geometry and valid triangle indices for
5,072 helmet, 7,252 ranger, 3,356 cook and 2,616 angler vertices.
