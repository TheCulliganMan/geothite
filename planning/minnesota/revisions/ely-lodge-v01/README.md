# Ely lodge and League

This revision applies to the two Northstar Gyms v01 archives. The later
Masters edition retains all eight maps. The dialogue and encounters editions
have separate script histories. The installer edits the maps it receives in
place in a private candidate and leaves every installed script and object alone.

## The walk from Route 13

The snow line and trail sign still mark the north landing. Follow the cedar
walk around the lodge, past the pond overlook, to the flagged forecourt.
The green-blue lake seal marks the two League doors. Across the square a
bridge links the clinic porch to the Mart road. The ring trail on the east
still leads to the supply cache and the shore pass. Both streets remain
open during preparation.

The desk faces the same two-way entrance. Its four panels show a nest, a mine
jack, a moon and a buoy in challenge order. Each room retains the center route
and gives the player space to step off it and explore.

- Fern's survey flags divide the nest plots from a chalked field and boardwalk.
- Flint's rail siding opens on the left of a braced shaft. Stone, timber,
  jacks and the hanging cord mark the edges of the working floor.
- Veil's footprints swing across a moonlit clearing from one lamp to the next.
- Halden's short side piers pass two moored canoes on opposite banks.
- Casey's aisle crosses a broad wooden dock between two open channels. The
  lake seal appears again beside the team register. A small overlook above
  the framed family picture gives the Hall a view of the water.

## Editing the maps

Each character in `plans.json` represents one 16-pixel standing square.
A dash preserves its original drawing and collision. The four quadrants at
each scripted door must remain dashes. Each named tile selects a drawing,
an ink row, a free run of four 8-pixel glyphs and a collision token. A sheet's
eight palette rows each contain four RGB hex colors, from light to dark.

In `drawings.txt` each strip starts with drawing names followed by sixteen
rows of pixels. The four shades are `.`, `o`, `x` and `#`. Glyphs go in
reading order. Keep the corresponding profiles in
`crates/crystal-voxel-view/src/minnesota/ely_lodge.rs` in sync when moving
glyphs. The four Elite sheets are private. The other four maps extend their
own sheets without renumbering older blocks.

The builder checks unchanged standing squares, reachable additions, the
service and ceremony approaches, both road links' boundary lanes and both
states of every battle door. It rejects any script, event, actor, dimension
or connection change. Save compatibility inherits the two exact parent
identities and their approved predecessors. No player save is used to build
or check a map.

## Isolated verification

Use fresh ignored paths for both outputs. The paired builder checks the
hosted result independently and reads both archives back. Keep these as
local review candidates and leave the selected pack alone.

```sh
cargo run --locked -p crystal-assets --bin pack_northstar_ely_lodge -- \
  content-packs/minnesota-gyms-v01.crystalpack \
  content-packs/minnesota-gyms-v01.hosted.crystalpack \
  target/ely-lodge-study/ely-lodge-v01.crystalpack \
  target/ely-lodge-study/ely-lodge-v01.hosted.crystalpack

MN_ELY_LODGE_PACK=content-packs/minnesota-gyms-v01.crystalpack \
  cargo test --locked -p crystal-assets --lib ely_lodge_checks -- --ignored
cargo test --locked -p crystal-voxel-view --lib ely_lodge
```

Use the location tester with `--view both`, an explicit map and position,
`--screenshot`, `CRYSTAL_RENDER_TEST_HEADLESS=1` and
`CRYSTAL_RENDER_TEST_CAPTURE_TARGET=image`. Useful positions are Ely
(24,4), (25,16) and (22,22), the desk (5,4), the four approaches (5,9)
and (4,14), Casey (5,9) and (4,17), and the register (5,6).
