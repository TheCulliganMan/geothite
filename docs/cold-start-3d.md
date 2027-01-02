# Move 3D work to a new host

The source branch is `feat/connected-johto-3d`. Transfer its commits and any
saves you want to keep. Generate fresh ignored content with `just crystalpack`
after installing the tools in [game content setup](game-content.md), or transfer
an already verified local pack separately.
Tracked models, textures, editable Blender sources and Rust tools travel with
Git. Do not copy `target/`, scratch captures, ROMs or disassembly into Git.

On the old host, after all working chats have committed their owned changes:

```sh
git status --short
git log -8 --oneline
git bundle create /tmp/geothite-3d.bundle feat/connected-johto-3d
tar -C .git/lfs -czf /tmp/geothite-3d-lfs.tar.gz objects
```

The bundle transfers local commits without requiring a push. Git bundles do
not contain Git LFS artwork: the second command archives those local objects.
Copy both files and `content-packs/` separately to the new host using your preferred file
transfer tool. The verified shared browser pack is
`content-packs/core-modular.browser.crystalpack`; `content-packs/` also holds
local saves and optional external models. Packs remain ignored on both hosts.
Create the bundle only after the final commits, or regenerate it afterward.
Uncommitted changes are not included in a Git bundle.

On the new host, with the bundle in the current directory:

```sh
GIT_LFS_SKIP_SMUDGE=1 git clone --branch feat/connected-johto-3d geothite-3d.bundle geothite
cd geothite
git remote set-url origin https://github.com/TheCulliganMan/geothite.git
git lfs install --local
mkdir -p .git/lfs
tar -C .git/lfs -xzf ../geothite-3d-lfs.tar.gz
git lfs checkout
mkdir -p content-packs
```

Install Git LFS before cloning and extracting the artwork. If you instead
clone from GitHub after the source and LFS objects have been pushed, use
`git lfs pull` to retrieve the artwork. LFS pointer files cannot render models.
Generate the canonical packs with `just crystalpack`, or restore your separately
transferred `content-packs/` directory here. The native and TUI packs are
`content-packs/core-modular.crystalpack` and `content-packs/text-tui.crystalpack`.
Install
Rust using rustup; `rust-toolchain.toml` selects Rust 1.99.0 automatically.
Native Linux builds require a C compiler, pkg-config, ALSA, udev and X11
development libraries. On Debian/Ubuntu, install these before building:

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config libasound2-dev libudev-dev libx11-dev libxkbcommon-dev
```

macOS requires Xcode command line tools (`xcode-select --install`). Native
play requires a working graphical session and GPU driver. A headless host can
serve the browser build for a browser with WebGL2 support.

```sh
./scripts/cold-start-3d.sh build
./scripts/cold-start-3d.sh play
```

`build` compiles the native client and validation tools together with
`voxel-view`, then validates the actual pack and artwork with Rust. `play` starts the normal production title and
save flow; F3 toggles 3D. The separate `preview` command opens a fresh New Bark
developer location preview in 3D, preserving story scripts and gates:

```sh
./scripts/cold-start-3d.sh preview --map CherrygroveCity
```

For a browser host, also install Node.js/npm for the pinned painted-TUI asset
in `tools/tui-ascii`:

```sh
./scripts/cold-start-3d.sh setup-web
./scripts/cold-start-3d.sh web
```

Open `http://localhost:3003/?multiplayer=off` for normal play or
`http://localhost:3003/?multiplayer=off&preview=new-bark` for a developer preview.
`setup-web` installs the Wasm target and the wasm-bindgen CLI version selected
by Cargo.lock under the ignored `target/cold-start-3d-tools/` directory,
preserving any globally installed CLI version. `web` selects that local CLI
and builds only the native server, pack verifier and artwork bundlers before
the browser modules. It validates and exports the artwork in one pass.
The shell preview scripts reuse bindings when the compiler output, bindgen
executable, staging helper and JS/WASM pair still match. They also skip
unchanged pack copies. The pinned painter is reinstalled when its dependency
inputs, adapter or license change. Set `CRYSTAL_WEB_HOST=0.0.0.0` to listen
on the host's network interfaces and `CRYSTAL_WEB_PORT` to change the port.
Server state stays ignored under `target/new-bark-3d-data`; preserve that
directory separately if you later need its server-side saves.

The script runs from any working directory. `CRYSTAL_PACK` and
`CRYSTAL_OPEN_MODEL_ROOT` override input locations; relative overrides resolve
from the calling directory. Builds use `target/` and default to two Cargo jobs;
set `CARGO_BUILD_JOBS` for the destination's memory budget. Native builds accept
`CRYSTAL_BUILD_PROFILE=dev` (default), `wasm-dev` (optimized without debug
symbols), or `release`, and `CARGO_TARGET_DIR` for a different build cache.
The browser helper honors the same `CARGO_TARGET_DIR` for compilation and
keeps the preview and server state in the repository's `target/` directory.
`check` builds only the pack and artwork validators. They use the verified
pack loader and check the desktop title and intro without starting the TUI
or writing disposable artwork archives. A successful check or build does
not establish gameplay or rendering quality; run the controller and MCP
regressions in AGENTS.md and inspect the 3D client on the destination GPU.

## Transfer verification on 2026-10-12

- The finalized script's `build` action passed with `CRYSTAL_BUILD_PROFILE=wasm-dev`
  and `CARGO_TARGET_DIR=$PWD/target-bevy20-verify`, compiling the native 3D client
  and validating the supplied realtime-clock pack and actual LFS artwork.
- `play --help` passed when invoked from outside the checkout, verifying the
  compiled client path and argument forwarding. This did not open a GPU window
  or prove gameplay.
- `cargo check --locked --target wasm32-unknown-unknown -p crystal-bevy --features location-tester`
  passed against the final source. Browser packaging, GPU rendering and the
  ChatGPT crash scenario were not rerun as part of this transfer check.
- All 22 shell command blocks in the transfer/goal notes passed syntax checks;
  all local handoff links resolve, and Git LFS integrity passed.
- An offline clone from the bundle, local LFS-object restore, content-pack
  restore and Rust pack-load smoke check passed in a fresh temporary checkout.
  The restored checkout was clean, and its temporary files were removed.

The six goal notes in [the handoff index](handoff/README.md) preserve unfinished
visual work and failing/pending checks, including inverted outdoor rock-cap
triangles, character defects and the unverified ChatGPT Goldenrod crash fix.


## Loading waterfall diagnostics

For a 30-frame WebGPU waterfall, run the walking harness with
`GPU_WATERFALL=1` and `loading-trace=on`, then render its report:

```sh
env GPU_WATERFALL=1 \
  PROBE_STARTUP_INPUT=1 SCENARIO=walking node tools/browser-walking-performance.mjs \
  'http://127.0.0.1:3004/?preview=route29&renderer=webgpu&multiplayer=off&loading-trace=on' \
  .local/loading-empty-storage.json 2.5d .local/webgpu-30-frame.json
.local/loading-charts-env/bin/python tools/render-frame-waterfall.py \
  .local/webgpu-30-frame.json
```

The chart renderer needs Matplotlib in its Python environment. Timestamp queries
are enabled only in this opt-in QA harness. It records exactly 30 render
submissions, reads timestamps after walking, and pairs them with 30 consecutive
Rust render frames using their submit-time clock bounds. CPU schedule spans and
GPU passes have separate clocks. Empty unwritten query pairs are reported and
excluded; sub-resolution passes can report zero duration. These are averaged
work timings, not displayed FPS, and include query/resolve instrumentation.
The completed full-detail captures measured the CPU main stage at 15.80 ms
before the latest changes and 10.50 ms afterward. Engine-frame interval changed
from 37.28 to 33.53 ms; the current opaque 3D GPU pass is still 16.65 ms and its
shadow pass 5.44 ms. Those GPU passes remain performance work. Both captures
passed real keyboard movement with no graphics errors. The rebuild explicitly
includes `crystal-voxel-view/scenery-full-detail`; the lower-detail build rejected
by the harness is not the served WebGPU bundle.

The palette-surface pipeline now specializes its two whole-object discard
modes from the material cutoff mode. Opaque trees omit these instructions;
fading clones retain the original source-alpha and screen-coverage tests.
Location-test browser builds accept `surface-discard=legacy` for a same-binary
comparison with the original uniform-guarded instructions. This switch does not
change geometry, lighting, shadows or fade values. The full-detail same-binary walking comparison measured the opaque pass at
17.73/17.86 ms with legacy instructions and 15.66 ms with specialization.
A fixed-camera comparison at Route29 `(50, 9)`, facing down, measured
20.96 versus 17.42 ms. Both fixed captures retained position/facing/time;
99.75% of screenshot pixels matched, with visible differences limited to NPC
turning and small idle animation. All five 30-frame captures and the 2D walking
regression passed without graphics errors. GPU clock variation and movement
make these observed workload timings rather than a universal percentage claim.
The QA artifact runs on port 3005; port 3004 keeps the prior playable bundle.
Whole-game loading acceptance remains open.

The separate
`shadow-receivers=on` control enables conservative receiver culling for QA;
it remains disabled by default pending moving-camera visual acceptance.

Merged opaque tree meshes restore 16-bit indices after merging when every
final offset fits; larger meshes and browser alignment retain 32-bit indices.
The 120-prototype canopy audit preserves 7,144,800 source indices, checks that
every density class retains a full tree, and confirms all tree UVs are zero. Character finger shaping now uses conservative projected
triangle bins with source order preserved. A frozen-source comparison across
16 supplied-rig cases measured 5,974 ms versus 603 ms for that isolated step,
with bit-exact geometry, normals, UVs, colors, indices and skin data. This is
not a whole-game loading-time measurement. The targeted geometry, placement,
fade, character and shadow regressions pass (48 tests).

As of the user's October 14 directive, graphical QA runs concurrently across
chats without waiting for `tools/with-graphics-lock.py`. Capture timelines even
under contention and record concurrent workloads; those measurements do not
establish isolated performance. Keep test commands alive until their browser
closes, and leave other chats' windows and processes alone. The optional lock
wrapper remains available for an explicitly requested isolated comparison.

