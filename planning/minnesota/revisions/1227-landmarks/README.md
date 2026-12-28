# Landmark and western town refresh

## Playable changes
- Moorhead: optional flood-watch course, north high-water reading, south drain reading, logical relief gate choice, permanent supply desk and a one-time Soft Sand reward.
- Detroit Lakes: station registration, lake warden briefing, actual local pier catch, return for Mystic Water; subsequent round rewards two Lure Balls. No mandatory detour.
- Minneapolis department store: each of five floors is 28x12 movement cells (previously 16x8). Each has distinct architecture and merchandising geometry (travel atrium, apothecary, gear gallery, nutrition counter, TM listening showroom), wall title and three interactive information displays, native clerk/elevator/warps and broad aisles.
- Itasca and Tall Tale Forest: 10x16 through-gates with native crossing, clerk and optional south interpretation alcoves, actual river diagram and logging exhibit. Grand Marais remains 10x12, with practical slate-floor portage equipment checkpoint.
- Grand Marais: a working harbor beacon with steel service floor, wall-mounted maritime equipment, a cedar-lined sleeping berth and galley, and a compact Fresnel optic on an iron-ring lantern deck. Split Rock: a historic cliff station with cedar floor, stonework and coastal interpretive cases, furnished keeper quarters, stove and desk, and a full-size banded Fresnel lens in a distinct bronze lantern gallery. Both lighthouse levels use framed Lake Superior windows, directional staircase landings, collision-backed fittings, and a coherent cutaway building envelope. Existing signal and repair scripts remain in ground floor; no new required flags.

## Compatibility
Existing movement-cell positions, map constants, group IDs, existing native FLOOR roles, warps and inventories remain unchanged for all ten original rooms, except the intended additions on old wall cells. Four lighthouse maps append to their existing groups. Western quest event flags append after all existing flag allocations. Source art only activates for exact authored block plan, with 1,104 original glyphs (lettering, trim and optical apparatus). No imported third-party sprites, scores or new music.

## Review
Static test of each native collision path used actual 2601 compiled map doors and NPC coordinates from world-audit plus exact packaged native block collision tables. Existing 10 room role matrices agreed with the corresponding 2601 Guide grids at every cell. All 14 expanded/new rooms pass reachability from native entrance to every existing/new door, actor and sign, with actual counter interaction adjacency respected. Source-art projection was inspected for all 14. Native runtime build and capture remain integration acceptance, not claimed here.

## Split Rock operational lantern deck

The prior native Fresnel proof showed an optical exhibit floating visually in
flat stock plank flooring and one oversized decorative ring. The original
16×14 native lantern floor is now an actual historic cast-iron/glazed deck:
continuous Superior windows with steel ribs and anchor plates, a faceted
quiet annular service race, grey radial steel deck joints, recessed clockwork
and oil cabinets, folded shoreline chart/keeper lamp, wall-mounted winding
and maintenance fittings, and a more graduated bolted brass/iron Fresnel
pedestal. Every physical fixture remains in the old blocked footprint. The
stairs and telescope's eight exact native visual cells are unchanged, as are
all 56 original blocks, three background event coordinates and the warp.
The exact local optical panel remains visible and independent of Grand Marais.
`split-rock-lantern-deck.py` reconstructs the checked-in native source cells
and supports full-resolution before/after source proof, without a game build.
Two native proof paths remain: the actual lens/optical cold read and stair
controller test, plus strict exact-room projection/preimage tests.

Second review: the first new deck still read as large flat grey panels with
straight windows. The refined source now models the actual visual detail of
riveted cast sill plates, fine varied glass reflections/facet uprights, angled
knee brackets, wall-contact shadows, irregular weathered iron plate joints,
flush bolted mechanical race seams, the winding handwheel versus a separate
pressure panel, and detailed chart, lamp, individual oil vessels and cabinet
joinery. Contrast is intentionally restrained so the player and lens remain
clear. Only the single deck source and its private palette changed; all 56
blocks, original eight staircase/telescope cells, event/warp data and other
landmark art remain untouched.
