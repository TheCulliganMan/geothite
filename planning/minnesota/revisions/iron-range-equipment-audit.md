# Iron Range source equipment audit

Baseline: actual exported 2603 hosted native pack, exact room metatile bank and occurrence coordinates. Original machinery courses retain collision and events; the new 2D LCD/transition drawing accepts only the exact room, block and glyph preimage. Runtime dynamic blocks retain separate extended/retracted frames. New metals, rail sleepers, drain grates, hazard guards, console lamps, vent and valve profiles replace original stock machine silhouettes; non-equipment land cells retain cave drawing.

| Native room | Bank | ID | Coordinates | Count | Collision NW/NE/SW/SE |
|---|---|---|---|---:|---|
| MnIronHaulage | mn_iron_haulage_rock | 53 | 5,3 | 5 | FLOOR / FLOOR / FLOOR / FLOOR |
| MnIronHaulage | mn_iron_haulage_rock | 40 | 7,3 | 2 | WALL / WALL / WALL / WALL |
| MnIronHaulage | mn_iron_haulage_rock | 54 | 5,4 | 1 | WALL / FLOOR / WALL / FLOOR |
| MnIronHaulage | mn_iron_haulage_rock | 41 | 13,5 | 1 | WALL / WALL / WALL / WALL |
| MnIronHaulage | mn_iron_haulage_rock | 52 | 5,7 | 1 | FLOOR / FLOOR / FLOOR / FLOOR |
| MnIronPumpGallery | mn_iron_haulage_rock | 41 | 15,3 | 2 | WALL / WALL / WALL / WALL |
| MnIronVentilation | mn_iron_vent_rock | 50 | 7,0 | 2 | WALL / WALL / WALL / WALL |
| MnIronVentilation | mn_iron_vent_rock | 43 | 6,2 | 1 | WALL / WALL / WALL / WALL |
| MnIronVentilation | mn_iron_vent_rock | 44 | 6,3 | 1 | WALL / WALL / WALL / WALL |
| MnIronVentilation | mn_iron_vent_rock | 40 | 8,8 | 1 | WALL / WALL / WALL / WALL |
| MnIronVentilation | mn_iron_vent_rock | 4D | 6,9 | 4 | FLOOR / FLOOR / FLOOR / FLOOR |
| MnIronVentilation | mn_iron_vent_rock | 41 | 10,9 | 1 | WALL / WALL / WALL / WALL |
| MnIronSump | mn_iron_sump_rock | 41 | 11,4 | 1 | WALL / WALL / WALL / WALL |
| MnIronSump | mn_iron_sump_rock | 51 | 3,9 | 1 | FLOOR / FLOOR / FLOOR / FLOOR |
| MnIronSump | mn_iron_sump_rock | 52 | 11,9 | 2 | FLOOR / FLOOR / FLOOR / FLOOR |
| MnIronSump | mn_iron_sump_rock | 50 | 3,10 | 1 | FLOOR / FLOOR / FLOOR / FLOOR |
| MnIronSump | mn_iron_sump_rock | 4F | 4,10 | 1 | FLOOR / FLOOR / FLOOR / FLOOR |
| MnIronSump | mn_iron_sump_rock | 48 | 12,10 | 1 | WALL / WALL / WALL / WALL |
| MnIronSump | mn_iron_sump_rock | 53 | 11,11 | 1 | FLOOR / FLOOR / FLOOR / FLOOR |
| MnIronDrillCore | mn_iron_core_rock | 50 | 9,2 | 1 | WALL / WALL / FLOOR / FLOOR |
| MnIronDrillCore | mn_iron_core_rock | 51 | 6,4 | 1 | WALL / WALL / WALL / WALL |
| MnIronDrillCore | mn_iron_core_rock | 52 | 7,4 | 1 | WALL / WALL / WALL / WALL |
| MnIronDrillCore | mn_iron_core_rock | 44 | 6,5 | 1 | WALL / WALL / WALL / WALL |
| MnIronDrillCore | mn_iron_core_rock | 43 | 7,5 | 1 | WALL / WALL / WALL / WALL |
| MnIronDrillCore | mn_iron_core_rock | 53 | 6,6 | 1 | WALL / WALL / WALL / WALL |
| MnIronDrillCore | mn_iron_core_rock | 54 | 7,6 | 1 | WALL / WALL / WALL / WALL |
| MnIronDrillCore | mn_iron_core_rock | 49 | 5,7 | 1 | FLOOR / FLOOR / FLOOR / FLOOR |
| MnIronDrillCore | mn_iron_core_rock | 4A | 5,8 | 4 | FLOOR / FLOOR / FLOOR / FLOOR |
| MnIronDrillCore | mn_iron_core_rock | 4B | 5,12 | 1 | FLOOR / FLOOR / FLOOR / FLOOR |

Baseline placed occurrences above: **43**. Native core 0x12, 0x16, 0x45, 0x46 also explicitly guarded for live callbacks/alternate frame source. Rock, water and ladders excluded from the new machine art.

Visual contract: authentic map names and full native metatile glyph preimages are fixed in the source lookup; a mismatch does not paint. No source palette, collision, layout, movement, script, event or save is changed. Existing cave wall detailing and ladder drawing continue as before.

This is source coverage, not an exhaustive native camera review. Other existing original art and the current modern facility bank are separate categories; no claim that every city tile has been upgraded.
