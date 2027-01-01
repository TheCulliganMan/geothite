# Working together on main

Use the main checkout for edits. The local queue coordinates processes that
use the same checkout, including independent Codex sessions. It needs Python
3.9+, Git and `just`. There is no server to install.

## Take a task

```sh
just agents
just claim rochester-art crates/crystal-bevy/src/bevy_shell/building_pixels
just claim rochester-art planning/minnesota/gyms/interior-art.json
```

Pick a unique task name. A claim covers the named file or directory, including
descendants. A parent and a child cannot belong to different tasks. Repeating
a claim for the same task adds the path and renews all its claims for four
hours. The Python command accepts multiple paths in one transaction.

Claims are advisory. Editors and Git can still write these files. If a claim
overlaps, leave that path with its owner and continue with independent work.
Keep other agents' edits and staged files intact. When a commit is requested,
stage only your own changes and limit the commit to the intended paths.
Release the claims with `just unclaim rochester-art` when finished.

## Request only the work you need

Editing does not request a build. The repository's limits on verification
still apply. For an authorized build, use a separate terminal or a background
shell job so edits can continue while the command waits. `just builds` shows
the owner, PID, time in the queue, input identity and current product paths.
Set `GEOTHITE_AGENT` to your task name for the queue display. Otherwise it uses
the Codex thread ID when available.

| Command | Work |
| --- | --- |
| `just build renderer` | Build the native map capture tool |
| `just build game`, `just build 2d` | Build the local client in the selected configuration |
| `just build core`, `just build runtime` | Compile a single library and its dependencies |
| `just web-build renderer` | Compile the development 2D WASM renderer |
| `just web-refresh target/preview renderer` | Refresh a prepared preview with the selected bindings |
| `just build pack` or `just crystalpack` | Request the existing Linux or WSL exporter and its publication gates |
| `just desktop-build` | Prepare the local desktop app using the platform's normal validation |
| `just web-package renderer` | Prepare a release archive from a clean checkout |

The first eligible caller runs the job. Other heavy requests wait in order.
Identical development requests share a result, including a build failure.
A new request can retry a failure. Captures use a separate graphics lock so
the previous renderer can run during compilation. The queue waits for that
capture to finish before replacing its executable. A process exit releases its
locks. The next caller drops abandoned queue entries.

The queue takes the bytes of selected tracked and unignored working files,
including local changes from other agents. It checks the temporary copies
against the requested hashes and retries staging if an editor changes those
inputs before the copy finishes. Once staged, new edits go into the next
request. The compiler works at a stable path with unchanged file timestamps
preserved. Temporary inputs are removed when the job exits. A build can still
fail if another agent's unfinished code was already present at submission.

A successful development request prints its product path. Reuse requires the
same input identity and matching product hashes. The queue copies completed
binaries and WASM out of Cargo's mutable output paths. Development products
are local only. Web packaging retains its clean Git commit, tree, pack identity
and transfer checks. Native signing and production rollout keep their own
guarded procedures. Direct Cargo commands, standalone scripts, CI and remote
hosts do not participate in this checkout's lock.

## Render a map

```sh
just render MnRochester 23 12
just render MnRochester 23 12 target/rochester.png content-packs/my-map.crystalpack 3d 17
```

This runs the completed renderer offscreen without Cargo. The default is both
views at noon, with a unique directory under `target/captures/`. The command
prints the renderer's input identity and the pack digest. It does not compare
the current checkout to the renderer. If an image needs new Rust changes,
request `just build renderer` first. If it needs updated map content, select
the completed pack containing that content.

An explicit pack wins, followed by `CRYSTAL_RENDER_TEST_PACK`. Otherwise
`Mn` maps use a raw or hosted pack matching `tools/northstar-release.json`.
The queue looks in the configured Minnesota pack location and then under
`content-packs/` using the edition name. Other maps default to
`content-packs/core-modular.crystalpack`. The Rust reader verifies the pack.
The capture tool loads optional native artwork from `assets/open-models` or
`CRYSTAL_OPEN_MODEL_ROOT`.

## Caches and cleanup

The queue uses one heavy job at a time with two Cargo jobs. It sets the cache
and clears per-caller compiler and profile overrides. Native development,
WASM development and release preparation have separate caches. Pack authoring
retains its Linux cache and `CRYSTAL_PACK_BUILD_DIR` override. The queue stores
metadata under `.local/builds/` and its own products in
`target/geothite-builds/` by default.

To use a different volume or an existing native cache, put only the applicable
keys in the ignored `.local/build-config.json` before starting any jobs.
Use absolute paths. For example,

```json
{
  "directory": "D:/Geothite",
  "native_cache": "D:/Geothite/desktop-build",
  "minnesota_pack": "D:/Geothite/content/hosted.crystalpack"
}
```

The coordinator owns only the `geothite-builds` subdirectory of `directory`.
An adopted `native_cache` must already contain Cargo metadata and live outside
that managed subdirectory. Keep the configuration stable across sessions.

Use `just build-clean` only when the shared products are no longer needed or
a terminated worker left temporary inputs. It refuses a busy queue, capture
or detected build tools. It removes the managed Cargo caches, ready products
and temporary source inputs. It leaves adopted caches, Linux pack-builder
output, external packs, captures, installers, release transfers and saves alone.
Coordinate cleanup of those separate outputs with their owners.