Native play now selects Bevy's supported CPU clustering backend, retaining
point/spot/rect lights, reflection/irradiance probes, decals and device limits.
The same frozen native binary measured GPU scene envelopes of
38.875 / 35.578 / 38.041 ms for GPU / CPU / GPU clustering, using 30 warmed
3D cycles per run on Apple M5 under shared graphics contention. All five GPU
clustering passes disappeared; significant image differences were confined to
animated characters. These are GPU scene envelopes, not displayed FPS or
isolated CPU assignment measurements. `CRYSTAL_CLUSTERING=gpu` restores the
GPU backend for comparison. Shadow HZB remains an opt-in experiment because
its three controls did not establish a net gain.

The prepared local native client was updated and launched with `just play-3d`.
The October 15 encounter-guard update is installed for subsequent launches;
the existing game window was left running. The binary and both `just play-3d`
and `just trace-3d` default to CPU clustering. A production-input Route 29 Cut interaction now displays
the authored notice in both 2D and 3D without crashing; controller story,
battle/PP, MCP movement/menu and clean-stdio regressions pass with the external
TUI pack. The first capture route walked past the Cut tile; only the corrected
capture ending at (46, 10), facing left, proves the graphical interaction.
The guarded native executable also completes twelve alternating Ilex Forest
walking legs from (1, 37), with an empty party and no Repel, without the former
invalid-battle crash. Paired captures preserve authoritative state. Walking
encounters require a usable party before committing a battle; real controller
tests cover empty, fainted and healthy parties, including a valid wild battle.
The native bedroom route `--walk S` exercises Select and its registered-item
notice, not Start; Start-menu coverage comes from the controller regression and
browser input tests.

The prepared browser copy on port 3003 now includes the matching WebGPU/WebGL
mains and terrain/appearance workers, together with the published tree-height
variation. All 50 production files were verified over HTTP after an atomic
directory exchange; the existing clock-derived pack and model inputs retained
their hashes. A fresh default WebGPU session then passed a house exit/return,
walking, Start and return to 2D with successful worker jobs and no fallback or
graphics errors. Prior height-v14 renderer directories remain available for
already-open pages; the new renderer configuration selects the worker build.

On macOS, the runner now retains the existing primary window handle holder
outside `app.run()` and releases it after rendering has shut down. This avoids
the observed main/render-thread wait when the renderer would otherwise destroy
the last native window owner during exit. The former moving 20-second
reproducer exited normally three times without forced cleanup. Ilex, the Cut
notice and the bedroom Select notice also passed paired 2D/3D checks and normal
exit. The fixed binary is installed for subsequent `just play-3d` launches;
an already-running game keeps its current executable until relaunched.

Direct native drawing remains an opt-in comparison using
`CRYSTAL_NATIVE_DRAWING=direct`. It removes indirect-parameter-building encoder
labels, but matched stationary A/B/A mean update intervals were
42.43 / 43.75 / 72.54 ms under changing contention, with no reliable whole-frame
gain. Standard indirect drawing remains the default. A running-thread CPU
sample identified buffer uploads and Metal staging allocations as significant;
grass material synchronization was minor in that sample. CPU stage envelopes
alone do not establish the time spent in either operation or exclude waits.

The first unrestricted 30-frame stationary depth-pass experiment passed GPU,
shader and device-loss checks in all three controls. Depth-off GPU spans were
50.97 ms and 28.29 ms; depth-on was 89.21 ms, including a 7.30 ms early depth
pass. External contention changed substantially between controls, so this does
not establish an isolated regression or gain. The experiment remains off by
default. Its paired screenshots retain 99.737% exact pixels, with 0.067% of
pixels changing by more than eight channel levels. The separate receiver
pruning experiment reduced caster candidates from 180 to 165 but showed no
GPU timing benefit in this sample; it also remains opt-in.

Runtime trees now defer hidden sorted fading children and transparent material
allocation until their first fade. The first-fade regression covers scroll,
rotation, scale, retention-first operation, populated default material assets,
reuse and map teardown. All 33 fade tests pass. Terrain preparation fuses three
coverage scans while retaining independent validation and sorted AABB results;
all 19 terrain tests pass. Isolated 73,728-triangle coverage measurements were
4.163 to 3.588 ms for opaque input and 3.763 to 3.437 ms for mixed grass input.
These are preparation microbenchmarks, not whole-game loading claims. Opt-in
nested schedule envelopes now distinguish transform propagation, visibility
propagation, camera visibility and light visibility work; all three trace tests
pass. Envelopes may include interleaved independent work and are not additive.

The same-bundle eager/lazy/eager walking controls measured CPU main spans of
18.72 / 16.14 / 20.77 ms under contention. The lazy sample retained 903 leaf
entities versus 5,479 in the eager control, deferring 4,576 sorted leaves.
Transform propagation was 3.15 / 2.21 / 4.44 ms and camera visibility checks
0.85 / 0.51 / 0.96 ms. All three captures passed shader/device checks and real
keyboard movement. Paths and concurrent workloads varied, so these are
observations rather than an isolated percentage or universal FPS claim.

Pack loaders now retain private immutable verification provenance. Successful
file and browser-byte loaders certify only after every runtime integrity check;
runtime construction skips the duplicate check for that certified wrapper.
Uncertified diagnostic inputs still receive full verification. Four loader
regressions pass, including valid CBOR with corrupt semantic metadata. An
eight-case alternating native control on the canonical 388-map browser pack
measured runtime construction medians of 1,443.7 ms with duplicate verification
and 241.7 ms with certification reuse. These unoptimized, contended native
measurements do not establish browser savings or compare directly to browser
profiles and capture workloads.

Native AArch64 builds enable the SHA-256 hardware backend. An alternating
legacy/accelerated/legacy control hashed the actual 581,973,763-byte native
pack three times per variant: median SHA times were 1,221 / 216 / 1,238 ms.
All nine digests matched exactly, and each pass also checked the existing frame
checksum. This measures the hashing stage rather than total game startup;
pack decoding, runtime construction, and integrity checks remain required.
Browser targets retain their existing backend.

Native task pools allocate one I/O worker, approximately half the available CPU
threads to asynchronous preparation, and the remainder to frame computation.
On a 10-core host that policy assigns 1 / 5 / 4 workers, versus the previous
3 / 3 / 4. Tree work reads the actual initialized asynchronous pool size and
keeps publication bounded. A fresh native Bevy process confirmed the actual
1 / 5 / 4 pool assignment. Actor warmup now initializes the shared rig catalog
once, then prepares independent character bases and their paintings on the
asynchronous pool, with at most one active job per loading worker.
Final CPU appearance work (skinning attributes, accessories, and mounted
bounds) now runs there too, using app-owned staging consumed by the existing
GPU publisher. Actual worker/direct comparisons preserve exact mesh bytes,
index widths, bounds, and painting data; first-pose and lifecycle regressions
also pass. A contended same-binary Route 29 control measured the worst main
character-update call at 924 ms with appearance warmup disabled, versus
1.4–4.5 ms enabled. `CRYSTAL_ACTOR_APPEARANCE_WARMUP=off` retains that control.
This measures a loading stall, not steady-state FPS or browser performance.

Native painted terrain images decode on the existing asynchronous pool while
terrain geometry builds. Publication waits for both exact images, moves them
into the existing asset cache once, and keeps no extra decoded copy. A
contended Route 29 off/on/off control measured terrain publication at
59.5 / 15.9 / 52.0 ms, with matching scenery in paired 2D/3D captures. Exact
bytes, image format, sampler, cancellation, atomic publication, and map-handle
reuse tests pass. `CRYSTAL_PAINTED_IMAGE_WARMUP=off` retains the control;
browser image decoding is unchanged.

Native water masks and shoreline images also prepare inside the existing
terrain job from its captured frame. Palette sampling and live phase uniforms
stay on main; stale terrain results drop their owned images. With PNG warmup
enabled, a same-binary water off/on/off control measured publication at
14.5 / 0.46 / 15.3 ms. The paired 2D control was pixel-identical; 3D differences
were confined to animated characters. Exact image/phase, stale-publication,
and all 22 water/shoreline regressions pass. Set
`CRYSTAL_WATER_IMAGE_WARMUP=off` for the original publication path. Browser
water-image publication remains unchanged.

Native terrain preparation also converts independent spatial batches on that
existing pool. Domain classification and batch ordering remain deterministic;
parallel conversion preserves mesh attribute bytes, index widths, bounds, and
all three collision coverage variants. Small jobs stay serial. Exact-output
tests include a parent terrain task running on a single-worker pool to check
that nested preparation cannot starve its children. Set
`CRYSTAL_TERRAIN_BATCH_PARALLEL=off` for a same-binary serial control. A
contended native Route 29 serial/parallel/serial control measured total mesh
preparation at 467.5 / 368.8 / 475.8 ms, with the solid-surface stage at
391.3 / 291.0 / 395.4 ms. Parallel conversion used five workers. Paired
production 2D/3D captures retained scenery, with image differences confined to
animated characters. These are preparation timings, not whole-startup or FPS
measurements.

Native spatial partitioning caches each triangle's bucket in one byte rather
than repeating its f64 centroid calculation. The temporary cache is released
before compact vertex buffers are allocated (about 2.37 MiB for Route 29).
An additional contended same-binary off/on/off control measured partitioning at
246.5 / 195.1 / 239.1 ms. Exact-output tests cover boundary, negative, reflected,
and extreme coordinates. `CRYSTAL_TERRAIN_BUCKET_CACHE=off` retains the original
calculation control; browsers retain their existing memory policy.

The browser release profile optimizes `crystal-assets`, `ciborium`,
`ciborium-ll`, and `sha2` at level 3. A production-loader Wasm probe using the
same default size optimization and these four overrides measured a median
863.05 → 472.30 ms in three paired ABBA rounds after warmup. CBOR decoding
measured 524.60 → 259.35 ms and identity hashing 263.95 → 136.40 ms. All cases
returned the same certified pack identity and rejected corruption. The small
probe grew by 712,854 bytes; this is not a measured game-bundle size increase
or whole-startup improvement. The shared host was under memory pressure.
An earlier probe optimized every crate and is not the shipping-profile control.

The browser packager now enables separate Rust terrain and appearance workers
and packages both WebGPU and its matching WebGL fallback by default. The game
controller and GPU publication remain on the main thread. Main and worker CPU
kernel identities must match; failed or incompatible workers retain the direct
loading fallback. `CRYSTAL_CPU_WORKERS=0` builds without either worker;
`CRYSTAL_TERRAIN_WORKER=0` and `CRYSTAL_ACTOR_WORKER=0` select them individually.
For a full-detail direct control, also set `CRYSTAL_SCENERY_FULL_DETAIL=1`.
The runtime URL controls `terrainWorker=0` and `actorWorker=0` remain available.

