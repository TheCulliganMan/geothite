# Guide actor layer

Read the current map's `manifest.maps[i].actors[period]` with `period` equal to
`day` or `night`. Each record includes `file` (relative to /explorer/),
`sha256`, `visible` and `total` counts. A null file means no visible sprites.
Missing actors metadata means the preview has no layer. Never retain the
previous map's layer on a change or an error.

Each period has `sprites: [{id,bounds,facing,x,y}]` for all visible actors.
Use the stable world-audit object id for lookup. Bounds are view pixels
and x,y are view tiles. Use these for direct hit targets by default,
plus a same-map list. Hide only by explicit choice. Resolve overlapping
targets in reverse paint order. Hidden objects have no hit target.

Inspector API v1. Each period has `atlas` (filename relative to /explorer/)
and `atlasSha256`. Each sprite has `frames` keyed by `down,left,up,right`.
Each direction is a list of source-pixel crop rectangles [x,y,w,h] in
playback order. One rectangle means static. Use nearest-neighbor integer zoom.
The optional `design` on each sprite or preview identifies the costume
actually applied by the 2D renderer. The compiled sprite key remains in
`sources` even when several jobs or named actors share that key.
For battle art use the 56px trainer portrait sheet and the `post.portrait`
index in `trainers.portraits`. A scripted opponent without a team card can
also carry `portrait` on the world-audit object. The native front is static.
Walking poses are for inspection. A preview rate is independent of live movement.
For hidden actors use `period.previews[id]` if present. This supplies frames and
facing for inspection only. Never paint them on the map. `period.excluded[id]`
gives the reason. Missing previews mean art could not be sampled.

Use `manifest.capture.trainerMotion` for native opponent movement. Its
`file` identifies the actual blackout entrance sheet under /explorer/ with
56px cells, 10 columns, indexed by `trainerMotion.portraits.indexOf(post.portrait)`.
The renderer captures `trainer-portraits.png` in the same order. The trainer
export checks `trainerMotion.frontSha256` before indexing the front sheet.
Clip to a 160px-wide field. Each `introX` entry gives the absolute left edge
of that cell at y=0 for one `tickMs` tick. Reveal the regular portrait at x=96
after entry. `exitX` and `resultX` use regular portrait art and the same timing.
The player alone has an overhand throw. No opponent throw exists.

Use one transparent, pointer-inert PNG directly above the terrain and below
controls and optional pins. Match the terrain's exact image box, pixelated
sampling and transform. No offsets, scaling corrections or sprite sheets.
Suggested selectors are `#actor-layer` and an independent `#actors` button
with aria-pressed. Default to visible. Label this a fixed-time starting
snapshot. Story flags, schedules and movement can change appearances.

Machine readers follow the v1 room's `parts.npcs` records. Each existing
`id` (room:object:one-based-index) has `appearance.day` and `appearance.night`
with `visible`, `reason` and, when rendered, view-pixel bounds
`[left, top, width, height]` in `bounds`. Local walk tiles remain
`localX,localY`. View tiles remain `x,y`. See `visibilityFlag` for conditional
objects. The browser never needs to fetch NPC records to paint a map.

The day layer's `sources[id]` binds each actor to the compiled script,
movement, sprite and initial local tile from the same runtime overlay as
the Guide. The day and night poses can differ from that initial tile when
a walker moves. The room's `schedule` contains the two runtime hour bytes.
Interpret both as unsigned. A first byte of 255 uses the second as a mask
with bits 1, 2 and 4 for morning, day and night. Two 255s mean all periods.
Otherwise read an inclusive hour range, wrapping across midnight when the
end precedes the start. Equal endpoints allow any hour. Visibility flags
and callbacks still apply. These captures sample noon and 22:00 on January 1,
2000. No published state reflects a player's progress.

## Focused sprite review

For a visual change, use the external pack and stack size from
[the map exporter](overworld-explorer.md#refreshing-the-artwork). Select
an empty ignored review directory separate from release output.

```sh
export NORTHSTAR_CAST_DIR="$PWD/target/cast-review"
export NORTHSTAR_CAST_VIEWS=route-1,route-4
cargo test --locked --offline -p crystal-bevy --lib --no-default-features \
  --features standalone,fullscreen-scaling \
  bevy_shell::tests::overworld_explorer::export_cast -- --exact --ignored --nocapture
```

`cast.json` indexes the native front and entrance sheets and `cast-poses.png`.
The roster includes hidden objects, using the starting appearance and variable
sprites. Compare `requested` with `design` for a costume that fell back to a
pack sheet. A pack sheet can itself contain original art. The optional
`NORTHSTAR_CAST_VIEWS` adds day and night captures under `guide/` with the
actual map-entry actors and pose rectangles in `review-catalog.json`.
Omit that variable to skip terrain. Publish only a full Guide export.

For the isolated Route 1 encounter, set `POKEGEAR_PC_RENDER_DIR` to the
same directory and use the filter
`bevy_shell::tests::original_ranger::local_cast_entry`. The fixture takes
the tile north of Kit on Shores and enters through the conversation. It
captures the approach, the ten distinct resting and walking poses in the
grass and the first battle screen. The actor stays on the authored tile
during pose selection. It never writes a save or takes a battle turn.
