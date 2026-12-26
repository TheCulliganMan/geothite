# Landmark and western town refresh

## Playable changes
- Moorhead: optional flood-watch course, north high-water reading, south drain reading, logical relief gate choice, permanent supply desk and a one-time Soft Sand reward.
- Detroit Lakes: station registration, lake warden briefing, actual local pier catch, return for Mystic Water; subsequent round rewards two Lure Balls. No mandatory detour.
- Minneapolis department store: each of five floors is 28x12 movement cells (previously 16x8). Each has distinct merchandise, wall title and two information displays, native clerk/elevator/warps and broad aisles.
- Itasca, Tall Tale Forest, Grand Marais shore: 10x12 through-gate, existing crossing and clerk; optional south interpretation alcove and physically readable trail signs.
- Grand Marais: compact white steel harbor beacon, service base, open-frame grated climb deck, then a guarded observation balcony with a modern compact lens and harbor outlook. Split Rock: historic stone cliff station with spiral stair details, furnished keeper quarters with a supply-tram chart and full-size original Fresnel lens gallery. Existing signal and repair scripts remain in ground floor; no new required flags.

## Compatibility
Existing movement-cell positions, map constants, group IDs, existing native FLOOR roles, warps and inventories remain unchanged for all ten original rooms, except the intended additions on old wall cells. Four lighthouse maps append to their existing groups. Western quest event flags append after all existing flag allocations. Source art only activates for exact authored block plan, with 727 original glyphs (lettering, trim and optical apparatus). No imported third-party sprites, scores or new music.

## Review
Static test of each native collision path used actual 2601 compiled map doors and NPC coordinates from world-audit plus exact packaged native block collision tables. Existing 10 room role matrices agreed with the corresponding 2601 Guide grids at every cell. All 14 expanded/new rooms pass reachability from native entrance to every existing/new door, actor and sign, with actual counter interaction adjacency respected. Source-art projection was inspected for all 14. Native runtime build and capture remain integration acceptance, not claimed here.
