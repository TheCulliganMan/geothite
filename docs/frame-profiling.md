# Finding stalls in native 3D

## Native display and field resolution

Use a 2560×1600 **output** for the Retina comparison, even for the scaled
run. The field defaults to a 1,024,000-pixel budget (1280×800 at that
aspect ratio). The projection and streaming bounds still come from the
output camera. Only the render-world field attachments shrink. The depth
prepass, AO and field post-processing run at that size. A five-sample
Catmull–Rom approximation reconstructs the result before the native overlay
draws dialogue, text and menus. The battle camera has a separate target.

| Native setting | Behavior |
| --- | --- |
| `CRYSTAL_WORLD_RESOLUTION=native` | Bypass scaling and reconstruction. Use as the same-build control. |
| `CRYSTAL_WORLD_RESOLUTION=0.5` | Fix the field at half the output width and height. Accepted scales range from 0.375 to 1. |
| `CRYSTAL_WORLD_RESOLUTION=adaptive` | macOS default. Start at the pixel budget. After five seconds at one size, sample 90 settled frames. Drop one eighth of the starting scale if the median exceeds 14.5 ms. Recover one step if the 90th percentile is below 10 ms. Limit changes to two steps and reset on output resize. |
| `CRYSTAL_3D_PACING=off` | Disable the macOS window limiter for headroom measurements. Image targets always run uncapped. |
| `CRYSTAL_3D_PACING=60` | Enable the 16.67 ms render-thread interval on other native windows too. |
| `CRYSTAL_FIELD_LOD=off` | Retain outdoor undersides and the original tree thresholds for a geometry control run. |
| `CRYSTAL_FIELD_NORMALS=full` | Keep full-width normals on large opaque field meshes while leaving the geometry cuts enabled. |
| `CRYSTAL_BATTLE_QUALITY=performance` | Use the half-size battle arena with a native HUD. Automatic hardware rendering on macOS selects this at 2560×1600. Explicit quality settings still win. |

Check `draws_3d.largest_view_px` against the validated screenshot dimensions.
The other `draws_3d` fields count scheduled opaque, alpha-mask and transparent
color calls across 3D views after batching. One multi-draw counts once.
The counters exclude shadow, prepass, UI and full-screen draws. GPU culling
can discard geometry inside a call. `render/field_resolve/elapsed_gpu` gives
the reconstruction cost on adapters supporting pass timestamps.

Match frame IDs to the open-closed interval from `submitted_start` through
`submitted_end` in `gpu-completions.txt`. Check the actual route in
`walk.movement.csv` too. A synthetic walk can start before the readback
drain ends, so use the surrounding frame records for a crossing that
precedes the timed window. Check `camera-orbit.txt` for all 16 sectors.
When comparing pipeline inventories, separate newly published descriptors
from state changes on earlier async requests.

For the isolated coastal route, use the queued renderer with
`--map MnDuluth --x 64 --y 8 --view 3d --hour 12 --date 2026-07-15 --measure <fresh-directory> --seconds 6 --walk north-shore`
and the same external pack on both runs. Set
`CRYSTAL_MEASURE_PROGRESSIVE=1`, `CRYSTAL_RENDER_TEST_WALK_INPUT=synthetic`
and `CRYSTAL_RENDER_TEST_WALK_STEPS=1`. This disposable fixture accepts no
saves. It extends the short observation until Grand Marais (4, 9). Include
`startup.first_surface`, `movement.sample`, `presentation.frame` and
`render.pipeline_inventory` in the loading trace. Report the six CPU
presentation gaps at changes of map separately from GPU completions and
from stationary runs in each of the eight North Shore Trail chunks.

### Compile native terrain ahead of time

`just levels MnDuluth,MnMinneapolis` requests the shared native renderer,
then loads the configured Minnesota pack once and compiles both seasons in
one process. Supply the external pack path as the second argument to
override the local configuration. The map form samples the centers of the
eight-tile streaming grid. A connected arrival, a turn or a starting point
can request a different origin. For an exact workload use
`just levels path/to/windows.json` with an array of source-cell origins,
for example `[["MnDuluth",116,40],["MnDuluthMart",-48,-48]]`.
Take the unique map and origin pairs from `region.build_source` and
`region.compiled_hit`, including speculative requests. The camera origins
in the movement CSV can differ from the terrain workers' requests.

By default the compiler uses a leafed July day and a winter day selected
with the game's snow-depth forecast. The renderer also accepts
`--compile-levels DIR --windows FILE --date YYYY-MM-DD --hour 12` for a
single fixture with an explicit `--pack`. An explicit date can select
spring blossoms or a snow-free winter. The compiler rejects disabled
field and tree LOD or full-width profiling overrides. It must reopen and
restore each compressed window before counting it as complete.

The compiler gives each map its own active source context. The heights
around St. Anthony Falls differed slightly when Minneapolis was a remote
sheet, even for the same market window. Water-only sheets use a legal
disposable map anchor when there is no walking tile. The compiler sends
no inputs and reads no saves. Repeating a batch restores matching files
and only rebuilds missing or invalid ones.

