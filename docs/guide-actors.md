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
For battle art use the existing 56px trainer portrait sheet and post.portrait
index in trainers.portraits. The native trainer front is a static frame.
Walking poses are for inspection. A preview rate is independent of live movement.
For hidden actors use `period.previews[id]` if present. This supplies frames and
facing for inspection only. Never paint them on the map. `period.excluded[id]`
gives the reason. Missing previews mean art could not be sampled.

Use `manifest.capture.trainerMotion` for native opponent movement. Its
`file` identifies the actual blackout entrance sheet under /explorer/ with
56px cells, 10 columns, indexed by `trainerMotion.portraits.indexOf(post.portrait)`.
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