Workers start on first 3D use. A genuine never-3D Continue session downloaded
and initialized neither worker, submitted no jobs, and retained the same main
Wasm capacity as its explicit opt-out control. It keeps the original validated
model strings until activation: about 29.14 million characters, or approximately
31 MB of additional main JavaScript heap in Chromium. That is a bounded memory
tradeoff, not a claim of lower total 2D memory. Movement and input checks passed.

Earlier full-detail WebGPU worker tests covered New Bark, Route 29, Ilex Forest,
and Dark Cave with full 116 by 114 regional terrain, real walking, production
Start menus, 30-frame GPU captures, and same-state 2D/3D comparisons. Eight house cycles
(16 warps) and the final return to 2D passed without worker fallback or rendering
errors. Late-cycle combined Wasm capacity stayed near 1.224 GB. Route 29 used
about 919 MB in the main Wasm and 2.00 GB across main and both workers, essentially
unchanged by moving mesh allocations into the wire format. These capacities
exclude JavaScript, browser and driver memory. WebKit also passed an actual
WebGL house exit/return and final 2D switch with both workers.

After integrating the published ordinary-tree height variation, both workers
and both renderer variants were rebuilt from one frozen source generation.
Route 29 at `(50, 9)`, facing down at preview hour 16, retained the same
authoritative paired state and tree silhouettes as the published height build.
The candidate retained full detail; the published reference reported reduced
detail, so this is not a global pixel-identity comparison. The new generation
also passed the original empty-party Ilex walk on WebGL and WebGPU, two WebKit
house exit/return cycles, and genuine never-3D 2D with no worker downloads,
initializations or jobs. Route 29 combined Wasm capacity remained about 2.002 GB.
Its heavily contended stationary trial recorded an 83 ms median frame interval
and 18.99 seconds to full terrain readiness; host load was about 22, versus
about 6 in the earlier walking trial. These different trials do not establish
a frame-rate or full-readiness improvement.

Paged restoration uses a soft 4 ms cooperative budget. Actual callbacks can
exceed it: headers of 7–11 ms and one 16.2 ms advance were recorded. Cold pack
verification and image publication still cause main-thread long tasks. One
contended New Bark trial responded to Start at 3.83 seconds and completed full
terrain at 9.28 seconds; these results do not establish faster whole startup
or full terrain readiness. Foreground trees can still obscure parts of Ilex's
view; the worker changes retain existing geometry and composition.

An earlier, historical terrain-only experiment moved 1.9 seconds of work off
the main thread and responded to controls at 3.54 rather than 6.57 seconds,
but full terrain readiness was slower: 9.11 rather than 8.17 seconds. That
experiment supported further development, not a claim that loading was fixed.
The current guarded builds also pass the original empty-party Ilex walking
regression without adding a starter or Repel; healthy-party wild battles remain
covered by the production controller tests.

Exact vertex welding of merged opaque tree meshes retains triangle order and
every vertex attribute. The current 120-prototype audit removes 14.83% of
prepared vertices and about 13.25 MB without reducing tree detail. A same-module
30-frame WebGPU legacy/weld/legacy control measured GPU spans of
38.66 / 36.65 / 39.06 ms under contention. Scenery captures matched; these
samples do not establish an isolated FPS improvement. Three subsequent house
exit/return cycles passed real movement and menu checks with no GPU errors or
device loss. Wasm capacity remained at 1,061,158,912 bytes; live GPU buffers
returned to 134,020,965 bytes in the final indoor sample. Loading and frame
times still need improvement.

The runtime forest implementation now selects shared full-detail prototypes
rather than generating a unique world-space mesh for every grove. Both tree
families retain three branch architectures, four prototype height/phase recipes,
and source density classes. Every authored tree remains present, including
dense interiors. Forest’s complete 4×4 canopy drawing retains an ancient tree;
its separate 2×2 Headbutt drawing retains a small pine at the authored location,
without an added ground colony. Stable source coordinates select the prototype, instance height, quarter-turn and a
trunk offset of up to 32% of the plot width on each axis. Fitting keeps the
rooted flare inside the blocked plot. Each placement replaces the shared
prototype's trunk offset, so repeated models do not repeat the planting grid.
Ordinary Johto and Kanto trees have a stable per-placement height factor
from 0.6 to 1.4 of their source recipe. Shared pine instances replace their
prototype height with the target height, so variation is applied once.
Ancient trees retain their existing height variation, with their complete
canopy and bole reduced vertically by 30% around the source footing.
National Park retains its centered trees and formal hedges. Ordinary Kanto
canopies use the same coordinate-seeded offset. Instance
translation and scale fit the authored plot. This deliberately replaces unique
per-placement branch geometry with a reusable modeled library. Bank-conforming
groves retain the original terrain-shaped path.

Each graphical app owns a bounded library of at most 120 canopy prototypes and
12 ground-cover prototypes. Ancient canopies retain their source roots and broad
crowns at 70% of their previous height; small Headbutt drawings keep their separate scale.
Only in Ilex Forest, at corners joining at least three ancient canopy plots,
large divided ferns, flowers, loose broadleaf plants, and fallen leaves span
all qualifying authored plots. Divided fern fronds meet at shared edge midpoints so growth connects
between trees while leaving open ground and irregular borders. Small trees do not qualify a junction. Other maps, including National Park,
do not receive the new underbrush.
Foliage pigment varies subtly within crowns, fern fronds, and grass blades.
Overlapping local color fields preserve lighting and avoid uniform tile tints.
Ground cover has its own
placement and scale: crown fitting, tree height and trunk offsets never shrink
or move it. Its leaves stay inside blocked plots; large ferns rise 1.7–2.1 tiles, below a 2.25-tile ceiling.
Instances
share GPU mesh handles and collision trees, permitting Bevy's normal instancing;
cutaway/fade state remains independent. The library survives regional rebuilds
and is released with its app, so GPU handles cannot cross asset stores. Cold
prototype construction runs outside the library lock, with one initialization
per key. Full-detail prototypes, rather than simplified crowns, are generated.

The streamer prepares beyond the camera/shadow footprint, retains a wider band
to avoid rebuilding trees during reversals, and prioritizes the camera rather
than the source-coordinate origin. Preloaded outer-band trees stay hidden until
needed, avoiding extra draw/shadow work. Native publication accepts at most two
completed cold grove tasks per frame. Already-cached shared placements now
bypass that cap in camera order, within a 4 ms CPU preparation/publication budget
and a 64-placement ceiling. Deferred GPU work is outside that CPU budget and
needs native frame measurement. The production-source geometry control checks
6,912 placements against the original conservative source bounds; those placements
reuse 92 generated prototypes. Desktop/browser moving-scene performance and
visual acceptance for this redesign remain pending; these are geometry-control
results, not a claim that the playable build has been replaced.
The isolated instancing bundles pass actual Route 29 keyboard walking in both
Chromium backends. WebKit and Firefox each pass three full-detail house
exit/reentry cycles, including walking and the production Start menu, without
context loss, device loss or shader errors. Tracked WebGL buffers return to
about 17 MiB inside the house after each cycle. These checks validate that
regression path; they do not establish acceptable frame times or cold loading.
An isolated native walking CPU sample also found repeated hashing of complete
palette keys during subtile scanning. The scanner now resolves art once for each
source map with the exact palette/time key, then borrows those art references for
texture, animation and priority lookups. Eight renderer regressions pass,
including distinct palette/time animation families, vertical scrolling, retained
LCD pixels and map transitions. Four production-controller regressions, MCP
movement/menu input and clean stderr pass. The native example compiles with
voxel rendering enabled; a measured speedup for this lookup change is pending.

The WebGPU renderer also explicitly destroys mesh buffers absent from every
allocator slab for three submitted frames. Live and allocator-reserved slabs
remain usable; this avoids waiting for browser garbage collection to retire
obsolete allocations. WebGL retains its dedicated index-buffer path.
The full-source mesh builders retain every tree for reference/regression captures.

Native character preparation starts on the background pool while terrain builds.
Only requested portraits are decoded and resampled; the complete roster is
checked for missing files, and corrupt requested artwork fails explicitly.
Rig-independent hand/head preparation is shared by characters using the same
rig. Clothing remains independently fitted. Collision-tree construction caches
triangle bounds and centroids, then compresses its final indices. Groves outside
the conservative ledge region skip the unchanged ledge-shaping pass.

Paired full-detail native captures on October 14, 2026 reached the bedroom in
3.97 seconds and Azalea in 13.64 seconds. Matching-state 2D captures retained
identical RGBA bytes. These are verified capture timings, not a loading target
or a guarantee for another host. The browser investigation remains unfinished:
the latest measured outdoor full-readiness time was 31.38 seconds, with the
production Start menu responding during scenery loading. Browser release-profile
and native window-input verification are still pending.

### Native North Shore measurement protocol

Use the release profile settings and external Headwaters fixture below. From
the checkout run the following once per fresh output directory.

```powershell
$env:WGPU_BACKEND = 'vulkan'
py tools/north-shore.py target/release/examples/new_bark_3d.exe content-packs/minnesota-headwaters-v01.crystalpack target/north-shore-repeat
```

Append `--gpu` for a separate diagnostic run. This enables Bevy pass
observations on Windows. Receipt timestamps describe when the CPU received
measurements. They cannot identify the originating movement frame. Metal
counter buffers remain available for Instruments. Empty GPU results mean
unavailable measurements. Distributions use nearest-rank median, p95, p99
and maximum in milliseconds. The script rejects dropped events, an incorrect
destination or a different number of crossings. Process-to-trace uses two
wall clock readings and includes Python launch overhead. The PNG creation
probe includes readback and scheduling. Neither measures scanout. A detailed
sample requires an active non-progressive terrain state after readback.
It does not establish when the final tree became visible. The current
runner additionally reports `settled_ms`, excluding active shader underlays,
model and profile work and held scenes. Earlier traces lack these flags.
Use `validated-warmup.png` for visual inspection. The engine now waits for
the temporary underlay to clear before validating. The first PNG and the
terrain state timestamp are unsuitable for detailed-launch claims.

Use `--orbit` by itself to rotate around the stationary Duluth fixture for
12 seconds after validation. The runner checks all 16 camera sectors and
requires active 3D throughout the timed CSV. The combined moving orbit
experiment stalled because camera-relative keys changed the route.

