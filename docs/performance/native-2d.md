# Native 2D memory capture

Use 64-bit CPython 3.11+ on Windows with EX2 process counters. Use an
existing release client built with the Cargo desktop-2d alias and its exact
external pack. Record revision, profile, features, adapter, window dimensions,
refresh rate and power mode. Keep receipts under ignored target/. Never supply
a player save. The sampler terminates its own client after 30 seconds.

An existing uninstrumented client supports the process counters. For paired
frame captures, once build space permits, use the same release environment
and `cargo desktop-2d --release --features native-2d-profile` on both revisions.
Carry the instrumentation alone onto the baseline. The existing performance-audit
feature pulls in voxel-view through location-tester, so exclude it here.

```powershell
New-Item -ItemType Directory -Force target/perf | Out-Null
$client = 'target/release/crystal-bevy.exe'
$pack = 'content-packs/headwaters.crystalpack'
python tools/native_2d_memory.py $client $pack target/perf/title.csv > target/perf/title.txt
python tools/native_2d_memory.py $client $pack target/perf/battle.csv --fixture target/perf/battle.crystalsave > target/perf/battle.txt
python tools/native_2d_memory.py $client $pack target/perf/warp.csv --fixture target/perf/warp.crystalsave > target/perf/warp.txt
```

Substitute actual paths. Use separately authored, matching seeded fixtures
at the battle command menu and one step before a warp. The sampler sends no
inputs. For the warp, record the single directional input and arrival times
in the trace. Reject runs with an unexpected scene or an unsettled final
five seconds. Use fresh filenames per run. Separate filesystem-cold trials
from subsequent process launches. Hashing after exit warms file caches.

Private bytes measure private commit. Private working set counts resident
private pages. Total working set also includes shared pages. Do not add these
figures. Samples taken about every 20 ms can miss transient peaks. The last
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

## Allocation boundaries

* crystal-assets/src/mutation_protocol.rs reads the file into a vector and
  decodes CBOR while that vector is live. Existing pack load observer spans
  separate frame hashing, decoding, identity and validation.
* crystal-runtime/src/runtime_catalog.rs computes save identity before
  destructuring the loaded wrapper. The discarded byte vector ends there.
  Measure live allocations before and after this point separately from OS
  allocator retention.
* Runtime construction moves compiled audio and runtime files into long-lived
  storage and builds map snapshots and a shared static catalog. Attribute
  retained heap by allocation stack before changing ownership. Compare CPU
  image backing, atlas handles and GPU resources separately. Count changed
  image uploads during idle and transition frames before changing redraw logic.

These are source observations. No Windows baseline or ARM64 result is recorded.
