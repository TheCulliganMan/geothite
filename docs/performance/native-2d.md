# Native 2D memory capture

Use 64-bit CPython 3.11+ on Windows with EX2 process counters. Use an
existing release client built with the Cargo desktop-2d alias and its exact
external pack. Record revision, profile, features, adapter, window dimensions,
refresh rate and power mode. Keep receipts under ignored target/. Never supply
a player save. The sampler terminates its own client after the requested duration.

An existing uninstrumented client supports the process counters. For paired
frame captures use the same release environment on both revisions.
Commit `5cf781f4` adds instrumentation to `e3a3b0a3`. Keep the current
sampler outside the checkout when switching revisions. Generate fixtures with
the revised client once and use the same two files for both runs. The existing performance-audit
feature pulls in voxel-view through location-tester, so exclude it here.

```powershell
New-Item -ItemType Directory -Force target/perf | Out-Null
$env:CARGO_INCREMENTAL = '0'
cargo desktop-2d --release --features native-2d-profile -j 6 --config profile.release.package.crystal-bevy.codegen-units=16 --config profile.release.package.crystal-runtime.codegen-units=16
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$client = (Resolve-Path "$target/release/crystal-bevy.exe").Path
$pack = 'content-packs/headwaters.crystalpack'
if (!(Test-Path target/perf/fixtures)) {
    $env:GEOTHITE_2D_FIXTURES = "$PWD/target/perf/fixtures"
    $env:GEOTHITE_2D_TRACE = "$PWD/target/perf/fixture.frames"
    try { & $client --pack $pack | Out-Null }
    finally { Remove-Item Env:GEOTHITE_2D_FIXTURES, Env:GEOTHITE_2D_TRACE }
}
$variant = 'after'
py -3.12 tools/native_2d_memory.py $client $pack "target/perf/$variant-title.csv" --seconds 50 > "target/perf/$variant-title.json"
py -3.12 tools/native_2d_memory.py $client $pack "target/perf/$variant-battle.csv" --fixture target/perf/fixtures/battle.crystalsave --seconds 20 > "target/perf/$variant-battle.json"
py -3.12 tools/native_2d_memory.py $client $pack "target/perf/$variant-warp.csv" --fixture target/perf/fixtures/warp.crystalsave --warp --seconds 20 > "target/perf/$variant-warp.json"
```

Substitute the external pack path and use the existing Cargo target directory
(default `target`). For the first capture, create a fresh fixture directory.
The fixture generator starts a seeded link battle and also writes a separate
field save one step south of the Duluth Hill House entrance. The warp run
sends Up only to the client PID's Northstar window. The title and battle runs
send no input. Reject runs with an unexpected scene or an unsettled final
five seconds. Use fresh filenames per run. Separate filesystem-cold trials
from subsequent process launches. Hashing after exit warms file caches.

Private bytes measure private commit. Private working set counts resident
private pages. Total working set also includes shared pages. Do not add these
figures. The WDDM counters sum dedicated and shared usage separately across
adapters for the child PID at half-second intervals. Missing GPU counters
remain null. Shared GPU memory can overlap process and system accounting.
Samples taken about every 20 ms can miss transient peaks. The last
five seconds give a retention estimate. Compare only the client PID, separately
recording launcher, GPU dedicated/shared usage and system memory pressure.
Keep development, voxel-enabled and debug builds separate.

The optional .frames file starts with Unix nanoseconds, then records monotonic
nanoseconds since that origin. Stage edges and scene changes in the summary
are milliseconds since the sampler requested process creation. The first
title entry measures title state at the Bevy Last schedule. Check the map
change against the expected destination. Every 60th frame includes the sum
of CPU image data lengths. Zeros between samples are placeholders. This
excludes texture memory on the GPU, allocation slack and non-Bevy caches.
CPU seconds include kernel and user time across threads. One average busy
core over the final five seconds gives a value of 1.

The reported percentiles use nearest ranks of Last-to-Last intervals in
the final five seconds. They include tracing overhead and any frame cap.
Use a synchronized presentation trace for the same PID to measure launch
to first visible title and p50/p95/p99 intervals between presents per scene.
Keep the transition window separate from idle frames. Memory samples cannot
measure frame pacing or identify a visible title.

When Windows returns NoDevice, traced profiling builds retain synthesis,
decode, source queues and deadlines using idle Rodio sinks. This excludes
device output and mixing costs. Ordinary builds keep the device requirement.

## Windows results, 2026-12-20