The separate `--gpu` walk records schedule and submission spans under
`cpu_stage_ms`. These overlapping CPU envelopes include worker waits and
cannot be summed or treated as GPU execution time.

The example counts allocations and frees on its entry thread from main
through application return, treating successful reallocations as one of each.
Mesh slab bytes exclude textures and driver overhead. Staging bytes count
mesh data admitted for publication. Publication intervals cover CPU work
per queue visit. GPU transfer time and display latency need separate probes.

#### Instrumented Windows baseline at d9acc2ac4

One fresh and one repeat run on the RX 7900 XTX, High, Vulkan, 2560x1600.
Both completed six crossings without held scenes. The fresh readback was
unusually late and showed detail. The repeat readback showed the temporary
surface. The repeat had **one fallback**, a regression from the prior series.

| Measurement | Fresh | Repeat | Target |
|---|---:|---:|---:|
| Launch to trace (ms) | 8497 | 15 | |
| Launch to PNG creation (ms) | 27577 | 2196 | <250 |
| Trace to first detailed state (ms) | 3666 | 3478 | <500 from launch |
| Pack open + runtime (ms) | 775 + 194 | 797 + 195 | <25 |
| Detailed median / p95 / p99 (ms) | 13.16 / 20.62 / 26.11 | 10.70 / 17.24 / 22.82 | <5 / 8.33 / 12 |
| Worst crossing (ms) | 48.53 | 40.52 | <16.67 |
| Staged mesh bytes (GB) | 2.984 | 3.121 | |
| Peak mesh slabs (MB) | 638 | 621 | |
| Returns to temporary terrain | 0 | 1 | 0 |

#### Verified native installation

Build the compiler alongside the client with the same release environment.
Use a new output path on every import. The external source is read only.
In PowerShell run the following from the checkout.

```powershell
cargo build --locked --release -p crystal-bevy --features performance-audit --example compile_native --example new_bark_3d
$env:GEOTHITE_NATIVE_ROOT = (target/release/examples/compile_native.exe content-packs/minnesota-headwaters-v01.crystalpack target/fixture.geo3d | Select-Object -Last 1)
if ($LASTEXITCODE -ne 0) { throw 'Native import failed' }
py tools/north-shore.py target/release/examples/new_bark_3d.exe target/fixture.geo3d target/installed
```

Only use the root from a successful local import or authenticated deployment.
Never take it from a downloaded sidecar. The root authenticates the engine
format, FlatBuffers key vector and parallel extent and SHA-256 records.
Windows keeps a read-only mapping and denies other writers. Unix uses
verified private reads because a regular file can change underneath a map.
The original framed digest still selects saves. Passing a loose crystalpack
continues to perform full verification and patching. Installed content is
a snapshot. Import again after changing the source or materialization rules.

The compiler runs the existing runtime patches and audio preparation.
Use a fresh import with the current native reader. It stores a metadata reference
instead of another MIDI payload when the authored program matches the
playback bytes for the same kind and ID. Independent programs remain
intact. Import compares the restored sequence against every source asset
before completing. Both in-memory consumers still receive their own strings.
For Minnesota outdoor maps it applies the same connected placement and ledge
selection as the client. Each compressed field contains corner levels,
water barriers, walkable mineral coordinates and the inland water plane.
Import round-trips every field against the solver. The installed reader
uses the same placement key as the live terrace cache. A changed block,
ledge or connected placement misses the field and invokes the ordinary
solver on a worker.
Presentation files are independently addressable. Current gameplay APIs
still require every map, global scripts, audio programs and catalog at
runtime construction. Report directory opening and runtime construction
together when comparing startup.

The separate baseline GPU walk recorded medians of 5.020 ms for the opaque
3D pass, 0.439 ms for SSAO, 0.108 ms for bloom and 0.104 ms for SMAA.
These are individual delayed samples across the walk. Do not sum them to
estimate GPU frame time.

Two installed walks used the same external source and a 79,021,272-byte
installation. An intentionally incorrect root failed before runtime setup.
The repeat saved 737 ms in combined pack startup, but **runtime construction,
p99 and the worst crossing regressed**. Both installed walks had one fallback.

| Measurement | Loose repeat | Installed fresh | Installed repeat |
|---|---:|---:|---:|
| Launch to trace (ms) | 15 | 8379 | 16 |
| Launch to PNG creation (ms) | 2196 | 9819 | 1433 |
| Trace to detailed state (ms) | 3478 | 2703 | 2742 |
| Pack open + runtime (ms) | 797 + 195 | 3 + 228 | 3 + 252 |
| Detailed median / p95 / p99 (ms) | 10.70 / 17.24 / 22.82 | 10.53 / 17.62 / 23.83 | 10.38 / 17.04 / 23.23 |
| Worst crossing (ms) | 40.52 | 38.77 | 42.42 |
| Staged mesh bytes (GB) | 3.121 | 3.072 | 3.121 |
| Peak mesh slabs (MB) | 621 | 621 | 604 |
| Returns to temporary terrain | 1 | 1 | 1 |

#### Native 16-cell terrain draws

The 80-cell native outdoor crop partitions solid and textured surfaces into
16-cell groups. Each draw uses its source placement and complete geometry
digest. Adjacent jobs can retain an identical mesh handle after insertion.
The pool holds at most 192 MiB or 1,024 handles in addition to active scene
references. Whole-crop meshing still runs and changes in baked attributes
prevent most reuse. This does **not** achieve 80% overlap retention.

**Repeat frame times and crossing latency regressed** despite lower staging
volume. Both walks ended at the requested position without held scenes.
The later validation images showed the modeled player, buildings and forest.

| Measurement | Installed repeat | Chunk fresh | Chunk repeat |
|---|---:|---:|---:|
| Launch to PNG creation (ms) | 1433 | 10062 | 1781 |
| Trace to detailed state (ms) | 2742 | 3238 | 3409 |
| Pack open + runtime (ms) | 3 + 252 | 4 + 252 | 3 + 278 |
| Detailed median / p95 / p99 (ms) | 10.38 / 17.04 / 23.23 | 11.33 / 18.56 / 26.53 | 11.05 / 19.21 / 27.43 |
| Worst crossing (ms) | 42.42 | 42.79 | 47.61 |
| Staged mesh bytes (GB) | 3.121 | 2.895 | 2.762 |
| Peak mesh slabs (MB) | 604 | 638 | 612 |
| Reused / new chunk draws | | 108 / 3257 | 53 / 3111 |
| Returns to temporary terrain | 1 | 0 | 1 |

#### Shared native terrain admission

Foreground publication, the connecting bridge, forward coverage and door
queues share one frame allowance in that order. The render graph attaches
nonblocking completion callbacks after submission. The limit is three
outstanding tracked submissions. CPU admission checks a 450 microsecond
allowance between meshes. The 4 MiB target has an exception for indivisible
meshes. **Both walks exceeded it on 15 frames**, peaking at 5,443,496 bytes.
The repeat recorded up to 97 microseconds in the admission loop and two
outstanding submissions at sampling time. This excludes scene setup, trees,
texture transfers and deferred render work.

| Measurement | Chunk repeat | Shared fresh | Shared repeat |
|---|---:|---:|---:|
| Launch to PNG creation (ms) | 1781 | 10218 | 1561 |
| Trace to detailed state (ms) | 3409 | 3393 | 3252 |
| Pack open + runtime (ms) | 3 + 278 | 3 + 251 | 3 + 240 |
| Detailed median / p95 / p99 (ms) | 11.05 / 19.21 / 27.43 | 10.86 / 18.95 / 26.11 | 11.11 / 18.77 / 25.61 |
| Worst crossing (ms) | 47.61 | 37.10 | 34.47 |
| Staged mesh bytes (GB) | 2.762 | 2.790 | 2.903 |
| Peak mesh slabs (MB) | 612 | 596 | 587 |
| Returns to temporary terrain | 1 | 0 | 0 |

Repeat staging volume and median frame time rose. Both runs retained detail
after the initial temporary surface. The crossing and frame budgets remain open.

#### Installed grades, travel prediction and native visibility

The compiler generated 109 fields for this pack, growing the installation
from 79,021,272 to 135,390,800 bytes. Every North Shore grade request used
its installed field. The sum of nine worker intervals went from 7,382 ms
on the installed repeat before grade compilation to 94 ms. These jobs
overlap other work. Lookahead now samples preparation latency and velocity.

| Measurement | Shared repeat | Grade fresh | Grade repeat | Camera culling |
|---|---:|---:|---:|---:|
| Launch to PNG creation (ms) | 1561 | 10441 | 1659 | 1566 |
| Trace to detailed state (ms) | 3252 | 2125 | 2071 | 1976 |
| Pack open + runtime (ms) | 3 + 240 | 3 + 255 | 3 + 255 | 3 + 233 |
| Detailed median / p95 / p99 (ms) | 11.11 / 18.77 / 25.61 | 10.75 / 18.13 / 26.51 | 10.59 / 18.04 / 26.36 | 11.25 / 20.18 / 29.54 |
| Worst crossing (ms) | 34.47 | 43.01 | 38.14 | 31.72 |
| Staged mesh bytes (GB) | 2.903 | 2.862 | 2.987 | 2.933 |
| Peak mesh slabs (MB) | 587 | 621 | 621 | 621 |
| Sampled peak process working set (GB) | | 2.925 | 2.419 | 2.456 |
| Returns to temporary terrain | 0 | 3 | 3 | 3 |

**All three walks regressed to three fallbacks.** The repeat accepted a tile
change at 1,511 ms after trace start. The validation readback after model
and terrain warmup arrived at 12,049 ms. This late probe does not timestamp
the first possible detailed frame. The first PNG still shows temporary art.
The fresh process spent 8,802 ms before tracing compared with 15 ms on repeat.

Append `--camera-culling` to enable depth and camera occlusion testing.
The runner requires a trace marker from the actual camera. An earlier run
that only requested camera culling was excluded because the map gate and
depth setting prevented activation. The confirmed run regressed frame
percentiles. This mode remains opt-in.

Append `--running` to hold the run button or `--reverse` to cross north
from Duluth and return three times. Running recorded 10.28 / 22.51 / 31.75 ms,
a worst crossing of 32.07 ms and eight fallbacks. The reversal fixture
returned to Duluth (64, 8) with 7.06 / 12.76 / 22.59 ms, a worst crossing
of 32.09 ms and zero fallbacks. It reused 369 draws and queued 301 new ones.

