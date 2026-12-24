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

All eight trainers are stationary and ask before battling. This gives
both anglers and swimmers zero automatic sight range. Fishers use adjacent
dry ground. Swimmers are approached from ordinary Water. Coordinates
are local to each map and use walking tiles.

| Trainer | Map | Tile and facing | Team |
| --- | --- | --- | --- |
| Fisher Mae | MnR18C00R00 | (16, 68), east | Jiglet 31, Pikeman 33 |
| Fisher Cal | MnR18C01R00 | (7, 19), south | Pikeling 30, Leechurge 32 |
| Swimmer Tess | MnR18C00R00 | (46, 60), north | Scutlet 32, Squallfin 33 |
| Swimmer Jo | MnR18C01R00 | (5, 71), east | Trollure 33, Rimefoil 34 |
| Fisher Nell | MnR07C00R00 | (57, 39), south | Loobit 32, Scutlet 33 |
| Swimmer Iva | MnR07C00R00 | (34, 25), south | Leechurge 32, Dartduck 34 |
| Swimmer Kit | MnR13C00R00 | (16, 16), south | Yodeloon 42, Pikeman 44 |
| Swimmer Bea | MnR11C01R01 | (8, 38), south | Keypout 41, Rillbow 43 |

The lake encounters reuse the repository's original Northstar Fisher and
Swimmer field grids and portraits. Route 3, Route 5, the Boundary Waters
Safari and Detroit Lakes remain outside this overlay.

The `pack_mille_lacs_basin` example takes the two 2305 Shores archives
followed by two fresh output paths. It adds the raw and hosted parents
to the existing Northstar save compatibility chain. No Route 18
position relocation is part of that policy.