One fresh process per scene and revision, 1280×800, release optimizations,
Headwaters desktop pack (66,908,374 bytes, SHA256
`0551402e233a6e4ceeb2851395b7ee40c3a519395c99f7c6c1cf197e6d4b92b0`).
The client was launched directly. Launcher, debug and voxel processes were
excluded. Windows reported NoDevice for both builds. The filesystem cache
was left intact. This measures process cold start with a warm pack cache.
The uninstrumented shipping binary stopped at audio initialization and its
error dialog is excluded. The PC had Radeon RX 7900 XTX and integrated
Radeon adapters. Measurements include the graphics driver's process costs.

The tables compare `5cf781f4` with `986966fd`. Memory entries give sampled
peak / final five-second median in MiB. The field run starts outdoors, enters
MnDuluthHillHouse and ends indoors. The battle uses Birchit and Kindlit.

| Scene | Private working set before | After | Private commit before | After |
|---|---:|---:|---:|---:|
| Title | 951 / 939 | 598 / 591 | 1193 / 1192 | 809 / 804 |
| Duluth | 1297 / 1070 | 670 / 646 | 1779 / 1552 | 911 / 889 |
| Battle | 1297 / 1060 | 654 / 619 | 1779 / 1543 | 879 / 834 |

| Scene | First update, seconds before → after | p50 / p95 / p99 ms before | After | Mean busy cores before → after |
|---|---:|---:|---:|---:|
| Title launch | 6.95 → 2.63 | 0.738 / 1.110 / 1.318 | 0.710 / 0.882 / 1.046 | 2.24 → 2.23 |
| Duluth | 5.99 → 2.36 | 0.717 / 0.853 / 1.000 | 0.715 / 0.837 / 0.968 | 2.48 → 2.33 |
| Battle | 6.08 → 1.97 | 0.740 / 1.334 / 4.012 | 0.726 / 1.274 / 3.750 | 2.26 → 2.18 |

The intro still ran for 34.5 seconds. First title state arrived at 41.46 s
and 37.13 s. Up to the first indoor viewport took 222 ms and 217 ms.
The two house window captures matched byte for byte. Small interval changes
are subject to scheduling and driver noise. The window ran over 1,000 Bevy
updates per second on this host despite AutoVsync. These intervals cannot
establish display FPS or input-to-photon latency.

### Where the memory went

1. CBOR decoding raised baseline title private commit from about 67 to 426
   MiB. The original archive is discarded after save identity calculation.
   The renderer and session used to deep-copy game data, audio and files
   when cloning the runtime. Sharing these immutable fields and serving the
   verified files from memory in standalone 2D reduced title mount time from
   3,908 to 0.84 ms and shell initialization from 212 to 0.37 ms. At the
   intermediate revision `0c5e6b7b`, battle peak private working set was
   963 MiB. The live session, saves and mutable battle state remain separate.
2. The intermediate battle retained 3,806 Bevy images with only 8.37 MB
   of CPU pixels, yet WDDM reported 448 MiB dedicated and 177 MiB shared
   GPU usage. Keeping source tiles and animation frames in the main world
   avoids separate GPU textures for CPU compositor inputs. The viewport and
   the directly drawn Headbutt tile still upload. The same image count and
   pixel lengths now cost 190 MiB dedicated and 105 MiB shared in battle.
   Duluth fell from 449 / 177 to 190 / 104 MiB. Title stayed near 190 / 105.
3. The decoded dataset, map snapshots, static catalogs and driver allocations
   remain substantial. Windows figures exceed the 256 MiB stretch target.
   No ARM64 or physical Pi result is implied.

## Second pass, revision a687fe5e

A one-off Rust allocation probe counted live requested bytes in the verified
Headwaters pack after dropping the archive. Dropping each field separately
attributed 98.74 MiB to the global source script index and 92.48 MiB to
per-map scripts out of 314.10 MiB total. The probe found 20,561 matching
label/body pairs. Allocator overhead and retained pages are excluded.

Standalone 2D removes exact duplicates from the source index after identity
verification and regional patches. The compiled maps remain authoritative.
It also trims excess capacity in MIDI strings and requests wgpu's
`MemoryUsage` allocation strategy. On this DX12 version that reduces
minimum device and host block sizes from 128/64 to 8/4 MiB. Compaction
took about 55 ms. It does not shrink the initial CBOR decode peak.

The same pack, saved fixtures, profiling flags and audio fallback were used
as above. The table compares 986966fd with a687fe5e in MiB. GPU columns
show final five-second medians.

