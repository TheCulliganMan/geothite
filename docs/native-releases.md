# Build and sign Northstar desktop releases

## Desktop terrain and classic downloads

The signed client includes both views. The desktop 3D renderer builds
terrain on the player's machine using the existing game process and pack.
No Rust installation, network fetch or all-map preprocessing step is needed.
The first visit still pays for uncached terrain. Preview windows may finish
before the player reaches them. Only one background write is allowed, so
some windows may be built again when streaming is busy.

On Windows the cache lives in `%LOCALAPPDATA%\Geothite\terrain`. On Mac
it lives in `~/Library/Caches/Geothite/terrain`. Linux uses
`$XDG_CACHE_HOME/Geothite/terrain` or `~/.cache/Geothite/terrain`.
The client budgets 512 MiB for compressed blocks and indexes across all
packs and seasons. It keeps recent windows first. Missing, corrupt or
unwritable data falls back to the normal build. This directory contains
no saves. Leave generated terrain out of installers and update feeds.

For a portable classic-only download, run
`just desktop-package-2d path/to/game.crystalpack` on the target OS.
Use Apple Silicon for Mac. The queue stages the named pack once with a
2D-only executable and the platform's launch files under
`.local/desktop-dist/2d/`. Distribute the archive and its SHA-256 file.
This edition omits the voxel renderer, 3D artwork, terrain compiler and
automatic updater. A later dual-view update cannot silently replace it.
The signed app feed and public 2D browser are separate release paths.

## Apple Silicon to Pop

Use `just publish-mac` from the main checkout on the Mac. It fetches GitHub
main, fast-forwards a clean checkout, builds locally if needed, signs the
update on this Mac and runs the guarded Geothite rollout on Pop. No other
platform or browser renderer is built. It stops if game or tooling inputs
are dirty, the signed parent changes or players are connected.

For a short release window, run `just release-mac` ahead of time on the
intended commit. This creates the PKG and launcher without publishing.
Publication checks all hashes and reuses the package for the same commit,
version, pack, tools and live feeds. Keep the shared Cargo target warm.
A first build or a large source change can take longer than ten minutes.
The DMG is optional and stays outside the publication path.

The Mac needs native arm64 Python, Xcode command line tools, Rust, OpenSSL
3, Git LFS, the external pack and the signing key described below. Set
`server`, `expected_host` and `root` in the ignored configuration. An optional
`cargo_target` selects an existing Cargo cache below the checkout's target
directory. The default is the regular project target. Do not share it with
a concurrent build if you need a predictable release window.

Use `just rehearse-mac` to warm the Pop site layer and test an isolated
candidate with the live signed downloads. This requires the managed Pop
deployment and its reviewed transaction scripts. The stable layer excludes
all Mac installers, update blobs, feeds and HTML. The changing layer carries
the new downloads, pages, policy and receipt. A site change invalidates the
base. The site validator checks complete installer and blob hashes before
activation. The public check compares the signed feed, versioned link,
length and first 64 KiB. A failed public check triggers rollback.

## Offline builds

Run these recipes from the repository root on the signing PC. The PC sends
local source over SSH. Docker starts a fresh Ubuntu 22.04 guest under
QEMU/KVM on the server for each Linux or Mac build. The guest has no network card.
The Windows build runs on the signing PC.
This path needs no GitHub login, push, hosted runner, artifact or run ID.

| Command | Result |
| --- | --- |
| `just release-setup` | Install or update the toolchain and boot it once. |
| `just release-linux` | Build `linux/Northstar-Linux-x86_64.run` for x86-64 Linux and Steam Deck. |
| `just release-mac-offline` | Build `macos/Northstar-macOS.dmg`, `macos/Northstar-macOS.pkg` and the Apple Silicon update launcher. |
| `just release` | Build Linux and Mac in sequence from one source export and release number. |
| `just release-dmg` | Make `dmg/Northstar-macOS.dmg` from the current authenticated Mac PKG on the server, without Cargo. |
| `just release-stage linux` | Sign and stage only a new Linux release. Use `macos` or `both` for the other selections. |

