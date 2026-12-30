# Deploy North Star

The production image serves the [Minnesota game](https://geothite.ryanculligan.com/#play),
Northwoods Pokédex, Sound Explorer and desktop downloads. `/#play` opens a
local game in 2D on first use. `/#play/3d` selects the dual-view client.
Use `/#play/multiplayer` or `/#play/multiplayer/3d` for online play.
Both `/tui` and `/tui/` redirect to `/#play/2d`.
Keep the [terminal clients](tui.md) and Flygon in separate local
environments. Remove any legacy mounts over the site or its downloads when
switching to this image.

## Browser-only updates

Use the smallest build that contains the changed code. The
[Northstar workflow](../.github/workflows/northstar-native.yml) takes the web
`version` and `raw` digest from the [release plan](../tools/northstar-release.json)
for browser targets. Its default is `browser`.

| Change | Workflow target | Raw artifact |
| --- | --- | --- |
| 2D renderer | `renderer` | `northstar-renderer-wasm` |
| 3D WebGL and WebGPU renderers, CPU workers and model bundles | `voxel` | `northstar-voxel-wasm` |
| Rust synthesizer worker | `audio` | `northstar-audio-wasm` |
| All browser components | `browser` | `northstar-browser-wasm` |
| Server | [Production server](../.github/workflows/northstar-server.yml) | `northstar-server` |

For changes to a shared library, rebuild each consumer that uses the changed
code. For example, the game also links the audio library. A worker-only change
can ship separately when it leaves the game's audio code and contract unchanged.
Keep signed installers, update manifests and versioned links together until a
[desktop release](game-content.md#homepage-downloads) is requested.

Web release `2026121701` pairs the [Headwaters archives](game-content.md#northstar-headwaters)
with the updated 2D landmarks. Its parent is Voucher `2026121603` at
`87847c4495036056a65ace5c01e4ec3324b9ad0e`. Save policy 39 adds the exact
[Voucher archive and content pairs](../crates/crystal-assets/src/northstar_friend.rs)
ahead of the inherited policy 38. The Rochester Gym voucher still works
as before. The [move gallery](https://geothite.ryanculligan.com/minnesota-moves.html)
uses silent player-side captures of all 100 regional moves. Desktop
downloads use signed release `2026121602`. This code update retains
the desktop pack and save slot from Beacon `2026121501`.
For a browser-only rollout, check the live 2D player once with its expected
WASM bundle and hosted pack. The installer procedures below apply only
when publishing new desktop downloads.

### Package a browser component

From a clean checkout of the intended commit, choose one of the following.
The first command runs Cargo with the locked `web-release` profile. The second
consumes an extracted, trusted workflow artifact and never invokes Cargo.
Use `voxel`, `audio` or `browser` in place of `renderer` to select the other targets.

```sh
just web-package renderer
just web-repack target/northstar-renderer-wasm renderer
```

Local compilation needs the pinned Rust toolchain and the
`wasm32-unknown-unknown` target. The `voxel` and `browser` builds also use
the native Rust model exporters and require Git LFS artwork from
`git lfs pull --include="assets/open-models/**"`. Packaging uses Python 3.9+ and
`wasm-bindgen` matching `Cargo.lock`. Set `WASM_BINDGEN` to select an executable.
Without `just`, use `python3 tools/web_build.py package renderer` with the
optional `--from-artifact target/northstar-renderer-wasm`.

The packager checks the selected WASM files, SHA-256 sums, full Git commit
and tree, and the edition and three web digests. Use artifacts from
a trusted run. Checksums detect corruption and do not authenticate the producer.
It prints the output directory under `target/web-dist`, keyed by commit,
component and raw input digests. Matching completed archives skip binding
generation and compression. The four transfer files are `browser.tgz`,
`source.json`, `identity.json` and `SHA256SUMS`. The archive keeps the
selected classic and audio pairs under `wasm2d/`. The `wasm3d/` directory
holds both 3D pairs, both worker pairs and the two validated JSON art bundles.
Stage the contents side by side before versioning. The pack identity comes from
the release plan. The candidate still checks the actual external packs.

Validate the transfer with `sha256sum -c SHA256SUMS` before staging. Reuse
other components only when their source inputs and content identities match.
These commands prepare files locally. Promotion still uses the guarded
release procedure and the focused public 2D check.

## Requirements

Run from a checkout of the intended release with Docker BuildKit and Compose
support for `additional_contexts`. The Dockerfile supplies Rust, WASM and Node.
Use [the release plan](../tools/northstar-release.json) for the web edition
and archive digests. Its separate `desktop` section pins the signed installers,
pack and current desktop versions. Prepare both read-only
build inputs before starting.

* **`game_content`** maps to the ignored `./content-packs` directory.
  Build [Rochester Gym voucher](game-content.md#rochester-gym-voucher) from the
  [Minnesota Trails](game-content.md#minnesota-trails) archives.
  Compose expects `<edition>.crystalpack` and `<edition>.hosted.crystalpack`.
  The server uses the standard archive to generate the hosted response.
  The second file supplies the reference bytes for verification.
* **`northstar_content`** maps to `NORTHSTAR_CONTENT`, an external directory
  with the following layout. Keep private keys and player data outside both
  contexts. Use the [website export instructions](game-content.md#local-staging)
  and [desktop packaging steps](game-content.md#homepage-downloads).

```text
northstar/0.webp through 3.webp, minnesota.mp4
northstar/sounds/index.html and Recordings/
pokedex/index.html and the rest of the exported guide
downloads/SHA256SUMS.txt and the three current installers
downloads/updates/{linux,macos,windows}.signed and every referenced SHA-256 blob
```

Keep only the current checksum file. Its digest must match
`desktop.checksums`. Each current Ed25519
manifest must bind the installer
digest, version and update files for its platform. The homepage uses
`?v=<version>` on installer links to avoid reusing old CDN responses.
Verify those links and check the unversioned URLs separately. A legacy signed manifest
without the installer digest cannot authenticate a new release. Sign with the
matching key offline. Updating a checksum list alone cannot repair a mismatch.
Never archive releases or installers, including on another disk or NAS.

## Configuration

Supply `NORTHSTAR_CONTENT` and the stable `CRYSTAL_AUTH_SECRET` in the
protected Compose environment. Compose supplies the latter as a
[secret file](https://docs.docker.com/reference/compose-file/secrets/).
The bare server also supports a single direct environment value. Never supply
both. Use a new random 32-byte or longer secret only for a fresh installation.
Preserve the existing key through the transfer window.

| Setting | Default or required value |
| --- | --- |
| `CRYSTAL_PUBLIC_ORIGIN` | Exact HTTPS origin, no trailing slash. Defaults to the public Geothite host. Only an isolated candidate may use HTTP on 127.0.0.1. |
| `CRYSTAL_SESSION_MIGRATION_DEADLINE` | Compose requires an absolute Unix timestamp. Use a fixed announced cutoff for existing players. Set 0 on a new installation or after compromise. Never advance the cutoff on each build. |
| `CRYSTAL_TRUSTED_PROXY` | Exact IP of the immediate proxy as seen by the container. Only this peer can set one X-Real-IP. If omitted, the Rust limits apply to the peer itself and may be shared by all players. |
| `POKECRYSTAL_PORT` | Loopback only, default 3003. The app listens on 8080 inside the container. |
| `CRYSTAL_MAX_CLIENTS`, `CRYSTAL_MEMORY_LIMIT`, `CRYSTAL_CPU_LIMIT` | Initial ceilings of 256 sockets, 4 GiB and 2 CPUs. Size for pack generation and connection headroom on the actual host. |
| `CRYSTAL_ONLINE`, `CRYSTAL_CHAT`, `CRYSTAL_INVITES` | Default true. Set false independently during maintenance. Online maintenance keeps the local 2D player, pack, guide and clock available. |
| `CRYSTAL_REPORTS` | Default false. Enable only with an assigned moderator and private review process. |
| `CRYSTAL_MODPACKS` | Optional additional exact pack identities. The generated pack is registered automatically. |
| `RUST_LOG` | Use production info logs. Keep HTTP debug and payload tracing disabled. |

The runtime image sets `CRYSTAL_WEB_POLICY` and `CRYSTAL_SOURCE_PACK` to
private inputs outside the served tree. Generate policy after final rewrites.
Keep the private release record with the exact promoted image ID. Build
identifiers are supplied by the builder. Retain trusted build provenance
separately.

## Build a candidate

Record the running image ID only for the guarded rollout. Preserve secrets,
mounts and live configuration during the transaction. Use the
same checkout for the browser, server and release plan. The build regenerates the world guide using the native 2D renderer and verified hosted pack; the release checker rejects missing rooms, mismatched pack/source identities, and unlisted image bytes. It compiles
the 2D WebGL client, both dual-view backends, the terrain and actor workers
and a separate audio WASM worker. The native artwork exporters read Git LFS
inputs under `assets/open-models`. It stages the site with
`CRYSTAL_NORTHSTAR_RELEASE=1`, versions the bundles, then runs
`node tools/northstar-release.mjs check /out/web`. A failed check blocks
image creation. The release check validates files on disk. Also verify the
hosted bytes generated at runtime.

The hashed selector pins the three renderer pairs and their decoded binary
digests. Both 3D variants refer to the same immutable artwork URLs. A fresh
2D session skips the GPU probe and all 3D modules, workers and art. The
signed desktop plan still binds the default WebGL renderer. The private
release record also includes all three pairs in `release.renderers` and
the individual worker and art digests in `assets`.

The Docker build separates the server, renderers, model exporters, audio worker and site.
The Rust stages share a locked target cache. Per-file content stamps keep
archived checkouts safe to reuse even when source timestamps go backwards.
When adding a workspace dependency, include its sources in the corresponding
Docker stage. Missing source sets fail compilation. The `browser` stage can
export the generated browser inputs with BuildKit's local output. It needs no site
media or packs. The runtime image keeps the large site files, browser modules,
server, source pack and private release metadata in independent layers. The
final release check sees the assembled tree before the image can ship.

```sh
docker compose -f docker-compose.production.yml build \
  --build-arg CRYSTAL_SOURCE_COMMIT="$(git rev-parse HEAD)" \
  --build-arg CRYSTAL_SOURCE_TREE="$(git rev-parse 'HEAD^{tree}')"
docker run -d --rm --name northstar-candidate -p 127.0.0.1:3047:8080 \
  -e CRYSTAL_PUBLIC_ORIGIN=http://127.0.0.1:3047 \
  -e CRYSTAL_SESSION_MIGRATION_DEADLINE=0 \
  -e CRYSTAL_AUTH_SECRET="$(openssl rand -hex 32)" crystal-multiplayer:local
mkdir -p target/deployment
docker cp northstar-candidate:/srv/crystal/input/release.json target/deployment/release.json
```

This disposable server has its own data and secret. Once it has generated
the hosted pack, run the [browser checks](#validate-browser-releases-through-the-public-url)
and [save checks](#check-save-upgrades-on-the-local-candidate) on
`http://127.0.0.1:3047` before promotion. The build uses two Cargo jobs
by default. Override with `build --build-arg CARGO_BUILD_JOBS=1` when needed.

For a separately assembled Linux image, the
[Northstar production server workflow](../.github/workflows/northstar-server.yml)
builds only the Rust server. Dispatch it on the matching revision, verify
`sha256sum -c server.sha256` in the extracted `northstar-server` artifact and
restore the executable bit. Verify the complete staged site separately.

## HTTPS and WebSockets

Use the [NGINX example](../docker/northstar.nginx.conf) on the Docker host
or apply equivalent rules to the existing proxy. Adapt the hostname, origin,
certificate paths and loopback port together. Keep the direct app port off
public and LAN interfaces on IPv4 and IPv6. Restrict access to the container
network, isolate management services and deny unneeded outbound access.
The example uses HTTP on the local proxy hop. Use authenticated TLS for a
separate proxy host. Do not send cookies over an untrusted network.

Pass the original public host and Origin. Overwrite forwarding headers.
Allow [WebSocket upgrades](https://nginx.org/en/docs/http/websocket.html)
only on `/v1/ws` and keep the idle timeout above 45 seconds. Preserve range
requests, CSP, gzip variants, no-store for API responses and cache keys for
signed desktop versions. The example starts HSTS at five minutes. Extend
it after validating certificate renewal and the scope of any child domains.

Use only the sanitized access format at each hop. Keep provider diagnostics,
error logs and backups private. Remove queries, authorization, cookies,
request bodies and chat from telemetry and support exports. Protect existing
logs that might contain prior bearer URLs. Alert on failed renewals, stale
backups, persistence errors, sustained 429 or 5xx responses, resource
pressure and abnormal connection churn.

## Start or update the server

Promote the exact approved candidate image under the existing build lock
and connected-player guard. Until the live check passes, preserve the running release,
signing key, mounted volume and unchanged signed downloads. Apply only the
game service transaction. The public client and server require the same
cookie protocol. Switch them together. The guard still reads `clients` from
`/v1/status`. The check at the public URL below uses an isolated browser.

For rollback use the existing guarded transaction only while the failed
candidate is active. Keep session creation and upgrades disabled at the
proxy if an older image could reaccept revoked credentials. Preserve the
current data volume for recovery. Restore into a separate location if
required. A server rollback cannot downgrade signed desktop clients.

After the focused live check, take the build lock and confirm the healthy
service, Compose paths and mounts are independent of the old release.
Delete superseded directories, images, unused build layers, temporary
checkouts, staging and transfer files. After rollback delete the failed
candidate instead. Preserve external packs, active work and persistent user data.
Check free space on the host and build machine before and after cleanup.

## Persistence and cleanup

Use the [private recovery procedure](northstar-recovery.md) before migrating
an existing server. The volume at `/srv/crystal/data` holds ratings, user
directory, leaderboards, safety preferences and session records. Server
backups cannot recover browser saves. Active matches, chat and queues are
temporary. Container logs rotate at 10 MB per file with three retained.

Public sessions use an opaque Secure, HttpOnly host cookie. The idle limit
is 30 days and the absolute limit is 180 days. Activity writes coalesce
over 15 minutes. Players should keep a current recovery code privately.
Existing signed credentials transfer once through a same-origin POST.
Only a matching interrupted migration or recovery can retry within ten
minutes before confirmation. The 65,536-record cap includes retired IDs.
Do not delete retirement records while old credentials could be accepted.

To revoke a player, atomically replace `sessions/revoke` on the private
volume via `sessions/revoke.new` with one numeric ID per line. The server
reloads it every five seconds. **`all` permanently invalidates all current
sessions and recovery codes** and pauses admission while present. For
suspected key compromise, also close migration, isolate the affected
service and rotate the compromised key before reopening. For temporary
maintenance use the online switch instead.

When enabled, private `reports.json` stores reporter, target, category and
time only. Reports expire after 30 days on the hourly sweep or at startup.
Keep them out of backups. Review reports and deletion requests through a
restricted operator channel. Never mount the data directory under the site.

## Diagnose startup problems

```sh
docker compose -f docker-compose.production.yml logs --tail=100 pokecrystal-multiplayer
docker compose -f docker-compose.production.yml exec pokecrystal-multiplayer \
  /usr/local/bin/crystal-web-server --northstar-healthcheck 127.0.0.1:8080
```

For the isolated candidate, use `docker exec northstar-candidate
/usr/local/bin/crystal-web-server --northstar-healthcheck 127.0.0.1:8080`.
The production probe checks the clock, shell, player, all three renderer pairs, shared art
and key asset routes over loopback. The general `--healthcheck` covers the
clock only. Neither exercises the public proxy or starts a browser.

### Validate browser releases through the public URL

Use the repository's locked browser tooling on the deployment workstation.
Keep reports and the private record outside the web root. During a deployment,
check the changed controls on the isolated candidate with disposable identities.
Use `node tools/browser-online-smoke.mjs http://127.0.0.1:3047` only for
candidate session changes. Keep player data and the live origin out of it.

After guarded promotion run one check with the new image's private record
and a fresh report filename.

```sh
node tools/browser-deployment-smoke.mjs https://geothite.ryanculligan.com \
  target/deployment/release.json target/deployment/public-2d.json
```

The check opens `/#play` once in Chromium and stops at **New Game**.
It uses the same responses to compare decoded renderer and pack digests
and read document policy. Local play must never request an online session
or open a socket. Keep additional compatibility checks on isolated candidates.

### Check save upgrades on the local candidate

Use the hosted Beacon v7 and Polish archives to generate fixtures in a fresh
directory. The Rust test creates the final directory itself. The local-only
browser check uses disposable profiles and title-screen controls to check
automatic migration, recovery copies, storage failure, deletion and restore
from a file or link. Keep both fixtures out of the web root and Git.

```sh
mkdir -p target/deployment
fixtures="$(mktemp -d "$PWD/target/deployment/saves.XXXXXX")/browser"
NORTHSTAR_BROWSER_SAVE_FIXTURES="$fixtures" \
CRYSTAL_BEACON_TARGET="$PWD/content-packs/minnesota-beacon-fieldwork-v07.hosted.crystalpack" \
CRYSTAL_POLISH_TARGET="$PWD/content-packs/minnesota-polish-v01.hosted.crystalpack" \
CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864 cargo test --locked -p crystal-runtime \
  --test browser_saves -- --ignored
node tools/northstar-save-smoke.mjs http://127.0.0.1:3047 "$fixtures"
```

## Historical notes (superseded, never retain these releases)

The dated records below describe earlier images. Their commands, private
paths, renderer choices and rollback targets apply only to those releases.
Use the [current build procedure](#build-a-candidate) for North Star.

## Verified homelab release, 2026-10-25

Deployed `geothite:9f40b434-battle-latency-20261025t170024z-speed` to
`sshpop:/mnt/homelab`. The image ID is
`sha256:0cd6af0aa0905a950704cd06b7b0820e81bd63bf51afe174da43c913eb88dc40`.
It includes working-tree changes over `9f40b434`; its recorded compile-input
tree digest is `2ff587eb185d7dfe2435bee7eaa612c6813c491ef45e577a1bdfffe68bf9d678`.
The release directory retains source, build recipe, previous service configuration
and guarded rollback helper. Only the Geothite service was recreated; its signing
configuration, data volume and Flygon data mount were preserved.

Public HTTPS checks passed health, exact WASM release, fresh/stale startup in
Chromium and mobile WebKit, nine renderer swaps, Start and Mom's dialogue/input
ownership. Real curl installs passed on macOS ARM64 and Linux x86_64, including
Continue, save preservation and authoritative MCP movement/Start. Installer and
downloads are served through the persistent mounts above. The served pack SHA-256
remains `a625e367ee7000e6968cf017264d5178c237887c5a63e1d9fc6883b7f079007c`.
See [battle latency measurements and existing limitations](runtime-input-performance.md#battle-search-frame-latency).

The macOS app was built and installed with:

```sh
python3 tools/desktop.py build --target-dir target/runtime-fps --profile release --jobs 4
python3 tools/desktop.py install --target-dir target/runtime-fps --profile release --skip-build
```

`~/Applications/Geothite.app` passed signature verification and
`--check-installation` from outside the checkout. Its external save location is
unchanged.

### Mobile controls and intro follow-up, 2026-10-25

The follow-up image is
`geothite:9f40b434-mobile-intro-20261025t225948z-final`, ID
`sha256:4744c4246393b1e1db24c4f66c5b8937ced83f8ce7b74c3acad57159dc201dc1`.
It restores the actual touch buttons, reserves space for them in both orientations,
and resolves intro OBJ tiles through the pack's shared BG/OBJ VRAM bindings.
No content pack, battle engine, signing configuration or persistent mount changed.
The updated Mac app passed signature verification and `--check-installation`
from `/tmp`, retaining the same external save path. Public curl installs passed
on both macOS ARM64 and Linux x86_64 after rollout.

The headless mobile regression uses trusted touches for gameplay; MCP only
observes. It watches the complete movie, starts CHRIS, moves the player, selects
and closes the production menu, checks small portrait/landscape layouts in all
three views, and checks multi-touch cancellation in Chromium:

```sh
node tools/browser-mobile-smoke.mjs https://geothite.ryanculligan.com /tmp/mobile-proof.json
```

Both public browser runs passed with no page or console errors, including a 3D
start in mobile WebKit and a 2D start in Chromium. WebKit uses an iPhone viewport;
these are browser-engine tests, not a physical iPhone run.

The full-frame intro regression and ROM pixel checkpoints pass with the external
TUI pack. Comparing the same 92 intro tests with the earlier native test binary
shows 42 failures before and 40 after; the two fixed tests are the full-frame
replay and ROM pixel checkpoints, with no new failures. The remaining failures
use older source fixtures or setup assumptions. Workspace formatting and
all-target Clippy still report existing failures; production-library Clippy passes
with the existing `bad_bit_mask` and `never_loop` lints allowed.

### Region preloading and 3D transitions, 2026-10-26

Deployed `geothite:9f40b434-region-preload-20261026t090056z-final`, image ID
`sha256:e0958be88074ead5e01cf2dec9401bea3799042f1c86f2d241bb22274e666249`.
The frozen working-tree source over `9f40b434` has compile-input digest
`5d2103fa718663ee062c3e2e4727369bf15a2abfcadeb17abb6c44114afa5d5c`.
The release is retained under
`/mnt/homelab/config/geothite/releases/9f40b434-region-preload-20261026t090056z`
on `100.101.29.133`, including source, build recipes, verification summaries,
and the previous service configuration. Only Geothite was recreated; signing
configuration, persistent data, Flygon data and terminal download mounts remain
unchanged. The served content pack retains the SHA-256 recorded above.

Connected-region preloading now follows the complete visible source window,
including chains beyond four small regions, and retains terrain and actors
through camera turns. The release also includes prepared 3D route/battle
transitions and modeled battle trainers. Both WebGL and WebGPU ship with terrain
and actor workers. Their normal scenery detail selection remains enabled, and
the bounded paged worker protocol accepts the larger preloaded scene. Existing
immutable browser assets are retained for tabs using the previous release.

Before rollout, headless production-candidate checks passed 33 camera positions
at the Route 29/New Bark boundary on each renderer, with no terrain rebuild,
pending terrain, additional worker submissions, worker failures or fallback.
A production Falkner battle displayed both modeled trainers and reached the
battle menu with modeled creatures. Fresh/stale startup checks passed in
Chromium and mobile WebKit. Local controller and browser checks also crossed
connected routes in both directions and preserved state when switching to 2D.

After rollout, the public HTTPS endpoint passed health and clock checks, exact
JavaScript/WASM hashes for both renderers, the unchanged pack hash, the same
33-position WebGPU boundary sweep and a modeled Falkner battle. The installer,
terminal release pointer and Flygon routes remain available. The preceding
release's immutable JavaScript URL also remains available.
All four public fresh/stale startup runs reached New Game without page errors
in Chromium and mobile WebKit. These checks ran headlessly with
`BROWSER_HEADLESS=1 node tools/browser-deployment-smoke.mjs`, using the public
game URL, the preceding release's JavaScript and a temporary JSON output path.

The release's guarded deployment commands are:

```sh
release=/mnt/homelab/config/geothite/releases/9f40b434-region-preload-20261026t090056z
python3 "$release/deploy.py" rollout
# Restore the captured previous service only if its configuration still matches:
python3 "$release/deploy.py" rollback
```

Targeted Rust streaming/controller tests, worker paging tests, browser unit tests
and bundle-versioning tests passed. Workspace formatting and unrestricted
all-target Clippy still fail on existing code; scoped Clippy passes with the
existing `bad_bit_mask`, `approx_constant`, `never_loop` and `erasing_op` lints
allowed. This is not a claim that the entire repository test suite passes.

## State Fair normal-speed release (2026-10-27)

The game service now uses `geothite:19688108-state-fair-realtime-20261027-final`,
built from committed source `19688108f2652d05a25f090aa7b7f976fac3dc66`.
Its image ID is
`sha256:fdff078cfd764e8f6625e23e623a61cbffd7ad577a07ea54fd0c2d702cd2a633`.
The build used one Cargo job and the existing external browser content pack.
Save data, signing configuration, downloads, Flygon data and the Pokedex mount
were preserved. Previous immutable browser bundles remain in the image.

The frozen source, hydrated LFS inputs, build recipe and rollback configuration
are retained in
`/mnt/homelab/config/geothite/releases/19688108-state-fair-realtime-20261027`.
The guarded candidate passed fresh/stale startup in headless Chromium and mobile
WebKit; all four sessions reached the production New Game menu without page
errors. The rollout reported healthy, and public health and clock checks passed.
All four fresh/stale startup checks also passed against the public HTTPS URL,
using WebGL in Chromium and WebGPU in mobile WebKit. Both new renderer
JavaScript/WASM pairs and the preceding WebGL JavaScript returned HTTP 200;
the public bundle manifest exactly matched the tested candidate. Temporary
candidate containers and secret files were removed after rollout.

The build snapshot was frozen before later shared authoring edits. Those edits
and required source fixtures were also committed and pushed in `be0ac4da`;
they are not part of the deployed `19688108` image.

The independently published fair showcase is
`20261027-state-fair-realtime-22`, with media under
`/pokedex/media/showcases/20261027-state-fair-v2/`.
The 58-second, 30-fps capture uses the explicitly labeled offline game clock for
normal-speed playback. It is not a host rendering-performance measurement.
Desktop and mobile playback, chapter seeking, media byte equality and HTTP Range
requests passed before publication. The frozen 224-species catalog and its cries
were preserved. See [the Pokedex runbook](pokedex-web.md) for publication details.

Recorder tests (14), browser unit tests (129), continuous patrol movement,
controller interaction/save/Continue and frozen showcase publication passed.
Workspace formatting still reports pre-existing offset-allocator differences;
all-target Clippy remains blocked by the existing `bad_bit_mask` in
`crystal-core/src/multiplayer/mod.rs`. Changed capture Rust files passed scoped
formatting. This is not a claim that unrelated shared work passes every test.

## Northstar native 2D story release (2026-10-29)

Published `geothite:d7634794-northstar-2d-20261029t115843z-final` to
`sshpop:/mnt/homelab`. The final image ID is
`sha256:8cb42a892b3e559e3396f80f086a5da7d78921cf984c858a8a6b640b25d93ab2`.
The source is a frozen working tree over `d7634794`, with the recorded lobby
and installer patches. This is a browser publication; the regional world
selector and existing save identities were preserved.

The input is `content-packs/minnesota-dialogue-overhaul-v05.crystalpack`, built
on the completed Cedar warmth/R20 descendant. It contains 730 maps and retains
the current Northstar scenes, active Minnesota species and native art. Input
SHA-256: `a77997c3e19dd0d7d6f327d9dd5f0fb6b78d9f326260d5ecc51a6850a6ce2446`.
The server applies its existing hosted clock, battle and customization overlays;
the served runtime pack SHA-256 is
`80deedd0db1fcf7b994ee980e260a47f1e8bade0e346e4444b193020c5fd0dd7`.
Independent comparison preserves all 342 Minnesota maps, 78 Minnesota encounter
tables, the complete trainer catalog, native runtime files and audio sections.

The Rust browser client compiles without the voxel feature. Minnesota stays in
2D through old display preferences, `?view=3d`, F3 and renderer requests; the
visible choices are 2D and TUI. The renderer/audio pairs and TUI adapter are
versioned together. Earlier immutable browser bundles remain available.

Public default-online testing caught the story's 14,708-byte manifest lineage
exceeding the lobby's previous 4 KB bound. The first rollout was restored to the
preceding image while the fix was built. The final server accepts compositions
up to 16 KB, retaining the 128-byte component checks and existing WebSocket
frame bounds. A real authenticated welcome with the served story identity
passes, alongside 25 lobby tests. The required all-target server Clippy check
passes with existing warnings. New Rust lines match pinned rustfmt output;
workspace formatting still reports pre-existing differences beginning in
`crates/offset-allocator/src/lib.rs:408`.

The later 732-map Minnesota story/world integration has a 16,467-byte identity.
Current server source therefore permits a separately bounded 32 KiB composition,
retaining every manifest name and the existing 128-byte component checks. All
16 local Hub tests and affected-server all-target Clippy pass, including a real
Hub join with 700 unique chapter IDs above 16 KiB and aggregate oversize rejection.
Actual WebSocket testing of the new final pack and any hosted rollout remain
unverified; the historical authenticated welcome above covers its own earlier
14,708-byte pack only.

The final public HTTPS checks pass:

- Fresh and stale-glue startup in Chromium and mobile WebKit, with exact
  JavaScript/WASM and source/hosted pack hashes matching the tested candidate.
- Default-online Winona New Game in both engines, Mom's actual dialogue pages,
  rejected movement during dialogue, production Start, TUI rendering and return
  to the same game. Native 2D captures were inspected headlessly.
- Native stdio Mom/Tamarack pages, movement ownership, starter decline, Start
  and byte-empty stderr; all 377 original audio PCM hashes, frame counts and
  loop ranges; 133 browser/installer unit tests.
- Existing terminal curl installs on macOS ARM64 and Linux x86_64, fullscreen
  Start/save, save-preserving reinstall and authoritative MCP movement/Start.
- Healthy service and clock, unchanged Pokédex HTML, available Flygon route and
  retained preceding browser assets.

Native downloads remain pinned to their previous verified release and pack via
the manifest's `pack-path`; the new story is available in browser 2D and TUI.
Only Geothite was recreated. Its signing configuration, named data volume,
Pokédex, Flygon data and terminal mounts were preserved. Existing saves were
not relabeled for the new pack. An uninterrupted ordinary-party campaign,
complete difficulty acceptance and native/browser listening review remain open.

The frozen source, build recipes, final source patches, verification records
and private rollback configuration are retained under:

```text
/mnt/homelab/config/geothite/releases/d7634794-northstar-2d-20261029t115843z
```

The guarded rollback restores the captured service and terminal configuration,
provided no subsequent deployment has changed them:

```sh
python3 /mnt/homelab/config/geothite/releases/d7634794-northstar-2d-20261029t115843z/deploy.py rollback
```

## Combined Minnesota release (2026-10-29)

Published `geothite:combined-native-2d-itasca-20261029-final`, image
`sha256:a1e07c74178dd714461acba907ed21303f64682cba3ce26ea292c9867b4fe9dc`.
The combined working-tree source snapshot is retained on the homelab; shared
source checkpoint `3fe69ad0` also includes the concurrent source/art/test work.
The release retains the reviewed Marais/Mille geography and latest dialogue,
adds Verdigrim's completed species/field art, all 225 authored regional cries,
research-count synchronization and both published starter signatures. The
excavation/containment scene and optional capture remain unfinished. The late accepted Lake Itasca grass/ledge revision is included. This publication
does not move the shared authoring selector; Safari admission stays closed.

Input: `content-packs/combined-native-2d-itasca-20261029.crystalpack`, 730 maps,
476 total species, 272 moves and 602 audio programs. Input SHA-256:
`a69580bac73e664e263083fe490cdf057ee73cc6e21bf50a415c0e99c6ba9c9a`.
The hosted clock/customization pack SHA-256 is
`0d6a1206d107f46c0766b440f145f0f58f02643437045a24cd4ebb153449265a`.
Its 342 Minnesota maps, complete trainer catalog, 7,818 runtime files and all
602 audio programs are identical to the checked input. All original 377 audio
programs remain exact. Every PCM hash, frame count and loop range verifies.

The Rust browser build excludes voxel features and offers 2D/TUI. Its public
Chromium/mobile WebKit checks pass fresh/stale startup and an ordinary New Game
through the intro, bedroom stairs, Mom's pages/input ownership and Start menu;
native views were inspected. The subsequent Itasca-only data update preserves
all 729 other maps and the exact browser binary. It passes two default-profile
park controllers, wild/RUN/Continue, 15 clean production MCP calls, a current-pack
headless 2D capture and authenticated browser startup. Trusted sound activation
and visible animation settling precede source-dependent dialogue inputs.
The service is healthy; the final HTTPS pack and connection are verified.

Other completed checks: 133 browser/installer unit tests, six Pokédex catalog/
media/browser suites, 25 lobby tests, all-target server Clippy, production
battle/Mom controllers, stdio-MCP movement/Start and byte-empty stderr. A fresh
combined-pack MCP New Game passes Mom's pages, movement ownership and Start in
43 calls with stderr0. Whole-workspace fmt retains the existing offset-allocator
differences; new Rust files pass scoped rustfmt. Complete earned campaign and
auditory design acceptance remain open.

Only Geothite was recreated. Existing data, signing configuration, Pokédex,
Flygon, terminal mounts and earlier immutable browser assets remain. Native
terminal downloads retain their previous verified executable/pack. No old save
identity was relabeled. Pokédex release `20261029-verdigrim-25` is published and
verified separately in [its release record](pokedex-web.md).

Source/build recipes, pack and private rollback records are retained under
`/mnt/homelab/config/geothite/releases/combined-native-2d-itasca-20261029`.
Guarded rollback, provided the service has not changed since publication:

```sh
python3 /mnt/homelab/config/geothite/releases/combined-native-2d-itasca-20261029/deploy.py rollback
```

## Reviewed Minnesota release (2026-11-01)

Published source commit `2344e5294e3bb2ec47743283ead3959ebc98a73c` as
`geothite:reviewed-v11-20261101t134616z-final`, image
`sha256:5e1044c307182d6d3a8a1d705e22e77bdaa2ed105f0a1cb091f14d9470c1b46a`.
It serves the selected 743-map Minnesota v11 pack, including the inland winter
belt, early fishing access, repaired towns/caves and reviewed route changes.
Input pack: `content-packs/minnesota-reviewed-maps-v11.crystalpack`, SHA-256
`d3c16929aade3df2e4b26406dd1bd1c0ac61f05b05be5f569c41e1657c3899d9`.
The browser was built without voxel features. The service and public HTTPS
health endpoint are healthy. Broader map acceptance and earned campaign review
remain separate from this deployment.

Only Geothite was recreated. Signing settings, persistent game data, Flygon,
Pokédex and terminal download mounts were preserved. Terminal downloads retain
their existing pinned release; saves were not relabeled or migrated.

Frozen source, build recipes and guarded rollback state are retained under
`/mnt/homelab/config/geothite/releases/reviewed-v11-20261101t134616z`.
Inactive build caches were removed after publication. To restore the captured
previous service, provided its configuration has not changed:

```sh
python3 /mnt/homelab/config/geothite/releases/reviewed-v11-20261101t134616z/deploy.py rollback
```

## Optional Flygon

For a separate local setup, use the [Flygon modpack](../modpacks/flygon/README.md).
Keep its prepared `graph.bin` and `metadata.json` outside Git. Check the
combined SHA-256 against `modpacks/flygon/dataset.json` before making those
files available read-only to the local viewer. The North Star production
configuration has no Flygon mount or viewer.

## Integrated Minnesota release (2026-11-16)

Published source commit `1ba193536f302602ef4cd020e6d9a733fc2c5430` as
`geothite:integrated-20261116-final`, image
`sha256:87eceee5ea689ba112bfd2638cab84e7b9e662c1a56740e7ebf6e1bcb01f7401`.
The 743-map integrated campaign is selected in `planning/minnesota/world.json`.
The graphical browser remains native 2D for Minnesota. The browser TUI and both
native terminal downloads were also rebuilt and published.

- Input: `content-packs/minnesota-integrated-campaign-v03.crystalpack`, SHA-256
  `6d4cca148a5e277442a714fd1474d84bd315a1c63aea0ff80dd2a1003437e3a7`.
- Hosted content identity, after the server's standard wrappers:
  `b5f8411db557d73a0a9c755243415a33342537f619e200f544233dffc8027c02`.
- Hosted/installer pack SHA-256:
  `8498ef8d685b32d468876dc46da069ab394f97dd9da3da73b4c40ac9afecec0e`.
- Native manifest: `downloads/terminal/current.txt`, release
  `integrated-20261116`, with `aarch64-apple-darwin` and
  `x86_64-unknown-linux-gnu`. Its versioned pack remains in that release directory.

Public checks matched 160 assets byte-for-byte, including the graphical and TUI
WASM, checked both compressed HTML pages, and confirmed health, clock, Flygon
and Pokedex routes. A WebSocket handshake accepted the integrated pack identity.
Both public native downloads, the launcher and versioned pack matched their
manifest checksums. The Linux candidate installer and public macOS installer
completed with `--no-play` and zero output; the downloaded macOS executable
matched the built binary. No gameplay, controller journeys or visual play review
were performed, per the user's instruction.

Formatting and production worker-library Clippy passed with existing warnings.
The worker's all-target WASM Clippy invocation exposed a pre-existing native-only
test call to `bevy::tasks::tick_global_task_pools_on_main_thread` in
`crates/crystal-voxel-view/src/pokemon_motion_quality.rs:304`; that invocation did
not pass. The production library and all release binaries built successfully.
The missing WinterPine worker serialization mapping was fixed in both directions.
Deployment tooling now matches the lockfile's wasm-bindgen CLI 0.2.129 and
includes the authored JSON required by the Rust build.

The first public check received Cloudflare error 1010 for Python's HTTP client
and automatically restored the previous healthy service. Repeating publication
with curl-based asset checks passed. Signing configuration, persistent data,
existing saves, Pokedex/Flygon mounts and older immutable downloads were retained.
Saves were not relabeled or migrated.

Frozen source, build recipes, checksums and guarded rollback state are retained
outside Git at `/mnt/homelab/config/geothite/releases/integrated-20261116`.
The completed build uses `Dockerfile.build`; `package.py` assembles a fresh image
while retaining historical assets. Use fresh staging for another release.
To restore the captured previous service, provided its configuration has not
changed since publication:

```sh
python3 /mnt/homelab/config/geothite/releases/integrated-20261116/deploy.py rollback
```

Inactive local debug/release/WASM compiler output and installer scratch were
removed, retaining the finished clients, packs, saves and review evidence.
Local free space increased from about 342 GiB to 396 GiB. Docker build-cache
cleanup reported 10.69 GB removed; the server has 227 GiB free. Published and
rollback images, volumes and release files were preserved.

## Minnesota adventure release (2026-11-16)

Published implementation commit `c44d317df809d7d41e2980d1550eb6a330f89b86` as
release `adventure-20261116`, image
`sha256:7cad0ccfab7bb68ba360c05a25c8c828fdb49995779b982877c1d23607796d4b`.
The selected 743-map adventure revision adds forty hidden items, eight optional
Champion gym rematches, accepted native leader art, battle-party corrections
and revised campaign dialogue. Minnesota remains native 2D. The graphical
browser, browser TUI and both native terminal downloads were rebuilt and
published.

- Input: `content-packs/minnesota-adventure-v01.crystalpack`, SHA-256
  `36da6928a3aa0b0d75c9ad9a7abe353a9d79a7d3d1327eed2dc29d4fc4adb181`.
- Raw content identity:
  `d4ce7998673f393e69771a36c3575878060f121102f6db840ddf197c583979dd`.
- Hosted content identity, after the standard server wrappers:
  `80dc44ba48e3347b3e760095c295d10748386b9e8ab2a985350f043862236baa`.
- Hosted/installer pack SHA-256:
  `5254da0a14f9bf6acdb6378ee9d7d3f890d4f6eab13e5334ff079033212c4858`.
- Native manifest: `downloads/terminal/current.txt`, release
  `adventure-20261116`, with `aarch64-apple-darwin` and
  `x86_64-unknown-linux-gnu` plus its immutable versioned pack.

Fresh production client/server and pack builds passed. Formatting, all-target
asset Clippy and all-target WASM worker Clippy passed with existing warnings.
Native dialogue compilation/protection, independent static content/preservation
checks and all 602 audio PCM hashes, frame counts and loop ranges passed.
The hosted/raw pack comparison confirms only the standard clock, customization
and manifest wrappers were added; the authored game content is unchanged.

Public checks matched 148 assets byte-for-byte and checked both gzip HTML pages.
Health, clock, TUI, Flygon and Pokedex endpoints passed. The public WebSocket
welcome matched the hosted identity, including its 22,238-byte composed modpack
ID. Both native downloads, the launcher and versioned pack matched the public
manifest checksums. macOS and Linux each completed two silent `--no-play`
installs with zero output; scratch save markers survived reinstall, and no game
client was launched. Two synthetic installer safety cases also passed.

An initial candidate permission issue was corrected before rollout. Publication
passed without a production rollback. Existing saves were preserved without
relabeling or migration. The candidate service and installer scratch were
removed after the checks.

No gameplay, controller journeys, visual review or playthrough verification was
performed, per the user's instruction. Builds and static/content release checks
do not establish complete campaign balance or playability. Earlier releases'
gameplay evidence remains historical and does not verify this release.

Frozen source, build recipes, checksums, verification receipts and guarded
rollback state are retained outside Git at
`/mnt/homelab/config/geothite/releases/adventure-20261116`.
To restore the captured previous service, provided its configuration has not
changed since publication:

```sh
python3 /mnt/homelab/config/geothite/releases/adventure-20261116/deploy.py rollback
```

Inactive local Cargo caches were removed while retaining standalone clients,
packs, saves, review evidence and publication records. Actual local free space
increased by 8.24 GiB, from about 386 to 394 GiB. Remote Docker build-cache
cleanup reported 14.5 GB removed; free space rose from about 204 to 218 GiB.
Current and rollback images, volumes and release files were retained.

## Minnesota refinement release (2026-11-17)

Published implementation commit `e0225a19a8e5bf3814f83e2c2eea4f7a1eec1977` as
release `refinement-20261117`, image
`sha256:720ada1d8afb4b1e7b5ad10746ac194516cbddd899fbe1a17b1b4da12c50dc1a`.
The selected 743-map revision implements the [ten accepted improvements](../planning/minnesota/QUALITY.md#refinement-release-2026-11-17),
including checked save continuity, training and supply services, leader tactics,
discovery rewards, the rematch circuit, Reed's optional battle, distinct museum
activities and persistent restoration aftermath. Minnesota remains native 2D.
The graphical browser, browser TUI and both native terminal downloads were
rebuilt and published.

- Input: `content-packs/minnesota-refinement-v02.crystalpack`, SHA-256
  `5b173130deed7dc9c2af97b4bc2509e4f54f848c207361ff5278e21abce513ad`.
- Raw content identity:
  `a9f23e3bc1dadad74c377d02c23df61dcf9ed70c1b1d5e3918805593f37a9527`.
- Hosted content identity:
  `5eba128f5fd1871d87a58bfca28833476591708c6a6ad6d04075ed29a6f087e4`.
- Hosted/installer pack SHA-256:
  `5d82fb89116f82856f8cc1cef77ceac018d2863f756ad8e7bbb7bbf589cc6c70`.
- Native manifest: `downloads/terminal/current.txt`, release
  `refinement-20261117`, with `aarch64-apple-darwin` and
  `x86_64-unknown-linux-gnu` plus its immutable versioned pack.

Fresh pack and production client/server builds passed. Formatting and all-target
Clippy checks, including native targets and WASM workers, passed with existing
warnings. Pure unit tests covered save compatibility/recovery, move reminder
selection/payment, reward ordering and native dialogue. Independent static
content checks and all 602 audio PCM hash,
frame-count and loop-range checks passed. The hosted/raw comparison confirms
only the standard clock/customization flags, manifests and derived identity
changed; authored game content and compatibility metadata are retained.

Public checks matched 142 assets and both gzip HTML pages. Health, clock, TUI,
Flygon and Pokedex endpoints passed. The public WebSocket welcome matched the
frozen hosted identity and its 22,440-byte modpack ID; the handshake sent zero
gameplay inputs. Both native downloads, the launcher and the versioned pack
matched the public manifest and frozen artifacts. macOS and Linux each passed two silent
`--no-play` installs with zero output and preserved scratch save markers.
Two synthetic installer safety cases and 17 pure publication failure-case tests
also passed. No game client was launched.

Save continuity accepts only the exact checked integrated/adventure releases
at an idle overworld checkpoint, validates the target state and writes an
independent slot. Prior release saves remain intact. Same-pack recovery archives
a damaged primary before restoring a valid backup. Explicit custom paths use
same-pack recovery and do not automatically import another release's save.
These contracts were checked in pure tests; no player's game was opened for
release verification.

Publication needed no candidate corrections or production rollback. The owned
candidate and temporary private files were removed after successful public and
Mac checks. Frozen source, build recipes, artifact hashes, verification receipts
and guarded rollback state remain outside Git at
`/mnt/homelab/config/geothite/releases/refinement-20261117`.

To restore the captured adventure release, provided no later service or terminal
publication has replaced this release:

```sh
python3 /mnt/homelab/config/geothite/releases/refinement-20261117/deploy.py rollback
```

No gameplay, controller journeys, rendering, visual review or playthrough
verification was performed, per the user's instruction. All ten implementation
areas are delivered; campaign balance was assessed through static coverage,
legality, progression and resource checks, not measured through an earned run.
Historical gameplay evidence does not verify this release.

Inactive local Cargo output was removed while preserving standalone binaries,
packs, saves and review/publication evidence. Cleanup recovered 18,744,950,784
bytes (about 17.46 GiB), leaving about 393 GiB free. Remote cleanup recovered
14,926,995,456 bytes (about 13.90 GiB), increasing free space from about 194 to
208 GiB and leaving Docker build cache at 0 B. Only the owned toolchain image
was removed; current and adventure rollback image IDs were verified unchanged.
Volumes, packs, saves, downloads and retained evidence were preserved.

## Minnesota floorplans release (2026-11-17)

The production image for `floorplans-20261117` is
`sha256:89fe18b0c0fece1d00079d714cfeb08259562fb2348d4500be5f33cfe88ac9f9`.
The Linux server, native terminal clients, browser builds and workers were
built from `b81f13a420e0a093568aca2470caa13a7a5996b1`. The final external
pack was authored at `172a0e7004a3d749b534a7e6c0951d03978775a3`.
The release records include the compiler input lists and the exact subsequent
pack-authoring changes.

| Artifact | SHA-256 | Content identity |
| --- | --- | --- |
| Raw Minnesota pack | `2e2554784f82f6b9e53c8b1d7a24e5993f730eefb460239d3edc4bc7d558a3df` | `dc8ae8db7bb28ea5fa3265e739f51d60a8f0cc7c688ee5b532150153b01a8860` |
| Hosted and installer pack | `de7379234cf30325688436bd2c846b7f00e23830f0125d762ea962ad304fddb4` | `9522073158484d254ad32f1b53b4aac326e24e95ba4a5ccad0067f0810d26e1a` |

The release includes all eight redesigned Gyms, the cave and mine revisions,
twenty route landmarks and twenty progress-aware guides. In Brainerd the
player crosses the shallows freely before earning Surf. The guide, both
trainers and Sivren stand on connected sand, and the trainers stay on shore
after approaching a challenger. All 301 ordinary Minnesota trainers have a
native sight battle. All eight Gym leaders retain their conversation, badge
and reward scripts. The two restoration partners at Winona and Leech Lake use
the active Chorip overworld art.

The final compiled pack changes 83 maps from the v04 parent. Comparing both
pack variants verified all 466 existing field pickups and all 2,625 warp
destinations. The regional roster check covered 335 trainer parties and 761
members. Native room renders and static route searches covered the Gym
approaches, including the eight-step walk from Brainerd's entrance to Sivren.
The final Linux checks passed formatting, all-target asset Clippy, Brainerd
and mine regressions, bounded save migration and all 602 hosted audio PCM,
length and loop checks. Verification used static maps, pure tests and
distribution checks. Campaign pacing and combat difficulty were not playtested.

The public server passed all 145 client asset checks, both HTML/gzip checks,
the immutable native download hashes and a WebSocket welcome with zero gameplay
inputs. The network welcome matched the hosted content identity above.
Apple Silicon macOS and Linux x86-64 each completed two silent installs using
`--no-play`, including retention of a scratch save marker. No game client ran.
The proxy briefly returned HTTP 502 during the container switch and subsequently
passed the public health, asset and pack verification. The private candidate
was removed after verification.

The previous refinement image is retained for guarded rollback. From the build
host, use the release transaction if this is still the active deployment.

```sh
python3 /mnt/homelab/config/geothite/releases/floorplans-20261117/deploy.py rollback
```

Paced local Cargo cleanup and removal of duplicate deployment inputs recovered
12.79 GiB on the Mac. Remote cleanup of the isolated validation checkout,
release scratch files and 42 attributable BuildKit records recovered 25.24 GiB.
The final source, published and rollback images, user saves and canonical packs
were retained.

## Minnesota story flow release (2026-11-17)

The external Minnesota pack was authored at `757178bf915e754e7b7b19be7267b521123a5058`.
The server, browser clients and native terminal clients were built at
`c38901eb9f53eaa0f27a134455ee0d6524c29189`, which adds the new save migration.

| Artifact | SHA-256 | Content identity |
| --- | --- | --- |
| Raw Minnesota pack | `02e18ba71203d8aa2e10658c6babc53512daeef592ee53fb2900630f91aa57cb` | `79c1c85ebc25b200c9fe30689299af09bc88182828931576e512736395ebd521` |
| Hosted and installer pack | `f4dd4819f039631c81372078d8640f7929114d46bdef90f5ae90d42612a789a0` | `9fadbe2b9ecf745d0cc2852e745b12d6fd2634dc694e38ac0f0986e4e38624e3` |

Independent checks compared the raw and hosted releases with their respective
parents. They covered 906 revised text entries across 113 maps and 114 maps
with changed programs. All 355 Minnesota rooms retained their floorplans,
warps, placed actors, field pickups and trainer identities. The checks followed
Mina's date offer, the independent Itasca reading, the Duluth distress call,
Hale's evidence check, Finn's return dialogue and the League's eight-badge
requirement. All 602 hosted audio programs matched their PCM, length and loop
references. Verification used compiled data, pure tests and service checks
with zero gameplay inputs.

Production serves `story-flow-20261117` from image
`sha256:e57d284dd3704d73da34dc159490fb8a5d5c431aaff69c0b3af5f691a2eb13e0`.
The public status endpoint and installer manifest match the hosted pack above.
The first promotion rolled back when the public proxy rejected the readiness
probe's default Python HTTP client with status 403. The second promotion used
curl for that probe and passed with the same candidate image.

Both public browser clients returned the expected WASM. Checks covered 144
changed client assets, two HTML/gzip versions and the zero-input network
welcome. The Linux and Apple Silicon installers each completed two silent
`--no-play` installs and retained a scratch save. Both native file hashes
matched their release manifest.

Two story tests, 26 save tests and a native checkpoint migration test against
each pack passed. All-target Clippy passed for the asset, runtime and graphical
client crates, including the 18 changed scene test files. The compiler reported
existing warnings. None pointed to a line changed for this release.

The Mac's two retained release executables and the previous debug executable
remain available. Removing disposable profile output reduced the profiles by
3.04 GiB, leaving 386 GiB free. The build host removed the temporary client
build cache, private candidate and independent validation directory. The
previous production image remains available for rollback.

To roll back the active Story Flow release, run this on the build host.

```sh
python3 /mnt/homelab/config/geothite/releases/story-flow-20261117/deploy.py rollback
```

## Minnesota regional design release (2026-11-18)

The regional revision uses the November 17 Story Flow release. The pack was
authored at `ccfb96f1`, and the native clients, browser clients and server use
the save-compatible runtime at `4e06870f`. Production serves
`regional-design-20261118` from image
`sha256:9b5b801c70c17bcc3f1fc4b82c2ae46c0e188a8504927cb8224e58b456c075be`.

| Artifact | SHA-256 | Content identity |
| --- | --- | --- |
| Raw Minnesota pack | `ea89ae2a3df712b16018c3f7d89f96cfef5486f24778476cff5f7df490af74dd` | `9f34e8a1279499804524a383a7c641fcee7a2e11581cce5fc14468c65338d2d9` |
| Hosted and installer pack | `19caa20f4616a72a378f757cbef7052c5bf2a91d079782e267a7b43f6b91a64e` | `4076beb45e8a5d5caeabc3e69449f243c3e57de2f6ec42653f418bf3b7051f49` |

Each independent pack comparison checked 743 maps, 48 changed map modules,
329 terrain changes, 125 fixed trainer sightlines, seven moved pickup receipts
and one new Fair reward. All existing warps, parties, badge and victory
scripts, item receipts and encounter tables passed. The hosted check matched
the PCM hashes, frame counts and loop ranges for all 602 audio programs.
The [four independent submissions](../planning/minnesota/reviews/regional-design-20261118/README.md)
record the original design evidence.

The 27 save tests and the raw and hosted target-pack tests passed. Four
previously walkable Route 10 takeoff squares were tested using a real old-format
save at each location for each parent. The migration preserved position and
progress, allowed the southward hop and retained a way back up. The new
compatibility metadata admits both exact story parents and inherits ten
earlier identities. Workspace formatting and all-target Clippy for the asset and
runtime crates completed. Compiler warnings were in existing code. Verification
used data, isolated saves and service checks without a playthrough.

Public verification matched 140 changed browser assets, both compressed
entry pages, the graphical and TUI WASM, and the hosted pack. The network
server returned the expected welcome and content identity. Apple Silicon and
Linux x86-64 each completed two silent installer passes with the scratch save
intact. The running service retained the previous storage mounts.

Local cleanup removed 5.14 GiB of temporary compiler output. It retained
the previous debug client, both updated release executables, and the two
verified packs. If rollback is needed while this release is
active, run this on the build host.

```sh
python3 /mnt/homelab/config/geothite/releases/regional-design-20261118/deploy.py rollback
```

## Minnesota wayfinding release (2026-11-18)

The wayfinding revision extends Regional Design. Its pack authoring source is
`83664cba`. Both browser clients, both downloadable native clients and the
server use the save-compatible runtime at `65dd2e42`. The release image is
`sha256:54596473ca15d5abaa41dfdf35a956cdf3d3be98ecffc251fa520f25fcb4283f`.

| Artifact | SHA-256 | Content identity |
| --- | --- | --- |
| Raw Minnesota pack | `e0638a9327e3296b214cdb8d3fdb6e25c33616cdacd2adac583bdd4eb70958bd` | `0495ee73a16a6aa6ceb180a7a349b818d86d982e52f6b41118fd8eb60ad95e7d` |
| Hosted and installer pack | `e17218b24ad2b8292d17658b1176e7e093851f7502b2b5a6177f67edf27d97c4` | `123e022fc3a37f46d8f06b7bae53f8b4ad1ffc5cd1d7b9b564b6a287dcbc73ac` |

Independent comparisons of both packs found 19 changed maps and 159 changed
terrain blocks across 743 maps. All previous metatile pixels by day and night,
and all previous metatile collision definitions, matched in the 15 affected
tilesets. The 602 audio programs matched their PCM hashes, lengths and loops.
Real prior-release checkpoint files passed the raw and hosted migration tests,
including positions on the Route 1 and Route 10 ledges. The release accepts
the two Regional Design identities and twelve inherited identities.
The [map notes](../planning/minnesota/revisions/wayfinding-v01/README.md)
document the field moves and paths. Verification used compiled maps, scripts,
native art renders and isolated saves.

Forty field-move and save tests passed. The target-pack migration test ran
separately against each released parent. The Cut test covers both the current
map after the tree is cut and the regrown tree when the player continues.
Formatting and all-target Clippy completed for the asset and runtime crates.
Clippy reported existing warnings and none on changed lines.

The Mac recovered 5.56 GiB from disposable compiler output and superseded
packs, leaving 386 GiB free. The selected raw and hosted packs, map comparisons
and installed local clients were retained.

The public `wayfinding-20261118` service returned the hosted content identity.
Both browser binaries, 143 updated browser assets, both compressed entry pages
and the multiplayer welcome matched the candidate. Apple Silicon and Linux
x86-64 each completed two silent installs, preserving a scratch save. The
running service retained its existing storage mounts.

While this release is active, the build host can restore the previous
Regional Design image and its installer manifest with the transaction tool.

```sh
python3 /mnt/homelab/config/geothite/releases/wayfinding-20261118/deploy.py rollback
```

## Minnesota Crossings release (2026-11-18)

Crossings extends the published Wayfinding release. [The five map revisions](../planning/minnesota/revisions/crossings-v01/README.md) include Shiner Narrows, Former Shores, the Ely Hall of Fame and the Gunflint and Mille Lacs rocks. Pack authoring was finished at `a224b7c9`. The production clients and server were built from `4408b36d`.

| Pack | SHA-256 | Content identity |
| --- | --- | --- |
| Raw Minnesota | `caecd60747ee26510651509c6567a3490d919c0d6c9f8c2528d9445de2ad1599` | `5ad096a303e84c34353f4ac61cca7e52184001f8df71c9a9de9f0cabfa115aff` |
| Hosted and installer | `966e3a8ac71190642addc67a010ffd4e59cb289401fc748ddd36594de4820ae3` | `fd716ecef2fcc77ff97ac1f4946356c36fc19d2559b0d019735dfe74e4f15a9b` |

Both published variants were compared against Wayfinding. Five of 743 maps changed, across 248 block placements. All 616 earlier blocks examined retained their footing and original pixels. The 189 newly used tiles matched their two-bit source graphics and a single four-color RGB555 background palette each. All 602 audio programs passed their PCM, timing and loop checks.

Save compatibility retains sixteen prior pack identities. The direct-parent checks write and reload old-format checkpoints on all five revised maps. On Gunflint, the stationary Rock Smash sprite carries Crystal's default fixed and sliding flags. The migration checks the declared object type and its movement state before accepting that checkpoint.

The public `crossings-20261118` service and installer returned the hosted identities above. The release image is `sha256:f48cf0b4216b182967006a59429115ba1a5630535837a8b76754bd748e10c412` and the installer manifest SHA-256 is `f09165a6ff9801a86585945447dbe37e9bedaf0450301dea2896609b2e95e189`. The six browser WASM modules, selected browser assets and their compressed responses matched the private candidate. Apple Silicon and x86-64 Linux each completed two silent installs and retained a test save. The network welcome used zero gameplay inputs.

The first public attempt rolled back to Wayfinding when a compressed download was interrupted. The same frozen image passed the repeated transfer and checksum checks. The final source at `9caef8ef` also reproduced both pack files byte for byte.

The rollback for this release restores the preceding Wayfinding service and installer manifest.

```sh
python3 /mnt/homelab/config/geothite/releases/crossings-20261118/deploy.py rollback
```

## Minnesota Fair Patrols release (2026-11-20)

The browser game, browser terminal, and macOS arm64 and Linux x86-64 installers use `northstar-fair-20261120`. The server and clients were built from `e5d497aae0f4cbd2fd1e6a0de12a6ccc58890105`. The selected edition has 358 Minnesota maps, including the Mothlight Battle Café, the Minneapolis Game Corner and the State Fair. The Game Corner gives out the Coin Case and exchanges coins for prizes. All 32 Fair counters are reachable with the crowd in place. [Pack recipe and save migration](../planning/minnesota/revisions/fair-release-v01/README.md)

| Edition | Archive SHA-256 | Content identity |
| --- | --- | --- |
| Raw Minnesota | `18003b91597173f1d98937a0f6cc2fa82cfd2c5b3612c9803cd5f615acad2a73` | `d81cdb3d46bd72ffd22a2793c66f1d2f7ff2b8500674bca1ec68e1ee230a3078` |
| Browser and installer | `9fbfa371972f6b3cdbd9d0ca9689aa5a66ee43d1d17e7650982da88d4e57f58e` | `415294715e2f50c60b3696966441a98a7b869fde34f6a3acbf94b4ab64bb8b4a` |

The save migration recognizes 20 previous identities. It copies eligible overworld checkpoints into a new slot and preserves the original. Raw and hosted Lakeside fixtures covered reopened gates, a newly walled road, a former water tile, a mounted canoe and the Fair crowd. Both new archives passed the audio checks for all 602 programs.

Public checks verified 74 selected web assets, including six compiled browser modules, and a multiplayer handshake. Fresh installs and reinstalls completed silently on each supported native platform and preserved an existing save marker. The four immutable Lakeside downloads checked after the switch still returned their previous bytes. These checks used zero gameplay inputs.

The public Pokédex uses `20261120-fair-patrols-sprite-edges-47`. The normal and shiny images on the four revised species pages match the game artwork. The game retains the selected trainer portraits. The separate full-body portrait set is available in the project for review. [Trainer art review](../planning/minnesota/npcs/portrait-faces-v03/README.md)

The production image is `sha256:cbdf6d6098581e2c8e12c1f08911ca90d5e04a43cdcbafc51ba720321f742984`. The installer manifest SHA-256 is `2924bf4f8b0cbfd4b476598a24931955184e371796efb09392e553463fa75f33`. To restore the previous Lakeside game and installer while this release is active, run the following command on the deployment host. The existing player-data volume stays attached.

```sh
python3 /mnt/homelab/config/geothite/releases/northstar-fair-20261120/deploy.py rollback
```

## Minnesota Fair presentation release

The browser game, browser terminal, and Apple Silicon and Linux x86-64
installers use `northstar-fair-presentation-20261122-r2`. The production
source is `cbbd7db7c1efd300e429502f5414c9f272a4e057`. The release
combines the full-cast trainer portraits, dialogue changes across 318 maps,
and save recovery for Gunflint Cave and Route 15.
[Pack recipe and save checks](../planning/minnesota/revisions/fair-presentation-v01/README.md)

| Edition | Archive SHA-256 | Content identity |
| --- | --- | --- |
| Raw Minnesota | `c28b37a15c0ae59151da94d4d70dde6ac3cc066b47afe993665cb071e7a4b3d4` | `d09a77f306578627e661a0811d2bacc12d22552e5e84041e0f002f6635db46c2` |
| Browser and installer | `f123f566ed0b70cd9e551a2c88673faac132555e610c3eb5e3ecc95816d1bc57` | `d03e25c72b2852c6c87e31924a7c2467f35f51469a7fc7e327370f7a84676a3e` |

Public checks matched 74 active web assets, including six compiled WASM
modules. Both supported native installers ran twice with `--no-play`,
matched the built executables, and preserved a scratch save marker. The
production game retained its existing storage mounts.

The production image is `sha256:d14eea33bb26a3aab3d65b72dd3cf3a6d680007b802810a0a2c15745a633dd3a`.
The installer manifest SHA-256 is
`1dba8280ddcebe3dbca71d7b7803ef62633eefce1f39a39b36a6899b63fb2b6e`.
While this release is active, the deployment host can restore the previous
Fair Patrols service and installer together.

```sh
python3 /mnt/homelab/config/geothite/releases/northstar-fair-presentation-20261122-r2/deploy.py rollback
```

## Regional Pokédex ordering release (2026-11-24)

The browser game, browser terminal, and Apple Silicon and Linux x86-64
installers now use `northstar-pokedex-order-20261124-v1`, built from
`0518db8642bc8683cf61f0cb7e145f1bcbf74eb1`. The website uses
`20261124-regional-order-48`. The 225-species regional Pokédex keeps ordinary
families first, the mosquito line at 218–220, and its five legendaries at
221–225. Evolution families remain adjacent.
[Pack recipe and verification](../planning/minnesota/revisions/pokedex-order-v01/README.md)

| Edition | Archive SHA-256 | Content identity |
| --- | --- | --- |
| Raw Minnesota | `9415b9ae8def05303e8cd07ade5525c9c6f92c8a775498cb69e67975a19e7f13` | `8123e801db425666fefa8c5d2b532f0c9f130ecc4b59b1636fe20a5ee251add6` |
| Browser and installer | `3f1df5134910d4c8b32e31428a668736ca8fbbc8b05e7c240865abcf6c7276d8` | `d77d63d93dc30b953cc5a8f8a8681a6c2af2fca4a4b480b86360863a1f13a8f6` |

Both packs preserve all other content, including 746 maps and all 602 audio
programs. Save policy schema 11 retains 22 inherited identities and adds both
Fair presentation parents. Isolated raw and hosted migration fixtures preserve
complete eligible idle checkpoints and the original primary/recovery files.
The separate local cave review remains unchanged and was excluded from this
release.

Private and public checks matched all 74 active assets and six WASM modules.
Desktop Chromium and mobile WebKit checked every Pokédex entry, all eight final
detail pages, view toggles and Save/Continue. Both downloaded native clients
passed real curl/PTY startup, painted/text transitions, Start/Pokédex input,
F5 save, silent reinstall and installed-launcher MCP resume. The fixture player
never moved; no campaign playthrough or player saves were used. The website's
227 canonical responses matched the release, with real desktop/mobile filters,
numeric search and adjacent-entry navigation.

The live image is
`sha256:72bdf3c3eb9a7c2c90d173e867e9d0bbf6775cf61744ba613699593a818246bd`.
The installer manifest SHA-256 is
`da6af0a49c740536b1b4f1024a6dad24df8c0178af0e630bd467964ff501675b`.
Existing mounts and immutable downloads remain available. This command restores
the preceding Fair presentation game and installer while this release is active:

```sh
python3 /mnt/homelab/config/geothite/releases/northstar-pokedex-order-20261124-v1/deploy.py rollback
```

The static guide retains release 47 separately under its immutable release path.