| Scene | Private working set peak / steady | Private commit peak / steady | Dedicated / shared GPU |
|---|---:|---:|---:|
| Title | 598 / 591 → 483 / 474 | 809 / 804 → 602 / 591 | 192 / 110 → 87 / 50 |
| Duluth | 670 / 646 → 573 / 547 | 911 / 889 → 741 / 718 | 190 / 104 → 117 / 65 |
| Battle | 654 / 619 → 549 / 510 | 879 / 834 → 701 / 648 | 190 / 105 → 117 / 56 |

| Scene | First Bevy update (s) | p50 / p95 / p99 (ms) |
|---|---:|---:|
| Title | 2.35 | 0.724 / 0.915 / 1.110 |
| Duluth | 4.85 | 0.706 / 0.787 / 0.869 |
| Battle | 1.93 | 0.814 / 1.473 / 4.301 |

The first Duluth launch spent 2.75 s before pack decoding. Repeating it
gave 1.95 s to first update and 558 / 526 MiB peak / steady private working
set. The house window PNG matched the original byte for byte. Title state
appeared at 36.85 s. Battle repeated at 557 / 510 MiB with intervals of
0.725 / 1.269 / 3.749 ms. The previous build repeated at 651 / 618 MiB
and 0.720 / 1.229 / 1.954 ms. The memory reduction held across repeats.
Battle p99 increased in both comparisons. This pass does not establish
a general speedup or a reduction in CPU load.

## Standalone battle rendering (ae7d01f1)

Once the opaque battle canvas owns the LCD, the standalone 2D renderer
skips field composition and disables ambient tile refreshes. The battle
clock, animated backdrop, actors and overlays keep their own timing.
Previously staged field surfaces stay available through the transition.
The renderer invalidates field keys so the next visible field reconciles
even if the player stayed on the same tile.

The same 20-second battle fixture ran in order A, B, B, A with A at
dcc0e966 and B at ae7d01f1. Memory values are in MiB. Timing columns
measure Bevy update intervals over the last five seconds.

| Run | Private working set peak / steady | Private commit peak / steady | First update (s) | p50 / p95 / p99 (ms) | Busy CPU cores |
|---|---:|---:|---:|---:|---:|
| A | 578 / 529 | 745 / 697 | 3.09 | 0.720 / 1.237 / 2.644 | 2.42 |
| B | 558 / 510 | 724 / 681 | 2.35 | 0.714 / 0.915 / 1.419 | 2.48 |
| B repeat | 538 / 490 | 682 / 629 | 1.92 | 0.719 / 0.939 / 1.469 | 2.38 |
| A repeat | 539 / 510 | 703 / 651 | 1.95 | 0.716 / 1.174 / 1.691 | 2.23 |

Both pairs ended with 3,806 → 136 Bevy images. Steady private working
set fell by 19–20 MiB. Dedicated and shared GPU medians stayed at
117 and 56 MiB. The first pair's battle window captures matched byte
for byte. These runs load directly into battle. They do not measure
battle exit or how much memory an already loaded field retains.

The B control runs reached title at 36.67 s and the house 223 ms after
the seeded Up input. Title and warp respectively reached first update
in 2.17 and 1.93 s. Private working set peaked at 484 and 557 MiB and
settled at 465 and 526 MiB. Private commit peaked at 596 and 702 MiB
and settled at 577 and 666 MiB. Update p50 / p95 / p99 measured
0.710 / 0.878 / 1.051 ms and 0.707 / 0.791 / 0.876 ms.

## CPU frame waterfall

The same opt-in feature now records main and render timestamps in the
private .frames file. Start with the capture commands above, with separate
variant names for each executable. Generate one offline report for any
combination of those captures.

```powershell
$traces = Get-ChildItem target/perf/*wf-*.frames | Sort-Object Name
py -3.12 tools/native_2d_waterfall.py target/perf/waterfall.html $traces.FullName
```

Each main row spans consecutive Last markers. The first segment includes
the previous trace write, window loop, scheduling and any wait for the
render thread. First, input entry/exit, playfield entry/exit and a
PostUpdate marker divide the rest. System spans include early returns.
The render track starts at an ExtractSchedule marker, splits at entry to
the Render schedule and before the Render system set, and ends after that
set. The two tracks share a monotonic clock. The report aligns work by
timestamp because rendering can overlap the next update. Adding the
tracks would double count time. Neither track measures GPU execution or
present-to-display latency.

The report uses the last five seconds ending at the final complete main
record. The sampler JSON instead anchors the window to the requested
process duration, so the endpoints may differ slightly. The 25 ms chart
bins retain maxima. Percentile examples select actual updates in duration
order. Each transition example picks the slowest update within 300 ms
either side of the scene marker. The first update has no preceding Last
marker and is measured separately by the sampler.

### What changed