Keep offline output outside Git. The profiling renderer and `just levels`
use `content-packs/compiled-levels` or an explicit `CRYSTAL_COMPILED_LEVELS`
directory. The offline batch has no eviction limit. Each `.glev` lists
immutable LZ4 blocks stored as `.gblk` files. Report the directory's size
for actual storage because logical window sizes count shared blocks repeatedly.
The desktop app normally uses a [bounded user cache](native-releases.md#desktop-terrain-and-classic-downloads).
Setting either the explicit directory or the strict coverage flag keeps
gameplay read-only for profiling. Use the same native build, profiles and art. The
lookup includes the renderer kernel, projected cells, sampled art,
terrain data and detail settings. Animation families use a fixed phase
for lookup. Actor movement, camera motion and session revision numbers
do not create variants. The live atlas, actors, effects, water resources,
visibility and GPU uploads still run at play time. Builds for two dates
do not cover every possible source change.

Set `CRYSTAL_REQUIRE_COMPILED_LEVELS=1` on an isolated native 3D measurement.
The process must report nonzero full coverage. Missing, damaged, stale
or unfinished requests fail that measurement. Ordinary play retains the
asynchronous builder for uncovered windows, caves and changed sources.
Compare with an empty level directory in a separate process with the
requirement unset. Include `region.worker`, `region.compiled` and
`region.build_source` in the trace. Compare worker durations separately
from frame intervals. A successful read still requires buffer uploads.

For a strict 60 Hz result put the `--measure` output under
`CASE/measurement`, `GEOTHITE_FRAME_PROFILE` at `CASE/profile.jsonl` and
`CRYSTAL_LOADING_TRACE` at `CASE/loading.json`. Include the level trace
prefixes above and `render.pipeline_inventory`. Enable
`CRYSTAL_TRACE_PIPELINE_INVENTORY=1` and GPU validation. Run
`just frame-budget CASE` on that measurement, or run
`python3 -B tools/native_frame_budget.py CASE1 CASE2` for several.
It returns failure for incomplete evidence, uncovered terrain, new,
waiting or failed pipelines, GPU poll errors, fewer than 60 queue
completions per second, p99 over 16.67 ms or a 100 ms stall. It never
launches a build or starts gameplay. This is a local measurement gate.
It does not certify display presentation or a different GPU.

### Geometry inputs

Blender 4.5.17 inspected 477 source scenes through `bpy`. These are
render-enabled mesh objects in the source scene, counting the base mesh
and its loop triangles once per object, before modifiers. Slots include
repeated materials. Model libraries contain alternative parts and seasons,
so these counts cannot be added together to estimate a frame.

| Source in `art/northstar-authored` | Mesh objects | Vertices | Triangles | Slots | Materials |
| --- | ---: | ---: | ---: | ---: | ---: |
| waymarkers | 506 | 482,615 | 737,314 | 4,024 | 109 |
| trail-steps | 373 | 372,181 | 565,884 | 3,672 | 108 |
| lakestore | 210 | 203,412 | 356,108 | 2,400 | 126 |
| pinecamp | 23 | 35,108 | 65,312 | 374 | 69 |
| outcrops | 27 | 28,910 | 52,960 | 333 | 88 |
| duluthmart | 5 | 28,048 | 50,336 | 86 | 69 |
| grove-hardwoods | 6 | 16,484 | 23,659 | 6 | 1 |
| grove-wetland | 4 | 11,486 | 15,758 | 4 | 1 |

A second pass checked exact triangle coordinates within each of 12
libraries' individual objects. Only pinetower (272) and waymarkers (200)
had matching triangle positions, facing and material slot. Lakewalk had
91 opposite-facing pairs. Coincidence across independently placed objects
does not prove a face is hidden. Transparent cutaways can expose joins,
and a normal or pigment seam may require distinct vertices.

The Rust scene preparation trace `region.prepare_linked` counted 863,387
solid and 1,940 textured triangles for the Duluth field, and 338,078 solid
and 54 textured triangles for the staged Mart. This is one preparation
stage before culling. Authored pigment is already batched into scenery
meshes. Groves share mesh handles and their distant crowns. Dense static
studio paint and stone groups can now use 64-pixel directional tiles
alongside the 96-pixel tree and 128-pixel building tiles. The bake stores
color, normal and depth. The original geometry remains available for
nearby views, collision and fading. Moving, illuminated and glazed prop
markers do not qualify for the new path.

`region.geometry_lod` counts solid triangles and vertices in each
eligible outdoor preparation before and after trimming. Only rigid,
downward horizontal faces qualify. Bounds and the coverage used by the
encounter camera come from the complete source. The opaque draw can
drop unused vertices while the sorted reveal leaves keep their original
indices. Use `frame.tree_lod` to measure crown substitutions separately.
These counters describe different work and do not sum to GPU primitives.

Use `region.chunk_residency` and `region.mesh_budget` to separate reuse
from uploads. Static chunks share normalized vertex and index streams.
Transforms and materials remain local. Pending reservations stay private
until insertion. Speculative publication has half the shared byte, CPU
and batch allowance, with a one-mesh progress exception. Native dense
domains contain at most 32,768 vertices and 98,304 indices.

### Native Vulkan comparisons

The working builds below used the shared optimized development renderer on
Windows, a Radeon RX 7900 XTX, High quality, CPU clustering and a 2560×1600
image target. All comparisons started at noon on July 15, 2026. The table
uses milliseconds and one uncapped observation per setting. Measurements
exclude the validation readback. GPU opaque time covers just that pass.
The 60 Hz goal gives each frame 16.67 ms. These numbers cannot establish
Metal performance or display pacing.

| Fixture and change | Median | p95 | p99 | GPU opaque median |
| --- | ---: | ---: | ---: | ---: |
| Duluth (77, 40), native field | 7.83 | 13.94 | 20.28 | 5.90 |
| Same build `5e5f396844eb`, 1280×800 field | 5.76 | 8.73 | 10.05 | 2.67 |
| Same tile at 1280×800, original fragment source | 4.30 | 5.75 | 12.41 | 2.88 |
| Same build `09a5db8ad692`, specialized fragment | 3.93 | 6.28 | 12.62 | 2.67 |
| Minneapolis (51, 47), original tree thresholds and undersides | 4.51 | 5.31 | 5.90 | 2.22 |
| Same build `336a1b8b2749`, field LOD enabled | 4.11 | 5.03 | 5.65 | 2.17 |

The Duluth reconstruction pass took 0.04 ms at the median. Both resolution
runs scheduled 22 color draws. The fragment change saved GPU time while
the observed tail varied in the opposite direction. At the Minneapolis
market, 27,315 of 759,054 eligible triangles and 52,403 vertices were
removed. Both runs scheduled 37 color draws. Distant trees retain fewer
small accents such as individual fruit.

The 16-second Duluth rotation covered all 16 sectors in both builds.
The longest interval fell from 4,157 ms to 10.62 ms between
`2c1bd35762e5` and `09a5db8ad692`. One new alpha-blend pipeline appeared
in the original window and none in the updated run. These builds also
differed in field resolution and other shared changes.

On the 16-step Duluth walk the median, p95 and p99 changed from
7.51 / 11.74 / 18.60 ms to 4.49 / 10.47 / 13.04 ms. The new pipeline
count went from 11 to zero. The Mart crossing still peaked at 24.62 ms
before the new timed interval. Route 1 still peaked at 77.32 ms there.

On the native Route 16 trainer-entry fixture, warmup brought the new
pipeline count from 18 to zero. Reusing the field's stone images and
the checked trainer configuration brought the longest interval from
189.10 ms after warmup alone to 29.79 ms at full arena resolution
or 27.11 ms at half resolution. The original worst was 5,484.53 ms.
The new full-resolution median was 5.13 ms against 4.21 ms originally.
These numbers include entry, preparation and the live battle.

The 28 stationary comparisons covered 19 towns and destinations
(two Minneapolis views) and all eight North Shore Trail chunks.
All 28 optimized p99 values were within 16.67 ms. Ely still had a
259 ms outlier. Warming the rigid layout and finish variants brought
the worst Ely interval to 6.10 ms with zero new pipelines in a focused
repeat. The Minneapolis market on the same build peaked at 5.96 ms.

### Continuous North Shore results

The final two pairs used `2932169f4ad5` and the same 1280×800 field.
The second pair ran in reverse order. The original single-file format
restored 866 windows across 61 maps from 20,445,781,269 bytes. This
measurement predates the block cache and describes an offline fixture. Those
433 origins cover the selected fixtures, including lookahead and forced
rebases. They are a subset of all possible windows.

| Route | Worker median ms | First surface s | Queue/s | Median ms | p95 ms | p99 ms | Worst ms | New pipelines |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Source A | 942.69 | 19.42 | 87.30 | 10.49 | 17.80 | 23.81 | 61.49 | 0 |
| Compiled A, 61/61 hits | 118.99 | 7.04 | 84.02 | 10.89 | 18.24 | 23.97 | 219.54 | 3 |
| Compiled B, 60/60 hits | 120.15 | 7.87 | 92.51 | 9.75 | 16.88 | 23.04 | 64.09 | 0 |
| Source B | 828.62 | 9.89 | 76.22 | 11.63 | 21.56 | 27.88 | 70.17 | 0 |

The compiled route reduced worker time in both pairs. Earlier terrain
readiness also started the timed interval sooner and included more of
the walk and async shader work. Compare the entire movement CSV as well.
In pair A the full movement p95 changed from 20.74 to 18.06 ms. In B
it changed from 20.55 to 17.28 ms. Both compiled runs failed the frame
budget. The main thread took 212.84 ms during frame 998 of A, with no
single instrumented phase accounting for the pause. It did not recur
in B. Grand Marais arrival and render preparation still require work.
Further scaling alone did not solve the slow frames. On the prior
compiled build the p95 values at 1280, 1120 and 960 pixels wide were
17.18, 17.50 and 18.90 ms respectively.

### Recording a frame profile

Set `GEOTHITE_FRAME_PROFILE` to a **new file** before starting a native
voxel-view client built with the profiler. The parent directory must exist.
The profiler is off by default. If the file exists or cannot be opened, the
client logs a warning and continues without recording.

For a prepared desktop client, run these commands in PowerShell from the
checkout. The same environment variables work when starting the native game
executable directly from this shell.

```powershell
$profilePath = Join-Path $env:TEMP ("geothite-{0}.jsonl" -f [guid]::NewGuid())
$env:GEOTHITE_FRAME_PROFILE = $profilePath
$env:GEOTHITE_STALL_MS = '25'
$env:GEOTHITE_FRAME_HUD = '1'
just play-3d
Remove-Item Env:GEOTHITE_FRAME_PROFILE, Env:GEOTHITE_STALL_MS, Env:GEOTHITE_FRAME_HUD
py -3 -B tools/compare-frame-profiles.py $profilePath --worst 5
```

Use a short capture around the hitch. Close the client normally to flush the
last partial window. The threshold defaults to 25 ms and accepts positive
fractional milliseconds. At 60 Hz a 25 ms interval exceeds one refresh period.
For comparisons keep the same scene, camera, display settings and hardware.
Separate first entry from a repeat entry with warm assets.

## Live view and capture options

During a recording, **Ctrl + backtick** toggles the in-game overlay. It
shows the last 60 render intervals, average render rate, peak gap, latest
main and render times, the most expensive measured GPU pass, terrain bytes
staged, pending pipelines and active jobs. It updates five times a second.
Green bars are within 16.67 ms, amber bars exceed that budget and red bars
exceed 50 ms. The graph caps bar height at 50 ms. The numeric peak retains
the full duration. GPU readings arrive later than CPU readings and measure
pass time, not device utilization. F8 and F9 keep their usual developer
overlay behavior in builds with those tools.

| Environment variable | Behavior |
| --- | --- |
| `GEOTHITE_FRAME_HUD=1` | Show the panel on startup. Omit it to start hidden. |
| `GEOTHITE_FRAME_GPU=0` | Disable pass timestamp collection for the frame file. By default the profiler uses the existing device capability checks. |
| `GEOTHITE_FRAME_ALLOCATIONS=1` | Count heap requests and releases in the native game and prepared 3D preview. This adds overhead on allocator calls. |
| `GEOTHITE_WATERFALL=1` | Write a second, time-ordered view of the same capture for Perfetto. Requires a fresh frame profile path. |
| `GEOTHITE_SYSTEM_MS=0.25` | In an `operation-trace` build, keep Bevy system and command spans at or above this duration in JSONL. Zero can saturate the event channel. The waterfall receives all observed system and command spans. |

The standard native client records named field and battle systems and
schedule boundaries. The optional `operation-trace` build also uses Bevy's
system names through the existing tracing subscriber. The full Chrome
trace has its own overhead. For baseline comparisons, match these options
and leave the panel hidden.

## Follow a single stall in Perfetto

For a short native capture, use a fresh path and enable the waterfall in
the same shell that starts the client.

```powershell
$profilePath = Join-Path $env:TEMP ("geothite-{0}.jsonl" -f [guid]::NewGuid())
$env:GEOTHITE_FRAME_PROFILE = $profilePath
$env:GEOTHITE_WATERFALL = '1'
try {
    just play-3d
} finally {
    Remove-Item Env:GEOTHITE_FRAME_PROFILE, Env:GEOTHITE_WATERFALL
}
Write-Output "$profilePath.trace.json"
```

Close the client normally to finish the JSON array. Open the resulting
`.jsonl.trace.json` in Perfetto. The two files share a monotonic clock.
The waterfall uses microseconds and the frame file reports milliseconds.
Events can finish out of order. Use their timestamps to align tracks.

1. Find **Stall** on **Render intervals**. Each slice spans consecutive
   render cleanups. Its arguments include frame ID, map, encounter,
   destination, prefetch lead, pipeline backlog and terrain upload bytes.
   The first cleanup has no previous interval. These intervals measure
   renderer cadence and cannot establish the exact display presentation time.
2. Compare **Main schedule**, **Extraction to cleanup**, **Render schedule**
   and **Graph encoding** at that time. Updates and renders can overlap.
   Expand CPU threads to inspect `simulation.*`, `snapshot.*`, `state.*`,
   field work and battle preparation. A `snapshot.rebuild_maps` or
   `snapshot.rebuild_boxes` interval marks a cache miss.
3. For a long battle entry, look across several frames. The independent
   model, trainer, terrain, camera, mesh and stage tracks mark the frames
   where each dependency was pending. Overlapping waits count only once
   toward wall time. Camera fitting includes `battle.index_terrain`.
4. Compare `region.worker_wait` or `battle.worker_wait` on **Outstanding
   work** with the corresponding worker interval. The `consumer_tid`
   argument identifies the thread that ended the wait. The longer
   `world.prepare_window` spans include time until the client observes a
   finished window. The renderer counters show staging volume, mesh buffer
   size and pending pipeline count.
5. Match **Pass readback** to the stalled frame by ID. It records CPU and
   GPU pass durations at the time results arrived. The renderer exposes
   no absolute GPU start times here. **Submission callbacks** include
   driver and callback scheduling delay. Only one probe can be outstanding.

The sidecar uses an independent bounded queue and a background writer.
If it falls behind, the game drops diagnostic events. Check the final
**Capture closed** marker for `dropped_events` and the JSONL frames for
`waterfall_dropped`. An existing sidecar is never overwritten. A sidecar
open failure leaves frame recording available. Enabling detailed graph
boundaries adds scheduling barriers. Use matching options on both builds
and leave the waterfall off for baseline frame pacing measurements.

## Minnesota Route 16 trainer entry

For an isolated native 3D capture, use the queued battle preview and the
configured Minnesota pack. Run in a fresh PowerShell session at the checkout
root. The preview places the player next to the trainer and holds the battle.
It uses no player save. The ready executable needs the checkout's model path
because the queue removes its temporary source directory.

```powershell
just build battle-preview
if ($LASTEXITCODE -ne 0) { throw 'Battle preview build failed' }
$exe = (Get-Content .local/builds/ready/battle-preview.json -Raw | ConvertFrom-Json).path
$pack = (Get-Content .local/build-config.json -Raw | ConvertFrom-Json).minnesota_pack
$release = Get-Content tools/northstar-release.json -Raw | ConvertFrom-Json
if ((Get-FileHash -LiteralPath $pack).Hash -ne $release.hosted) { throw 'Minnesota pack mismatch' }
$root = New-Item -ItemType Directory -Path ("target/captures/mn-r16-{0}" -f [guid]::NewGuid())
$env:GEOTHITE_FRAME_PROFILE = Join-Path $root.FullName 'entry.jsonl'
$env:GEOTHITE_WATERFALL = '1'
$env:GEOTHITE_STALL_MS = '25'
$env:CRYSTAL_RENDER_TEST_HEADLESS = '1'
$env:CRYSTAL_RENDER_TEST_CAPTURE_TARGET = 'image'
$env:CRYSTAL_MEASURE_3D_VALIDATION = 'on'
$env:CRYSTAL_RENDER_TEST_WALK_INPUT = 'synthetic'
$env:CRYSTAL_RENDER_TEST_HOLD_BATTLE = '1'
$env:CRYSTAL_RENDER_TEST_NATIVE_TRAINER_ENTRY = '1'
$env:CRYSTAL_CLUSTERING = 'cpu'
$env:CRYSTAL_OPEN_MODEL_ROOT = (Resolve-Path -LiteralPath assets/open-models).ProviderPath
$env:RUST_LOG = 'warn'
$measure = Join-Path $root.FullName 'measurement'
& $exe $pack --regional-trainer 'MnR16C00R00:MN_R16_T01' --walk ('A' * 80) --measure $measure --seconds 26 --size 1280x720
```

Check `measurement/battle-timing.csv` for `modeled_3d` and the actual pair.
Compare the species in `battle.prefetch_mesh` with the confirmed lineup.
`battle.preview_trainer` runs the nearby trainer's team preparation on a worker
so the hint can include Minnesota's local species substitutions.

This preview uses synchronous pipeline compilation for validated measurements.
Windows gameplay normally compiles asynchronously. In a detailed waterfall,
`render.before_graph`, `render.graph` and `render.after_graph` divide the CPU
time inside `render.submit`. The first includes pipeline queue processing and
scheduling. The last includes readback and presentation work. Avoid adding
these intervals to their parent or attributing a long wait to GPU execution
without a matching GPU sample.

## Mac field shader stalls

Bevy 0.20 waits for Metal pipeline creation on macOS even when the client
requests asynchronous compilation. A limit of two new pipelines per frame
can still block the render thread for hundreds of milliseconds. High uses
Gaussian shadows on both sides of a doorway. Its warmup skips the alternate
hardware filter. Lower presets can still prepare both filters.

The native warmup uses staged destinations, actor cards and the first field's
building and tree fade materials. It also prepares the shared skinned
creature layout for color, shadows and the camera prepass. The first field
drains available work during loading and allows the environment map to
reach the view. Streaming another terrain window leaves the warmup closed.
The first field also supplies the opaque terrain layouts for dry surfaces,
water atlases and outdoor paint. The macOS backend has no application-managed
binary pipeline cache here. Reconstructing the keys from actual prepared
materials and view layouts on each launch avoids storing device-specific
or stale binaries. Bevy keeps compiled pipelines for the session. A new material, mesh
layout or lighting configuration can still require compilation on first use.

To isolate this cost, use the Duluth setup below with
`--seconds 12 --walk RRLLRRLLRRLLRRLL` to stay outside the Mart. Include
`render.preload_material_pipeline,render.pipeline_inventory,render.voxel_specialize`
in `CRYSTAL_LOADING_TRACE_PREFIX`. Compare the frame IDs for new pipelines
with the measured interval in `gpu-completions.txt`. Separate the initial
loading frames from movement. `CRYSTAL_DESTINATION_PIPELINES=off` disables
the warmup for a control run. It leaves the visible draw path intact.

### Duluth results on Apple M5

The 12-second headless Metal walk used High at noon on July 15, 2026 in
game time. The comparison held the terrain fragment shader at revision
`1435d619e` while other art changes were in progress. These are render
intervals in milliseconds during the measured window. The ranges show
separate runs. Other build activity varied between runs.

| Resolution | Warmup | Median | 95th percentile | Longest interval |
| --- | --- | ---: | ---: | ---: |
| 1280×800 | Previous | 25 | 60 | 472 |
| 1280×800 | Initial field | 23–30 | 32–50 | 50–74 |
| 2560×1600 | Previous | 57–61 | 136–178 | 549–557 |
| 2560×1600 | Initial field | 60–73 | 67–115 | 179–338 |

At 1280×800 the inventory originally recorded 10 speculative color
pipelines and three skinned mesh pipelines during movement. Both runs
with the new warmup recorded zero new pipelines. The separate `RRU`
doorway capture with the embedded shader also reached Duluth Mart with
zero new pipelines during measurement.

At 2560×1600 the longest remaining interval included 270 ms in
`render.prepare_assets` during terrain uploads. The repeat run spent a
median 45 ms waiting for GPU submission room. These timings include
CPU waits. Metal pass timestamps were unavailable on this device.

## Minnesota Mart doorways

For an isolated native Windows capture, use the queued map renderer and
the configured Minnesota pack. This starts outside Duluth Mart, walks
right twice to (79, 40), then steps north into the shop. The synthetic
walk uses the field controller without loading or writing a player save.
Run in a fresh PowerShell session from the checkout root.

```powershell
just build renderer
if ($LASTEXITCODE -ne 0) { throw 'Map renderer build failed' }
$exe = (Get-Content .local/builds/ready/renderer.json -Raw | ConvertFrom-Json).path
$pack = (Get-Content .local/build-config.json -Raw | ConvertFrom-Json).minnesota_pack
$root = New-Item -ItemType Directory -Path ("target/captures/mn-mart-{0}" -f [guid]::NewGuid())
$profilePath = Join-Path $root.FullName 'field.jsonl'
$env:GEOTHITE_FRAME_PROFILE = $profilePath
$env:GEOTHITE_WATERFALL = '1'
$env:GEOTHITE_STALL_MS = '22'
$env:CRYSTAL_RENDER_TEST_HEADLESS = '1'
$env:CRYSTAL_RENDER_TEST_CAPTURE_TARGET = 'image'
$env:CRYSTAL_MEASURE_3D_VALIDATION = 'on'
$env:CRYSTAL_RENDER_TEST_UPDATE_POLICY = 'focused'
$env:CRYSTAL_RENDER_TEST_WALK_INPUT = 'synthetic'
$env:CRYSTAL_RENDER_TEST_WALK_STEPS = '1'
$env:CRYSTAL_RENDER_TEST_ASYNC_WALK_PIPELINES = '1'
$env:CRYSTAL_TRACE_PIPELINE_INVENTORY = '1'
$env:CRYSTAL_CLUSTERING = 'cpu'
$env:CRYSTAL_OPEN_MODEL_ROOT = (Resolve-Path -LiteralPath assets/open-models).ProviderPath
$env:CRYSTAL_LOADING_TRACE = Join-Path $root.FullName 'loading.json'
$env:CRYSTAL_LOADING_TRACE_PREFIX = 'movement.,region.,world.,frame.,presentation.,render.frame,render.pipeline_inventory,terrain.,warp.,gameplay.,asset.,actor.'
$measure = Join-Path $root.FullName 'measurement'
& $exe --pack $pack --map MnDuluth --x 77 --y 40 --view 3d --hour 12 --date 2026-07-15 --measure $measure --seconds 6 --walk RRU
py -3 -B tools/compare-frame-profiles.py $profilePath --crossings --map MnDuluthMart --worst 3
```

Check `walk.movement.csv` in the measurement directory for both
`runtime_map` and `terrain_map` reaching `MnDuluthMart`. The controller
can enter the shop while the camera still shows Duluth. Look for
`world.source_atlas` with `kind=prefetched` on arrival. A terrain hit
alone does not establish that the rendered image survived the change.

In the crossing report, `depart` is the peak time spent retaining the
source scene in the last 750 ms of approach or the first destination
frame. Walking past the shop should skip this work. Stepping into it
still needs the departing street. `arrival` includes the same window
and the following 500 ms to catch setup across the fade. It shows the
largest `world.arrival` sample, or a dash when none was recorded. Isolate
one crossing so nearby transitions do not share a timing window.

To start beyond the eight-tile prefetch radius, substitute `--x 70 --y 43`
and `--seconds 10 --walk RRRRRRRUUURRUU`. This route passes another
prefetch candidate and continues to (6, 6) inside the Mart. Compare the
Mart's `world.preload_ready` timestamp with its first `world.source_atlas`
event to measure how much lead time the renderer had.

For a turn that can leave the player off center, use the same start and
`--walk RRRRRRRRRUUUUUU`. Compare with `--x 79 --y 43 --walk UUUU` for a
centered approach. If Up stays held at (79, 40) while frames continue,
check movement and collision before attributing the stop to rendering.
An attempted entry without a map change has no crossing in the report.

## Minnesota Route 2 wild entry

Use the Mart capture setup above through the assignment to `$measure`,
with a fresh output directory. Replace the walk and report commands with
the following to capture continuous movement through the grass.

```powershell
$env:CRYSTAL_RENDER_TEST_WALK_STEPS = '0'
$env:CRYSTAL_AUDIO_TRACE = '1'
$env:CRYSTAL_LOADING_TRACE_PREFIX += ',battle.,audio.'
& $exe --pack $pack --map MnR02C00R00 --x 40 --y 8 --view 3d --hour 12 --date 2026-07-15 --measure $measure --seconds 10 --walk ('U' + ('LR' * 7) + 'L')
py -3 -B tools/compare-frame-profiles.py $profilePath --worst 5
```

The field controller rolls the encounter. Check `battle-timing.csv` for the
actual pair and `modeled_3d`. A field-only walk provides no entry timing.
Compare runs with the same pair, view and resolution. In the unfiltered
report, `reveal` is the first battle interval. Its `reveal_field` and
`reveal_views` columns measure playfield work and render view preparation.
`peak_dispatch` is the longest per-frame native audio dispatch during entry,
including the reveal. `audio.prepare` measures background work independently.

`battle.wild_hold` starts only when a controller tick reaches the closed
wipe and has to wait for the 3D scene. It ends when the wipe resumes.
The ordinary 56-tick wild intro and any work hidden inside it contribute
to total entry time even when there is no hold. During a hold the loading
trace's `battle.overlay` events carry the same transition frame with
increasing `hold_ticks`. Reduced motion keeps its still image.

On native Minnesota wild entries, `battle.park_field` marks the first
update where the opaque wipe covers a prepared arena. The render trace's
`field_camera_active` flag shows whether the field camera actually ran.
The field can remain resident while the camera is off. If preparation
runs late, expect fewer covered frames with the field camera off.
`ready_field_on` and `ready_field_off` split the ready portion of the
intro by camera activity. Both measure elapsed time, excluding the
reveal frame. Neither measures GPU time saved. The unfiltered operation
report also lists confirmed model and picture jobs and cold skin builds.

For native 3D wild encounters with at least four background workers,
the last walking step can start painting the first two intro frames.
`battle.paint_overlay` times the worker. The loading trace's
`battle.overlay` event reports `prefetched` for the actual displayed
frame. The renderer polls once and paints locally on a miss. At most
two predictions are queued, keyed by encounter, size, motion and frame.
Reduced motion and hold animations keep the live painter.

## Compare two builds

The report tool uses Python's standard library. Use two fresh captures of the
same short action. Pass the newer capture first.

```powershell
py -3 -B tools/compare-frame-profiles.py $profilePath --baseline $baselinePath --worst 3
py -3 -B tools/compare-frame-profiles.py $profilePath --scene battle_entry --worst 8
py -3 -B tools/compare-frame-profiles.py $profilePath --crossings --map MnDuluthMart --baseline $baselinePath
```

For a doorway, `--crossings` separates the maximum render interval during
the last 750 ms on the outgoing map, the first frame on the new map, and
the maximum interval starting in the next 500 ms. The preload column is
the peak `world.prepare_sources` time on approach. Scan is the first
frame's `frame.visual_source_scan` time. Each delta compares the same
ordered map pair, window dimensions and occurrence number. Use the same
walk for both runs. The movement log can sample before rendering finishes,
so use the frame file to identify the actual render interval.

The tool groups intervals by map, presentation state and pixel dimensions.
A positive Δp99 means a slower tail. A dash means there is no matching
baseline group. Use `--map` for a particular map ID and `--worst 0` for
summaries only. Check sample sizes before interpreting a small change.
Entry durations are grouped by map and outcome and include the animation.
Each group lists the worst frame and ranks overlapping preparation times
by p95. The largest dependency is a starting point for investigation.
Use an unfiltered report to compare worker dispatch delays by job type.
A worker can start before the first entry frame, so these delays are
summarized across the capture. A missing baseline measurement has no delta.
The detailed report joins delayed GPU results by ID and clips operation and
system durations to the overlapping portion of each slow interval.

The working goals for ordinary play are a median below 12 ms when uncapped,
p99 below 20 ms and no gaps over 50 ms. A 60 Hz display with synchronization
enabled can pace the median near 16.67 ms. A transition should keep animating
through preparation. These are performance targets. Only a capture from the
relevant build and hardware establishes the actual result.

## What the client prefetches

The native client prioritizes the party lead, nearby trainer and local
encounter slots. Minnesota fills remaining mesh slots by combining the
current encounter table's slot probabilities for each species. Shared
candidates stay ahead of stale predictions when the player changes areas.
During battle the client can warm actual bench members. Minnesota
can prepare two species concurrently with four or more background workers.
Smaller pools prepare one at a time. The lead can load while a trainer's
team is being resolved. New speculation yields during terrain handoffs
and battle entry. The decoded sheet cache holds at most 24 sheets
or 8 MiB of pixels. The separate speculative regional model limit is 12.
Confirmed encounters bypass that limit. A fully warmed regional model
skips the confirmed worker queue, including on repeat encounters. A skin
alone is insufficient because the worker may still be measuring its
geometry. Missing art retains the normal demand loader and error reporting.

The native hardware renderer can warm the battle camera on its private
1×1 target during the initial Minnesota field handoff, including on
synchronous drivers. Two offscreen requests supply the view key for
the ball, contact shadow, skinned models and compact terrain layouts.
`battle.warm_view` marks each request. An encounter ends the warmup.
The real lineup, arena, effects and final resolution still need preparation.

Native Minnesota room changes can reuse the preloaded source tiles and
atlas when the map, crop, drawing inputs and texture handles agree.
Native 3D startup begins parsing the shared room catalog on a worker.
The loading trace records this as `world.room_catalog` when tracing is
already active. A predicted doorway can prepare sheets concurrently and
resume room assembly when the catalog is ready. Moving
the camera within the same grid only refreshes animated tiles. During a
modeled entry the field stays live while visible and the hidden classic
map stays cached. Once the arena covers the field, the
renderer retains the staged map until the return to exploration. When
the source grid survives, `world.publish_tiles / resume` counts refreshed
animation slots on return. New source content invalidates the covered
grid. `world.release_tiles` measures worker time spent dropping superseded
tile buffers.

On native clients with at least four Bevy background workers, two dedicated
workers handle confirmed pictures, models, camera fitting and mesh builds.
This keeps speculative scenery out of the encounter queue. Smaller pools
share Bevy's existing workers. A `battle.worker_wait` operation measures
submission to first execution. Its `detail.kind` identifies the job. Tasks
canceled before they start emit no wait sample.

Authoritative ticks share the prior PC box and map actor sequences until
an edit requires private data. Presentation snapshots reuse projected PC
records by source identity. They reuse map lists only for the same base
catalog, active map and live blocks, saved overrides and seasonal gate.
The current box, party count and actor visibility still come from the live
state. Background terrain requests retain the existing immutable window
through dispatch and prepare their private frame on the worker.

While walking, the native PBR renderer can prebuild neutral meshes for
the first four candidates. The worker makes each picture available as
soon as it decodes. The cache holds at most four meshes or 32 MiB of
accounted vertex, index and color buffers. A matching rig takes its
buffers once, so actors can change colors independently. Custom palettes
and vertex-lit geometry still use the final appearance or pose.

On a miss, the native PBR path prepares participant meshes alongside
the camera fit. It publishes at most one new participant per hidden
update across both paths. Terrain reuses identical chunks
and their triangle coverage. The shared upload budget limits incoming
draws and bytes, with one oversized draw allowed to guarantee progress.

When a separate battle arena is needed, a native worker builds its meshes,
lighting and tangent data during entry. Finished geometry can upload under
a hidden root while other participants are still loading. The scene keeps
one matching arena and drops an obsolete request when its inputs change.

On compact outdoor maps, the renderer estimates how far ahead to prepare
terrain from recent movement and completed windows. It allows one gameplay
tile of sideways drift before switching a prediction near a grid boundary.
Forward crossings still request the next window immediately. Doorway and
outdoor requests each keep their own drawing identity. A map crossing can
reuse the larger verified overlap while animated cells follow the live clock.
While walking, the old field can supply the trailing cells and the predicted
window can supply the leading edge. Matching crops with identical tile
textures share the immutable source image. The moving terrain has its own
animated texture. On compact native fields the separate source image only
needs a GPU upload when the temporary ground view uses it.

## Find the slow frames

```powershell
$rows = Get-Content -LiteralPath $profilePath | ForEach-Object { $_ | ConvertFrom-Json }
$rows | Where-Object type -eq summary | Format-Table
$rows | Where-Object type -eq battle_entry | Format-Table -AutoSize
$stalls = $rows | Where-Object { $_.type -eq 'frame' -and $_.stall } |
    Sort-Object interval_ms -Descending
$stalls | Select-Object -First 10 id,map,scene,interval_ms,main_ms,render_ms,outside_render_ms,longest_main,longest_render |
    Format-Table -AutoSize
$stalls | Select-Object -First 1 | ConvertTo-Json -Depth 4
```

Each line is one JSON record. All times are in milliseconds.

* **adapter** gives the GPU name, backend and stall threshold when the
  adapter is available. Frame rows include the physical window dimensions
  and the prepared battle target dimensions in pixels.
* **frame** pairs the main update with the render that extracted it. `id`
  is Bevy's main frame number. `interval_ms` measures the gap between
  successive render cleanup markers. The first frame has no preceding gap.
  `elapsed_ms` places the marker on the recording timeline. `main_interval_ms`
  comes from Bevy's real clock. These measure CPU pacing, not displayed FPS.
* **summary** reports p50, p95, p99, the maximum, its frame ID and the number
  of intervals at or above the threshold for each 300 recorded intervals and
  the last partial window. Compare p99 and stall count across similar windows.
  The 60 Hz budget is independent of the hitch threshold. The summary also
  counts missed deadlines, the longest consecutive run in the window,
  cumulative time over budget and gaps above 50 ms.
* **hitch** captures six preceding and six following frames around slow
  intervals. Nearby hitches share a capture, capped at 60 rows. A partial tail
  indicates the limit or shutdown. Use `worst_frame` to find the complete
  phase timings. Frame IDs, elapsed times and cumulative drop counts identify
  any missing context.
* **battle_entry** covers the first observed preparation interval through
  the first frame that leaves preparation. Check `outcome` for the resulting
  scene. `duration_ms` includes the authored transition. `pending_ms` and
  `models_pending_ms` count intervals whose frame still required scene work
  or lineup preparation. `trainers_ms`, `terrain_ms`, `camera_ms`,
  `meshes_ms` and `stage_ms` break out the other dependencies.
  They can overlap each other and the animation.
  The worst frame and stall count include the reveal itself.
* **operation** places model preparation, camera searches and selected region
  builds on the same timeline using `start_ms` and `duration_ms`. They can
  run across frames or on workers. Overlap alone cannot establish a stall.
  `detail` includes available asset, species or map identities. A
  `battle.cold_sheet` marks a synchronous sheet miss. The nested
  `battle.decode_sheet` also appears for prefetch jobs.
* **system** gives a timed Bevy system or deferred command in a detailed
  capture. Each interval uses the same origin as the frame file.
* **passes** gives CPU and GPU pass timings for the frame ID carried through
  the GPU readback. `gpu_support` reports whether the required timestamp
  features are enabled. Missing samples cannot be treated as zero-duration
  passes. The standalone `CRYSTAL_RENDER_GPU_TRACE` still supports its
  separate 30-frame report.
* **queue** identifies a submitted frame by `id`. `callback_ms` includes
  outstanding GPU work, driver polling and callback scheduling. Only one
  probe can be outstanding.

## Interpret a hitch

Read the slow frame and the frames immediately before it. The main and render
threads can overlap. Each phase map contains inclusive timings and sums
repeated spans of the same name. Avoid adding nested phases together.

| Signal | Where to look |
| --- | --- |
| High `main_ms` | Expand `main_phases_ms` for controller, snapshot, field publication, terrain, lighting, visibility and battle work. |
| Hitch during movement | Inside `frame.controller`, compare `frame.direction_routing` and `frame.free_movement` with `frame.world_tick`. The `frame.object_capture` and `frame.object_changes` spans cover actor bookkeeping. `frame.departure_scene` covers preserving a potential transition source. |
| Hitch at the end of a door fade | `world.arrival` measures controller time for destination setup, scene scripts and event draining. Its loading trace includes the destination map and arrival reason. Compare it with `frame.world_tick` for the triggering step and `frame.playfield` for the first destination draw. |
| High `render_ms` | Expand `render_phases_ms` for asset preparation, queueing, pipeline work and submission. Metal reports the time spent at its in-flight submission limit. |
| High `outside_render_ms` | This is the remaining interval outside the render envelope. Inspect `extract_to_end_ms`, `render.pipeline_extract`, main pacing and frame limiting. Cleanup, extraction, synchronization and idle time can all contribute. |
| Long field handoff | Look for `held`, `terrain_pending` or a change in the cumulative `terrain_builds`. |
| Late outdoor coverage | Compare `prefetch.lead_cells` and `preparation_estimate_ms` with completed `world.prepare_window` operations. These time admission through base terrain readiness, including queueing and uploads. They exclude source composition and subsequent grove warmup. `detail.kind` separates stream and destination work. |
| Spikes on animated terrain | `frame.resolve_phases` samples source families, `frame.publish_phases` sends updated handles and `region.animate_atlas` applies sparse changes. `region.rebase_atlas` updates a shifted grid. `region.water_phases` includes the optical water pass. |
| Cold destination | Inspect `prefetch` for requested map, stream origin and cumulative promotions. `terrain_uploads` gives CPU staging time, bytes, largest batch, reused chunks, admission deferrals and batches in flight. `mesh_buffer_bytes` covers allocator slabs only. |
| Memory churn | `allocations` records requested bytes and operation counts across game threads between render markers. Reallocation counts both sides. The writer thread is excluded. Concurrent updates near a boundary can land on adjacent samples. These are traffic counters, not resident memory. |
| Delayed battle reveal | Follow `battle_entry`, `battle_ready` and `battle` for the same encounter. Compare `models_pending` and `battle_pending` with the model and camera operations. An encounter ID is available only for a witnessed location. |
| Long `battle.freeze_terrain` | `battle.retain_meshes` prepares accepted geometry that still needs mesh handles. `battle.publish_terrain` creates the frozen scene entities. Both are included in the freeze time. |
| Queued battle work | Compare `battle.worker_wait` with `battle.prepare_models`, `battle.prepare_pictures`, `battle.establish_camera` and `battle.prepare_mesh`. Long waits with short jobs point to worker contention. These intervals can overlap rendering. |
| Battle mesh reuse | `battle.prefetch_mesh` measures speculative CPU work. `battle.publish_prefetched` confirms reuse at entry and includes `battle.actor_upload`. A demand build appears as `battle.prepare_mesh`. |
| Slow arena preparation | Compare `stage_ms` with dispatch delay for `stage` and the CPU operation `battle.prepare_stage`. The main-thread phase `battle.build_stage` covers publication and any synchronous fallback. |
| Field texture churn | `frame.source_atlas` includes matching and assembly. `world.source_atlas` distinguishes `prefetched`, `lcd` and `composed` images. `world.present_source_atlas` marks temporary ground texture activation, not GPU completion. |
| Minnesota walking | `world.source_pixels` times moving and painting the CPU tile image before landmarks. `world.publish_tiles` times preparing the independent 3D tile records. The comparison tool groups each by slide or full rebuild and reports the fraction of cells repainted or cloned. Use `--map` without `--scene` to include these operations. A shared atlas skips pixel assembly. |
| Cold tilesets | `world.tileset_decode` separates worker preparation from immediate loads. `world.tileset_publish` records the frame-thread cost of inserting a prepared sheet and its image count. Compare the asset names to identify late predictions. Use an unfiltered capture for sheets shared across maps. |
| Regional artwork | `world.resolve_drawings` records uncached donor matching and water-mask preparation. Inspect `detail.asset` in an unfiltered capture. The Grand Marais reef uses its own variant. `frame.visual_source_projection` runs inside `frame.visual_source_scan` on the first live cell that needs projection. A fully reused grid skips that step. |
| Elevation | `region.grade` covers a worker job. Look inside for `region.installed_grade` when reading prebuilt heights, or `region.grade_connected` and `region.grade_sources` when solving fresh heights. Cache hits skip the corresponding solve span. Ledge relaxation appears as `region.resolve_legacy_terraces` in an unfiltered capture. These nested times overlap. |
| Predicted terrain | For Minnesota doorways (`door`) and outdoor lookahead (`stream`), `world.projection_wait` measures dispatch to worker start. `world.project_preload` times tile projection on that worker. `world.bind_preload` times binding the accepted grid to live images and moving overlapping tiles on the frame thread. A discarded prediction has no binding step. Filter by destination map without `--scene`. |

The comparison tool lists operation counts, p95 and maximum durations.
Use unfiltered captures to include worker jobs without a map identity.
Filtering by scene omits the operation summary because jobs can span scenes.

The cumulative `prefetch.hits` counts adopted destinations, including
in-flight work. `prefetch.stream_promotions` counts outdoor windows switched
into use. A preparation interrupted before readiness has no completion row.

The writer uses a bounded channel. If storage falls behind, samples can be
lost. An increase in `dropped_frames` marks missing frame rows. Queue and
operation rows are best effort. `dropped_events` counts lost auxiliary events.
The file grows while recording and includes GPU, map, species and encounter
identifiers. Delete temporary captures after analysis.