Paths in the table are relative to the ignored `target/native-release/`.
Each result has a checksum list and receipt. A successful build replaces
the selected output in place. A failed build leaves the prior result alone.
The separate [portable desktop recipes](../README.md#build-and-distribute)
still build for the machine running them.

## Configure once

The server needs x86-64 Linux, hardware virtualization with `/dev/kvm`,
Docker with BuildKit, Bash, Python 3.10 or newer, OpenSSL 3, GNU tar and
`flock`. The SSH account needs Docker access. Jobs use two virtual CPUs,
4 GiB of guest RAM and a disposable swap file. Allow 72 GiB of disk
headroom above the free-space reserve for a source build. The builder
uses a read-only container, an unprivileged user and only the KVM device.
It runs on demand and has no service ports or Compose dependencies.

The PC needs Git, locally available LFS artwork, `just`, Python 3.10 or
newer, OpenSSH and OpenSSL 3. Git for Windows can supply OpenSSL.
Use the existing trusted SSH host key and noninteractive authentication.
Put machine-specific values in the ignored `.local/native-release.json`.

```json
{
  "server": "builder@server",
  "expected_host": "server",
  "root": "/absolute/path/to/geothite"
}
```

For the managed deployment, `root` is the server directory containing
`releases/` and the shared build lock. The builder identifies the running
Geothite image and its matching release receipt before reading that
release's pack, package or signed manifests. An optional `host_key_alias`
selects a previously trusted key. Strict host checking stays enabled.
Keep the local Ed25519 key outside the checkout. The default path is
`~/.northstar-signing/updates.pem`. Override it with `SIGNING_KEY`.

Environment overrides are `NORTHSTAR_SERVER`, `NORTHSTAR_EXPECTED_HOST`,
`NORTHSTAR_HOST_KEY_ALIAS`, `NORTHSTAR_ROOT`, `NORTHSTAR_PACK` and
`NORTHSTAR_SIGNING_KEY`. For a standalone Linux build host, omit `server`
to run Docker locally. Omit `root` to build independently of a running
service, set `NORTHSTAR_PACK` to the matching external raw pack and set the
intended version in the [release plan](../tools/northstar-release.json).
Repacking and staging require the managed deployment.

Run `just release-setup` after changing the Dockerfile or guest scripts.
Setup downloads the pinned base images, toolchains, Apple SDK and
packaging tools. Go dependencies use the Go module proxy with direct VCS
fetching disabled. Cargo uses the sparse crates.io index. A source job
fetches locked dependencies before starting the offline guest. The registry
cache contains dependencies only. Job disks, source and transfer files are
temporary. The signing key never goes into the builder.

## Choose the build

Commit the game changes locally first. The release uses **local HEAD**,
including its lockfile, Cargo aliases and same-revision artwork. Working
tree game edits are excluded. The recipes use the current checkout's
packaging scripts and record their digests separately. Missing or changed
LFS objects fail the export without contacting a remote. The server mounts
the active external pack read-only after checking its SHA-256. An explicit
`NORTHSTAR_PACK` must have the same digest.

The managed build uses a newer planned desktop version when present.
Otherwise it chooses the greater of the current UTC date followed by
`01` and the highest signed live version plus one. Keep the same commit,
pack, release plan, toolchain and packaging code through staging. A pack
change requires a matched site release and a verified save migration.

The Mac job cross-compiles only for Apple Silicon using the macOS SDK and LLVM.
It signs the arm64 game and update launcher ad hoc.
The DMG is for drag installation. Existing update clients and the public
installer checksum contract still use the PKG. These products have no
Developer ID signature or Apple notarization. A Linux packaging check
cannot establish macOS launch or Gatekeeper behavior. Check the requested
Mac candidate on a Mac before publishing it.

The Linux job uses the same `cargo desktop` target features and packages
the game as a user-local self-extractor. The installer checks the release
number and the 2D and 3D markers before installing. Desktop updates accept
files up to 1 GiB each. For compatibility with older clients that accept
only 512 MiB, the signed Windows and Linux feeds use a small launcher for
larger games. It verifies the installer and game hashes before launch.

## Sign and stage

For example, to ship the two platforms together, run

```sh
just release
just release-stage both
```

### Windows, Linux, Mac and browser together

Start from the same clean commit on the Windows signing PC. Install NSIS 3
or set `MAKENSIS` to the absolute path of its compiler. Run `just release`
for Linux and Mac. Use the version in the Linux receipt for Windows.
When the browser build is ready, set `$renderer` to the 64 hex digits in
the **classic** `crystal-bevy-<digest>.wasm` filename. This digest covers
the JavaScript glue and WASM together.

```powershell
$receipt = Get-Content -Raw target/native-release/linux/receipt.json | ConvertFrom-Json
$env:NORTHSTAR_RELEASE = [string]$receipt.job.version
$env:CARGO_INCREMENTAL = '0'
cargo desktop --release
if ($LASTEXITCODE) { throw 'Windows build failed' }
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
py -3 -B tools/native_release.py stage all --windows-exe "$target/release/crystal-bevy.exe" --renderer-sha256 $renderer
```

This command packages the Windows game with the Linux job's verified pack
and checks the game in an isolated profile. Large Windows games use the same
signed launcher scheme as Linux. The launcher authenticates the NSIS installer
and extracts the game to a private directory without changing the player's
shortcuts or uninstall registration. The update signature covers the installer
digest. The Windows executable has no Authenticode signature.

Passing `--renderer-sha256` advances both release numbers together and binds
all three manifests to the browser build. Omit it when publishing all three
desktop clients with an unchanged browser. Keep the source plan unchanged
until staging is complete. Use the candidate's plan for publication.

### Publish the candidate

Staging rechecks the receipts, game markers, pack and current signed feeds.
It signs only the selected platforms on the PC, then uploads their
installers, signed manifests and referenced blobs under the build lock.
The server verifies the signatures and fills in unchanged platforms from
the live release. A changed live parent invalidates the candidate.

The private `native-candidate/` under the configured root contains
`source.json`, `northstar-release.json` and a complete `downloads/`.
It contains one installer and feed per platform and only referenced update
blobs. The separate DMG stays on the PC. Staging never switches the live
image. For a requested publication, use that plan and downloads directory
together in the [guarded service rollout](deployment.md#start-or-update-the-server).
Preserve the server, mounts, pack, player guard and any unchanged browser assets. After the
focused live check, keep the published release plan in sync, remove the
private candidate and delete the matching local build products. Keep only
the active installers, feeds, referenced blobs and required release metadata.