#### Earlier direction acquisition and parallel relief

The compact predictor now responds after one committed step and reacquires
a turn after two. Independent mountain corner rows share the conversion
pool, with ordered assembly before smoothing. On the repeat route the
fallback count fell from three to one, but p95 and staged bytes regressed.

| Measurement | Baseline | Previous | Repeat | Target |
|---|---:|---:|---:|---:|
| Trace to terrain state (ms) | 3478 | 2071 | 2039 | <500 from launch |
| Pack + runtime (ms) | 992 | 259 | 259 | <25 |
| Median / p95 / p99 (ms) | 10.70 / 17.24 / 22.82 | 10.59 / 18.04 / 26.36 | 11.50 / 19.85 / 29.05 | <5 / 8.33 / 12 |
| Worst crossing (ms) | 40.52 | 38.14 | 36.01 | <16.67 |
| Staged GB / peak mesh MB | 3.121 / 621 | 2.987 / 621 | 3.158 / 621 | |
| Peak working set (GB) | unavailable | 2.42 | 2.32 | |
| Returns to temporary terrain | 1 | 3 | 1 | 0 |

The fresh launch spent 8619 ms before tracing. Its p95 was 19.56 ms with
one fallback. The repeat controller changed tiles at 1565 ms and the
post-warmup GPU capture arrived at 12051 ms. Neither measures scanout.

#### Native opaque scenery upload domains

Opaque merges now keep the original leaves when merging would exceed the
terrain transfer allowance. The same triangles retain their collision
owner and materials. The fresh and repeat routes both recorded zero
terrain admissions above 4 MiB, down from 15 each. This measures only
the terrain ledger. Other Bevy assets and driver traffic are outside it.

| Measurement | Baseline | Previous | Repeat | Target |
|---|---:|---:|---:|---:|
| Trace to terrain state (ms) | 3478 | 2039 | 2046 | <500 from launch |
| Pack + runtime (ms) | 992 | 259 | 262 | <25 |
| Median / p95 / p99 (ms) | 10.70 / 17.24 / 22.82 | 11.50 / 19.85 / 29.05 | 11.21 / 18.34 / 25.42 | <5 / 8.33 / 12 |
| Worst crossing (ms) | 40.52 | 36.01 | 35.14 | <16.67 |
| Staged GB / peak mesh MB | 3.121 / 621 | 3.158 / 621 | 3.312 / 604 | |
| Peak working set (GB) | unavailable | 2.32 | 2.40 | |
| Returns to temporary terrain | 1 | 1 | 2 | 0 |

Repeat peak admission was 4,193,404 bytes. The admission CPU maximum was
111 microseconds. Total bytes and fallbacks regressed on repeat. The fresh
run had one fallback and a 34.13 ms worst crossing. An experimental probe
at model readiness still captured a flat atlas and was rejected. The
post-warmup image showed modeled buildings, trees, shadows and the player.
The repeat validation readback arrived at 13,571 ms from trace start.

#### Verified audio bindings and first connected coverage

The compact predictor considers a cardinal neighbor within 20 source cells
on initial outdoor entry. It checks the resolved owner at the predicted
point and uses facing to break ties. Movement takes over after one step.
The same build removed redundant on-disk audio programs, taking this
installation from 135,390,800 to 120,772,504 bytes. These changes were
measured together. The comparison cannot isolate their individual effects.

| Measurement | Baseline | Previous | Repeat | Target |
|---|---:|---:|---:|---:|
| Process to trace (ms) | 15 | 15 | 15 | |
| First temporary PNG (ms) | 2196 | 1707 | 1536 | excluded |
| Trace to terrain state (ms) | 3478 | 2046 | 2165 | excluded |
| Launch to validated warmup readback (ms) | unavailable | 13586 | 12303 | <500 to first detailed gameplay |
| Pack + runtime (ms) | 992 | 262 | 244 | <25 |
| Comparable median / p95 / p99 (ms) | 10.70 / 17.24 / 22.82 | 11.21 / 18.34 / 25.42 | 11.08 / 18.82 / 27.32 | <5 / 8.33 / 12 |
| Settled median / p95 / p99 (ms) | unavailable | unavailable | 11.45 / 19.03 / 27.32 | <5 / 8.33 / 12 |
| Worst crossing (ms) | 40.52 | 35.14 | 33.99 | <16.67 |
| Staged GB / peak mesh MB | 3.121 / 621 | 3.312 / 604 | 3.324 / 604 | |
| Peak working set (GB) | unavailable | 2.40 | 2.39 | |
| Returns to temporary terrain | 1 | 2 | 0 | 0 |

**Frame percentiles and staging volume regressed against baseline.**
The repeat walk reused 117 draws and queued 3600. This still builds whole
coverage windows. It falls short of retaining the overlapping 80 percent.
Mesh admission peaked at 217 microseconds and 4,192,774 bytes. This is
only part of streaming CPU time. All nine grade lookups hit the installation.
The controller first changed tiles at 1389 ms from trace start. No timing
here measures the first input visible on a physical display.

The fresh binary spent 8540 ms before trace initialization. Pack and
runtime took 248 ms. Settled frames measured 11.38 / 18.68 / 25.85 ms,
the worst crossing took 38.13 ms and no temporary terrain returned.
The validated image showed the modeled field. This deliberately late
capture is an upper bound on reaching detail in the image target.

Running still produced **eight fallbacks**, up from six in the opaque
merge build. Its settled median / p95 / p99 were 12.22 / 22.96 / 30.36 ms
with a worst crossing of 37.10 ms. Three out-and-back crossings returned
to Duluth with zero fallbacks, 357 reused draws, 404 new draws, settled
7.44 / 11.95 / 19.39 ms and a worst crossing of 28.90 ms. Neither fixture
exceeded the terrain ledger allowance.

#### CPU and GPU diagnostic controls

On the GEO3D002 build before adding installed ledges, the separate
`--gpu` walk reported the following medians and p95 values in ms.
Rows may overlap. None measures compositor or display latency.

| Interval | Median | p95 |
|---|---:|---:|
| CPU main schedule | 4.098 | 12.667 |
| CPU controller | 0.286 | 0.685 |
| CPU world publication | 0.043 | 0.102 |
| CPU compose preload | 10.007 | 19.629 |
| CPU render preparation | 4.175 | 7.013 |
| CPU render queue | 0.723 | 1.203 |
| GPU opaque pass | 4.792 | 6.714 |
| GPU SSAO | 0.445 | 0.861 |
| GPU prepass | 0.226 | 0.483 |
| GPU bloom | 0.110 | 0.236 |
| GPU SMAA | 0.105 | 0.147 |

The standalone Duluth camera visited 16 of 16 sectors. Frame intervals
were 6.64 / 11.89 / 14.09 ms with a 56.91 ms maximum. The process
peaked at 3.93 GB working set. This stationary control uses the normal
measurement pipeline policy without the asynchronous walk override.
The headless renderer logged a missing window shadow LOD origin and
empty mesh warnings. Physical display and shadow parity remain unverified.

#### Installed collision ledges

The compiler now writes the ordered jump edges for each connected outdoor
domain beside the grade. Each record holds start, end and descent as six
little-endian i32 coordinates. Import decodes and compares them against
authored collision. Live and speculative coverage share the eight most
recent edge sets. A changed placement or block revision misses the
installed record and falls back to collecting live collision. These
visual edges never grant movement permission.

| Measurement | Baseline | Previous | Repeat | Target |
|---|---:|---:|---:|---:|
| Launch to validated warmup readback (ms) | unavailable | 12303 | 12621 | <500 to first detailed gameplay |
| Trace to terrain state (ms) | 3478 | 2165 | 2728 | excluded |
| Pack + runtime (ms) | 992 | 244 | 229 | <25 |
| Comparable median / p95 / p99 (ms) | 10.70 / 17.24 / 22.82 | 11.08 / 18.82 / 27.32 | 11.42 / 18.69 / 24.59 | <5 / 8.33 / 12 |
| Settled median / p95 / p99 (ms) | unavailable | 11.45 / 19.03 / 27.32 | 11.74 / 18.88 / 24.01 | <5 / 8.33 / 12 |
| Worst crossing (ms) | 40.52 | 33.99 | 31.86 | <16.67 |
| Staged GB / peak mesh MB | 3.121 / 621 | 3.324 / 604 | 3.209 / 587 | |
| Peak working set (GB) | unavailable | 2.39 | 2.35 | |
| Returns to temporary terrain | 1 | 0 | 0 | 0 |

**The latest fresh run regressed to one fallback** on MnR11C00R02
from 10.51 to 11.70 seconds after trace start. Its pre-trace delay was
8776 ms and its worst crossing took 35.52 ms. Both walks used nine
installed ledge domains and nine installed grades. The new file measured
120,811,024 bytes. The repeat opened the index in 3.50 ms and built
the runtime in 225.95 ms. The controller first changed tiles at 1583 ms.
The temporary PNG at 1742 ms is excluded. Inspection of the validated
readback confirmed detailed terrain, models and shadows.

The repeat walk reused 175 draws and queued 3490. Admission peaked at
112 microseconds and 4,193,404 bytes with no over-budget terrain frames.
The median and staging volume are still worse than the instrumented
baseline. Each entry represents a single route, not a confidence interval.

With installed ledges the diagnostic preload median / p95 changed from
10.007 / 19.629 to 9.271 / 16.609 ms. P99 rose from 25.049 to 27.363 ms.
The main schedule measured 4.218 / 12.328 ms and CPU render preparation
4.266 / 7.932 ms. GPU opaque pass time rose to 4.912 / 6.984 ms.
The running fixture still had eight fallbacks. Its first GPU surface
receipt arrived unusually late at 10.695 seconds, shortening the measured
sample. Settled frames in that sample took 11.87 / 20.35 / 28.97 ms.
The full run's worst crossing was 37.45 ms.

#### Remaining acceptance gaps

The installed path is opt-in. It still materializes the gameplay graph.
The outdoor worker generates whole crops before identifying reusable draws.
A persistent static GPU scene, offline meshes and scenery, visibility-only
movement and a transfer budget across all renderer resources remain open.
No measurements establish zero synchronous walking reads, total GPU
memory, full GPU frame time, display presentation or the first visibly
reflected input. These runs do not cover save resume, cycling, doorways,
separate dense-town and forest controls, or a long memory soak. Apple
Silicon requires a separate device run and Metal profiling.

#### Native initialization and fallback controls