* `basewf` at 39c05503 adds profiling to fd2beaae.
* `fastwf` at de76baa9 keeps the separate render thread and runs the
  standalone 2D Render schedule on it without dispatching each system to
  workers. The interactive timer also stops cloning its mutation command
  and building unused sound and cry ID sets on every VBlank.
* `labelwf` at dfd8563d additionally checks the live text label, window and yes/no
  state before asking for a full validated snapshot. It skips the
  completion snapshot when there is no reveal. Pending control events
  were enough to enter this dialogue code on every battle tick. The
  existing validation and prompt checks still run for eligible labels.

The sampler JSON gives these Last-to-Last update intervals in milliseconds.
The initial runs used title for 50 seconds and the two fixtures for 20
seconds each. Repeat rows are fresh processes. These measurements precede
the later Kindlit front portrait edit.

| Scene | Base p50 / p95 / p99 | Final p50 / p95 / p99 | Final private working set peak / steady (MiB) | Final private commit peak / steady (MiB) |
|---|---:|---:|---:|---:|
| Title | 0.722 / 0.986 / 1.147 | 0.529 / 0.756 / 0.987 | 481 / 465 | 597 / 579 |
| Duluth | 0.721 / 0.878 / 0.999 | 0.688 / 0.830 / 1.041 | 539 / 526 | 699 / 668 |
| Duluth repeat | 0.711 / 0.801 / 0.889 | 0.656 / 0.751 / 0.833 | 558 / 527 | 700 / 665 |
| Battle | 0.719 / 0.951 / 1.453 | 0.670 / 0.755 / 0.856 | 536 / 506 | 716 / 673 |
| Battle repeat | 0.754 / 1.293 / 1.792 | 0.688 / 0.789 / 0.945 | 538 / 491 | 683 / 632 |

Render preparation medians dropped from 0.201–0.229 ms to 0.121–0.132 ms.
Battle input system p99 went from 0.743 and 0.957 ms to 0.083 and 0.086 ms.
Battle CPU averages went from 2.37 and 2.36 to 2.28 and 2.23 busy cores.
The intermediate build alone gave battle p99 of 1.616 and 1.387 ms.
Memory stayed in the previous range. The final first updates took 2.26 s
for title, 1.94 s for field and 2.38 s for battle on the initial runs.

Field p99 moved in both directions. The final house transition took 215
and 218 ms from the input. The slowest nearby updates took 11.75 and 13.31 ms,
with 10.04 and 11.63 ms inside playfield rendering. This remains the
clearest transition cost. Five settled house captures matched the original
house PNG byte for byte after an initial black window capture. The battle
captures show moving water and were taken at different animation phases.

### Combined 2D changes and revised Kindlit portrait

The `nextwf` capture at 2a8f0364 includes the native room preload, one source tile
decode with shared handles for identical opaque layers, idle input and
root change detection, and the new Kindlit shading. It uses the same
Headwaters pack, camera and seeds as `basewf`. The timings below compare
those two executables. Median time between input exit and playfield entry
fell from 0.066 to 0.006 ms in battle and 0.039 to 0.005 ms in the house.

| Scene | Base p50 / p95 / p99 (ms) | Combined p50 / p95 / p99 (ms) | Private working set peak / steady (MiB) | Private commit peak / steady (MiB) |
|---|---:|---:|---:|---:|
| Title | 0.722 / 0.986 / 1.147 | 0.633 / 0.761 / 0.983 | 479 / 465 | 594 / 579 |
| Duluth | 0.721 / 0.878 / 0.999 | 0.499 / 0.737 / 0.781 | 578 / 547 | 743 / 717 |
| Duluth repeat | 0.711 / 0.801 / 0.889 | 0.541 / 0.757 / 0.852 | 553 / 525 | 703 / 665 |
| Battle | 0.719 / 0.951 / 1.453 | 0.510 / 0.747 / 0.820 | 527 / 490 | 683 / 630 |
| Battle repeat | 0.754 / 1.293 / 1.792 | 0.643 / 0.770 / 0.905 | 528 / 491 | 682 / 629 |

The slowest updates near the doorway fell from 12.68 and 11.98 ms to
7.54 and 7.61 ms. Playfield composition took 5.80 and 6.02 ms of those
updates. The transition itself took 218 and 216 ms from the seeded input.
The house retained 3,992 images versus 4,451. Field memory varied across
runs and increased in the first comparison. Preloading moves the shared
room catalog into memory before the first door. It remains cached.
Initial first updates took 2.23 s for title, 2.41 s for field and 1.93 s
for battle. The repeated field and battle runs took 2.01 and 1.96 s.

