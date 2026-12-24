# Mille Lacs basin and lake trainers

The two existing Route 18 chunks grow south from a combined 40×24 to
40×44 metatiles. The 40 added walking-tile rows contain a broad open-water
approach, a western dock, two low islands, and wooded southern bays. The
northern road, the original Revive island, and all existing item and story
coordinates retain their positions. The large southwest island holds a
hidden Net Ball at its flower bed.

The structure follows the DNR's description of a broad basin with protected
southern bays, compressed to fit the existing Brainerd and Mille Lacs
connections. [Minnesota DNR lake habitat report](https://files.dnr.state.mn.us/natural_resources/water/lakes/vegetation_reports/mille-lacs-lake-aquatic-plant-report.pdf#page=9)

The Route 18 renderer uses the open lake palette and ripple on wet pixels
of the existing masked shoreline glyphs. The authored masks retain the dry
sand and do not change movement permissions.

## Trainer placements

Mae, Cal, Nell, Jo and Bea ask before battling. Tess, Iva and Kit
watch the ordinary Water square directly ahead and automatically
challenge a surfer who enters it. A swimmer stays in place during the
alert, so passing to either side remains possible. Coordinates are
local walking tiles.

| Trainer | Map | Tile and facing | Trigger | Team |
| --- | --- | --- | --- | --- |
| Fisher Mae | MnR18C00R00 | (16, 68), east | Talk | Jiglet 31, Pikeman 33 |
| Fisher Cal | MnR18C01R00 | (7, 19), south | Talk | Pikeling 30, Leechurge 32 |
| Swimmer Tess | MnR18C00R00 | (46, 60), north | Surf into (46, 59) | Scutlet 32, Squallfin 33 |
| Swimmer Jo | MnR18C01R00 | (5, 71), east | Talk | Trollure 33, Rimefoil 34 |
| Fisher Nell | MnR07C00R00 | (57, 39), south | Talk | Loobit 32, Scutlet 33 |
| Swimmer Iva | MnR07C00R00 | (34, 25), south | Surf into (34, 26) | Leechurge 32, Dartduck 34 |
| Swimmer Kit | MnR13C00R00 | (16, 16), south | Surf into (16, 17) | Yodeloon 42, Pikeman 44 |
| Swimmer Bea | MnR11C01R01 | (8, 38), south | Talk | Keypout 41, Rillbow 43 |

The lake encounters reuse the repository's original Northstar Fisher and
Swimmer field grids and portraits. Route 3, Route 5, the Boundary Waters
Safari and Detroit Lakes remain outside this overlay.

The `pack_mille_lacs_basin` example takes the two 2305 Shores archives
followed by two fresh output paths. It adds the raw and hosted parents
to the existing Northstar save compatibility chain. No Route 18
position relocation is part of that policy.



## Integration fixture and 2D capture positions

With the integrated pack and renderer, select the single-map controller
fixture for Tess. It starts afloat beside Tess, approaches from the
side, then steps into the front square without using A to initiate.
The fixture completes the battle, checks that Tess stayed at her
station and the player retained Surf, and crosses the defeated lane again.

```sh
CRYSTAL_MILLE_LACS_SHORE_TEST_PACK=/absolute/path/to/basin.crystalpack \
  cargo test --locked -p crystal-bevy --lib \
  mille_lacs_swimmer_sees_only_the_front_water_square_and_returns_to_surf \
  -- --ignored
```

For the integrated native 2D renderer, capture `MnR18C00R00` at
`(60, 36)` against both editions of the geometry at midday and night.
This is the original southwest Revive-island edge. On the expanded
edition, frame the western dock at `(15, 68)`, the Net Ball island
landing at `(24, 64)`, and the east island landing at `(56, 68)` at
the same player scale. These fixtures use the real packed palette,
shoreline masks and actor placement. The authoring preview uses the
packed metatile art and has no native renderer overlays.