To isolate pack work, add `--example native_init` to the build command
above. Set `GEOTHITE_NATIVE_ROOT` from the compiler before either client.
Use the following to print worker completion times and five independent
runtime constructions in one process.

```powershell
$env:GEOTHITE_INIT_TIMING = '1'
target/release/examples/native_init.exe target/fixture.geo3d
Remove-Item Env:GEOTHITE_INIT_TIMING
```

Each full interval starts before `StreamingPack::open` and ends after
`into_runtime`. The index interval is included in the full interval.
These probes exclude graphics and destruction of the previous runtime.
Use separate processes for acceptance. The walk harness records fallback
map, tile, grid origin and time on each transition back to temporary
terrain. It also records held scenes separately. Inspect both measures.

#### Compact native script loading

GEO3D003 imports the gameplay compaction pass, preserving save identity
and removing the duplicate map-script index entries that client compaction
already removes. Native command records allocate instructions on first
use. The importer round-trips each script bank, including definitions with
nonstandard fields. NPC, animation, tileset, story and global script records
are decoded separately. Re-import from the verified external pack when
changing native schemas.

The first five-run probe constructed all 807 maps in 101.81, 105.96,
111.49, 114.73 and 100.48 ms. Median initialization was 105.96 ms
against the previous route's 229.45 ms and the 25 ms target. On the
first probe the remaining catalog took 92.51 ms from runtime start,
maps took 64.27 ms and audio took 38.53 ms. These intervals overlap.

#### Running coverage queue

Two older coverage requests can finish while a third advances. All
three share the existing terrain budget and the unchanged proof of
visible coverage. Sustained running can request up to 36 cells ahead.
The first run with these changes returned to temporary terrain twice
instead of eight times. The gaps lasted 3.37 and 9.64 seconds, so the
count alone understates the problem. The first surface readback arrived
late, 21.24 seconds into this fresh run. Peak working set was 4.89 GB.
The repeat walk and six-crossing reversal each had zero fallbacks and
zero held frames. The walk took 104.72 ms to initialize and recorded
10.84 / 19.34 / 26.38 ms, a 37.15 ms worst crossing and 3.69 GB staged.

#### Independent native gameplay catalogs

GEO3D004 keeps the authenticated FlatBuffers directory, binary artwork,
terrain and compact program records. It splits out trainer, world, species,
event and title data, using direct slice decoding of typed JSON for the
gameplay sections. The previous largest catalog dropped from 92.51 ms
to 18.79 ms in the first probe. Five full initialization measurements
were 65.31, 57.09, 60.65, 62.25 and 60.74 ms. The 60.74 ms median still
missed the 25 ms target. The 807 map modules were the last dependency,
finishing at 49 to 57 ms before the map snapshot pass. The installed
size grew from 114,177,700 to 120,155,876 bytes.

#### Connected boundary requests

When an entry connection is already being prepared, the first committed
step requests the following strip. Long running predictions divide the
lead between axes on a diagonal. Connections in front take priority over
the one just crossed throughout the existing 24-tile approach.

With GEO3D004, walking and reversals again recorded zero fallbacks.
Running had four returns lasting 3.12, 0.45, 0.46 and 0.74 seconds.
This is more returns than the preceding run, though less time in
temporary terrain. MnR11C00R02 became current at 6.43 seconds but the
grade worker only started at 7.95 seconds. Its actual work took 10.91 ms.

##### Windows allocation and scenery scheduling

The Windows 3D executable and allocation-counting fixture now use
mimalloc. Five full opens of GEO3D004 in one process took 41.41, 34.56,
36.16, 37.40 and 37.10 ms. Separate route processes took 43.55, 44.76
and 45.06 ms for open plus runtime. With cached terrace classifications
and a separate actor queue, walking returned to progressive terrain once,
running three times and reversing zero times. The first two running gaps
began on the entry row of a new map. All three runs had zero held scenes
and stayed under the 4 MiB frame admission cap.

##### Map and grade deadlines

GEO3D005 split music and global definitions, assigned the largest maps
first and avoided repeating client compaction. Five opens took 35.84,
26.81, 26.41, 24.41 and 26.52 ms. The three fresh route launches still
needed 38.66, 37.35 and 36.62 ms. The independent elevation worker kept
all ten running-route queue waits below 3.3 ms. Walking had one fallback,
running three and reversal zero. No scenes were held. Both through routes
fell back at MnR11C00R01 (43, 47). In the running trace the stream
submitted an origin of (44, -80) in the departing map at 11.22 s before
switching to the receiving map at 11.26 s.

##### Binary gameplay indices

GEO3D006 stores typed text, control, flag, object and map-event indices
and blocks in field order. The compiler checks binary round trips against
validated source data. The loader verifies section hashes before decoding
and builds the map snapshots alongside the gameplay records. A first
attempt used the art namespace and failed to open. The corrected loader
resolved the required sections directly in the same installation.

The five full intervals were 29.31, 22.07, 22.91, 22.49 and 20.55 ms.
Fresh walking, running and reversal processes took 29.65, 28.57 and
28.87 ms. Preparing connected terrain in the receiving map's coordinate
system removed the fallback on entry to MnR11C00R01. Walking and
reversals saw zero returns. Running had three short returns totaling
about 0.31 s. None of these runs held a scene or exceeded the frame
admission limit.

##### Current Windows results for GEO3D007

Regenerate the installed file from the external pack with compile_native
and use the new trusted root. The reader separates title phases, tilesets,
story and character records. The renderer prepares connected coverage in
the receiving map, checks for duplicate border work, and keeps the 16-cell
stride. The 80-cell source atlas now snaps every four cells. Resident
meshes can use 24 cells of the same combined 28-cell movement budget.

Measured at e75bd5981 on Windows, Ryzen 9 9950X and RX 7900 XTX, Vulkan
High at 2560 by 1600, using the isolated native 3D North Shore fixture.
The full interval includes opening, verification and runtime construction.
Each row starts a fresh client. Fallback counts begin after detailed terrain
first appears. The startup surface is separate from the detailed 3D scene.

| Route | Full pack ms | Returns to temporary terrain | Held frames | Frames above 4 MiB |
| --- | ---: | ---: | ---: | ---: |
| Walk | 28.48 | 0 | 0 | 0 |
| Run | 28.47 | 0 | 0 | 0 |
| Reverse | 28.52 | 0 | 0 | 0 |
| Repeat run | 27.98 | 2 | 0 | 0 |

The second run lost coverage for about 360 ms on MnR11C00R02 at (37, 47)
and 100 ms on MnR11C00R01 at (39, 14). A wider request stride and later
corner prediction experiments increased gaps and were discarded.
The full five-load probe recorded 29.36, 23.47, 22.89, 20.85 and 20.07 ms
for 807 maps. Its 22.89 ms median includes four loads in a warmed process.
Fresh launches still exceed 25 ms and running still lacks reliable coverage.
There are no Apple Silicon measurements for this revision.

### Minnesota native walking benchmark on Windows

Native Minnesota 3D reads presentation assets from the verified pack in memory.
At startup the native GPU client can show the live map texture and actor
sprites until the first detailed scene is ready. A worker solves large
elevation grids. The atlas stays beneath the first mesh while the GPU
specializes its shaders. Trees continue streaming in camera order.

Once the detailed camera is active, a terrain miss never selects the startup
surface again. The camera follows the player across compatible resident
terrain. If movement exhausts that coverage, the renderer holds the previous
3D scene, including its actors and footing heights, until compatible terrain
is available. Doorway fades wait for the destination during a hold.

In a loading trace, `presentation.frame` reports `progressive` while that
first surface is active. Use `terrain_map` and `scene_held` to distinguish
movement on the destination from a retained view of the previous map.
Keep the time to full detail separate from time to the first playable view.

The native Minnesota outdoor window spans 80 x 80 source tiles. The host
reuses its snapped origin until the camera moves 8 source tiles. The
renderer may retain another 20 tiles of compatible geometry. During travel
the stream worker starts with a 16-cell lead. It samples travel over 200 ms
intervals and smooths observed preparation latency. At each new direction
sample the product of speed and latency plus a six-cell reserve sets the
lead, clamped to 16 through 20 cells within the coverage margin. The stream tracks movement over four steps to avoid
retargeting for a single sidestep. Prepared destination tiles can supply
static art when the ordered map placements, blocks, art keys, time and
seasonal overrides still match. Only the 3D atlas is
rebuilt on ordinary outdoor movement. Returning to classic forces the LCD
to refresh. At shallow angles the distant terrain ends sooner than with
the previous 152 x 152 window. Adaptive mode reduces distant ground
samples and decorative turf. Encounter grass keeps the same roots, tips
and height, with fewer faces on distant leaves. Set
`CRYSTAL_SCENERY_FULL_DETAIL=1` to disable these mesh reductions.

The following two isolated cases exercise initial load and a connected crossing
using the production asynchronous pipeline policy. Run from the checkout in
PowerShell with an external Minnesota pack. Use fresh ignored output paths
each time and delete the outputs after comparison.

```powershell
$env:CARGO_INCREMENTAL = '0'
$env:CARGO_PROFILE_RELEASE_LTO = 'off'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '64'
$env:CARGO_PROFILE_RELEASE_OPT_LEVEL = '2'
cargo build --locked --release -p crystal-bevy --features performance-audit --example new_bark_3d
$env:WGPU_BACKEND = 'vulkan'
$env:CRYSTAL_RENDER_QUALITY = 'high'
$env:CRYSTAL_RENDER_TEST_HEADLESS = '1'
$env:CRYSTAL_RENDER_TEST_CAPTURE_TARGET = 'image'
$env:CRYSTAL_MEASURE_3D_VALIDATION = 'on'
$env:CRYSTAL_RENDER_TEST_UPDATE_POLICY = 'focused'
$env:CRYSTAL_RENDER_TEST_WALK_INPUT = 'synthetic'
$env:CRYSTAL_RENDER_TEST_WALK_STEPS = '1'
$env:CRYSTAL_RENDER_TEST_ASYNC_WALK_PIPELINES = '1'
$env:CRYSTAL_TRACE_PIPELINE_INVENTORY = '1'
$env:CRYSTAL_LOADING_TRACE_PREFIX = 'pack.,region.,world.,frame.,presentation.,terrain.,renderer.,render.frame,render.pipeline_inventory'
$client = 'target/release/examples/new_bark_3d.exe'
$pack = 'content-packs/minnesota-headwaters-v01.crystalpack'
$env:CRYSTAL_LOADING_TRACE = "$PWD/target/winona.json"
& $client $pack --map MnWinona --hour 12 --date 2026-07-15 --size 2560x1600 --measure target/winona --seconds 6 --walk RRRRRRRRRRRR
$env:CRYSTAL_LOADING_TRACE = "$PWD/target/crossing.json"
& $client $pack --map MnR01C00R00 --x 61 --y 24 --orbit 0 --hour 12 --date 2026-07-15 --size 2560x1600 --measure target/crossing --seconds 6 --walk RRRRRRRR
```