The final house capture matched the original PNG byte for byte. The
Windows PrintWindow API returned black for the final DX12 battle window.
The portrait was inspected with a separate Vulkan capture. All timing
comparisons above use DX12. No audio device was available for playback.

### Streaming, compact scripts and room reuse

Standalone play still decodes and validates the existing CBOR archive. After
validation the native client matches canonical file entries against the
open pack and indexes their byte ranges. It reads and checks each requested
file once, retaining the bytes for borrowed readers. A valid pack with a
different encoding keeps its decoded files. The index saves retained memory
after load. It does not eliminate the peak during validation.

The runtime drops redundant map dimensions only when the surviving fields
agree, trims spare capacity and packs canonical script bodies separately by
label. First access loads typed command and operand records. Editing and
source-level consumers can still request the original JSON representation.
Unusual records keep their source form. Static indoor compositions can reuse
two cached sets of color, priority and transition rows with a 1 MiB payload
limit each. Animated or oversized rooms follow the normal composition path.
CPU-only staging sheets avoid GPU copies. Mutable display surfaces share the
incremental upload path, and unchanged camera and transform values skip writes.

Use the same fixtures and profile build as above. The CPU-only option runs
the main schedule with a 1 ms runner interval and no presentation device.
The waterfall measures First through Last and excludes the runner gap.
Use separate reports for wall-clock frame intervals from windowed runs.
For a windowed return trip omit --cpu-only and use a fresh output stem.

```powershell
py -3.12 tools/native_2d_memory.py $client $pack target/perf/cpu-title.csv --cpu-only --seconds 50 > target/perf/cpu-title.json
py -3.12 tools/native_2d_memory.py $client $pack target/perf/cpu-warp.csv --cpu-only --fixture target/perf/fixtures/warp.crystalsave --warp --revisit --seconds 20 > target/perf/cpu-warp.json
py -3.12 tools/native_2d_memory.py $client $pack target/perf/cpu-battle.csv --cpu-only --fixture target/perf/fixtures/battle.crystalsave --seconds 20 > target/perf/cpu-battle.json
py -3.12 tools/native_2d_waterfall.py target/perf/cpu.html target/perf/cpu-title.frames target/perf/cpu-warp.frames target/perf/cpu-battle.frames
```

On Windows the old and revised Headwaters field traces reached the shell
after 1,566 and 1,653 ms from trace origin. File indexing added 50 ms and
compaction rose from 50 to 78 ms. The nearest process samples around shell
entry were approximately 343 to 283 MiB private working set and 359 to
296 MiB private bytes. Sampling was roughly every 20 ms, aligned to the
first process sample. Both runs still reached about 414–415 MiB private
working set during pack processing. These estimates precede presentation.
The revised DX12 trace stalled after a few frames and the previous binary
stalled during Vulkan initialization. Neither run establishes a new
windowed frame rate or a GPU memory delta.

#### Headwaters CPU-only receipts

These Windows captures used the same paired fixtures and profile executable
(SHA256 prefix 4b432f9834ca31c7). The final script runner edits that avoid
cloning commands for counts and prompt boundaries, and the switch to
label-only enumeration, came after this profiling build. Startup measures
process launch through the first update with an uncontrolled OS file cache.
The title state began at 36.52 s after the intro.

| Scene | First update (s) | Main CPU p50 / p95 / p99 (ms) | Private working set peak / steady (MiB) | Private bytes peak / steady (MiB) |
|---|---:|---:|---:|---:|
| Title | 2.01 | 0.152 / 0.415 / 0.638 | 415 / 320 | 431 / 338 |
| Duluth house | 2.14 | 0.153 / 0.283 / 0.353 | 416 / 346 | 432 / 362 |
| Duluth house repeat | 1.71 | 0.150 / 0.260 / 0.322 | 415 / 347 | 431 / 362 |
| Battle | 1.74 | 0.159 / 0.299 / 0.442 | 415 / 309 | 431 / 324 |

Both runs reported a room restore. The first house update took 4.95 and
4.57 ms on first entry and 1.30 and 1.11 ms on reentry. Playfield work
fell from 4.29 and 4.05 ms to 0.85 and 0.74 ms. These are different
crossings within each run. Input to arrival took 208 ms on entry and
343–345 ms on reentry, including movement and transition timing. Returning
outdoors cost 28.22 and 26.08 ms in the arrival update, including 20.05
and 17.90 ms in input and ticks. This remains a reproducible hitch.

CPU-only samples omit the GPU, presentation and windowing. These figures
cannot establish ARM64 memory usage or Pi Zero 2 W compatibility. The
Windows process already exceeds the 256 MiB stretch budget before graphics.