To measure the first visible field and walk during streaming, keep the
PowerShell settings above and run the North Shore fixture. It starts on
Duluth's north road, routes around occupied tiles through six map crossings
and ends at Grand Marais (4, 9).
Only this disposable location session marks the route trainers as defeated
and suppresses wild battles. It accepts no player save.

```powershell
$env:CRYSTAL_MEASURE_PROGRESSIVE = '1'
$env:CRYSTAL_LOADING_TRACE_PREFIX = 'startup.,movement.,pack.,region.,world.,frame.main,frame.controller,frame.field_setup,frame.project_field,frame.visual_source_scan,frame.compose_field,frame.sync_3d,presentation.frame,render.frame,render.pipeline_inventory'
$env:CRYSTAL_LOADING_TRACE = "$PWD/target/north-shore.json"
& $client $pack --map MnDuluth --x 64 --y 8 --orbit 0 --hour 12 --date 2026-07-15 --size 2560x1600 --measure target/north-shore --seconds 6 --walk north-shore
```

The progressive run sends arrows once the field is active. It extends the
timing interval until the walk settles. Inspect `first-surface.png` alongside
`startup.first_surface`, the first GPU readback passing a color-diversity
threshold. The trace starts in the executable and excludes OS launch.
Use `walk.movement.csv` to check the controller positions and frame times.
The GPU probe adds readback overhead. PNG encoding and warmup validation
run on the I/O pool. Inspect the images because color count alone cannot
prove that all the terrain and actors are visible.

Report the median, p95 and p99 of the CSV `frame_ms` column, including
startup samples, plus the worst gap after first draw. For each consecutive
pair of `presentation.frame` events with different maps, subtract their
trace timestamps and divide by 1000 for milliseconds. These are CPU
presentation intervals. They do not measure monitor scanout. Count
`movement.sample` events with `progressive=false` separately. They include
shader warmup and do not guarantee that all scenery is visible. Compare a
fresh executable launch and a second launch of that same executable.

#### What belongs on the loading path

The North Shore benchmark uses the native client's `StreamingPack::open`
and `into_runtime`. For packs from 8 through 128 MiB on machines with
at least four available cores, the loader tries to reserve a temporary
buffer for the complete file. It computes the save digest and decodes the
same bytes concurrently. This costs up to one pack of additional memory
during startup. Larger packs retain bounded reads. The file index is
prepared alongside pack verification. Indexed reads check the bytes on
disk because a loose pack can change while the client is running.

`pack.verify` measures the whole open, including reading, decoding and
waiting for the index. `pack.identity_hash` includes serializing the decoded
content again. The digest used for saves covers the original framed bytes.
On native machines with at least four available cores, asset payloads
totaling 1 through 16 MiB are encoded concurrently with the game data.
The temporary buffer holds up to two bytes per payload byte plus asset
names and CBOR headers. The identity writer consumes those sections in
the original tuple order. These identities have different inputs. Replacing one with the other
would change which saves the client recognizes.

The exporter checks the complete standard script catalog. During play,
map callbacks look up individual scripts and skip assembling numeric
constants for unconditional branches, returns and literal boolean tests.

The native installation path above performs full verification during import.
Its independently supplied directory digest binds each extent to its content.
Keep loose packs on the verification path.

#### PC baseline before overlapping asset encoding and terrain preparation changes

These measurements predate the specialized native asset reader, parallel
identity encoding, elevation validation cache and single-pass scenery
classification. The next section reports the revised paths on this fixture.

Two instrumented runs used the Ryzen 9 9950X and Radeon RX 7900 XTX with
Vulkan, high quality and a 2560 x 1600 offscreen target. Both reached
Grand Marais (4, 9) with zero held scenes, no fade and no dropped trace
events. These are local observations, not timing guarantees.

| Metric | Fresh executable | Repeat |
| --- | ---: | ---: |
| Process launch to first surface PNG | 10.980 s | 2.714 s |
| Trace start to first GPU readback | 2.552 s | 2.589 s |
| Trace start to first detailed terrain state | 4.304 s | 4.296 s |
| Movement median / p95 / p99 (ms) | 5.45 / 15.05 / 24.47 | 5.95 / 16.09 / 24.05 |
| Six crossings in order (ms) | 22.7 / 37.8 / 41.0 / 38.2 / 37.6 / 25.5 | 18.4 / 17.7 / 32.0 / 41.7 / 40.1 / 33.1 |
| Movement samples outside progressive mode | 2450 / 5737 | 2451 / 5503 |

The largest CSV sample was 765 ms during startup. The worst presentation
interval after first readback was 54 ms. The controller accounted for
2.6 ms at the Grand Marais crossing on the repeat run, down from 29 ms
in the preceding instrumented walk. The loader also changed between
those walks. Neither launch nor crossings meet the latency targets.

On repeat, pack open took 995 ms, including 368 ms of CBOR decoding,
47 ms of frame checksum and 508 ms of content identity computation.
Indexing finished before verification. Runtime construction added 171 ms.

Summing the intervals between consecutive movement samples by the earlier
sample's state gives 26.6 and 27.1 seconds outside progressive mode.
The temporary surface still appears for 14.8 and 14.3 seconds and can show
its far edge. Frame counts understate time in detailed terrain because
those frames take longer to render.

#### PC results after the asset and terrain changes

One fresh executable launch and three subsequent runs used the hardware
and offscreen settings above, Vulkan driver 26.12.1 and the 66,908,374-byte
Minnesota pack. The release build used opt-level 2, 64 codegen units and
LTO off. All four synthetic walks reached Grand Marais (4, 9) with no
dropped trace events, held scenes or fades. Fresh means the first run
after compilation. The OS file cache was left intact.

| Metric | Fresh | Repeat 1 | Repeat 2 | Repeat 3 |
|---|---:|---:|---:|---:|
| Launch to first surface PNG (s) | 10.859 | 2.399 | 2.377 | 2.420 |
| Trace to first readback (s) | 2.271 | 2.277 | 2.259 | 2.293 |
| Trace to first detailed state (s) | 3.938 | 3.981 | 3.960 | 3.952 |
| Pack open (ms) | 843.5 | 847.1 | 803.3 | 814.0 |
| CBOR decode (ms) | 401.0 | 410.1 | 362.4 | 375.5 |
| Content identity (ms) | 321.4 | 321.2 | 321.3 | 321.2 |
| All samples median / p95 / p99 (ms) | 5.42 / 16.44 / 22.35 | 4.79 / 13.77 / 20.65 | 5.82 / 14.46 / 22.13 | 5.79 / 14.18 / 21.51 |
| Detailed state median / p95 / p99 after readback (ms) | 10.12 / 18.95 / 24.42 | 9.31 / 16.42 / 23.96 | 9.68 / 16.67 / 24.45 | 9.70 / 16.43 / 24.44 |
| Worst presentation interval after readback (ms) | 40.5 | 41.9 | 44.1 | 46.0 |
| Intervals over 16.7 / 25 / 50 ms after readback | 303 / 50 / 0 | 186 / 39 / 0 | 223 / 42 / 0 | 196 / 38 / 0 |
| Time on progressive terrain (s) | 15.09 | 15.71 | 14.07 | 14.79 |
| Returns to progressive terrain | 12 | 10 | 11 | 11 |
| Longest return (s) | 2.95 | 3.29 | 2.64 | 2.71 |

| Crossing into destination (ms) | Fresh | Repeat 1 | Repeat 2 | Repeat 3 |
|---|---:|---:|---:|---:|
| MnR11C00R03 | 15.2 | 14.7 | 18.8 | 23.0 |
| MnR11C00R02 | 17.9 | 18.1 | 21.7 | 17.9 |
| MnR11C00R01 | 20.1 | 22.4 | 19.9 | 22.7 |
| MnR11C00R00 | 27.4 | 31.7 | 34.6 | 30.5 |
| MnR11C01R00 | 27.8 | 22.9 | 22.8 | 25.7 |
| MnGrandMarais | 29.6 | 29.6 | 28.9 | 28.4 |

The longest fallback on every walk occurred in MnR11C00R03. The fourth
crossing had the slowest median across the repeats. These are separate
problems. A fallback can last seconds while frames continue arriving.
The repeat median time in progressive mode increased from the prior
single repeat of 14.26 s to 14.79 s. The runs do not establish a speedup
in CBOR decoding or continuous availability of detailed terrain.

#### PC results with continuous terrain streaming

The same high-quality offscreen Duluth to Grand Marais fixture ran once
after compilation and three more times with extra terrain admission,
rejection and elevation trace events enabled. All four runs reached
MnGrandMarais (4, 9) without dropped events, held scenes or fades.
A return means a detailed movement sample followed by a progressive
sample. The initial temporary surface is counted in progressive time.

| Metric | Fresh | Repeat 1 | Repeat 2 | Repeat 3 |
|---|---:|---:|---:|---:|
| Launch to first surface PNG (s) | 11.239 | 2.418 | 2.309 | 2.441 |
| Trace to first readback (s) | 2.337 | 2.288 | 2.181 | 2.308 |
| Trace to first detailed state (s) | 3.970 | 3.944 | 3.873 | 3.979 |
| Pack open (ms) | 812.0 | 813.6 | 821.6 | 837.4 |
| Time on progressive terrain (s) | 2.55 | 2.56 | 2.50 | 2.58 |
| Returns to progressive terrain | 0 | 0 | 0 | 0 |
| Detailed state median / p95 / p99 after readback (ms) | 11.60 / 19.51 / 25.75 | 12.21 / 19.82 / 26.88 | 11.83 / 19.70 / 25.64 | 11.55 / 20.65 / 26.35 |
| Worst presentation interval after readback (ms) | 47.7 | 51.6 | 48.3 | 46.9 |
| Intervals over 16.7 / 25 / 50 ms after readback | 439 / 91 / 0 | 471 / 88 / 2 | 465 / 78 / 0 | 497 / 96 / 0 |

| Crossing into destination (ms) | Fresh | Repeat 1 | Repeat 2 | Repeat 3 |
|---|---:|---:|---:|---:|
| MnR11C00R03 | 24.5 | 21.2 | 19.0 | 22.7 |
| MnR11C00R02 | 29.0 | 34.4 | 33.1 | 29.3 |
| MnR11C00R01 | 30.3 | 30.3 | 30.9 | 27.2 |
| MnR11C00R00 | 39.2 | 41.9 | 45.7 | 34.8 |
| MnR11C01R00 | 23.7 | 22.7 | 23.3 | 21.5 |
| MnGrandMarais | 33.0 | 32.1 | 30.0 | 31.5 |

The repeat median time on temporary terrain fell from 14.79 s to 2.56 s.
The detailed frame p95 rose from 16.43 ms to 19.82 ms. Every crossing
exceeded 16.7 ms. The route retained detail once it arrived, but startup
and frame timing still miss the targets. These measurements include
instrumentation and do not establish display latency or Mac performance.

Unset `CRYSTAL_MEASURE_PROGRESSIVE` for ordinary post-warmup timing.

Measure launch through creation of `validated-warmup.png` separately from
the initial `region.build_source` span. Compare the maximum difference between
adjacent `seconds` in `render-timing.csv` and check `presentation.frame` for
the destination terrain and released scene hold. A changed map name alone
can still mean the camera is waiting on the previous scene. The headless
update times and queue callbacks do not measure display presentation.

For the prepared local client, `just play-3d` starts `PlayersHouse2F` in 3D and
skips the intro; `just trace-3d` records `.local/loading-trace.json`. A trace can
also be collected with the source-built native example:

```sh
CARGO_TARGET_DIR=target/desktop-3d-loading cargo build --locked -p crystal-bevy --features location-tester --example new_bark_3d
CRYSTAL_LOADING_TRACE="$PWD/.local/loading-trace.json" \
  ./target/desktop-3d-loading/debug/examples/new_bark_3d \
  content-packs/core-modular.browser.crystalpack --map PlayersHouse2F --x 3 --y 3
```

The local compact pack is compatible with this native renderer. The current
browser verification uses the `web-release` profile, the
`wasm32-unknown-unknown` target, full-detail scenery, and the production renderer
with `location-tester`, `fullscreen-scaling`, and both worker feature hooks.
Packaging requires wasm-bindgen CLI 0.2.129; `WASM_BINDGEN` selects its executable.
`tools/new-bark-3d-web.sh` now packages separate WebGPU and WebGL builds by
default. Set `CRYSTAL_WEBGPU=0` to build only WebGL. Bevy selects WebGL uniform
padding and texture views at compile time, so a dual-feature binary cannot
serve as its own WebGL fallback. The loader selects an available adapter;
`renderer=webgl` forces the legacy bundle. The modern bundle also probes its
adapter in Rust before renderer construction. GPU shader normalization remains
in Rust; `gpu-shaders.js` only forwards browser shader descriptors.

The helper defaults to the `wasm-dev` iteration profile and one Cargo build
job. Set `CRYSTAL_WEB_PROFILE=web-release` for the profile used in the current
worker verification. Enabled workers require full-detail scenery; the helper
includes it in both main backends and worker builds. It strips the debugging
name section from generated Wasm. A historical Azalea release experiment took
32.20 seconds to finish terrain versus 32.88 seconds for its iteration baseline;
that result was not accepted as a loading-time improvement.

Branch and twig generation now compute each ring's repeated normal and pigment
once per limb. A control against the original production functions verifies
identical position, normal, color and UV bits and indices for 512 branches and
512 twigs. Whole-scene loading improvement from this change remains unverified.
The terrain-finishing waterfall also separates bank approaches, rock geometry,
cave crowns and palette, shore ecology, terraces and authored landmarks.

Johto pine visibility bounds now follow the generator's fitted crown margin
instead of extending two whole plot widths past each edge. They retain the
understory extent and extra bank-lip room; source geometry and the shadow-volume
test are unchanged. An independent production-source control checks containment of
287,400,744 vertices across 9,216 groves and both families, including narrow
plots and a bank-lip displacement control. The browser prepares 441 groves
instead of 513 and reaches the same final resident count of 405. Full readiness
still takes 30.43 seconds. One house exit/return cycle passes with no graphics
errors and byte-identical matching 2D captures; playable loading remains
unaccepted.

Rock-cap restoration now indexes triangle centroids by source cell instead of
filtering the complete scene's indices for every restored corner. It retains
the original strict height and cell-boundary tests, processes appended cap and
wall triangles in the same order, and releases the temporary index afterward.
All eight rock-contact regressions pass, including whole-mesh comparisons with
the original full scan. The browser full-scene measurement improves from
30.43 to 27.30 seconds, with no graphics errors or lost trace events. Rock
sculpting drops from 1.20 to 0.90 seconds. Loading remains unaccepted: the
worst first-frame work still blocks for 4.59 seconds.

Grove collision surfaces now retain exact positions and indices and construct
their triangle BVH only when a ray reaches the actual source bounds. The bounds
test only rejects distant rays; a nearby ray always uses the original triangle
intersection code, including concave openings. Construction releases the
temporary source buffers and reuses the resulting immutable tree. Ordinary
authored wall surfaces keep their eager construction. All 27 occluder regressions
and three shared-grove cache/retirement regressions pass, with zero ignored.
Before the instancing redesign, the WebGPU full-scene test reached readiness in 21.90 seconds versus 27.30
seconds for eager collision preparation. It builds 10 BVHs instead of 449.
Three house exit/return cycles pass with no graphics errors or device loss;
matching 2D captures remain byte-identical. Wasm capacity peaks at 1.63 GiB,
versus 1.83 GiB in the older three-cycle reference (different compiled profile).
The forest capture has a visible color difference from the prior build, so 3D
visual acceptance remains open. A same-binary `loading-collision=eager` control
and fade-count traces were added to distinguish algorithm effects from
changes between compiled assets. The later tree redesign requires fresh moving-scene
verification. Loading and publication remain unaccepted.

Append `loading-trace=on` to the browser URL. The generated bindings expose
`crystal_loading_trace_read()` for Chrome trace JSON and, in location-test builds,
`crystal_loading_memory_read()` for live/peak Rust allocations. That export and
the counting allocator require the explicit `allocation-tester` feature (or
`CRYSTAL_ALLOCATIONS=1` with the packaging script); ordinary previews omit it so
allocation counters do not distort performance. Trace spans cover
pack fetch/verification, artwork installation, regional preparation/publication,
tree prototype preparation, instance reuse/upload and every render frame's preparation, queue,
sort and submission stages. Captures are bounded at 131,072 events and expose
`droppedEvents`; a complete verification capture requires zero drops.
CPU render/submission spans are not GPU timestamps or displayed FPS.
The outer `render.submit` span includes Bevy's whole render system, including
graph execution, final readback submission and presentation. Nested
`render.graph_begin`, `render.graph_encode`, `render.graph_submit` and
`render.graph_finish` spans distinguish the public render-graph schedule stages.
They are CPU envelopes inside `render.graph` and `render.submit`; do not add
their durations to either parent or interpret them as GPU execution time.
Graph boundaries require tracing enabled before app creation (`loading-trace=on`
or `CRYSTAL_LOADING_TRACE`). Their diagnostic ordering barriers are absent from
ordinary play; trace timings therefore include that diagnostic overhead.
Snapshots also include unfinished spans with `inProgress: true` and their
elapsed duration. Completion replaces that live span with its final event,
so a stalled regional operation remains visible before it finishes.

Allocation-test builds also accept `allocation-stacks=on`. They capture one
browser stack per large allocation layout, bounded to 64 layouts. For named
Wasm functions, build the final diagnostic binary with `cargo rustc` and
`-- -C strip=none`, then package with wasm-bindgen `--keep-debug`. This larger
artifact is for diagnosis; ordinary builds omit the counting allocator and
stack bridge. The browser harness checks actual WebGPU device loss,
uncaptured validation errors and shader compilation errors as well as WebGL
context loss.

The local `offset-allocator` 0.2.0 patch initializes node records on demand.
It retains the upstream allocation limit and freelist ordering rather than
reserving 128K records for every mesh slab. Upstream tests and a differential
run of 635,326 operations cover fragmentation, resets and metadata exhaustion.

Merged opaque objects keep their exact transparency-sorting meshes deferred
until the object first fades. Hidden sorting meshes no longer upload alongside
every opaque object. Fade activation publishes the original meshes before
render extraction, and later fades reuse them. The WebKit WebGL regression
passed three full-detail exit/reentry, movement and menu cycles with zero
context losses and pixel-identical returned 2D captures. Chromium WebGL and
the published port-3003 WebKit build also passed a cycle. To exercise that
backend, add `renderer=webgl` to the URL below and use `webkit` as the engine.

The source-built verification command is:

```sh
BROWSER_HEADLESS=0 node tools/browser-house-memory.mjs \
  'http://127.0.0.1:3003/?preview=house-door&multiplayer=off&loading-trace=on' \
  .local/house-memory.json chromium 3
```

Headed Chromium is necessary for hardware WebGPU measurements on this Mac;
the latest headless trial selected software WebGL. The command verifies gameplay,
full detail, actual rendering errors and context loss, and reports memory without
an arbitrary pass/fail budget. Three WebGPU cycles completed without shader
errors/context loss. Live allocations settle after later returns while the
non-shrinking WASM heap remains larger. Native paired captures can use
`CRYSTAL_RENDER_TEST_HEADLESS=1 CRYSTAL_RENDER_TEST_CAPTURE_TARGET=image`
without creating an OS window or changing focus, including when the desktop is
locked. Native one-shot screenshots default to this offscreen mode. Automated
checks must use it; visible/live review requires an explicit user request.

The Chromium 156 buffer-retirement regression completed three full-detail
exit/reentry, movement and menu cycles without renderer errors or context loss,
and its 2D capture is pixel-identical. Tracked GPU-buffer peak fell from about
1,562 to 860 MiB compared with the preceding run. An additional ten-second idle
check settled indoor mesh slabs at 47.6 MiB. To include that ownership check, add `BROWSER_SETTLE_MS=10000` to the
command above. Reports include per-buffer labels and a final return to 2D.
These storage counts exclude driver overhead and are not whole-process memory.
