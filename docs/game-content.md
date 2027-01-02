# Build and run game content

## Northstar website

In production, open `/` for North Star or `/#play` to play. First launch
uses the small 2D client. Play remembers your explicit choice. Use
`/#play/2d` or `/#play/3d` to choose a view directly. The shell embeds
`/player.html` on the same origin. Use `/#play/multiplayer` for online
play or `/#play/multiplayer/3d` to start online in 3D. A fresh launch starts with the intro
and title screen. Reduced motion skips to the still title. Choose **Continue**
to resume a compatible browser save or **New Game** to begin. **Continue**
on the homepage returns to the open game.

In 2D the player keeps one centered Game Boy Color screen (160 × 144
source pixels). The canvas fits between the toolbar and controls, including
when you rotate a phone or dock chat. Field illustrations fill the area above
the dialogue box. Fades, flashes and battle transitions stay inside the canvas.

The first switch from the small client loads a 3D-capable renderer. At the
title this can happen immediately. During play, return to the map and use
**Save & switch** to keep your progress. Once 3D is loaded, subsequent view
changes keep the current session. If startup fails, choose 2D to recover.

Old `/northstar/` bookmarks redirect to the same section at `/`.
The `/tui` and `/tui/` routes redirect to `/#play/2d`. Shared save links
keep their `#geothite-save=` fragment for the player to read. Local and
multiplayer saves remain separate.
Save from Start or **Save games** before closing the tab. Use the same
browser profile, host and port to resume. Close an existing player tab
before opening a second copy of that save.

The shell loads each companion on first use. The game keeps its canvas,
input controller, save lock and display settings when you switch tools.
The Pokédex opens inside this page. Direct links to `/pokedex/`, moves,
species and the State Fair load the same navigation and icons. The Pokédex
plays the same linked recordings as the Explorer. Open an entry
and follow **Open in Sound Explorer** to hear its evolution line. Direct
links include `/#sounds/routes`, `/#sounds/effects`
and `/#sounds/MUSIC_MN_ARTIST_POINT` for Harbor Lights. Downloads on the
homepage open directly without starting the game.

### Local staging

Use Node with the repository's locked dependencies (`npm ci --ignore-scripts`),
the Rust web server and a compatible browser build. Keep media, the pack,
generated sites and binaries external. Set `CRYSTAL_NORTHSTAR_ASSETS` to
the external directory containing `0.webp` through `3.webp`, `minnesota.mp4`
and `sounds/index.html`. Alternatively set `CRYSTAL_NORTHSTAR_SOUNDS` to the
Rust export's `Music and Cry Explorer.html`, with `Recordings/` beside it.
For Beacon v7, export the [Sound Explorer](#northstar-sound-explorer)
from the standard [Beacon archive](#northstar-beacon). Use a fresh output
directory when changing editions so no obsolete recordings remain. The
stager preserves compressed recording bytes. Replacing the listening
library does not change the campaign pack or its save identity.

Supply the [exported Pokédex](pokedex-web.md) with its species, versioned
assets, animations and State Fair media as the sibling `pokedex/` directory,
or set `CRYSTAL_NORTHSTAR_POKEDEX` to that export. This build used the
regional-order-48 export with the current repository UI. Publish the staged
site together. Mounting the original guide or historical release directory
over `/pokedex/` replaces Northstar's navigation and exposes old exports.

For a local 2D preview, set `CRYSTAL_WEB_OUT` to a separate web root with
a 2D game build, audio worker and standard pack. The preview flag selects
the 2D shell. It cannot change the features compiled into the game. Desktop
downloads are optional for previews.

```sh
CRYSTAL_NORTHSTAR_2D=1 sh tools/stage-northstar.sh "$CRYSTAL_NORTHSTAR_ASSETS" "$CRYSTAL_WEB_OUT"
crystal-web-server --dir "$CRYSTAL_WEB_OUT" --host 127.0.0.1 --port 3047
```

From a second terminal run
`node tools/northstar-smoke.mjs http://127.0.0.1:3047 --2d` to check the
title, touch controls, Pokédex, audio and return to the same game. Add
`--downloads` to check all three desktop downloads against their checksums.
Set `NORTHSTAR_CHROME=chrome` to use installed Chrome.

For optional 3D development, set `CRYSTAL_PACK` to the standard archive
and use `sh tools/new-bark-3d-web.sh` with separate output. Leave
`CRYSTAL_NORTHSTAR_2D` and `CRYSTAL_NORTHSTAR_RELEASE` unset and omit
`--2d` from the local smoke command. For production use the
[deployment procedure](deployment.md#build-a-candidate).

### Homepage downloads

A full release includes the browser player, website, guide and all three
desktop downloads and update feeds. Build the player and desktop clients from
the same game sources. Set `rendererSha256` in the release plan to the 64 hex digits
in the new `crystal-bevy-<hash>.wasm` filename from the classic 2D WebGL
bundle. This digest covers both the original JS glue and WASM. Use the
same raw pack across channels. The signer binds the renderer digest and
hosted pack digest to each platform. Run the production release checker on
the complete staged site before promotion. A changed 2D renderer or pack needs
a matching signed desktop plan. Never keep prior installers for upgrade checks.

Each signed standalone desktop client ships both views in one executable. The
`desktop` Cargo alias enables `standalone,fullscreen-scaling,voxel-view`.
It reads the [shared artwork](../assets/open-models/README.md) from Git LFS,
resizes NPC paintings to the renderer's 512 × 512 samples during the build,
and embeds those PNGs alongside individually compressed rigs and furniture. The renderer loads them on
demand. The game pack, save slot and signed update file list stay the same
when players switch views. Native builds also compare ordinary gzip with
lossless byte-plane packing for each GLB and embed the smaller payload.
The decoder checks the restored model against the original SHA-256.
Unchanged models can reuse their validated compressed outputs on rebuild.

The desktop client compiles visible and predicted Minnesota terrain from
the installed pack on its 3D workers. Identical compressed blocks share
disk space across windows and seasons. No compiled windows ship with the
app. See [native packaging](native-releases.md#desktop-terrain-and-classic-downloads)
for cache locations and the classic-only package.

For a Mac-only publication use `just publish-mac` on Apple Silicon. This
builds from GitHub main and publishes the signed PKG and feed on Pop.

For offline packaging build the requested clients from the local commit on the
[Docker and QEMU release server](native-releases.md). Run `just release-linux`
for Linux and Steam Deck, `just release-mac-offline` for the Apple Silicon DMG and PKG,
or `just release` for both. To repackage the current authenticated Mac
installer without rebuilding, run `just release-dmg`.

Use `just release-stage linux`, `just release-stage macos` or
`just release-stage both` on the signing PC. The managed build advances
the ten-digit desktop release number and uses both views. Staging pins
the unchanged platforms in `desktop.retained` and writes the new checksum
digest into the private release plan. It preserves the external game pack
and save slot. Keep the current feeds and downloads live until the guarded
rollout. A new pack needs a separate, verified save migration.

For a release that also replaces Windows, use the [full release instructions](native-releases.md#windows-linux-mac-and-browser-together)
to build the Windows executable, package all three clients, and sign their
updates against the new browser bundle. This handles executables above the
legacy 512 MiB update limit.

For manual assembly with prebuilt clients, prepare a private build directory `INPUT` with Northstar.exe, Northstar
(Linux x86-64), Northstar.app, Northstar-macOS.pkg and the update/ directory from the Mac job,
core-modular.crystalpack, LICENSE, geothite.ico and geothite.png. Include
the Linux job's linux-update/ directory and matching installer if present. Use
`tools/desktop.py`'s windows_icon and icon functions for the desktop icons.
Verify the native clients with `--check-installation` and isolate their
save directories. This command checks the embedded artwork in the installed
client. Confirm that it prints `Northstar views: 2D + 3D` and the Northstar
release number used for signing. The signer requires both markers in each
executable, including both Mac slices. Use a clean distribution folder and keep the Ed25519
private key outside the repository and server.

Set `NORTHSTAR_CONTENT` to the external [site input directory](deployment.md#requirements).
Package on Linux with NSIS and GNU tar. Use OpenSSL and the existing North
Star Ed25519 key to sign the manifests for the finished installers and updates.

```sh
DIST="$NORTHSTAR_CONTENT/downloads"
UPDATES="$DIST/updates"
(cd "$INPUT" && sha256sum Northstar.exe Northstar Northstar-macOS.pkg \
  core-modular.crystalpack LICENSE geothite.ico geothite.png > SHA256SUMS.txt)
bash tools/northstar-installers.sh "$INPUT" "$DIST" "$NORTHSTAR_RELEASE"
python3 tools/northstar-updates.py "$INPUT" "$UPDATES" "$SIGNING_KEY" "$NORTHSTAR_RELEASE" \
  --installers "$DIST"
```

The signer includes each installer's SHA-256 in its platform's signed
manifest. Repacking after signing breaks this binding. Old manifests
without `installer` cannot pass release staging. The Ed25519 signature
authenticates the update and installer digest. Platform trust is separate.
The Mac packaging script signs the app ad hoc and does not notarize it.
The Windows packaging step does not apply Authenticode.

Keep only the current installer, signed feed and referenced files for each
platform. Pin the current checksum file in `desktop.checksums`. Never archive
old releases or installers. Remove temporary downloads and builds after the
live check. Follow the [deployment cleanup instructions](deployment.md).

The [Docker build](deployment.md#build-a-candidate) handles release staging.
For manual assembly, start with a clean `CRYSTAL_WEB_OUT` containing the
fresh bindings for the 2D renderer, both 3D backends, the audio, terrain
and actor workers, plus `open-models.json` and `open-people.json`. The
[browser package](deployment.md#package-a-browser-component) supplies those
files in `wasm2d/` and `wasm3d/`. Put their contents together in the web root.
The stager includes
approved HTML, JS and CSS. Keep both packs outside the web root. Set
`CRYSTAL_WEB_POLICY` and `PRIVATE_RECORD` to fresh private outputs and
`SERVER_BINARY` to the matching executable. Use the locked dependencies
and a clean release checkout.

```sh
export CRYSTAL_NORTHSTAR_RELEASE=1
export CRYSTAL_NORTHSTAR_DOWNLOADS="$DIST" CRYSTAL_NORTHSTAR_UPDATES="$UPDATES"
edition="$(node -p 'require("./tools/northstar-release.json").edition')"
export CRYSTAL_SOURCE_PACK="$PWD/content-packs/$edition.crystalpack"
export CRYSTAL_HOSTED_PACK="$PWD/content-packs/$edition.hosted.crystalpack"
sh tools/stage-northstar.sh "$NORTHSTAR_CONTENT/northstar" "$CRYSTAL_WEB_OUT"
sh tools/version-browser-bundle.sh "$CRYSTAL_WEB_OUT"
export CRYSTAL_SOURCE_COMMIT="$(git rev-parse HEAD)"
export CRYSTAL_SOURCE_TREE="$(git rev-parse 'HEAD^{tree}')"
node tools/northstar-policy.mjs "$CRYSTAL_WEB_OUT" "$CRYSTAL_WEB_POLICY"
node tools/northstar-release.mjs check "$CRYSTAL_WEB_OUT" --record "$PRIVATE_RECORD" "$CRYSTAL_WEB_POLICY" "$SERVER_BINARY"
```

For a native app request, publish only the requested platform and its signed
feed. Check the current installer with its SHA-256 and platform version.
For a public Mac check leave `native_run` empty. For a Mac build pass
the native run ID and the raw pack SHA-256 instead.


### Northstar Sound Explorer

Open **Pokédex → Sound Effects** or go to `/#pokedex/effects`.
On **Moves** and individual species pages, press a named sound beneath a
battle preview to hear it. Select **Sound Effects** on that card to see
the recordings credited to the move. **← Pokédex** returns to the same page
and search, including when you opened a direct Pokédex link.

**Sounds** opens on **Headwaters** with **Game loop** on. The player shows
the return time under the waveform. Each song starts on the full game mix
using the pack's stereo PCM at 22,050 Hz. The pickup plays once and the
music repeats from the authored loop start. One-shot recordings finish
naturally. Turn off **Game loop** to stop after one pass or use
**Play category** to advance automatically.

Open **Music**, select **MN · Routes** and use **Play category**.
Search for a route number or a place such as Grand Marais. **Score** opens
the four parts of a song. **Play opening** starts at the first note.
**Hear loop** plays the last two bars into the returning phrase, skipping
the one-time opening. Try it on the full mix or isolate the bass first.
Closing the score restores the repeat setting. The offline player uses the
same controls and needs the adjacent `Recordings` folder.

To prepare the current Explorer, build the [Beacon pair](#northstar-beacon)
and use a fresh `$NORTHSTAR_CONTENT/northstar/sounds` directory. Keep the
resulting `Recordings/` beside the HTML file.

```sh
mkdir -p "$NORTHSTAR_CONTENT/northstar/sounds"
cargo run --locked -p crystal-assets --features pack-authoring --example sound_explorer -- \
  --linked content-packs/minnesota-beacon-fieldwork-v07.crystalpack \
  "$NORTHSTAR_CONTENT/northstar/sounds/index.html"
```

For the earlier regional album, choose a fresh external directory for
`LISTEN` and a new ignored pack path for `SCORE`. Use the original local
Wild Rice score pack as input. The graphical client plays *Ice-Out* once
during the opening film, then starts the separate title track *Headwaters*.

```sh
cargo run --locked -p crystal-assets --features pack-authoring --example prairie_score -- \
  content-packs/minnesota-wildrice-v04.crystalpack "$SCORE" "$LISTEN"
cargo run --locked -p crystal-assets --features pack-authoring --example sound_explorer -- \
  --linked "$SCORE" "$LISTEN/Music and Cry Explorer.html"
```

Run `node tools/northstar-dex-audio-smoke.mjs http://127.0.0.1:3047` against
the staged site for desktop and touch checks of the Pokédex previews,
the opening, and the return from the final bar to the first repeating bar.
Set `NORTHSTAR_MOUNT=/northstar/` when the shell is mounted under that path.

### Harbor V11 offline game packs

To prepare separate offline game packs, use the `crystal-assets` Rust binary
`pack_northstar_harbor` with the `pack-authoring` feature. It takes both
original Mothlight Wilds archives and the verified Harbor V11 score archive.
Run it from the checkout with fresh, ignored output names.

```sh
pack_northstar_harbor \
  content-packs/minnesota-mothlight-wilds.crystalpack \
  content-packs/minnesota-mothlight-wilds.hosted.crystalpack \
  content-packs/minnesota-harbor-v11.crystalpack \
  content-packs/minnesota-harbor-wilds-v01.crystalpack \
  content-packs/minnesota-harbor-wilds-v01.hosted.crystalpack
```

The two outputs keep Wilds game content and add the Harbor score and active
voices. They require a client with the Harbor save policy. On first use of
an empty slot, the client checks the matching Wilds edition first and copies
a validated checkpoint into the new slot. The original slot stays intact.
The standalone score archive comes from another revision and is only an
audio input for this build.

For either edition, set `CRYSTAL_HARBOR_PARENT` to its original Wilds file,
`CRYSTAL_HARBOR_TARGET` to its new file and `CRYSTAL_PRAIRIE_PACK` to Harbor
V11. The ignored `prairie_score` test `harbor_preserves_wilds_and_matches_the_explorer`
compares the programs, assignments and unaffected game content. The
`crystal-runtime` test `harbor_saves` uses temporary slots to verify copying,
resuming with the new route music and keeping an existing destination.

## Minnesota conversations

The [Voices build and interaction checks](../planning/minnesota/STORY.md#voices)
use the Field Notes pair and a client with save policy 22. Use the standard
archive for the desktop client. A new slot can copy an eligible earlier save
and leaves its original slot intact.

## Early training on Routes 1–4

Each route has two trainers who watch the full width of the path. Each
brings one partner. Once you win, you can pass freely in either direction.
All the other trainers can be skipped together. The listed XP totals
include every trainer on that route, with no wild battles or gym rewards.

| Route | Required trainers | Optional trainers | Levels | Total XP |
| --- | --- | ---: | ---: | ---: |
| 1 | Kit and Art | 13 | 2–4 | 868 |
| 2 | Jeb and Edna | 13 | 6–8 | 1,907 |
| 3 | Runa and Neve | 14 | 9–12 | 3,883 |
| 4 | Lou and Van | 12 | 13–16 | 3,792 |

Build from the [Route 1 practice pair](#route-1-practice) below with
fresh output paths. Keep the matching web client and both packs together.
The client recognizes the previous Route 1 edition and its parent chain.

```sh
cargo build --locked --profile test -p crystal-assets --bin pack_northstar_dialogue_revision
"${CARGO_TARGET_DIR:-target}/debug/pack_northstar_dialogue_revision" --early-routes \
  content-packs/minnesota-route-one-v01.crystalpack \
  content-packs/minnesota-route-one-v01.hosted.crystalpack \
  content-packs/minnesota-early-routes-v01.crystalpack \
  content-packs/minnesota-early-routes-v01.hosted.crystalpack
export MN_EARLY_ROUTES_PACK="$PWD/content-packs/minnesota-early-routes-v01.hosted.crystalpack"
cargo test --locked -p crystal-assets --lib --features test-fixtures \
  early_route_trainers_trigger_once_and_prepare_each_starter_for_four_gyms -- --ignored
```

## Route 1 practice

This revision branches from the Mothlight Wilds web campaign. Brook,
Josie and Pat keep their original positions and victory flags. Twelve
new trainers each have a separate flag. They give 750 XP together.
Clearing all 15 with one level 5 starter earns 868 XP and reaches level 12.
Only the tile directly in front of each trainer starts an automatic battle.
North of the first grass, Nelson Farm offers free healing.

Use the original Wilds pair and fresh output paths from the repository root.
Build the matching browser client with the Route 1 compatibility policy.

```sh
cargo build --locked --profile test -p crystal-assets --bin pack_northstar_dialogue_revision
"${CARGO_TARGET_DIR:-target}/debug/pack_northstar_dialogue_revision" --route-one \
  content-packs/minnesota-mothlight-wilds.crystalpack \
  content-packs/minnesota-mothlight-wilds.hosted.crystalpack \
  content-packs/minnesota-route-one-v01.crystalpack \
  content-packs/minnesota-route-one-v01.hosted.crystalpack
export MN_ROUTE_ONE_PACK="$PWD/content-packs/minnesota-route-one-v01.hosted.crystalpack"
cargo test --locked -p crystal-assets --lib --features test-fixtures \
  route_one_trainers_trigger_once_and_prepare_each_starter_for_rochester -- --ignored
```

Use the standard output for `core-modular.browser.crystalpack` in the
[web build](#local-staging). The served `/realtime-clock.browser.crystalpack`
should match the hosted output byte for byte.

## Lena's field test

Use the standard and hosted [Ice-Out Wilds pair](minnesota-score.md#rebuilding-the-ice-out-editions)
as the two inputs. The publisher adds the Lakelight lessons, Lena's eight
stops and the Rochester field test. It checks the parent identities, rebuilds
the hosted overlays, and reads back both outputs. Choose fresh, ignored
output paths. Keep the original packs and saves.

```sh
cargo run --locked --profile test -p crystal-assets --bin pack_northstar_friend -- \
  content-packs/minnesota-ice-out-wilds-v01.crystalpack \
  content-packs/minnesota-ice-out-wilds-v01.hosted.crystalpack \
  content-packs/minnesota-friend-v02.crystalpack \
  content-packs/minnesota-friend-v02.hosted.crystalpack
```

For the scored release, use both v02 outputs above. First Light adds Lena's
conversation and battle themes. Both tracks are available in the linked
Music and Cry Explorer when exported from this edition.

```sh
cargo run --locked --profile test -p crystal-assets --bin pack_northstar_harbor -- \
  --first-light content-packs/minnesota-friend-v02.crystalpack \
  content-packs/minnesota-friend-v02.hosted.crystalpack \
  content-packs/minnesota-first-light-v01.crystalpack \
  content-packs/minnesota-first-light-v01.hosted.crystalpack
```

For the local [Field Notes dialogue revision](../planning/minnesota/STORY.md#field-notes),
use both First Light outputs as parents. Its journal, phone calls and
Tamarack illustrations also require the updated client.

Use the final standard output with the desktop player's `--pack` option or supply it
as `core-modular.browser.crystalpack` to the server. The server applies the
clock and customization overlays. Compare the resulting
`/realtime-clock.browser.crystalpack` against the hosted output. When restoring
progress, the current slot takes priority, then the matching Friend checkpoint
and the previous live Harbor Lakelight release. The original slot stays intact.

| Your first partner | Lena's partner | Advantage |
| --- | --- | --- |
| Kindlit | Birchit | Water over Fire |
| Birchit | Pouchid | Grass over Water |
| Pouchid | Kindlit | Fire over Grass |

Boxing or evolving your starter keeps that first choice intact. Lena's duck
opens each match. Her other recruits use damaging attacks against the types
in your current party, taking both types into account. A solo player faces
Tapduck and her level 8 starter on the bluff. If you bring company she can
bring a third partner. Reed keeps Crookit.

Lena walks up to you on Route 1 and heads to Nelson Farm after the photo.
Talk to her inside, then follow her west to the stairs by the cave. She
waits there until you catch up and climbs to the bluff. Beat any two of
Brook, Josie and Pat, then win against Lena on the bluff. Previous trainer wins
count. You still need to deliver Ivy's envelope. Earning the Care Badge
before upgrading keeps Rochester open. After that first test, the five
later matches are optional. Each requires the previous win and the story
milestone shown below. Open Journal → Lena for your next goal.
Use Up and Down to browse the six photos.

| Match | Available after | Starter level |
| --- | --- | --- |
| Route 1 bluff | Farm visit and two Route 1 wins | 8 |
| Route 2 bridge | Badge 1 | 16 |
| Brainerd | Badge 4 | 28 |
| Duluth | Badge 7 | 38 |
| Ely | Badge 8 | 47 |
| Winona, repeatable | Becoming Champion | 60 |

## Minnesota in 3D

The desktop client selects 3D for Minnesota packs. Authored pixel art
remains the source for textures, creature models, and the classic F3 view.
Models are built on first use from the current pack's front and back artwork.
Map Pokémon, Surf mounts and battles share those models. A battle uses the
encounter location when the camera can frame it. A restored or scripted battle
without a suitable location uses a 3D stage for the local environment.

Desktop `GEOTHITE_REDUCED_MOTION=1` and the browser's reduced motion setting
keep optional portraits and idle effects still. Attacks, hits and movement
continue to follow the game clock. The terminal keeps its painted and text views.

Build the desktop client with the default features and an existing local pack.
The [Battles guide](northstar-battles.md) covers the pack inputs.

```powershell
cargo build --locked --release -p crystal-bevy --features desktop-app --bin crystal-bevy
```

For a separate Windows copy, place the release executable in a fresh folder as
`Geothite.exe`, copy `assets/open-models` into the same relative location
there, include `LICENSE` and copy the native pack there as
`core-modular.crystalpack`. From that folder, run
`.\Geothite.exe --check-installation` to verify the pack, artwork and save
directory. Run `.\Geothite.exe` to open the title screen.

### First Light location check

Use the standard First Light pack built from the Friend v02 pair above.
The native client and the location renderer share the same Minnesota
scenery. From the repository root in PowerShell, use the pinned Rust
toolchain, the local artwork in `assets/open-models`, and a Cargo target
directory with enough space for the optimized development build.

```powershell
cargo build --locked --profile dev --jobs 3 -p crystal-bevy --features desktop-app,performance-audit --example performance_audit --example render_at_location --bin crystal-bevy
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
$pack = (Resolve-Path "content-packs/minnesota-first-light-v01.crystalpack").Path
& "$target/debug/crystal-bevy.exe" --pack $pack --check-installation --save-path "$target/installation-check.crystalsave"
```

For normal desktop play, start `crystal-bevy.exe` with just `--pack $pack`.
For a fixed camera on the Mille Lacs fishing pier, use a separate PowerShell
session with the same `$target` and `$pack` values.

```powershell
$env:CRYSTAL_RENDER_TEST_HEADLESS = "1"
$env:CRYSTAL_RENDER_TEST_CAPTURE_TARGET = "image"
$env:CRYSTAL_RENDER_TEST_CAMERA = "0 0 35 0"
$env:GEOTHITE_REDUCED_MOTION = "1"
& "$target/debug/examples/render_at_location.exe" --pack $pack --map MnMilleLacs --x 24 --y 22 --hour 12 --view 3d --screenshot "$target/mille-lacs.png"
```

Use the Town Map's `TOWN_MAPS` in
`crates/crystal-bevy/src/bevy_shell/minnesota_atlas_routes.rs` for regional
coverage. Lake Itasca and Mille Lacs both appear there, though the pack
classifies their outdoor maps as routes. The State Fairgrounds are an
additional location.

From the repository root, `./tools/render-minnesota-towns.ps1 -List` checks
the camera locations against that list. Pass `-Map MnLakeItasca,MnBoundaryWaters`
to inspect just the two timber crossings. Omit both options to render every
destination into `$target/town-renders`. The script uses the same location
renderer, restores the caller's camera settings, and never opens a save.

## Minnesota gameplay update

Use the updated client and both verified [Beacon v7 archives](#northstar-beacon).
This local revision needs two fresh output paths in the ignored content
directory. The Rust builder verifies the parents, applies the same changes
to the standard and hosted editions and reads back both archives.

```sh
cargo run --locked --profile test -p crystal-assets --bin pack_northstar_dialogue_revision -- \
  --polish content-packs/minnesota-beacon-fieldwork-v07.crystalpack \
  content-packs/minnesota-beacon-fieldwork-v07.hosted.crystalpack \
  content-packs/minnesota-polish-v01.crystalpack \
  content-packs/minnesota-polish-v01.hosted.crystalpack
```

Use the standard output for the [local desktop build](#minnesota-in-3d).
Continue imports compatible Beacon progress into a separate slot. These
files stay local until a separate release.

* The Journal shows the levels Lena and Varel will use against your party.
  At Dispatch, in the mine and at the intake, press Down for a clue and
  again for exact directions. Up hides a hint. ICE Evidence tracks six
  optional discoveries. After the rescue, tell Jo at home what you found.
* With the Map Card, press Select on a marked Journal page to open its
  guide. The guide offers train connections between stations you have
  visited when a ride saves walking. A pins or unpins the trip. Saving
  remembers your pin.
* The Pokédex Area page distinguishes patches, route sections and river
  reaches. A percentage is the share of grass or Surf encounters at the
  listed site and time. It does not include the chance of starting a battle.
* Press Start on the compact move list to check the field. Highlight a
  healthy reserve to see its matchup and entry hazards. TM counters
  show which party members can learn or already know the move.
* With HM Cut and the Prairie Badge, face a tree and press A. A healthy
  partner can help without replacing a move. The [Gym guide](../planning/minnesota/GYMS.md)
  covers alternate routes in St. Paul, Brainerd and Bemidji.
* See the [battle and fishing notes](../planning/minnesota/revisions/polish-v01/battles.md)
  for opening trainers, Minneapolis EXP, Reed at Union Depot, Mississippi
  encounters and the five League rematches.

## Northstar Beacon

Start with the exact standard and hosted [Returning Current](#northstar-returning-current)
archives. Use the updated client for party assistance, Journal directions,
trainer rewards and save import. The builder checks both parents, compares
the hosted rebuild with a direct update and verifies each output on disk.
It requires two fresh, ignored output paths. The hosted file stays local
until explicitly deployed.

```sh
cargo run --locked --profile test -p crystal-assets --bin pack_northstar_dialogue_revision -- \
  --beacon content-packs/minnesota-current-v01.crystalpack \
  content-packs/minnesota-current-v01.hosted.crystalpack \
  content-packs/minnesota-beacon-fieldwork-v07.crystalpack \
  content-packs/minnesota-beacon-fieldwork-v07.hosted.crystalpack
```

For local desktop play, use the standard archive with the
[Windows build](../tools/build-desktop.ps1) tools. To keep an existing
installation separate, give the new copy a fresh directory and omit the
shortcut. The installer checks the archive and 3D art before installing.

```powershell
./tools/build-desktop.ps1 -Action Install -NoShortcut -Profile dev `
  -Pack content-packs/minnesota-beacon-fieldwork-v07.crystalpack `
  -InstallDirectory "$env:USERPROFILE/Games/Northstar-Beacon-v7"
```

For a fresh dev executable already in `$env:CARGO_TARGET_DIR/debug` and
existing release validators, add `-SkipBuild` and
`-ValidatorDirectory "$env:CARGO_TARGET_DIR/release"` to that command.

Finish an active battle or scene on the old edition before switching.
Open `Geothite.exe` in the new folder. An eligible idle checkpoint imports into
a separate slot. Beacon v7 checks Beacon v6, v5, v4, v3, v2, the original Beacon and
Returning Current in order, preferring the matching edition. Existing Fair stamps,
partner assistance and unclaimed ring toss prizes carry over.

Beacon v7 builds Jackrabbit, Whitecaps and Switchback from the current
trainer scores. The three trainer approach cues stay the same. Build Sound
Explorer from the new standard archive so its full mixes, isolated parts
and loop points match the game.

The [Side Trips index](../planning/minnesota/PROGRESSION.md#neighborhoods)
opens with A from any Side Trips card. Beacon v7 adds three pairs of rooms
with shared activities. Use the updated client to choose a rescue partner,
see the new gym hints and apply reduced EXP for overleveled partners at the
State Fair and in the Mississippi woods.

In Minneapolis, the six rooms of Team ICE headquarters each have a piece
of [evidence](../planning/minnesota/STORY.md#beacon). The updated 3D client
shows the dispatch desk, badge press, shredder and transfer cage. The
[classic drawings](../planning/minnesota/revisions/beacon-v01/headquarters.json)
mark the same fixtures and lettered pads.

The [street plans](../planning/minnesota/revisions/beacon-v01/streets)
open the mill yard in Grand Rapids, distinguish the ski trail from the
south road in International Falls and mark the approaches to the Gyms,
station and lake crossings. To review a location directly, pass the new
standard archive to `tools/render-minnesota-towns.ps1 -Pack` with
`-Map MnGrandRapids,MnInternationalFalls`.

At the State Fair, the ring toss booth is just east of the quiz. For the
[two-ring challenge](../planning/minnesota/PROGRESSION.md#state-fair),
steer with Left and Right. The desktop keyboard uses X for the game's A
button and Z for B. Press X to start the meter and X again to throw.
Use Up and Down to set the power without a timer, then press X once.

The [story](../planning/minnesota/STORY.md#beacon) and
[field choices](../planning/minnesota/PROGRESSION.md#beacon-field-choices)
describe the investigation. The [road guide](../planning/minnesota/revisions/beacon-v01/balance.md)
explains the encounter and EXP changes. These checks use isolated fixtures.
Use matching `.hosted.crystalpack` paths for all eight archives to repeat the
archive checks with the hosted edition.

```sh
export RUST_MIN_STACK=33554432 CARGO_INCREMENTAL=0
export CRYSTAL_CURRENT_TARGET="$PWD/content-packs/minnesota-current-v01.crystalpack"
export CRYSTAL_BEACON_V1="$PWD/content-packs/minnesota-beacon-v01.crystalpack"
export CRYSTAL_BEACON_V2="$PWD/content-packs/minnesota-beacon-midway-v02.crystalpack"
export CRYSTAL_BEACON_V3="$PWD/content-packs/minnesota-beacon-streets-v03.crystalpack"
export CRYSTAL_BEACON_V4="$PWD/content-packs/minnesota-beacon-ice-v04.crystalpack"
export CRYSTAL_BEACON_V5="$PWD/content-packs/minnesota-beacon-trails-v05.crystalpack"
export CRYSTAL_BEACON_V6="$PWD/content-packs/minnesota-beacon-score-v06.crystalpack"
export CRYSTAL_BEACON_TARGET="$PWD/content-packs/minnesota-beacon-fieldwork-v07.crystalpack"
export CRYSTAL_GRANDSTAND_PACK="$CRYSTAL_BEACON_TARGET"
export CRYSTAL_KEEPSAKES_PACK="$CRYSTAL_BEACON_TARGET"
export CRYSTAL_RESCUE_CAPTURE="$(mktemp -d)"
cargo test --locked -p crystal-assets --test prairie_score -- --include-ignored beacon_only_replaces trainer_battles_keep
cargo test --locked -p crystal-runtime --lib beacon_v6_
cargo test --locked -p crystal-assets --lib -- --include-ignored beacon_ neighborhoods:: field_battles:: field_gyms:: brainerd_north_grass canonical_dialogue_fits_native_pages --test-threads=2
cargo test --locked -p crystal-runtime --test current --test harbor_saves beacon -- --ignored --test-threads=2
cargo test --locked -p crystal-core --lib -- systems::battle_rewards::tests:: fair_ring_toss
cargo test --locked -p crystal-voxel-view -p crystal-bevy --lib --features crystal-bevy/voxel-view -- headquarters_ northstar_journal ring_toss:: rescue_line:: northstar_rescue
cargo test --locked -p crystal-bevy --lib --features voxel-view -- --include-ignored grandstand:: fair_passport beacon_hall_ beacon_trainer_ beacon_trip_index beacon_rescues northstar_dex:: --test-threads=2
```

To check the Start menu, Journal and pinned routes against the same pack,
run these isolated fixtures from the repository root. The Rust test
writes native 160 × 144 previews into a fresh temporary directory. The
browser tests use simulated saves and gamepads.

```sh
export CRYSTAL_KEEPSAKES_CAPTURE="$(mktemp -d)"
export CRYSTAL_ECHOES_FRAMES="$CRYSTAL_KEEPSAKES_CAPTURE"
cargo test --locked -p crystal-bevy --lib -- --include-ignored --test-threads=2 \
  northstar_pause_ journal_navigation_counts tests::northstar_gear:: \
  dispatch_directions_stay care_badge_remembers badge_six_keeps
node --test web-client/save-management.test.mjs web-client/gamepad-controls.test.mjs
```

The dispatch, mine and intake fixtures write isolated checkpoints to
`CRYSTAL_RESCUE_CAPTURE`. Use a fresh directory for each run. Pass a
checkpoint to `render_saved_session` with `--pair` to see the same moment
in both graphical views.

To inspect the other displays, point `CRYSTAL_GRANDSTAND_CAPTURE` at a fresh
ignored directory before running the two Bevy commands. The fixtures
write PNGs of the Fair, trainer and Hall scenes. The throw test records
`toss.rgba` as 600 consecutive 160×144 RGBA frames at 60 Hz.

## Northstar Returning Current

Build both local editions from the exact [Daybreak archives](minnesota-score.md#rebuilding-daybreak).
Run from the repository root with the pinned Rust toolchain and fresh ignored
output paths. The publisher checks the two parents, rebuilds the hosted
overlay, compares its gameplay data with a direct update, and reads both
archives back. It keeps the Daybreak audio bank. Use the updated client for
the new journal, fishing survey and save imports.

```sh
cargo run --locked --profile test -p crystal-assets --bin pack_northstar_dialogue_revision -- \
  --current content-packs/minnesota-daybreak-v01.crystalpack \
  content-packs/minnesota-daybreak-v01.hosted.crystalpack \
  content-packs/minnesota-current-v01.crystalpack \
  content-packs/minnesota-current-v01.hosted.crystalpack
```

The standard archive is for local play. The hosted archive retains the
real-time clock and player customization. Building the pair leaves existing
archives, player slots and the published downloads in place. The save importer
checks the original archive and content identities before writing a new slot.
Finish any active scene or battle on the prior edition before upgrading.

The [progression guide](../planning/minnesota/PROGRESSION.md) covers the
NPC handoffs. The [field guide](../planning/minnesota/revisions/current-v01/field-guide.md)
describes the habitat and trainer checks. These tests use independent
fixtures and temporary slots. Set both environment variables to the hosted
pair to check its save import.

```sh
export CRYSTAL_CURRENT_PARENT=content-packs/minnesota-daybreak-v01.crystalpack
export CRYSTAL_CURRENT_TARGET=content-packs/minnesota-current-v01.crystalpack
cargo test --locked -p crystal-runtime --test current -- --ignored --test-threads=2
cargo test --locked -p crystal-runtime --test harbor_saves current_preserves_daybreak -- --ignored
cargo test --locked -p crystal-bevy -p crystal-voxel-view --lib -- northstar_journal prairie_lab mill_clues
CRYSTAL_KEEPSAKES_PACK="$CRYSTAL_CURRENT_TARGET" cargo test --locked -p crystal-bevy --lib -- --include-ignored 'keepsakes_phone::'
cargo test --locked -p crystal-assets --lib -- --include-ignored 'northstar_current::' 'authored_dialogue::'
```

## Northstar Cast

This edition combines the [new character art](../planning/minnesota/npcs/northstar-v02/README.md)
with the Gyms courts and Battles updates. Use the two [Gyms](#northstar-gyms)
archives and follow the [Cast build and verification steps](../planning/minnesota/npcs/northstar-v02/BUILD.md).
Launch the standard pack from the repository root.

```powershell
cargo run --locked --release -p crystal-bevy --features desktop-app --bin crystal-bevy -- --pack content-packs/minnesota-cast-v01.crystalpack
```

The new slot can import eligible Gyms checkpoints. It leaves the original
save in place. The standalone Trainers edition has a separate save history.

## Northstar Gyms

[Northstar Halls](../planning/minnesota/GYMS.md) contains all eight Minnesota
gyms. Defeat every trainer in each gym before challenging its leader.
Use the [paired build and inspection commands](../planning/minnesota/gyms/README.md#build-and-inspect-the-halls)
with the two local Lifeline packs. Curtain is also supported as a direct
parent. The Lifeline build accepts both Lifeline and Curtain checkpoints.
The new slot keeps earned badges and resets positions inside rebuilt gyms
to their entrance. Existing slots are left intact.

For a local Windows installation, keep the desktop executable beside the
standard pack named `core-modular.crystalpack` and the repository's `assets`
directory. The hosted pack remains a separate local output.

### Northstar Treasures

The [Treasures edition](../planning/minnesota/discoveries/treasures-v01/README.md)
builds from both Gyms v01 archives. Select
`content-packs/minnesota-treasures-v01.crystalpack` with the desktop
command above. Read Winona's Field Station sign for the first tip. Check signs again
after a find, and revisit the side paths with Cut, Rock Smash and Strength.

## Boundary Intake

The intake edition uses the two local Northstar Gyms archives. It retains the
intake's entrances, collision, crew positions and story flags. Build to fresh
ignored paths, keeping both parent files.

```powershell
cargo run --locked --profile test -p crystal-assets --features pack-authoring --bin pack_northstar_intake -- content-packs/minnesota-gyms-v01.crystalpack content-packs/minnesota-gyms-v01.hosted.crystalpack content-packs/minnesota-intake-v01.crystalpack content-packs/minnesota-intake-v01.hosted.crystalpack
```

Use a current client with the intake pack for both the new 3D machinery and
the revised interactions. Older packs keep their original control positions.
In the shelter, read the shutter for the next step. Both sides of the radio
operate the same link.

At the intake, face north from either chevron below a machine. After Reed,
stop the red motor **1**, follow the gold line south and east to close the
sump wheel **2**, then take the blue line west and north to open the bypass
**3**. Recheck a finished machine for directions. The crew still needs to
reach the stairs and finish the head count.

## Boundary Waters · Four Calls

At Boundary Waters, head southeast to Portage Rest. The guide has a tape
from his daughter's first solo canoe trip. Listen at the signs beside the
four stone rings to work out where she went. The survey shelter, medic
and main story are free. Only the optional lake trip needs a permit.

Check in with the ranger at the north end of basecamp. Bring a canoe or
a partner with field access to Surf. The 500 fee covers 30 Safari Balls
and 500 travel steps. Open **Start → Journal** here or on the water.
The red pin marks your position outdoors. Use **Up / Down** for directions
and wildlife notes, and **Right** to turn back to Field Notes.

For a single outing, try Reed, Pine, Granite, then Quiet. At Granite, launch
just south of the sign and follow the eastern channel. The ranger just
south of Quiet Camp can take you back. Any order works and the journal
keeps each call across trips. Nothing needs to be caught. Return to the
guide for Mystic Water and ask to hear the tape again. If your item
pocket is full, make room and talk to him again.

The shoreline plan in `planning/minnesota/revisions/boundary-v02` covers
basecamp and all six outdoor lake sections. Each character marks one
32-pixel block. A dot keeps the original terrain, a tilde opens water,
a plus adds a walking path and a lowercase o adds a grassy landing.
The compiler rejects edits on existing routes, actors and map edges.

This local edition uses both Gyms v01 packs. Build to fresh ignored paths
from the repository root. The hosted file retains the hosted settings.

```powershell
cargo run --locked --profile test -p crystal-assets --bin pack_northstar_boundary -- content-packs/minnesota-gyms-v01.crystalpack content-packs/minnesota-gyms-v01.hosted.crystalpack content-packs/minnesota-boundary-v02.crystalpack content-packs/minnesota-boundary-v02.hosted.crystalpack
```

Open an existing build with a current desktop client.

```powershell
cargo run --locked --release -p crystal-bevy --features desktop-app --bin crystal-bevy -- --pack content-packs/minnesota-boundary-v02.crystalpack
```

The waterways test reads the map collision in both packs. For the clockwise
trip above, it considers every dry square next to each sign and the return
ranger. The shortest trip takes 309 steps, down from 351 in Gyms v01.
That leaves 191 steps to explore. The new landings and channels add 72 land
squares and 984 water squares. The test also checks that every existing
passable square keeps its terrain.

Use the following checks for the route, landmarks, journal and guide.
The controller tests use temporary checkpoints.

```powershell
$env:CRYSTAL_INTERIOR_PACK = (Resolve-Path content-packs/minnesota-boundary-v02.crystalpack).Path
$env:CRYSTAL_BOUNDARY_BASE = (Resolve-Path content-packs/minnesota-gyms-v01.crystalpack).Path
$env:RUST_MIN_STACK = "67108864"
cargo test --locked -p crystal-assets --test boundary_waterways -- --ignored
cargo test --locked -p crystal-voxel-view --lib minnesota_streets::boundary
cargo test --locked -p crystal-bevy --lib -- boundary_painted_water
cargo test --locked -p crystal-bevy --lib -- northstar_journal::waters::tests
cargo test --locked -p crystal-bevy --lib -- --ignored --test-threads=1 safari_expedition::camp_calls safari_public_boards_keep_trails_free
cargo test --locked -p crystal-runtime --lib runtime_safari::tests
```

## Northstar Trainers

The [trainer art and build guide](../planning/minnesota/npcs/northstar-v01/README.md)
covers all 51 character designs, the two Keepsakes inputs, native sprite
checks and checkpoint compatibility. Trainers is a separate local edition
from Battles and Grandstand.

## Lake Country moves

Lake Country adds 60 shared moves to the Polish edition and replaces the
animations for its 40 regional moves. The original 251 moves keep their
programs. Each new move has three to seven learners, and all 225 active
Minnesota Pokémon learn at least one.
The [lesson guide](../planning/minnesota/pokemon/BALANCE.md#lake-country-moves)
lists all 280 lessons, including which form learns each move. Each new
move also appears on a different trainer team. An eligible idle Polish or
Lake Country v01 checkpoint keeps its party moves and spent PP. Visit the
Move Reminder for missed lessons.

The builder takes both local Polish archives and writes a fresh pair.
Keep the inputs, outputs, and saved games outside version control.

```sh
cargo run --locked -p crystal-assets --bin pack_northstar_dialogue_revision -- \
  --lakecountry \
  content-packs/minnesota-polish-v01.crystalpack \
  content-packs/minnesota-polish-v01.hosted.crystalpack \
  content-packs/minnesota-lakecountry-v02.crystalpack \
  content-packs/minnesota-lakecountry-v02.hosted.crystalpack
```

For local play use the standard `minnesota-lakecountry-v02.crystalpack`
with a client from this checkout. The hosted archive is a separate output.
The drawings use the existing object commands, palettes and audio bank.
All 100 regional moves have a cast sound and a second cue at contact or
when a support effect takes hold. In single and double battles the cast
can interrupt the page click, and the second cue can interrupt a long cast.
These playback changes work with existing packs.
The second 30 moves cycle through four poses as they travel. All eleven
support moves omit the hit star that triggers recoil. Talus Trap raises
spikes on the opposing side, while Prairie Sun and Squall Line change
the weather overhead.

For a browser release set `CRYSTAL_NORTHSTAR_MOVE_GALLERY` to the external
`Minnesota-Moves.html` capture gallery before staging the pages. The stager
publishes it at `/minnesota-moves.html` and links it from the Pokédex Moves
page. Keep the generated gallery and frame captures out of Git.

## Northstar Headwaters

Headwaters pairs [seven updated outdoor maps](../planning/minnesota/ROUTES.md#headwaters)
with [postgame starter access](../planning/minnesota/PROGRESSION.md#starter-families).
Use the matching client and both [Voucher](#rochester-gym-voucher) parents.
Choose fresh ignored output paths for the two editions.

```sh
cargo run --locked -p crystal-assets --bin pack_northstar_dialogue_revision -- \
  --headwaters \
  content-packs/minnesota-voucher-v01.crystalpack \
  content-packs/minnesota-voucher-v01.hosted.crystalpack \
  content-packs/minnesota-headwaters-v01.crystalpack \
  content-packs/minnesota-headwaters-v01.hosted.crystalpack
```

Save policy 39 accepts the two Voucher identities. The player's original
choice, party, storage and existing research claims carry over. The new
pack's `MN_POSTGAME_STARTERS` marker enables the wild encounter rule.
The matching client supplies the new landmarks and location hints.

## Rochester Gym voucher

The browser campaign uses the [Minnesota Trails](#minnesota-trails)
archives as parents. Use a fresh pair of ignored output paths.

```sh
cargo run --locked -p crystal-assets --bin pack_northstar_dialogue_revision -- \
  --voucher \
  content-packs/minnesota-trails-v01.crystalpack \
  content-packs/minnesota-trails-v01.hosted.crystalpack \
  content-packs/minnesota-voucher-v01.crystalpack \
  content-packs/minnesota-voucher-v01.hosted.crystalpack
```

The publisher installs the [revised conversations](../planning/minnesota/STORY.md#who-knows-what)
and adds both Trails identities to save policy 38. The browser client
supplies the matching Journal, phone calls and radio bulletins.
The existing bluff victory unlocks the stamp on **Journal → Lena → 02**
and admits the trainer to Rochester Gym. There's no Pack slot to clear or
item to use. Trainers who already passed keep the stamp, and the Care Badge
still grants entry independently. Ivy's delivery is checked at Varel's court.

## Minnesota Trails

The [route changes](../planning/minnesota/ROUTES.md#trails-revision),
[20 single-file paths](../planning/minnesota/ROUTES.md#single-file-paths)
and [five wider mazes](../planning/minnesota/ROUTES.md#side-mazes) use
the standard and hosted Lake Country v02 archives as parents. The
builder writes a new pair with save policy 37. Use fresh ignored paths
and keep the parents for players with older saves.

The Trails pair supplies the [clearings, shortcuts and local rumors](../planning/minnesota/ROUTES.md#hidden-clearings-and-shortcuts).
The 2D client uses its encounter zones for the overhanging branches and
its collection flags for the Trails journal. Older packs keep their
existing terrain and journal sections.

The first healthy, non-egg Minnesota Pokémon marked LEAD in the PKMN
menu follows one square behind the trainer on foot. Use SWITCH to change
the leader. The partner yields to scripted scenes and occupied squares
and never changes collision or the save. The party list, status tabs and
storage use the same 16-pixel artwork, including the shiny palette.
Both menu poses share a single crop so the face stays centered as the
feet move. Reduced motion holds the resting pose in menus.

```sh
cargo run --locked -p crystal-assets --bin pack_northstar_dialogue_revision -- \
  --trails \
  content-packs/minnesota-lakecountry-v02.crystalpack \
  content-packs/minnesota-lakecountry-v02.hosted.crystalpack \
  content-packs/minnesota-trails-v01.crystalpack \
  content-packs/minnesota-trails-v01.hosted.crystalpack
```

## Lakelight signatures

The [twelve signature moves](../planning/minnesota/pokemon/BALANCE.md#lakelight-signatures)
bring both editions to 291 moves. Each attack has hand-drawn tiles, a
battler gesture, a 3D effect, and two new sounds. The battle script starts
the first sound during the windup and the second on the first frame of
contact. The Pokédex exporter reads the same lessons as the game.

Choose the pair that matches your campaign. Harbor Wilds retains the
Harbor score and scenery and receives the earlier nine Battles moves,
learnset updates, Fire/Water softshell typing and battle scripts. Puzzle
Gyms already includes those changes and keeps its Gym courses and Master
teams. The builder checks both parent identities and refuses to overwrite
an existing output. All packs stay local and ignored.

Run from the repository root with the pinned toolchain. The commands
below use the default Cargo target directory. On Windows with MSVC,
the local verification used the test profile and a 64 MiB stack. For an
unoptimized build, run `editbin /STACK:67108864` on each newly built local
tool in a Visual Studio developer shell before using it.

```sh
export CARGO_INCREMENTAL=0
bin="${CARGO_TARGET_DIR:-target}/debug"
cargo build --locked -p crystal-assets --bin pack_northstar_lakelight \
  --bin verify_crystalpack --bin audit_pokemon_balance
for pair in harbor-wilds:lakelight puzzle-gyms:lakelight-gyms; do
  parent="content-packs/minnesota-${pair%:*}-v01"
  output="content-packs/minnesota-${pair#*:}-v01"
  "$bin/pack_northstar_lakelight" "$parent.crystalpack" "$parent.hosted.crystalpack" \
    "$output.crystalpack" "$output.hosted.crystalpack"
  for edition in '' .hosted; do
    pack="$output$edition.crystalpack"
    "$bin/verify_crystalpack" "$pack" --desktop --audio
    "$bin/audit_pokemon_balance" "$pack" planning/minnesota/pokemon --check-active
  done
done
```

Use the standard output with the updated native client’s `--pack` option.
The matching hosted output is for browser builds. Prior save files remain
separate. The updated runtime can copy an eligible checkpoint into an empty
slot and keeps existing moves and PP. The Move Reminder offers missed lessons.

### Preview the twelve moves offline

Use a fresh capture directory and an output file outside the checkout.
The Rust exporter checks the pack identity, lesson, move and audio cues
against the native captures. It embeds the battle frames and stereo
sound in one local HTML file. Choose **Play all** or use **Impact** to
inspect the first frame of contact. Switch between **Back** and **Front**
to see the attack from either side. **Shiny** changes the attacker's palette.

```sh
export RUST_MIN_STACK=67108864 CARGO_INCREMENTAL=0
export CRYSTAL_BATTLES_PACK="$PWD/content-packs/minnesota-lakelight-v01.crystalpack"
export NORTHWOODS_ANIMATION_MOVES=HIVE_RIVET,SAP_FLARE,BANK_SHOT,POLE_STAR,LOON_ECHO,GREY_TAG,HERD_ROLL,BOG_CHORD,TILE_VEIL,RUNE_STOMP,PATINA_FANG,PAW_TRAIL
export NORTHWOODS_ANIMATION_RENDER_DIR="$(mktemp -d)"
CRYSTAL_RENDER_TEST_HEADLESS=1 CRYSTAL_RENDER_TEST_CAPTURE_TARGET=image \
  cargo test --locked -p crystal-bevy --lib -- \
  northwoods_moves_render_native_frames_both_sides_and_cleanup
cargo run --locked -p crystal-assets --example lakelight_showcase -- \
  "$CRYSTAL_BATTLES_PACK" "$NORTHWOODS_ANIMATION_RENDER_DIR" "$HOME/Lakelight.html"
```

Use `NORTHWOODS_ANIMATION_REVIEW_ONLY=1` on the capture command for a
shorter player-side recording. Leave it unset to check both sides and
both palettes. These checks use isolated battles without a save.

To include **3D**, build the [native battle study](battle-3d-performance.md#minnesota-signature-moves)
and record each learner into `study-MOVE_ID` under a fresh directory.
Use the same pack for both captures. For example, the following records
Goalossus. Repeat for the other eleven [learners](../planning/minnesota/pokemon/lakelight-moves.json)
using each entry's `runtime_name` and move ID.

```sh
studies="$(mktemp -d)"
CRYSTAL_CAPTURE_CLOCK=game CRYSTAL_CAPTURE_FPS=30 \
CRYSTAL_RENDER_TEST_HEADLESS=1 CRYSTAL_RENDER_TEST_CAPTURE_TARGET=image \
  "${CARGO_TARGET_DIR:-target}/release/examples/immersive_battle_3d" \
  "$CRYSTAL_BATTLES_PACK" --wild-species GOALOSSUS --study-move BANK_SHOT \
  --size 640x480 --record-on-move --record "$studies/study-BANK_SHOT" --seconds 2
```

Pass `"$studies"` after a fresh HTML output path in the showcase command.
The exporter checks the modeled species, move, clock and first hit against
the classic sound cue. The player starts in 3D and preserves the playhead
when switching views. It uses JPEG for the 3D frames and lossless PNG for
the classic art.

## Northstar Battles

The [Battles build and verification guide](northstar-battles.md) covers
the two local Keepsakes inputs, native 2D battle art, 279 moves and
checkpoint compatibility. The [balance notes](../planning/minnesota/pokemon/BALANCE.md)
list the seven new attacks, their effects and the levels at which each
species can learn them.

## Northstar Afterglow

From Route 5, head south into Minneapolis and follow Route 4 east to
St. Paul. Walk north on Snelling Avenue through **Gate 5** in the Fair
Annex. Both lanes lead to the southeast plaza. Look for red checks at the Midway,
warm brick along Food Row, wooden boards at the Barn and blue diamonds
around Dairy. The compass arrows are part of the pavement. Walk right over
them. Follow the lane west of the Grandstand into **Star Garden**, or
circle around the far end of Food Row to **Lemonade Lookout**. Read the
sign in each clearing for a clue to a souvenir.

**Start → Journal** opens the Fair Passport on the grounds and in all three
halls. **Up** opens the pocket map. Cycle its stops with the arrows or A.
Mint marks your position, or the hall door if you're inside. Red marks your
destination. **Down** from the passport opens Midway Games.

Pick a game with Up or Down. Left or Right switches between Open and Gold.
A starts a round. B backs out. Practice costs nothing and has no timer.

| Game | How to play |
| --- | --- |
| Corn Roast | A turns the selected ear and its horizontal and vertical neighbors. A plus marks an ear that will turn gold and a minus marks one that will turn raw. Watch NEXT to plan a flip that gets all nine golden at once. |
| Hay Slide | Steer Oatlet along the dotted paths. Brackets show where she will stop. Gold marks a route that picks up hay. Collect every bale. A resets the board. |
| Giant Wheel | Follow the arrow across the sunset. Press A when focus locks. Each of the three subjects fills a frame on the film strip. You can retry a missed shot. |

Both courses count toward the picture. Gold offers a different grill,
barn layout and three new camera subjects. Ribbons persist after saving.
Leaving a puzzle discards that attempt. After a win, visit the barn or
catch the guests at the corn stand and wheel between 10 a.m. and 2 p.m.
Each game leaves a print in **Pokégear → Photo Album**.

Win all three and conduct **The Last Note** in either order. Follow the
red balloon pin on the map to meet the girl on the west lawn. You can
come back later for the group picture. Check the Fair Line afterward.

### Local build

Start from both [Grandstand v1](#northstar-grandstand) archives. Afterglow
is a separate edition with its own save identity. It accepts compatible
Grandstand checkpoints and inherited saves. The publisher requires two
fresh output paths. Keep both packs local and ignored.

```sh
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864
cargo build --locked -p crystal-assets --features pack-authoring \
  --bin pack_northstar_afterglow --bin verify_crystalpack
bin="${CARGO_TARGET_DIR:-target}/debug"
"$bin/pack_northstar_afterglow" \
  content-packs/minnesota-grandstand-v01.crystalpack \
  content-packs/minnesota-grandstand-v01.hosted.crystalpack \
  content-packs/minnesota-afterglow-v01.crystalpack \
  content-packs/minnesota-afterglow-v01.hosted.crystalpack
for ext in '' .hosted; do
  "$bin/verify_crystalpack" "content-packs/minnesota-afterglow-v01$ext.crystalpack" --desktop --audio
done
```

The exterior uses the original four-channel Midway score. The other 602
audio programs are preserved. Both archives use the same events, booth
locations and walking lanes. The [overworld plan](../planning/minnesota/zones/afterglow-fairgrounds.txt)
is one character per metatile. The [publisher](../crates/crystal-assets/src/northstar_afterglow/grounds.rs)
checks it against the parent terrain and rejects lost approaches or
unreachable clearings with the entire crowd in place.
Use the desktop build and external artwork
from [Minnesota in 3D](#minnesota-in-3d). On Windows the local build links
the existing application icon.

```powershell
$res = (Resolve-Path -LiteralPath 'target\desktop-build\geothite.res').Path
cargo rustc --locked -p crystal-bevy --bin crystal-bevy --features desktop-app -- -C link-arg=$res
```

Install in a fresh external folder with the raw Afterglow archive named
`core-modular.crystalpack`, the client named `Geothite.exe`, `LICENSE` and
`assets/open-models`. Run `.\Geothite.exe --check-installation` there.
Open `.\Geothite.exe` to play. F3 switches between 3D and classic graphics.

### Isolated checks

```sh
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864
export CRYSTAL_RENDER_TEST_HEADLESS=1 CRYSTAL_RENDER_TEST_CAPTURE_TARGET=image
cargo test --locked -p crystal-assets --lib canonical_dialogue_fits_native_pages
cargo test --locked -p crystal-voxel-view --lib -- fair_midway fair_booths fair_avenue fair_paving minnesota_fair
for ext in .hosted ''; do
  export CRYSTAL_AFTERGLOW_PARENT="$PWD/content-packs/minnesota-grandstand-v01$ext.crystalpack"
  export CRYSTAL_AFTERGLOW_PACK="$PWD/content-packs/minnesota-afterglow-v01$ext.crystalpack"
  cargo test --locked -p crystal-runtime --lib afterglow_preserves -- --ignored
  export CRYSTAL_RENDER_TEST_PACK="$CRYSTAL_AFTERGLOW_PACK"
  export CRYSTAL_GRANDSTAND_PACK="$CRYSTAL_AFTERGLOW_PACK"
  export CRYSTAL_KEEPSAKES_PACK="$CRYSTAL_AFTERGLOW_PACK"
  cargo test --locked -p crystal-bevy --lib -- --include-ignored --test-threads=2 \
    afterglow_ grandstand:: fair_passport renderer_policy:: \
    keepsakes_all_call_branches_and_album_entries_fit
done
```

## Northstar Grandstand

To leave the State Fair, follow the brick avenue east to the southeast
plaza. Turn south at the directory and walk through either lane of
Gate 5 to return to the St. Paul Fair Annex.
At the fair, **Start → Journal** opens your Fair Passport. Left and
Right still reach the usual pages.

**The Last Note** is a free, replayable show in the northwest Grandstand.
Rehearse with the fiddler on the left and the choir on the right in
either order. Talk to the host to conduct. Every sound cue also appears
in the text. Take as long as you like to answer. If you miss a cue you
can retry or come back later. Look for the child with the red balloon
outside afterward, then call **Fair Line** in Pokégear.

The passport also shows your stamps from the southwest barn, southeast
dairy and northwest midway quiz. Take all three to the southwest prize
desk for a Rare Candy and a midway print. If your bag is full, make room
and return with the same stamps. Bring the redeemed card to the show
for an extra scene. The two activities can be completed in either order.
The midway, fiddle rehearsal and finale each add a picture to
**Pokégear → Photo Album**. If you already redeemed your card in Keepsakes,
your midway print is waiting there.

### Build from Keepsakes

Use both local Keepsakes v1 archives. The publisher checks both identities
and requires fresh ignored output paths. It preserves the original archives
and admits their save identities alongside the inherited sources. The
desktop client renders the ticket, passport, album and phone at native
2D resolution. Build the dedicated 2D client below with default features
disabled so that saved view preferences cannot change the presentation.

```sh
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864
cargo build --locked -p crystal-assets --features pack-authoring \
  --bin pack_northstar_grandstand --bin verify_crystalpack
bin="${CARGO_TARGET_DIR:-target}/debug"
"$bin/pack_northstar_grandstand" \
  content-packs/minnesota-keepsakes-v01.crystalpack \
  content-packs/minnesota-keepsakes-v01.hosted.crystalpack \
  content-packs/minnesota-grandstand-v01.crystalpack \
  content-packs/minnesota-grandstand-v01.hosted.crystalpack
for ext in '' .hosted; do
  "$bin/verify_crystalpack" "content-packs/minnesota-grandstand-v01$ext.crystalpack" --desktop --audio
done
cargo build --locked -p crystal-bevy --bin crystal-bevy --no-default-features \
  --features desktop-app,fullscreen-scaling
"$bin/crystal-bevy" --pack content-packs/minnesota-grandstand-v01.crystalpack --check-installation
```

To play locally, use the last command without `--check-installation`.
For a standalone Windows install, put the client named `Geothite.exe` and
the raw edition named `core-modular.crystalpack` in a fresh external folder.
These Grandstand commands build the smaller classic-only client. For the
graphical default, follow [Minnesota in 3D](#minnesota-in-3d) above.

```powershell
$res = (Resolve-Path -LiteralPath 'target\desktop-build\geothite.res').Path
cargo rustc --locked -p crystal-bevy --bin crystal-bevy --no-default-features --features desktop-app,fullscreen-scaling -- -C link-arg=$res
```

Run `.\Geothite.exe --check-installation` in that folder to verify the adjacent
pack and writable save directory. Neither archive is included in Git.

### Isolated checks

```sh
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864
export CRYSTAL_RENDER_TEST_HEADLESS=1 CRYSTAL_RENDER_TEST_CAPTURE_TARGET=image
cargo test --locked -p crystal-assets --lib canonical_dialogue_fits_native_pages
for ext in .hosted ''; do
  export CRYSTAL_GRANDSTAND_PARENT="$PWD/content-packs/minnesota-keepsakes-v01$ext.crystalpack"
  export CRYSTAL_GRANDSTAND_PACK="$PWD/content-packs/minnesota-grandstand-v01$ext.crystalpack"
  cargo test --locked -p crystal-runtime --lib grandstand_preserves -- --ignored
done
export CRYSTAL_KEEPSAKES_PACK="$CRYSTAL_GRANDSTAND_PACK"
export CRYSTAL_ECHOES_PACK="$CRYSTAL_GRANDSTAND_PACK"
export CRYSTAL_FAIR_TEST_PACK="$CRYSTAL_GRANDSTAND_PACK"
export CRYSTAL_FAIR_SOURCE="$PWD/planning/minnesota/zones/state-fairgrounds.json"
cargo test --locked -p crystal-bevy --lib --no-default-features \
  --features desktop-app,fullscreen-scaling -- --include-ignored --test-threads=2 \
  grandstand:: fair_passport keepsakes_all_call_branches_and_album_entries_fit \
  keepsakes_field_line_controls_album_topics_and_map echoes_journal_moves \
  state_fair_controller_all_room_stories_every_carpet_and_continue \
  state_fair_controller_full_bag_preserves_stamp_prize_then_recovers
```

## Northstar Mothlight

[Mothlight scenery and build instructions](../planning/minnesota/revisions/scenery-v01/README.md)
cover the lodge, streets, rooms and landscapes across all 358 Minnesota maps.
Build the Mothlight pair from the matching raw and hosted Keepsakes archives.
The rebuilt graphical client uses the archive’s original block addresses
to place the painted furniture in 3D. F3 switches to classic art.

## Minnesota Pokégear

Open **Start → Pokégear**. Use **Left** and **Right** to switch between
the unlocked tabs. The highlighted tab is your current card. Press **B**
on a main card to return to Start.

In Keepsakes and later editions, the Field Line opens first. Answer or
decline any incoming call to reach the directory. From there, press
**Left** for the map or **Right** for the radio.

| Card | Controls |
| --- | --- |
| Clock | Up and Down cycle through field notes, Gym advice and your pinned trip. A shows the next reminder. On the pinned trip, Select opens the full route guide. |
| Map | Up and Down browse stops. Select cycles through all stops, places and numbered roads. A shows local exits at your location or directions to another stop. |
| Route guide | Up and Down change pages. A pins the destination or clears its pin. B returns to the map. |
| Phone | Up and Down pick an entry. A calls a contact or opens the album. Use Left and Right for call history or photos. B returns to the directory. |
| Radio | Up and Down tune stations. A advances through three bulletins. |

On the map, press **Start** to jump back to your location. If you have a
pin, press **Start** from your location to jump to it. The counter tracks
your position among the filtered stops. A jump switches back to All only
if the filter would hide the destination.

On the desktop keyboard, use **X** for A, **Z** for B, **Backspace** for
Select and **Enter** for Start.

The mint diamond marks your location. The gold brackets mark your selection.
The highlighted line follows the numbered roads. In the guide, `R01 W`
means leave through the west gate for Route 1. Choose your current stop
to see its exits. The guide does not check story gates, required field moves
or train access. A pin lasts for the current game session. Reopening the Gear
retains the destination and recalculates the route from your current stop.

River Wire follows the story. Lake Report uses the time of day and a nearby
road's grass encounters, favoring missing catches when you have a Pokédex.
Gym Desk covers the next badge. Glacier FM follows the trains and mail.
Lantern Hour offers a different riddle for each weekday, with a hint and an
answer on the following pages. Leaving the radio restores the map music.

These cards are part of the client. Use an existing Minnesota pack with the
updated client. The controls and readouts are shared by the graphical and
text clients. For an isolated controller check with the Gyms pack, run

```powershell
$env:CRYSTAL_KEEPSAKES_PACK = (Resolve-Path content-packs/minnesota-gyms-v01.crystalpack).Path
cargo test --locked -p crystal-bevy --lib --features location-tester -- --include-ignored northstar_gear northstar_directions northstar_radio
```

## Northstar Keepsakes

Follow Kindlit, Birchit and Pouchid from the Winona trail across a frozen
lake and the Stone Arch Bridge in Minneapolis. They stop for ice cream at
the State Fair before the light of the Ferris wheel gives way to Kettlurk's
silhouette in the deep. The 160 × 144 film runs for 2,060 ticks before the
three-second title reveal. The game synthesizes *Ice-Out* once, using
the four-channel instruments of the Minnesota trainer battle theme.
The starters pick up the lighthouse call and carry it across the lake
and the bridge. The bass keeps time through the dive. A final leap and
a held A major chord lead into *Headwaters*. Its four opening notes,
A–F–G–D, come back under
a higher refrain. The first four bars play once and the rest loops until
you press a button. The graphical client plays the new arrangement with
the original Stillwater, Compass and Harbor packs.

Press Enter, X or Z to skip to the title. Press Enter or X again to open
the menu. Set `GEOTHITE_REDUCED_MOTION=1` for a still title on desktop.
The original film remains available in earlier editions.

Start with Mom downstairs in Winona. Open **Start → Pokégear** to use
the field line. Choose a name with Up or Down and press A to call. During
a call, use Up or Down to pick a reply and A to speak. Use Left and Right
to review unlocked topics. Press B to hang up. From the list, Left opens
the [Minnesota map](#minnesota-pokégear), Right opens the radio, and
Other Numbers opens the ordinary phone book.

The Gear offers a call at 18 story milestones. The latest eligible call
takes priority. An offer rings when you open the Gear in service, once per
milestone in a running session. You can decline and call back. Restarting
the game can show the latest offer again. The nine contacts share 53 short
conversations with two answers each. The topics and the 15 pictures in
Photo Album follow the saved story flags. Calls do not set quest flags.

For **The Blue Slip**, check on Reed's partner after the Rochester rematch.
Look for a pay slip at the relay, talk to Mina at Union Depot, then visit
Ellis at his home in Minneapolis after the water returns. The new scenes
also reach the radio log, the intake, and the St. Cloud station. Earlier
saves can hear the tape after the rescue even without the new decisions.
The event flags for the seven new outcomes are appended to the registry.
The direct Echoes parent already includes the earlier Drill Core repair.

In **Fight**, Right opens the focused move's details. Left restores the
list. Up and Down move through the list in either view. Select still swaps
moves. The panel reads battle previews without making a turn. The notes
describe the move's usual effect. Actual outcomes depend on the turn.

### Local build

Use the pinned Rust toolchain at the project root. Both Echoes v1 files
are required. The builder checks both parents, derives the hosted overlays,
and verifies the written archives. Choose fresh Git-ignored paths for a
new build. Keep your existing inputs.

```sh
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864
cargo build --locked -p crystal-assets --features pack-authoring \
  --bin pack_northstar_keepsakes --bin verify_crystalpack
target/debug/pack_northstar_keepsakes \
  content-packs/minnesota-echoes-v01.crystalpack \
  content-packs/minnesota-echoes-v01.hosted.crystalpack \
  content-packs/minnesota-keepsakes-v01.crystalpack \
  content-packs/minnesota-keepsakes-v01.hosted.crystalpack
for ext in '' .hosted; do
  target/debug/verify_crystalpack "content-packs/minnesota-keepsakes-v01$ext.crystalpack" --desktop --audio
done
cargo build --locked -p crystal-bevy --features desktop-app --bin crystal-bevy
target/debug/crystal-bevy --pack content-packs/minnesota-keepsakes-v01.crystalpack --check-installation
target/debug/crystal-bevy --pack content-packs/minnesota-keepsakes-v01.crystalpack
```

These commands use Cargo's default output directories. For the local Windows
build, Cargo used an external target on D, the optimized dev profile without
debug info, and the existing desktop icon resource. The final linking step
in PowerShell was

```powershell
$res = (Resolve-Path -LiteralPath 'target\desktop-build\geothite.res').Path
cargo rustc --locked -p crystal-bevy --features desktop-app --bin crystal-bevy -- -C link-arg=$res
```

For standalone Windows play, put the resulting client named Geothite.exe
beside the raw edition named core-modular.crystalpack. All maps, sprites,
music and effects are in the pack. The native menu, battle notes, phone
scripts and original story illustrations compile into the client.

### Checkpoints, mechanics and assets

```sh
export RUST_MIN_STACK=67108864 CARGO_INCREMENTAL=0
export CRYSTAL_RENDER_TEST_HEADLESS=1 CRYSTAL_RENDER_TEST_CAPTURE_TARGET=image
for ext in '' .hosted; do
  export CRYSTAL_KEEPSAKES_PACK="$PWD/content-packs/minnesota-keepsakes-v01$ext.crystalpack"
  export CRYSTAL_KEEPSAKES_PARENT="$PWD/content-packs/minnesota-echoes-v01$ext.crystalpack"
  cargo test --locked -p crystal-runtime --lib keepsakes_preserves -- --ignored
done
export CRYSTAL_KEEPSAKES_PACK="$PWD/content-packs/minnesota-keepsakes-v01.crystalpack"
export CRYSTAL_ECHOES_PACK="$CRYSTAL_KEEPSAKES_PACK"
export CRYSTAL_NORTHSTAR_TITLE_PACK="$CRYSTAL_KEEPSAKES_PACK"
cargo test --locked -p crystal-assets --lib northstar_keepsakes
cargo test --locked -p crystal-assets --lib northstar_echoes
cargo test --locked -p crystal-bevy --lib -- --ignored --test-threads=2 \
  keepsakes_ echoes_ northstar_title_and_tamarack_opening \
  minnesota_direct_menu_preserves_continue northstar_original_movie_skip_preserves_title_and_menu
GEOTHITE_REDUCED_MOTION=1 cargo test --locked -p crystal-bevy --lib \
  northstar_reduced_motion_starts_at_still_title -- --ignored
```

Use isolated fixtures. The phone tests exercise call selection, history,
callbacks, album unlocks and home dialogue. Story checks use both choices
and Continue. FIGHT checks cover the move catalog and an isolated battle
turn. The save checks compare three checkpoints with their original state
and verify all inherited sources. No personal save files are required.

## Northstar Echoes

Echoes builds on the two local Fieldwork archives. The opening and main story
use 134 revised map passages, eight new responsive passages and four revised
welcome passages. The cousin in Winona remembers the original partner even
after a trade. The choice at the intake changes the rescue scene and what
your cousin draws. Both responses let the crew get to safety.

Look for red boxes inside the five Glacier Line stations. Each waiting room
has a clue to its own question. Correct answers leave illustrated postmarks,
and you can collect them in any order. Revisit a marked box to claim a reward
that wouldn't fit in your Pack. No ride or League win is required.

Open **Start → Journal** for the current lead, the next Gym, missing postmarks
and optional trips. Left and Right change tabs, A advances, B returns to Start,
and Up and Down browse all 13 side trips. The four pages use eight miniature
landscapes. The journal reads existing progress on demand. Echoes and Keepsakes
both include this menu entry.

### Build and run locally

Use the pinned Rust toolchain and both December 2 Fieldwork inputs. Run at
the repository root with fresh ignored output paths. The authoring tool
checks both parent archive and content hashes, verifies the hosted overlays
and reads back both outputs. On Windows the verified desktop build used
`target/desktop-build` as its Cargo target, a separate intermediate build
volume, the existing Geothite icon resource, and the optimized dev profile.
The commands below use Cargo's default folders and omit the optional icon.

```sh
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864
cargo build --locked -p crystal-assets --features pack-authoring \
  --bin pack_northstar_echoes --bin verify_crystalpack
target/debug/pack_northstar_echoes \
  content-packs/minnesota-fieldwork-v01.crystalpack \
  content-packs/minnesota-fieldwork-v01.hosted.crystalpack \
  content-packs/minnesota-echoes-v01.crystalpack \
  content-packs/minnesota-echoes-v01.hosted.crystalpack
for ext in '' .hosted; do
  target/debug/verify_crystalpack "content-packs/minnesota-echoes-v01$ext.crystalpack" --audio --desktop
done
cargo build --locked -p crystal-bevy --features desktop-app --bin crystal-bevy
target/debug/crystal-bevy --pack content-packs/minnesota-echoes-v01.crystalpack --check-installation
target/debug/crystal-bevy --pack content-packs/minnesota-echoes-v01.crystalpack
```

For standalone Minnesota desktop play, place the executable beside the raw
edition named `core-modular.crystalpack`. The native 2D art, dialogue and audio
travel in the archive. The hosted edition is for the corresponding overlay
configuration. Both editions retain the approved save ancestry, including
the direct Fieldwork checkpoints and the older Drill Core migration.

### Isolated checks

```sh
export RUST_MIN_STACK=67108864 CARGO_INCREMENTAL=0
export CRYSTAL_RENDER_TEST_HEADLESS=1 CRYSTAL_RENDER_TEST_CAPTURE_TARGET=image
export CRYSTAL_ECHOES_PACK="$PWD/content-packs/minnesota-echoes-v01.crystalpack"
export CRYSTAL_ECHOES_PARENT="$PWD/content-packs/minnesota-fieldwork-v01.crystalpack"
export CRYSTAL_NORTHSTAR_TITLE_PACK="$CRYSTAL_ECHOES_PACK"
cargo test --locked -p crystal-assets --lib northstar_echoes
cargo test --locked -p crystal-bevy --lib northstar_journal::tests
cargo test --locked -p crystal-bevy --lib echoes_ -- --ignored --test-threads=1
cargo test --locked -p crystal-runtime --lib echoes_preserves -- --ignored
cargo test --locked -p crystal-bevy --lib -- --ignored northstar_title_and_tamarack_opening \
  minnesota_direct_menu_preserves_continue northstar_original_movie_skip_preserves_title_and_menu
GEOTHITE_REDUCED_MOTION=1 cargo test --locked -p crystal-bevy --lib \
  northstar_reduced_motion_starts_at_still_title -- --ignored
```

Repeat the runtime test with the two matching hosted input filenames.
Both editions passed the desktop and audio audit for all 602 programs, and
idle checkpoint tests in the Drill Core, St. Cloud Gym and station. The native
controller checks cover the journal cursor and tabs, all three original partners,
both intake responses across Continue, all 80 local station and stamp combinations,
cancellation, hints and a full Pack. These are isolated fixtures. No player save
or campaign playthrough was used.

The authoring inputs are in `planning/minnesota/revisions/echoes-v01/`.
The 54 surface designs decorate 21 maps. The mailbox sheet uses the existing
station walls and earned variants. All generated packs stay local and ignored.

## Northstar Fieldwork

Fieldwork builds on the exact raw and hosted Northstar journey editions.
The Driftless Trail has level 4–7 road opponents and an optional level 5–7
practice patch below the bluff. Driptip gives new teams a Rock-type answer
to the Normal attacks they will see in Rochester. Nelson Farm offers free
team care before the walk into town. The early grass outside the practice
patch retains its original levels. The pacing pass draws on [Crystal Legacy](https://pokemonlegacy.com/crystal-legacy).

The St. Cloud catwalk opens after Saven even if the player skipped Hallen.
Winning both shore battles earns pre-leader team care in Brainerd. The St.
Paul guide points to the center hall once an archive or workshop victory
opens it. The Glacier Line lists visited destinations and boards through the
nearer door. Tamarack and Ivy read the player's evidence before suggesting
the next stop. Seven residents have new replies after milestones affect
their towns.

Use the local journey archives and fresh ignored output paths.

```sh
CARGO_INCREMENTAL=0 cargo build --locked -p crystal-assets --features pack-authoring \
  --bin pack_northstar_fieldwork --bin verify_crystalpack
target/debug/pack_northstar_fieldwork \
  content-packs/minnesota-journey-v01.crystalpack \
  content-packs/minnesota-journey-v01.hosted.crystalpack \
  content-packs/minnesota-fieldwork-v01.crystalpack \
  content-packs/minnesota-fieldwork-v01.hosted.crystalpack
target/debug/verify_crystalpack content-packs/minnesota-fieldwork-v01.crystalpack --audio --desktop
target/debug/verify_crystalpack content-packs/minnesota-fieldwork-v01.hosted.crystalpack --audio --desktop
```

Both builds passed the desktop verifier and matched all 602 audio programs.
Static checks covered the walkable bypass around the Route 1 practice patch,
all 80 station destination states, all Airworks relay and win combinations,
and the seven milestone conversations. The Journey build still produces its
original raw and hosted archives byte for byte.

The save policy carries idle Journey checkpoints forward in place, including
Drill Core saves that already have the repair. Older approved saves keep
their existing migrations. In both editions the save fixtures retained the
Drill Core, gym and station positions. On resume the Wind Badge opened the
catwalk from a saved closed state. The older Cave Audit to Fieldwork fixture
still applied the earlier Drill Core repair.

For the isolated checkpoint test, set
`CRYSTAL_FIELDWORK_PARENT` and `CRYSTAL_FIELDWORK_TARGET` to one matching
pair of Journey and Fieldwork archives.

```sh
RUST_MIN_STACK=67108864 cargo test --locked -p crystal-runtime --lib \
  fieldwork_preserves_idle_journey_checkpoints_and_inherited_sources -- --ignored
```

## Northstar journey revision

The journey revision builds on the published cave-audit editions. It rewrites
Winona's first assignment, the Team ICE and Team Lode scenes, local witness
dialogue, and the League handoffs. Winona supplies travel with the Pokédex and
envelope. Finn meets the player on the Drill Core's east aisle, and the Survey
Shelter medic registers local recovery after healing the party.

All eight Gym plaques show the highest level on the leader's first team. Six
guides read the challenger's actual course progress. The first battles use
original Minnesota teams with revised held items or moves. St. Cloud's
Silohawk takes to the air with Fly, and Bemidji's Zizalith brings sun that
improves Cyprielle's Synthesis. The level previews draw on [Crystal Clear](https://github.com/ShockSlayer/ccdocs/blob/master/docs/changelogs/2_5_0_Changelog.md).
The leader tactics draw on [Polished Crystal](https://github.com/Rangi42/polishedcrystal/blob/master/FEATURES.md).
The shorter opening and optional supply retry draw on [Crystal Legacy Gaiden](https://github.com/luther7718/Pokemon_Crystal_Legacy_Gaiden).

The journey and Gym dialogue are authored in `journey_revision_dialogue` and
`gym_challenge_revision.dialogue` in `planning/minnesota/story.json`. The Gym
team edits are in `gym_challenge_revision` in `planning/minnesota/story-pokemon.json`.

From the repository root, use the exact November 24 cave-audit parent archives.
The builder checks both archive and decoded content identities. The raw edition
uses the same overlay order as the web server to produce the hosted edition.
The retained inputs are `content-packs/minnesota-cave-audit-release-v05.crystalpack`
and `content-packs/minnesota-cave-audit-release-v05.hosted.crystalpack`.

```sh
mkdir -p target/northstar-journey
CARGO_INCREMENTAL=0 cargo build --locked -p crystal-assets --features pack-authoring \
  --bin pack_northstar_journey --bin verify_crystalpack
target/debug/pack_northstar_journey \
  content-packs/minnesota-cave-audit-release-v05.crystalpack \
  content-packs/minnesota-cave-audit-release-v05.hosted.crystalpack \
  target/northstar-journey/raw.crystalpack target/northstar-journey/hosted.crystalpack
target/debug/verify_crystalpack target/northstar-journey/raw.crystalpack --audio --desktop
target/debug/verify_crystalpack target/northstar-journey/hosted.crystalpack --audio --desktop
```

The November 24 raw archive was served at `/core-modular.browser.crystalpack`
and its hosted counterpart at `/realtime-clock.browser.crystalpack`. Direct
parent saves resume in place except for a checkpoint in the repaired Drill
Core, which resumes at its safe entrance. Idle checkpoints from earlier
supported releases retain their existing upgrade rules. Both editions passed
desktop and audio verification, including all 602 PCM programs. Static review
covered the installed story branches, all eight Gyms, and connected walking
terrain from Winona to Ely.

Verify the repair with isolated saves using `CRYSTAL_JOURNEY_PARENT` and
`CRYSTAL_JOURNEY_TARGET`. Use a 64 MiB test-thread stack when running this
fixture on Windows.

```sh
RUST_MIN_STACK=67108864 cargo test --locked -p crystal-runtime --lib \
  journey_preserves_cave_checkpoints_except_the_repaired_drill_room -- --ignored
```

## Previous revisions

The [concise dialogue review](../planning/minnesota/revisions/dialogue-clarity-v01/README.md)
builds a local candidate over the selected Fair release. It shortens campaign,
town and trainer dialogue and gives Winona's paired wardens separate replies.
The public release and existing saves remain on their current pack.

The [Fair Patrols build instructions](../planning/minnesota/revisions/fair-patrols-v01/README.md)
reproduce the Field and Intro editions from their respective Fair Table packs.
The archive checks cover the trainer circuits, vendor access and Route 15 shortcut.

The local Minnesota typing child `content-packs/minnesota-typing-continuity-v02.crystalpack`
was built over the selected R06 reviewed-map v11 pack. Its 22 installed species
typing changes match the roster; all other game data matches the parent, all 602
audio programs pass their PCM hash/frame/loop checks, and the native client
opens the new pack. It has not replaced the selected world revision or hosted game.

```sh
CARGO_INCREMENTAL=0 cargo build --locked -p crystal-assets --bin pack_minnesota_typing
target/debug/pack_minnesota_typing content-packs/minnesota-reviewed-maps-v11.crystalpack \
  planning/minnesota/pokemon/roster.json content-packs/minnesota-typing-continuity-v02.crystalpack
target/debug/verify_crystalpack content-packs/minnesota-typing-continuity-v02.crystalpack --audio --desktop
```


Geothite's Rust builders generate the game content from the source and toolchain
pinned in `pret-source.lock.json`. The initialization script assembles that source,
exports runtime catalogs, compiles and verifies the packs, and publishes local
agent inputs. Source checkouts, ROMs, intermediate exports, PCM, and packs stay
outside tracked source.

## Runtime and authoring builds

`crystal-assets` separates compiled-pack loading and gameplay support from pack
creation through the `pack-authoring` feature. Workspace runtime dependencies
disable that default feature; package-targeted client and server builds omit
the hundreds of map, story, sprite and revision builder modules. Pack decoding,
verification, native animation data and the server's convenience wrappers remain
available. This does not change release optimization or the content in a pack.

Existing authoring commands keep their defaults:

```sh
cargo build --locked -p crystal-assets --bin pack_northstar_adventure --bin verify_crystalpack
```

The runtime library boundary can be checked independently:

```sh
cargo check --locked -p crystal-assets --no-default-features --lib
```

Use `--features pack-authoring` when explicitly disabling defaults for a builder.
New authoring tools should declare that required feature in `Cargo.toml` and put
their leaf-module declarations and exports in `src/pack_authoring.rs`. That file
is included at crate scope to preserve the builders' existing private helper
paths. Shared runtime data and policies belong in separate always-compiled leaf
modules, so a small gameplay helper does not pull a builder back into clients.

Authoring remains enabled for asset unit tests and `test-fixtures`. Cargo merges
features across selected packages: `--workspace` or selecting the authoring crate
alongside a client also enables its builders. Build production packages and pack
tools in separate commands; retain one target directory so common dependencies
remain cached. The no-default-feature command above intentionally checks only
the runtime library, rather than the authoring CLI targets.

## Trainer battle artwork

The `trainer_battle_native` authoring example accepts a battle-only source with
`schema_version: 1`, an `mn_portrait_` ID, four `palette_rgb555` inks and 56
`battle_rows` of 56 `.123` pixels. It writes only the trainer PNG, 2bpp bank and
GBC palette. It neither requires nor creates overworld poses. Run
`target/debug/examples/trainer_battle_native SOURCE_JSON FRESH_OUTPUT_ROOT` after
building it with `cargo build --locked -p crystal-assets --example trainer_battle_native`.

`pack_trainer_portrait_overrides PARENT PLAN_JSON FRESH_OUTPUT` adds these banks
and `gfx/trainers/portrait-overrides.json` to an ignored pack. Build the matching
`crystal-assets` example first. Its version-one plan contains `portraits` entries
with `source`, `trainer_class`, exact `trainer_ids`, and `expected_art` containing
the original class resource `id` and its `png_sha256`, `tiles_sha256` and
`palette_sha256`. Stale art, wrong IDs/classes and resource collisions fail the
build. Existing game data, stock/field artwork and audio remain unchanged;
trainers retain their class AI, style and music. The runtime resolves the
optional map by exact trainer ID and class for graphical and painted TUI
portraits. Missing bindings retain the original class artwork. The manifest is
part of the existing pack identity; old packs need no schema migration.

## Minnesota Lakeside

Lakeside extends the released Crossings pair. Its authoring inputs include the
selected Minnesota family manifests, the matching reviewed battle sheets and the
complete walking-sprite registry. The source loader checks the native pixels,
bitplanes, source digests and palettes before installation. Run from the repository
root at the Lakeside authoring revision, using fresh ignored output paths.

```sh
mkdir -p target/lakeside-20261118
CARGO_INCREMENTAL=0 cargo build --locked -j 2 -p crystal-assets --bin pack_northstar_lakeside \
  --bin materialize_northstar_hosted --bin verify_crystalpack
target/debug/pack_northstar_lakeside content-packs/minnesota-crossings-v01.crystalpack \
  target/crossings-20261118/hosted.crystalpack planning/minnesota/pokemon \
  target/minnesota-pokemon/native content-packs/minnesota-lakeside-v01.crystalpack
target/debug/materialize_northstar_hosted content-packs/minnesota-lakeside-v01.crystalpack \
  target/lakeside-20261118/hosted.crystalpack
target/debug/verify_crystalpack target/lakeside-20261118/hosted.crystalpack --audio --desktop
uv run --with cbor2 --with pillow python planning/minnesota/tools/audit_lakeside.py \
  content-packs/minnesota-crossings-v01.crystalpack content-packs/minnesota-lakeside-v01.crystalpack
uv run --with cbor2 --with pillow python planning/minnesota/gyms/brainerd-lakeside-v01/audit.py \
  content-packs/minnesota-crossings-v01.crystalpack content-packs/minnesota-lakeside-v01.crystalpack
```

The same audits accept the two hosted packs. The [design notes](../planning/minnesota/revisions/lakeside-v01/README.md)
cover the gym encounters, story directions and native art.

## Minnesota crossings

Crossings extends the exact released Wayfinding raw and hosted packs. It changes
five Minnesota maps and connects the party menu to the native Strength script.
The release uses one manifest for the maps and Ely's new Game Boy Color tileset.
The [map notes](../planning/minnesota/revisions/crossings-v01/README.md) describe the
timber crossing, fossil beds, northern rocks and family gallery.

From the repository root, use fresh, ignored output paths.

```sh
mkdir -p target/crossings-20261118
cargo build --locked -p crystal-assets --bin pack_northstar_crossings \
  --bin materialize_northstar_hosted --bin verify_crystalpack
target/debug/pack_northstar_crossings \
  content-packs/minnesota-wayfinding-v01.crystalpack target/wayfinding-20261118/hosted.crystalpack \
  content-packs/minnesota-crossings-v01.crystalpack
target/debug/materialize_northstar_hosted \
  content-packs/minnesota-crossings-v01.crystalpack target/crossings-20261118/hosted.crystalpack
target/debug/verify_crystalpack target/crossings-20261118/hosted.crystalpack --audio --desktop
uv run --with cbor2 --with pillow python planning/minnesota/tools/audit_crossings.py \
  content-packs/minnesota-wayfinding-v01.crystalpack content-packs/minnesota-crossings-v01.crystalpack
uv run --with cbor2 --with pillow python planning/minnesota/tools/audit_crossings.py \
  target/wayfinding-20261118/hosted.crystalpack target/crossings-20261118/hosted.crystalpack
```

## Minnesota wayfinding

The wayfinding builder uses the exact raw and hosted Regional Design releases.
Use fresh output paths. The published data includes the native Rock Smash
party command and the standard interaction for facing a rock. The Gallery
surveyor offers TM08 before either breakable passage. He keeps the TM if the
player’s pocket is full. The Minneapolis department store also stocks it.
[Map layouts and geographic references](../planning/minnesota/revisions/wayfinding-v01/README.md)

```sh
mkdir -p target/wayfinding-20261118
cargo build --locked -p crystal-assets --bin pack_northstar_wayfinding \
  --bin materialize_northstar_hosted --bin verify_crystalpack
target/debug/pack_northstar_wayfinding \
  content-packs/minnesota-regional-design-v01.crystalpack \
  target/regional-design-audit-20261118/hosted.crystalpack \
  content-packs/minnesota-wayfinding-v01.crystalpack
target/debug/materialize_northstar_hosted \
  content-packs/minnesota-wayfinding-v01.crystalpack target/wayfinding-20261118/hosted.crystalpack
target/debug/verify_crystalpack target/wayfinding-20261118/hosted.crystalpack --audio --desktop
uv run --with cbor2 --with pillow python planning/minnesota/tools/audit_wayfinding.py \
  content-packs/minnesota-regional-design-v01.crystalpack content-packs/minnesota-wayfinding-v01.crystalpack
uv run --with cbor2 --with pillow python planning/minnesota/tools/audit_wayfinding.py \
  target/regional-design-audit-20261118/hosted.crystalpack target/wayfinding-20261118/hosted.crystalpack
```

## Minnesota regional design

The November 18 design revision uses the released story pack and its exact
hosted counterpart. The regional designs live under
`planning/minnesota/revisions/regional-design-v01`. The four independent
[submissions and design decisions](../planning/minnesota/reviews/regional-design-20261118/README.md)
explain the route, cave, crowd, cache and trainer changes.

From the repository root, use fresh ignored output paths. The first command
builds the regional authoring tool, the production hosted-wrapper tool and the
runtime verifier.

```sh
mkdir -p target/regional-design-audit-20261118
cargo build --locked -p crystal-assets --bin pack_northstar_regional_design \
  --bin materialize_northstar_hosted --bin verify_crystalpack
target/debug/pack_northstar_regional_design \
  content-packs/minnesota-story-flow-v01.crystalpack \
  target/story-flow-20261117/hosted.crystalpack planning/minnesota \
  content-packs/minnesota-regional-design-v01.crystalpack
target/debug/materialize_northstar_hosted \
  content-packs/minnesota-regional-design-v01.crystalpack \
  target/regional-design-audit-20261118/hosted.crystalpack
target/debug/verify_crystalpack target/regional-design-audit-20261118/hosted.crystalpack --audio --desktop
python3 planning/minnesota/tools/audit_regional_design.py \
  content-packs/minnesota-story-flow-v01.crystalpack \
  content-packs/minnesota-regional-design-v01.crystalpack
python3 planning/minnesota/tools/audit_regional_design.py \
  target/story-flow-20261117/hosted.crystalpack \
  target/regional-design-audit-20261118/hosted.crystalpack
```

The Python audit reads the shipped packs and uses Pillow and cbor2. Save
compatibility accepts the two exact story parents and inherits their ten earlier
sources and room rules. On ordinary roads, an undefeated trainer with a stored
spinner pose faces the newly authored lane when that checkpoint is upgraded.

## Minnesota story flow

The story revision builds on the released floorplans. Mina offers her date when
Reed moves, and the Itasca marker can supply the date if the visitor skipped the
Brainerd ranger. Finn's meter and the Duluth radio call open the confrontation
with Hale. The Ely registrar still requires all eight badges. The later drill
and valve controls each have an action and a consequence. Finn remembers which
controls are already closed on return visits.

The source of the 906 revised passages is `story_flow_revision.dialogue` in
`planning/minnesota/story.json`. The 276 separate trainer return conversations
are reachable through the ordinary follow-up interaction. The current floorplan
pair can carry forward an idle save in place. The eight earlier raw and hosted
sources retain their existing room reentry and mine relocation rules.

Run these commands from the repository with both external floorplan parents
available. The two output packs must have fresh, ignored paths.

```sh
mkdir -p target/story-flow-20261117
cargo build --locked -p crystal-assets --bin pack_northstar_story_flow \
  --bin materialize_northstar_hosted --bin verify_crystalpack
target/debug/pack_northstar_story_flow \
  content-packs/minnesota-floorplans-v01.crystalpack \
  target/iron-workings-20261117/hosted-v01.crystalpack planning/minnesota \
  content-packs/minnesota-story-flow-v01.crystalpack
target/debug/materialize_northstar_hosted content-packs/minnesota-story-flow-v01.crystalpack \
  target/story-flow-20261117/hosted.crystalpack
target/debug/verify_crystalpack target/story-flow-20261117/hosted.crystalpack --audio --desktop
python3 planning/minnesota/tools/audit_story_flow.py \
  content-packs/minnesota-floorplans-v01.crystalpack content-packs/minnesota-story-flow-v01.crystalpack
```

The Python audit uses `cbor2` and Pillow. Supply the hosted pair to the same
command to check the installer and browser content. The audit reads installed
script branches, trainer callback targets and native text pages without starting
a game session.

## Minnesota regional floorplans and exploration

The floorplan revision builds on the exact v04 raw pack and its hosted counterpart.
The cave authoring command reads the Voyageurs ice floors, Granite Den,
six Iron Range mine rooms, statewide wayfinding dialogue and the twenty
numbered route designs from `planning/minnesota`. It preserves the gym
rooms already in that parent. Use the original external floorplan pair
for downstream tools that require its exact hashes.

The two Voyageurs floors use distinct ice courses. Granite Den places its Revive
on the upper shelf and its Spell Tag in the rock above the seep. The Iron Range
haulage chute returns to the lower gallery, and the sump's shutter has four
gauge readings reflecting the two actual valves. A Heavy Ball and a Surf-accessible
Max Revive have individual, persistent native hidden-item receipts.

Each numbered road has a native landmark at the end of a short branch or loop.
The twenty route caches retain their items and earned collection flags. Regional
guides change their directions after major handoffs. The Pokégear displays the
actual town or road under the cursor, even where the underlying caught-location
catalog gives both the same ID.

Minnesota's ordinary trainers initiate their first battles on sight. At the
State Fair the stamp-card activities still use their own interactions. Gym
leaders, invitations and rematches retain their authored conversations.

Run the following commands on the build server with the retained external v04
files and an unused ignored output path. Run full-pack verification and Cargo
checks there as well so they do not compete with applications on the Mac.

```sh
CARGO_INCREMENTAL=0 cargo build --locked -p crystal-assets \
  --bin pack_iron_workings --bin materialize_northstar_hosted --bin verify_crystalpack
target/debug/pack_iron_workings \
  content-packs/minnesota-gym-cave-overhaul-v04.crystalpack \
  target/northstar-gym-overhaul/hosted-v04.crystalpack planning/minnesota \
  content-packs/minnesota-floorplans-v01.crystalpack
target/debug/materialize_northstar_hosted content-packs/minnesota-floorplans-v01.crystalpack \
  target/iron-workings-20261117/hosted-v01.crystalpack
target/debug/verify_crystalpack content-packs/minnesota-floorplans-v01.crystalpack --audio --desktop
```

The v04 save upgrade re-enters the six affected gym and cave rooms at their safe
arrivals and preserves progression. In the mine only four former standing tiles
need local alternatives. Every candidate landing is checked against the saved
actors and block overrides. The six earlier supported releases also receive
their previous Gym and cave reentry rules.

## Minnesota cave overhaul

The [cave replacement](../planning/minnesota/caves/crystal-replacement-v02/README.md)
builds 19 new Minnesota interiors on Fair Presentation. The
[cave wall finish](../planning/minnesota/caves/crystal-wall-finish-v03/README.md)
adds quieter backgrounds and hand-authored cliff edges. The
[cave routes and landmarks](../planning/minnesota/caves/crystal-detail-v04/README.md)
pass reshapes the walkways, clarifies entrance and reward cues, and stages
slide stops and working mine routes. The [comparative cave audit and replacement](../planning/minnesota/caves/crystal-audit-v05/README.md)
reworks all 19 interiors against original Crystal floorplans. It includes the
room-by-room findings, exact build inputs, and checks for the selected local
pack.

The [cave design notes](../planning/minnesota/caves/continuation-20261117/README.md)
cover branching routes, nine hidden items and cave trainer sightlines.
See [Northstar Halls](#northstar-gyms) for the current gym layouts.

## Minnesota refinement revision

The refinement recipe extends the exact adventure v01 release. It adds the
500-cost move reminder, regional supplies, rematch circuit, interactive museum
activities, optional Reed challenge, restoration aftermath and discovery clues.
It verifies the geometry and saved identifiers of all four approved previous
raw/hosted releases before embedding their exact save identities. Generated
packs remain external and ignored; the builder never opens player saves.

The selected v02 pack is published as
[refinement-20261117](deployment.md#minnesota-refinement-release-2026-11-17).
The graphical browser, browser TUI and both native terminal releases use the
published content; generated packs and frozen publication inputs remain
external and ignored.

Verified commands (choose a fresh output path, and substitute the local paths
to the two retained hosted release packs):

```sh
CARGO_INCREMENTAL=0 cargo build --locked -p crystal-assets \
  --bin pack_northstar_refinement --bin verify_crystalpack
target/debug/pack_northstar_refinement \
  content-packs/minnesota-adventure-v01.crystalpack \
  planning/minnesota/story.json planning/minnesota/story-pokemon.json \
  planning/minnesota/discoveries/refinement-v01.json \
  content-packs/minnesota-refinement-v02.crystalpack \
  target/deploy-adventure-20261116/hosted.crystalpack \
  target/northstar-refinement/integrated-hosted.crystalpack \
  content-packs/minnesota-integrated-campaign-v03.crystalpack
target/debug/verify_crystalpack \
  content-packs/minnesota-refinement-v02.crystalpack --audio --desktop
```

The verified raw content identity is
`a9f23e3bc1dadad74c377d02c23df61dcf9ed70c1b1d5e3918805593f37a9527`;
file SHA-256 is
`5b173130deed7dc9c2af97b4bc2509e4f54f848c207361ff5278e21abce513ad`.
The independent content comparison and all 602 Rust audio synthesis checks
pass. No game client or controller was used for verification.

The hosted content identity is
`5eba128f5fd1871d87a58bfca28833476591708c6a6ad6d04075ed29a6f087e4`;
hosted pack SHA-256 is
`5d82fb89116f82856f8cc1cef77ceac018d2863f756ad8e7bbb7bbf589cc6c70`.
Only the standard server clock/customization wrappers distinguish it from the
raw pack. Production builds, unit tests and public static release checks
passed. No gameplay, controller or visual verification was performed.

Automatic save continuity is restricted to the checked integrated/adventure
releases and an idle overworld checkpoint. The new slot is independently
validated; prior files remain intact. Current-slot backup recovery archives a
damaged primary before restoring its valid backup. Explicit custom paths use
same-pack recovery and do not automatically import another release's save.

## Minnesota adventure revision

The adventure recipe uses the selected integrated v03 pack directly. It adds
forty native hidden items, eight optional Champion gym rematches, twelve party
slot corrections, current dialogue and the eight leaders' already accepted
native artwork. The builder preserves terrain, non-Minnesota maps and existing
audio, rejects unstaged dialogue, and reads the written pack back for equality.
It does not change selection or player saves.

Verified build and content-check commands (choose a fresh output path):

```sh
CARGO_INCREMENTAL=0 cargo build --locked -p crystal-assets \
  --bin pack_northstar_adventure --bin verify_crystalpack
target/debug/pack_northstar_adventure \
  content-packs/minnesota-integrated-campaign-v03.crystalpack \
  planning/minnesota/story.json \
  planning/minnesota/discoveries/hidden-items-v01.json \
  content-packs/minnesota-adventure-v01.crystalpack
target/debug/verify_crystalpack \
  content-packs/minnesota-adventure-v01.crystalpack --audio --desktop
```

The verified candidate's content identity is
`d4ce7998673f393e69771a36c3575878060f121102f6db840ddf197c583979dd`;
its file SHA-256 is
`36da6928a3aa0b0d75c9ad9a7abe353a9d79a7d3d1327eed2dc29d4fc4adb181`.
It contains 743 maps, including 355 Minnesota maps and 42 total regional hidden
items. All 602 audio programs pass PCM-hash, frame-count and loop-range checks.
The hidden-item geometry checks establish local collision access from authored
entries. They do not establish earned campaign access or measured game balance.
Gameplay verification is excluded at the user's request.

## Minnesota campaign polish review

The local campaign polish pack uses the selected Glacier Line revision as its
parent. It installs current authored dialogue, replaces retired Pokémon in
regional trainer parties and remaining optional discoveries, and lowers the
first Old Rod catches in Winona, Route 1, and Rochester to levels 4–6. The
local candidate uses the parent’s map geometry, warps, art, and audio. The
Itasca and Duluth handoffs keep their existing badge requirements.

Run these commands from the repository root. The output path must be fresh.

```sh
CARGO_INCREMENTAL=0 cargo build --locked -p crystal-assets --bin revise_northstar_story --bin verify_crystalpack
target/debug/revise_northstar_story \
  content-packs/minnesota-glacier-rear-rail-v01.crystalpack \
  planning/minnesota/story.json \
  content-packs/minnesota-campaign-polish-v04.crystalpack --campaign-polish
target/debug/verify_crystalpack content-packs/minnesota-campaign-polish-v04.crystalpack --audio --desktop
CARGO_INCREMENTAL=0 cargo build --locked -p geothite --bin geothite
target/debug/geothite play content-packs/minnesota-campaign-polish-v04.crystalpack \
  --save target/minnesota-campaign-polish-v04.crystalsave
```

The parent’s SHA-256 is
`8af676f7344a7a5d9a3656058f8ca7930919dbd9e86b6788cc10047923162c99`.
The verified candidate’s SHA-256 is
`21596bfe673401248894049f01f14012c96facac2fd43076c70ef71b1128261d`.
The dialogue pass brought 2,722 authored entries into agreement with the pack
and reported 50 authored labels absent from the candidate. Those labels had
no references in its map programs or event bindings. The roster audit checked
6,036 references across 355 regional maps and 323 trainers.
All 602 audio programs passed PCM, frame count, and loop verification. The
native Minneapolis shop test covers its authored greeting, purchase, exit,
and return to movement. The standard shop regression also passed in all
thirteen original rooms. Controller checks passed for a level-5 starter’s
first Old Rod catch and Continue, fishing and Continue afloat, all twenty
Glacier Line rides, and the installed Itasca and Duluth hint branches.

The earned replay continued across same-pack saves from New Game through the
Wind Badge, the Minneapolis rescue, the St. Paul return trip, and both Lake
Gym trainers. The first Lake leader attempt exhausted five Super Potions
and blacked out. The later retry also blacked out. Hall of Fame coverage
remains open. The earned recovery saves and replay logs are under the ignored
`target/northstar-audit-repairs/` directory.

The unselected v05 follow-up names the Field Station by the river in Mom's
opening conversation. To reproduce it, use the same builder command with
`content-packs/minnesota-campaign-polish-v05.crystalpack` as the fresh output.
The v05 SHA-256 is
`c31aa18cb074ae2bf092095250f04fa6b2e3c4e5a63a3a8ee10b724815188a5c`.
Use a fresh save path for v05. The badge counter is a terminal client change
and requires rebuilding the client.

The unselected v06 follow-up keeps that opening and identifies Lorla as the
floating-walk operator in Brainerd. After beating Lorla, talk to her again
and choose CENTER for Bravel. Return to Lorla after beating Bravel and choose
LEFT for Sivren. The gym guide and both trainers' post-battle directions
describe that sequence. Reuse the builder command above with
`content-packs/minnesota-campaign-polish-v06.crystalpack` as the fresh output
and a separate save path for play.

The v06 SHA-256 is
`9dc64eb4469b0393dc58c9b977d0aefa85c52b0cfff12e45c52d434f44ccebdd`.
The v05 and v06 payloads differ only in the five Brainerd dialogue entries
and the content identity. The desktop verifier passed all 602 audio programs.
Production terminal inputs verified Mom's opening in a fresh game. A separate
v06 gym fixture with both trainer wins verified the guide, Bravel's reminder,
Lorla's LEFT option and the resulting approach to Sivren. A healed, earned
v04 checkpoint lost to Sivren on the same battle data. Lake Badge and League
completion remain open.

## Minnesota startup and Tamarack welcome

The earlier Northstar pack plays the original Geothite opening movie
inside the game, then a three-second Northstar title entrance: an illuminating
star, Kettlurk gathering and releasing its current, and the complete name
arriving with a lettering shine. Its idle head, chest and arm gestures keep
the feet planted while body currents and falling water continue. A/Start
remains available throughout the reveal, and reduced
motion starts with the finished composition. This accompanies revised
Tamarack/Mom/starter/Reed dialogue. Its opt-in
marker preserves direct New Game/Continue startup for existing Minnesota packs.
Continue, options and naming keep their production flows; Jiglet retains its
matching cry. Reduced motion presents a still title. The
[opening runbook](../planning/minnesota/title/README.md) gives the scoped Rust
publisher, exact local candidate and verification boundaries. Other regions
retain their authored startup.

## Early research partners and both fossils (2026-10-31)

The [early research runbook](../planning/minnesota/pokemon/acquisition-v01/early-research.md)
records the Rust publisher and verified child of the mainland pack. That
edition offered both partners after the first Rochester parcel delivery.
[Headwaters](#northstar-headwaters) moves them to the postgame. Restoring
either fossil unlocks the other free specimen from the lab assistant or original
bluff researcher, sharing one saved claim. Fossils require no Champion victory.
Native checks cover every starter choice, refusal/full party, actual New Game
delivery/return before any badge, both complete fossil paths and Continue.
Production stdio continues the earned three-starter save with 36 clean calls.
The current selector remains authoritative. This stage preserves the larger
roster integration gap; it does not declare a complete campaign or collection.

## Iron Range fitted crosscut (2026-10-31)

The [crosscut runbook](../planning/minnesota/caves/iron-crosscut-v01/README.md)
records the guarded Rust publisher, full native source and current connection
contracts. `content-packs/minnesota-iron-crosscut-bends-v01.crystalpack` preserves
the Gunflint grotto, newer research and all734 other complete maps. Fitted ore
passages and the original Ether bench replace repeated boulder rectangles; a
standalone two-lane native westward lip shortens the Spoil-side return. Four
native gameplay cases,1,420 public stdio calls, ten zero-difference native
frames, actual reached lip/landing views, full-parent/roster policy and all377
audio checks pass. Both affected crates pass all-target Clippy with existing
warnings; owned formatting passes and pre-existing workspace differences remain.
The composed source index and both original ladder pairs are selected through
`planning/minnesota/world.json`. Declared local setup does not establish earned
campaign progression or intended-level balance; broader map review continues.

## Gunflint spring grotto (2026-10-31)

The [grotto runbook](../planning/minnesota/caves/gunflint-grotto-v01/README.md)
records the executed guarded Rust publisher, exact sources and native contracts.
`content-packs/minnesota-gunflint-grotto-v02.crystalpack` preserves the newer
research-access parent and all 734 other complete maps. The 20×14 native night
cave has four dry branches, fitted30/36 stairs, the original acknowledged camp
rest and moved Max Ether, plus an optional Surf-gated pillar Revive. Five native
gameplay cases,663 public stdio calls, ten full-frame visual comparisons, an
actual saved Surf view, regional roster audit and all377 audio checks pass.
Both affected crates pass all-target Clippy with existing warnings; owned
formatting passes and unrelated workspace formatting differences remain.
The composed source index and shared cave reservation are selected through
`planning/minnesota/world.json`. Declared local fixtures do not establish earned
campaign progression; broader regional map review continues.

## Leech Lake mainland pines (2026-10-31)

The [mainland runbook](../planning/minnesota/towns/leech-lake-mainland-v01/README.md)
records the guarded Rust publisher, complete native source and exact parent
binding. `content-packs/minnesota-leech-mainland-v01.crystalpack` extends the
newer water/cave habitat pack, retaining its Surf tables and Moorhead access.
Pine-framed cabin clearings replace empty lawns; a 34-step grass trail offers
an alternative to the 54-step safe road. An optional fly-tier battle and native
Super Repel reward give its side clearing a purpose. Eight controller cases,
1,202 production stdio calls, eight native camera comparisons and 377 audio
checks pass. All 734 other complete maps and original programs/assets survive.
Owned formatting and affected-crate all-target Clippy pass; unrelated workspace
format differences remain. Active local selection is recorded in
`planning/minnesota/world.json`; this is not a browser deployment or earned
campaign completion claim.

## River, lake and cave habitats (2026-10-31)

The [water/cave runbook](../planning/minnesota/pokemon/acquisition-v01/water-caves-v01/README.md)
records the executed four-argument Rust publisher and pinned external native
Sweet Scent source. The selected local child is
`content-packs/minnesota-water-caves-v05.crystalpack`:19 Surf habitats, ten cave
floors, 26 inherited fishing-header repairs and a signed bounded Red River bank
in Moorhead. Leech Lake's zero-rate water fallback is explicitly replaced;
its pine-island grass, rewards and programs remain exact. All prior active
encounter tables, the indoor fossil lab, train service, unrelated maps and 377
audio programs are retained.

Six habitat cases pass 33 native captures, 32 caught-Dex Save/Continue paths,
512 peaceful-floor steps, night burbot encounters and native Sweet Scent.
Four original Moorhead cases, five inherited island cases, 88 production stdio
calls, three original-game controller/MCP cases and the clean-stdio regression
pass. Native 2D views were inspected. Full-parent preservation, fresh byte-exact
publication replay and 4,599 regional species references pass. Scoped formatting
and affected-crate all-target Clippy pass with unrelated existing warnings;
whole-workspace formatting still has unrelated differences. Declared local
fixtures do not establish earned statewide collection. Existing grass/rod
ecology, Route 2 decorative water and nine rare routes/roster alignment remain.
The matching static Pokédex release is `20261031-water-caves-28-v06`.

## Leech Lake pine island (2026-10-31)

The [island runbook](../planning/minnesota/towns/leech-lake-island-v01/README.md)
records the guarded Rust publisher, exact source/parent hashes, fast source
render loop and complete gameplay contract. The verified local
`content-packs/minnesota-leech-island-v05.crystalpack` retains the Rochester lab
and all734 other complete maps. A pine island adds required grass, an optional
regional naturalist battle, Mystic Water and a dry ledge return. A separate
native Whirlpool gates a once-only PP Up cache. Five controller cases,360 stdio
calls with empty stderr, whole-town/native pixel checks and377 audio checks pass.
Owned Rust formatting passes; existing unrelated workspace differences remain.
Declared local fixtures establish these activities, rather than earned campaign
completion. Active selection is recorded in `planning/minnesota/world.json`.

## Rochester Fossil Lab (2026-10-31)

The [lab runbook](../planning/minnesota/landmarks/fossil-lab-v01/README.md)
records the executed Rust publisher and complete native contract. The verified parent
`minnesota-fossil-lab-v01.crystalpack` adds a signed 5×5 indoor lab between the
clinic and mart, moves the existing restoration service inside, and updates the
Driftless directions. Four controller cases and74 stdio calls pass both gifts,
returns/reentry, badge/full-party retry, evolution and Continue. All732 unrelated
original maps, encounters, train service and377 audio programs remain exact.
The matching web Pokédex points both fossil families to the lab. The later
water/cave phase above retains this lab; broader grass/rod ecology and rare
acquisition paths remain active work.

## Harvest and smokehouse habitats (2026-10-31)

The [habitat runbook](../planning/minnesota/pokemon/acquisition-v01/landmark-habitats.md)
records the executed Rust `pack_landmark_habitats PACK PLAN OUTPUT` publication.
The selected `minnesota-landmark-habitats-v02.crystalpack` retains the new
five-stop passenger service and all734 native maps. Six existing grass beds
gain base-level8 Oatlet in the harvest fields and base-level40 Cinderfin beside
the North Shore Smokehouse. Two native capture/Continue cases,14 current-pack
production stdio calls, six-bed access, guarded byte-identical replay, complete
parent preservation and377 audio checks pass. Native2D captures were inspected.
The [web guide](pokedex-web.md) publishes installed locations and pending routes.
The later lab, island and water/cave children above retain this stage; broader
grass/rod ecology remains under review.

## Glacier Line passenger service (2026-10-31)

The [current service runbook](../planning/minnesota/transit/glacier-current-v01/README.md)
records the executed Rust `pack_glacier_line_service PACK SOURCE FRESH_OUTPUT`
publication on the selected Driftless gallery parent. The local child is
`content-packs/minnesota-glacier-current-v03.crystalpack`: Detroit Lakes,
Staples, St. Cloud, St. Paul and Winona retain their original halls and stories,
with twenty guarded native rides and free fares after the St. Paul courier
victory. Six gameplay cases plus a separate train-art case, 115 stdio calls,
five actual arrival captures and all 377 audio programs pass. Public road
approaches, the original Winona checkpoint, all 80 visit masks, refusals,
cancels, repeat returns and Continue are covered by declared local fixtures.
The complete-parent audit preserves all 729 other maps and all original art,
audio, catalogs and recovery data. Active local selection belongs to
`planning/minnesota/world.json`; no browser deployment or earned campaign is claimed.

## Driftless fossil gallery (2026-10-31)

The [gallery runbook](../planning/minnesota/caves/driftless-fossil-gallery-v01/README.md)
records the executed Rust `build_driftless_fossil_gallery PACK SHA256 SOURCE CONTRACT OUTPUT`
publication and byte-identical fresh replay. The local child
`content-packs/minnesota-driftless-fossil-gallery-v03.crystalpack` retains the
Rock Cut revision and all 732 other existing maps, adding one optional lower
gallery and its paired stair below the original Route 1 hollow. Three gameplay
cases, 233 production stdio calls, seven exact illuminated native frames,
two inspected dark views and all 377 audio programs pass. Checks cover the
original HM gift and teaching, native Flash, acknowledged fossil pages,
full-pocket retry, once-only cache and Continue. These are declared local
fixtures; they do not establish an earned campaign. Active local selection is
recorded in `planning/minnesota/world.json`; this does not publish a browser release.

## Rock Cut shelf return (2026-10-31)

The [Rock Cut runbook](../planning/minnesota/caves/r05-shelf-drop-v01/README.md)
records the executed existing Rust `revise_authored_cave BASE BEFORE AFTER OUTPUT`
publication, byte-identical fresh replay and rejected unsafe side-course variant.
The local child `content-packs/minnesota-r05-shelf-drop-v01.crystalpack` retains
Cedar Shelter and all732 other maps. Three default-profile gameplay cases,
263 production stdio calls, eight exact native2D cameras and all377 audio
programs pass. Its native shelf drop changes the descent; the original stairs,
two mouth pairings, healer and100-step Repel remain intact. The world file
records active local selection; wider map work remains in progress.

## Cedar Shelter fishing bank (2026-10-31)

The [Cedar Shelter runbook](../planning/minnesota/caves/r13-cedar-basin-v01/README.md)
records the executed Rust `rebuild_r13_cedar_basin PACK SHA256 BEFORE AFTER CONTRACT OUTPUT`
publication and default-profile controller commands. The selected local child is
`content-packs/minnesota-r13-cedar-basin-v01.crystalpack`. Four gameplay cases,
282 production stdio calls, eight exact native 2D cameras, all 377 audio programs
and whole-parent preservation pass. The original healer, fishing tables, cache,
exterior warp and all 732 other maps remain intact. Active selection belongs to
`planning/minnesota/world.json`; this local revision does not publish a browser release.

## Comprehensive campaign review (2026-10-30)

The [campaign runbook](../planning/minnesota/revisions/comprehensive-game-v01/README.md)
records the unselected 741-map review v11 and remaining earned-campaign gates.
The [haulage integration](../planning/minnesota/revisions/comprehensive-haulage-successors-v01/README.md)
and [Route10 integration](../planning/minnesota/revisions/comprehensive-r10-successor-v01/README.md)
retain the story, optional areas and roster while adopting accepted terrain.
The exact pack passes independent preservation, native pressure-network and
renderer-policy cases, its production opening, fullscreen terminal Start/quit,
local WebSocket protocol and all602 audio programs.

These commands were executed in this checkout. The release build command below
produced the preserved v04 client, which passes the actual opening and PTY run.
The MCP input file exercises nine real production opening actions with empty
stderr. Generated packs, executable copies and verification inputs stay ignored.

```sh
CARGO_TARGET_DIR=target/verdigrim-scene cargo build --release --locked -p geothite
.local/current-main-client-release-v04/geothite mcp \
  content-packs/minnesota-comprehensive-native-review-v11.crystalpack --name CHRIS \
  < .local/final-minnesota-release-stdio-v06/requests.jsonl
.local/comprehensive-audio-v11/verify_crystalpack \
  content-packs/minnesota-comprehensive-native-review-v11.crystalpack --audio --desktop
```

The pack remains unselected. These scoped checks and inspected native mine
camera do not establish an earned full campaign or public deployment.

## Comprehensive mainland integration (2026-10-31)

The unselected V20 candidate adds the current Leech mainland pines to V19.
The wrapper pins the full parent, authored source, original contract binding and
reviewed output identity. It rebinds only parent provenance and the complete
native town preimage, then runs the original Rust builder and its safeguards.
These build and frozen-copy commands completed successfully:

```sh
CARGO_TARGET_DIR=target/verdigrim-scene RUST_MIN_STACK=67108864 \
  cargo build --locked -p crystal-assets --bin integrate_comprehensive_leech_mainland
.local/comprehensive-mainland-build-v02/integrate_comprehensive_leech_mainland \
  content-packs/minnesota-comprehensive-native-review-v19.crystalpack \
  content-packs/minnesota-comprehensive-native-review-v20-reproduced-v01.crystalpack
```

The pinned publisher SHA256 is
`83811535b7d7b366821e89e670fc610b7acc4097eff9f013e7568f7e8756b3db`.
Its reproduced output is byte-identical to the original V20 candidate, SHA256
`85d1f1239b60af581f1f6803584d6a714544c00d22d57abd224970466773d40a`,
content identity
`8c847f3ae7628d8117bebe571fb14a437fbe3108186dd88cfa6ae79054c995af`.
A wrong-parent invocation fails without writing output. Existing outputs must
not be overwritten. The external mainland-builder regression, including unsafe
terrain, foreign wildlife and stale-input negatives, passes. All-target assets
Clippy and independent preservation pass:742 other complete maps are exact;
104 mainland metatiles change, with existing island/services/programs/art/audio
retained. All602 PCM checks and current225-species policy also pass. Native
component, final earned campaign and current-client production checks remain
required; the selector and existing saves are unchanged.

## Comprehensive water and cave integration (2026-10-31)

The unselected V19 candidate reconciles the selected water/cave donor with the
complete V18 campaign through their common fossil-lab parent. It preserves
campaign event identities and testimony, keeps the eastern-cove reward, adds
island directions and allocates the optional trainer within its native class.
Original art/audio stay intact; only the reviewed animation metadata may be
added. These commands completed successfully:

```sh
CARGO_TARGET_DIR=target/verdigrim-scene RUST_MIN_STACK=67108864 \
  cargo build --locked -p crystal-assets --bin integrate_comprehensive_water_habitats
.local/comprehensive-water-integrator-build-v03/integrate_comprehensive_water_habitats \
  content-packs/minnesota-comprehensive-native-review-v18.crystalpack \
  content-packs/minnesota-fossil-lab-v01.crystalpack \
  content-packs/minnesota-water-caves-v05.crystalpack \
  content-packs/minnesota-comprehensive-native-review-v19.crystalpack
```

The frozen publisher SHA256 is
`bac17d131d22b775606319711c5e53c892b403eb76e33d5e3485d1eb430e8c46`.
The fresh output SHA256 is
`02c4278605188d7c833a149930088a5d691bfccc2ba6000bb838a9c65ba4da3a`;
its content identity is
`97976793b82861495b5c6a6bc13732c5ab588a9f5b0ba4fd43741163d2e305df`.
Existing outputs must not be overwritten. Three pure reconciliation tests,
all-target assets Clippy, Rust runtime/geography checks, independent full-data
preservation with six rejected corruptions, all602 PCM checks and the225-species
regional policy pass. Current native gameplay and production acceptance remain
required. No selector or save migration was performed; a newer selected
mainland-pines revision remains a separate integration dependency.

## Comprehensive fossil-lab reproduction (2026-10-31)

The unselected V18 candidate adds the currently selected fossil lab to the
complete V17 campaign. Its tracked Rust integration binds both reviewed content
identities, reuses the original lab builder and verifies complete readback.
The following build and frozen-copy invocation completed successfully:

```sh
CARGO_TARGET_DIR=target/verdigrim-scene RUST_MIN_STACK=67108864 \
  cargo build --locked -p crystal-assets --bin integrate_comprehensive_fossil_lab
.local/comprehensive-fossil-reproducer-build-v01/integrate_comprehensive_fossil_lab \
  content-packs/minnesota-comprehensive-native-review-v17.crystalpack \
  content-packs/minnesota-comprehensive-native-review-v18-reproduced-v01.crystalpack
```

The frozen binary is a byte-identical copy of the built publisher. Its output
matches `content-packs/minnesota-comprehensive-native-review-v18.crystalpack`
byte for byte (SHA256 `1111a481d2261ccf9c327f24da1f431772d99b2004ffcd208659ff465bfc10a0`).
Existing outputs deliberately cannot be overwritten. A stale-parent invocation
also failed before writing any pack. All-target assets Clippy passes with no
diagnostics in the new integration files. Generated packs and frozen binaries
remain ignored. Integrated native lab/service cases, visual review and the
full earned campaign are still pending; this is not active-game acceptance.

## City cyclist overworld revision (2026-10-30)

The [city cyclist runbook](../planning/minnesota/npcs/city-cyclists-v01/README.md)
records the executed `tools/build-city-cyclist-sprites.sh BASE NEW` recipe over
the current Mill/Arts streets pack. Repository Rust tools encode and bind two
private NPC bicycle banks to all 18 existing riders. The verified local result
is `content-packs/minnesota-city-cyclists-v01.crystalpack`; battle/player art,
patrols, teams, scripts and geometry are preserved. Four production cycling
regressions, actual native2D review, 22 clean-stdio client calls, raw full-pack
preservation and all 377 audio programs pass. Packs and review output stay
ignored; this is separate from the paused broad regional trainer publication.

## Duluth open harbor and fishing platforms

The [harbor runbook](../planning/minnesota/revisions/duluth-harbor-platforms-v01/README.md)
records the exact selected North Shore shops parent, complete current layout,
Rust `revise_duluth_harbor PACK SHA256 BEFORE AFTER OUTPUT` publisher and local
`content-packs/minnesota-current-duluth-harbor-v02.crystalpack` output. The edit
retains the map perimeter, native art, audio, city rooms and existing activities.
Two floating decks provide optional Surf excursions and native paged dialogue.
Selection and verification status belong to `planning/minnesota/world.json`;
this local content revision does not imply a browser deployment.

The [rocky shoreline and open routes runbook](../planning/minnesota/revisions/shore-rocks-open-routes-v01/README.md)
records the subsequent Rust `revise_shoreline_and_fences PLAN OUTPUT` publication
on the newer fitted R10 cave parent. It adds38 Duluth shore rocks, revises fences
on Routes10,15,16 and17, confirms Route12 already has none, and removes19
tree-backed buoy cells. Routes15/16 use explicit native shore edges so automatic
fitting cannot restore posts. The verified local child is
`content-packs/minnesota-current-shore-rocks-open-routes-v02.crystalpack`;
the source index, full preservation, native captures and production input results
are linked from that runbook.
The [final one-cell buoy cleanup](../planning/minnesota/revisions/duluth-interior-buoy-clearance-v01/README.md)
produces the selected v03 child, clearing Duluth's last interior buoy corner
while preserving the full v02 revision and every exposed boundary buoy.

## Minneapolis Game Corner

The machines in southern Minneapolis open three floors. Starlight offers
Slots, Blackjack, Roulette and Lucky Dice. Aurora offers Card Flip, Draw
Poker, Baccarat and High Low. Midway Arcade adds Loobit Lock,
Party Rush, North Star Pinball and Lake Superior Pachinko. Press **Select**
on the floor to cycle through them. All twelve games use your Coin Case.
The [Game Corner guide](../planning/minnesota/game-corner.md)
covers the free case and starting coins, controls, payouts and six repeatable
prizes. These games work with existing Game Corner packs.

North Star Pinball offers Lake, Foundry and Garden. Each table has its own
Pokémon to catch and evolve over three balls. Evolution opens a free bonus
round in Rapids or Forge while the main table holds your ball. Bank a run
to record its stamps, high score and bonus clears in the regular save.
Pinball catches leave your party and Pokédex alone. Each 50 points pays
one coin up to 200. In Pachinko, lighting all three bells adds nine coins
to the gate prize. In both games the ball rotates as it travels.

Open the [Prize Club](../planning/minnesota/game-corner.md#prize-club)
with **Start** on Starlight or Aurora, or **Start → Right** on Midway.
The pot begins at 75 coins and grows by three per accepted stake at the
ten club games, up to 999. Each of the three weekly pinball cups pays
for improvements in rank. **A** on the first page moves as much of your
unclaimed awards into the Coin Case as fits. Collect eight medals to
unlock the full Prize Booth. Each named partner joins once. A full team,
a full item pocket or a cancelled trade costs nothing.

The Rust `pack_minnesota_game_corner`
publisher consumes the selected current Minnesota pack and
`planning/minnesota/game-corner.json`. It preserves every unrelated map,
encounter, source asset and audio program. Generated packs remain ignored.

## North Shore smokehouse and pie shop

The [shops runbook](../planning/minnesota/landmarks/north-shore-shops-v01/README.md)
records the Rust `pack_north_shore_shops PACK SOURCE_JSON OUTPUT` publisher,
native room/door contracts and local verification. The separate ignored
`minnesota-north-shore-shops-v01.crystalpack` adds both cafes and surrounding
grass while preserving the parent's encounters, trainers, art and audio.
Specific new spawns remain separate authoring.

## State Fair building repair (2026-10-29)

The [fair runbook](../planning/minnesota/playable/state-fairgrounds.md#contiguous-building-repair-2026-10-29)
records the executed `revise_state_fair_buildings PACK LAYOUT OUTPUT` Rust
publication over the selected730-map regional pack. It fixes15 solid building
cells using three explicit native glyph compositions, preserving all entrances,
walking collision, existing art, actors, encounters and audio. Six actual2D
captures, every room return, Save/Continue, full preservation and all377 audio
programs pass. The repaired local pack remains ignored; no web deployment is
claimed.

## Combined Minnesota browser publication (2026-10-29)

The [live release record](deployment.md#combined-minnesota-release-2026-10-29)
identifies the deployed 730-map/476-species/272-move/602-audio pack and its
preservation checks. It is a child of the reviewed Itasca world with the current dialogue revision, with
completed Verdigrim assets/research and starter signatures. The excavation scene
remains in progress; this is not full encounter acceptance.

The executed Rust composition uses the canonical Pokemon source, its completed
native banks and the reviewed field manifest. Set a fresh ignored prefix on
reruns; existing packs remain immutable.

```sh
stage=content-packs/combined-native-2d-itasca-20261029
source=planning/minnesota/pokemon
native=target/minnesota-pokemon/native
bin=target/northstar-story/debug
"$bin/revise_northstar_story" content-packs/minnesota-current-grass-itasca-v01.crystalpack \
  planning/minnesota/story.json content-packs/combined-itasca-dialogue-20261029.crystalpack
"$bin/pack_minnesota_pokemon" content-packs/combined-itasca-dialogue-20261029.crystalpack \
  "$source" "$native" "$source/species-profiles.json" "$stage-species.crystalpack" --family MN_F145
"$bin/pack_minnesota_cries" "$stage-species.crystalpack" "$source" "$stage-cries.crystalpack"
"$bin/pack_minnesota_overworld" "$stage-cries.crystalpack" "$stage-field.crystalpack" \
  "$source/overworld/20261027-v1/sources/mn_f145/verdigrim.manifest-v3-eye-registration.json"
"$bin/pack_minnesota_dex_roster_sync" "$stage-field.crystalpack" "$source" "$stage-dex.crystalpack"
target/fishing-rods/debug/pack_northwoods_starter_signatures \
  "$stage-dex.crystalpack" "$stage.crystalpack"
"$bin/verify_crystalpack" "$stage.crystalpack" --audio --desktop
```

These are repository Rust publishers; their Cargo package is `crystal-assets`.
The cry and selected overworld publishers preserve the previous programs and
banks. Publication does not move the shared regional authoring pointer or
change existing saves' content identity. Packs and compiled tools remain ignored.

## Minnesota canoe

The [canoe publication runbook](../planning/minnesota/canoe/README.md) records
`pack_canoe BASE OUTPUT`, its verified Rust build, native 2bpp source inputs and
current gameplay acceptance status. It publishes an ignored successor
with a St. Paul canoe-shop handoff, passive key item, paddling sprite banks and
updated shore directions. The red canoe refresh takes
`content-packs/minnesota-region-ecology-v02.crystalpack` as its parent and
writes `content-packs/minnesota-region-ecology-red-canoe-v01.crystalpack`.
The rider keeps the bike palette and the red hull has its own colors. Canoeing
uses the ordinary Surf encounter tables. All 602 audio programs pass PCM hash,
frame-count and loop-range verification.

## Glacier Line rear-edge stations

The [station runbook](../planning/minnesota/transit/glacier-rear-rail-v01/README.md)
records the Rust publisher, exact red-canoe parent and local review commands.
It puts the Winona, Detroit Lakes, St. Cloud and St. Paul station doors along
their northern edges and extends the existing rear tracks at Staples.

## Short coast and compact Gunflint

The [verified compact foundation](../planning/minnesota/revisions/superior-gunflint-quality-v01/VERIFICATION.md)
is `content-packs/minnesota-superior-compact-v03.crystalpack` (689 maps).
Use `planning/minnesota/world.json` → `active_local_review_revision` for the
current descendant; later regional work must not be rolled back to this foundation.
The guarded Rust `build_compact_superior` stage consumes the exact earlier
694-map winter pack, removes the straight coastal approach and long inland Neck,
and publishes the reviewed32×32 Gunflint. Its runbook records all input/output
hashes, the executed fresh-output replay command, canonical-source promotion,
thirteen passing controller cases, audio verification and actual headless views.
The native pack and every render remain ignored.

## Earlier Superior coast and inland winter correction

The [publication runbook](../planning/minnesota/revisions/north-shore-ely-geography-v01/VERIFICATION.md)
records the executed three-stage Rust build from the exact supplied
`minnesota-superior-inland-art-v01.crystalpack` parent to the 694-map
`minnesota-superior-inland-winter-v01.crystalpack`. It includes required input
hashes, frozen source contracts, fresh-output commands and the actual connected
render. Native readback, local controller checks, headless visual review,
canonical Rust parity and byte-identical replay are verified. All packs remain
ignored. The older south-quay/gatehouse geography is not this correction.

## Minnesota cry revision

The [cry authoring runbook](../planning/minnesota/pokemon/CRIES.md) records
revision 8: longer developed performances for all active legendary and mythical
Pokémon and the complete pseudo-legendary line. Nine rare adult cries run
2.71–3.48 seconds; the other 213 performances retain exact revision-7 PCM,
including the loon and Velcro refinements. The separate ignored candidate is
`content-packs/minnesota-cries-v8.crystalpack`, built over revision 7. The
[current listening gallery](http://127.0.0.1:8937/crafted-v8/listen/) presents
these voices first, with revision 7 as Previous version and effective Lugia,
Ho-Oh, Tyranitar and Suicune renders from the local pack. The runbook gives
reproducible Rust commands and verification results. Shared synthesis kernels
and published campaign packs remain unchanged.

## Minnesota ice dungeon

The [Voyageurs Ice Cavern runbook](../planning/minnesota/ice-caves/README.md)
records the Rust `pack_voyageurs_ice BASE SOURCE_JSON OUTPUT` publisher. Its
executed inputs are `content-packs/minnesota-cave-quality-v01-09.crystalpack`
and `planning/minnesota/ice-caves/voyageurs-ice.json`; the output is
`content-packs/minnesota-voyageurs-ice-v02.crystalpack`. This optional R20
extension preserves the original Ice Path maps, source art and audio. It adds
two authored floors and a paired dry mainland entrance. Generated packs and
all verification renders remain ignored. See the runbook for exact commands
and current controller/native-capture acceptance status.

## Minnesota machine distribution

The [TM/HM runbook](../planning/minnesota/playable/tmhm.md) records the Rust
`pack_minnesota_tmhm PACK DISTRIBUTION_JSON OUTPUT` publisher. It uses the
completed `content-packs/minnesota-cries.crystalpack` and
`planning/minnesota/tmhm-distribution.json` to stock all 57 machines at the
existing Minneapolis Department Store fifth-floor counter and add 20 one-time
hidden TM caches. HMs cost ¥3,000 and remain reusable; TMs retain their existing
prices. The output is `content-packs/minnesota-all-tmhm.crystalpack`. The
runbook records validation commands and results; generated packs stay ignored.

## Northstar story relay

The current [dialogue overhaul](dialogue-overhaul.md) publishes staged scenes
and rewritten native pages on the accepted regional descendant. Its Rust
revision stage runs last in the current story composer. The earlier text-only
publisher below cannot overwrite a pack containing that revision.

The reviewed dialogue is a final Rust publication stage over the completed
relay/supplies pack. It reads `planning/minnesota/story.json`, rewrites only
existing native text, and preserves executable progression and original audio.
Use the [dialogue revision runbook](../planning/minnesota/playable/northstar-relay.md#dialogue-quality-revision--2026-10-27)
for the executed command and verification scope. Its output is the ignored
`content-packs/minnesota-northstar-dialogue.crystalpack`. Existing saves retain
their original content identity; do not relabel them for the revised pack.


The [Northstar relay runbook](../planning/minnesota/playable/northstar-relay.md)
records the Rust `pack_northstar_relay PACK SCENE_JSON OUTPUT` publisher and
`planning/minnesota/northstar-relay.json` scene contract. Its completed candidate,
`content-packs/minnesota-northstar-relay-v2.crystalpack`, combines the selected
eight-gym story parent with the existing reviewed 474-species/270-move pipeline
and the native Kettlurk remote feed. The publisher requires the installed free
Q07 shelter and KETTLURK's reviewed catalog/assets; it preserves unrelated maps,
services, recovery and all original audio. Controller/stdio Continue, matched
headless source/native views, preservation and all 377 audio checks pass.
The runbook gives exact inputs, executed build commands and actual replay saves.
Earlier campaign saves retain their own pack identity. This candidate now has
its own fresh Winona course and actual saved continuations through four badges,
ICE rescue/evidence, the separate courier manifest and Minneapolis return.
Both evidence scenes pass actual stdio replay. Wind onward and full earned
progression remain open. Generated packs stay ignored.

The same runbook records `pack_northstar_supplies PACK SUPPLIES_JSON OUTPUT`
and `planning/minnesota/northstar-supplies.json`. Its published
`content-packs/minnesota-northstar-supplies.crystalpack` appends the existing
Awakening to St Cloud's native stock. The written identity and full preservation
case pass; all other datasets, runtime files and original audio stay exact.
All 377 audio checks and affected-crate all-target Clippy pass as well.
The new identity has its own fresh two-badge saves; that course fails after four
ICE losses. The user's explicit level-75 story review continues its actual
clinic checkpoint with separate boosted saves. See the runbook for commands
and the distinction between supplied levels and played story progression.
That continued party now passes all eight badges, the separate northern
readings/custody/depot actions, Harbor reveal, coast, chief and relay shutdown.
The review minimum rises to 100 for the final three League matches; native Hall
of Fame, credits and postgame Continue pass. The runbook records the actual
same-pack saves and distinguishes these checks from unboosted balance.

## Rebuilding the reviewed Minnesota maps

The [reviewed-map runbook](../planning/minnesota/revisions/reviewed-maps-v01/README.md)
records the executed Rust `rebuild_minnesota_reviewed_maps REPOSITORY_ROOT
PARENT_PACK RECIPE OUTPUT` command. It consumes the frozen coastal passing-width
pack and twenty-three bound authoring files, runs eighteen existing guarded builders
in memory, then writes one ignored continuation pack. Every stage identity and
the final complete pack bytes match the separately verified winter/Ely/Inner
Basin/Haulage/Safari/Rochester/Grand Rapids/Mankato/Brainerd continuation. The parent source index, recipe and complete source closure
are checked before composition; changed/missing inputs and unsafe outputs are
rejected without publication.

Its current source index and read-only auditor resolve all 30 affected native
layouts to their latest frozen rows. This is a verified rebuild from an existing
regional parent. The optional Safari stage preserves terrain while enabling
actual ranger admission, native trainer-back capture battles and safe return;
the [current integration](../planning/minnesota/revisions/boundary-safari-runtime-v01/CURRENT-INTEGRATION.md)
records paid journeys and free story/fishing preservation. The combined pack
is now selected for local map review; the
[regional review](../planning/minnesota/revisions/reviewed-maps-v01/REGIONAL-REVIEW.md)
records 33 additional city/train/fair/river/renderer/weather tests and remaining
story/visual work. This is not a fresh core-content initializer, full campaign
acceptance, browser publication or save migration. Use the exact inputs and fresh
ignored output paths; preserve early dry-bank fishing and the warm Superior/
Boundary Waters exclusions. The
[tighter Rochester](../planning/minnesota/towns/rochester-care-green-v01/README.md)
keeps all 742 other maps and existing programs/art/audio exact. Nine current
controller cases cover its doors, signs, roads, services, early research/fishing
and earned first badge; two actual stdio sessions and five native player views
complete the local town review.
The [Grand Rapids depot/quay revision](../planning/minnesota/towns/grand-rapids-depot-quay-v01/README.md)
adds the sixteenth stage, retained as
`content-packs/minnesota-reviewed-maps-v05.crystalpack`. It brings the original
services onto a tighter street/waterfront circuit, with complete facades and two
clear street/pier lanes. Twelve controller cases and two actual stdio sessions
(269 calls, empty stderr) preserve MS09, services and native fishing. Five saved
native views and the whole 108-map atlas were inspected. Earlier recipes remain
supported; the v04 compatibility rebuild is byte-identical. Full campaign and
broader visual acceptance remain separate.
The [Mankato terrace/pond garden](../planning/minnesota/towns/mankato-terrace-pond-v01/README.md)
adds the seventeenth stage, retained as
`content-packs/minnesota-reviewed-maps-v06.crystalpack`. Complete facades and the
original Gym/ledge course remain; services share a tighter court/garden circuit.
Two dry rod banks and all52 contained Surf tiles pass actual native input. Six
controller cases,403 stdio calls with empty stderr, five saved native views and
five exact source-frame comparisons pass. All742 other maps and602 audio
programs remain exact. The new master reproduces v05 byte for byte; thirteen
publisher and ten index refusals pass. Early zero-badge Old Rod gift/casting/
Run/Continue and guru gifts/repeats pass on v06, with ten Winona and six R01
banks reachable from dry land. See the current recipe for exact hashes, commands
and fixture limits.
The [Brainerd lake-street revision](../planning/minnesota/towns/brainerd-lakeside-loop-v01/README.md)
adds the eighteenth stage and was selected as
`content-packs/minnesota-reviewed-maps-v07.crystalpack`. The native supply cabin
joins the lake street, the rail leaves both road lanes clear, and native42 fits
the right pier cap. Four successful controller cases, 845 actual stdio calls
with empty stderr, eight complete source-frame matches and four actual played
native views bind this revision. All 742 other maps and 602 audio programs stay
exact. The master reproduces v06 byte for byte, with thirteen publisher and
eight index refusals passing. Both early fishing courses pass on current bytes.
The runbook records exact source/pack hashes and fixture limits.
The [R16 seed-bank revision](../planning/minnesota/routes/r16-seed-bank-v01/README.md)
adds the nineteenth stage and was selected locally as
`content-packs/minnesota-reviewed-maps-v08.crystalpack`. Fifteen native terrain
cells fit a short low-bank hop and yellow-grass uphill gates beside the existing
grower/flowers. Both bridge rows, the original hayfield lanes, current stories,
early fishing and all742other maps remain exact. Three native courses,186clean
stdio calls, six complete source-frame matches, two played native captures and
the current108-map atlas bind the revision. All602audio checks and assets/Bevy
all-target Clippy pass. Recipe-v08 also reproduces v07 bytes exactly; its source
index binds32layouts, seven route groups,24sources and26town anchors. See the
[rebuild runbook](../planning/minnesota/revisions/reviewed-maps-v01/README.md)
for executed commands and known fixture/formatting limits.
The [R02 working garden](../planning/minnesota/routes/r02-working-farmyard-v01/README.md)
adds the twentieth stage and is selected locally as
`content-packs/minnesota-reviewed-maps-v09.crystalpack`. Seventeen native cells
shape crop beds, stakes and a two-tile approach to a new Berry grower. The grant
is transactional and once-only, with native item use, full-pocket Toss/retry and
Continue verified. Five native cases,496clean stdio calls, six exact source-frame
matches and three played views pass, including both lanes of both actual town
seams in both directions. All742other maps, all existing programs, regional
fauna/fishing/art and all602audio programs remain exact. The twenty-stage master
reproduces v08; the default source index binds33layouts, eight route groups,
25sources,26retained town anchors and the new grower/reward.

## Minnesota cave reference pass

The [eleven-room cave review](../planning/minnesota/caves/johto-quality-v01/REVIEW.md)
records the explicit layouts, Crystal reference study and verification of
`content-packs/minnesota-cave-quality-v01-09.crystalpack`. All nine route dossiers
retain the same revised rooms. All 68 headless production cameras match native
source art exactly, and all 377 audio programs retain their PCM hashes, frame
counts and loop ranges. Complete cave traversal, original rewards, resident
dialogue and Save/Continue pass on both the stone pack and the additive Voyageurs
ice addition. The completed 683-map pack is
`content-packs/minnesota-voyageurs-ice-v02.crystalpack`. Its two ice floors also
pass all three rewards, forced sliding, both ladders, exterior return and
Save/Continue. All 77 production views match native source art, and all 377
audio checks pass. The final review records preservation checks and the unrelated
workspace formatting/lint failures. Generated packs and renders remain ignored.

## Minnesota city residents

The [interior-life runbook](../planning/minnesota/interior-life/README.md) records
`pack_minnesota_interiors BASE STORIES_JSON OUTPUT` and the explicit
`planning/minnesota/interior-life/stories.json` v4 contract. First run
`pack_northstar_dialogue` over `minnesota-northern-winter-v01.crystalpack` with
`planning/minnesota/story.json`, producing the canonical base. The completed
narrative publication is `content-packs/minnesota-interior-life-v04.crystalpack`:
187 non-gym interiors, 117 new residents, free cabin care and remembered errands.
The publisher rejects overrides of reviewed chapter text as well as unsafe actor
placements and service replacement. Earlier v03 flavor text incorrectly replaced
the Duluth receiver reveal; the current lineage rebuilds from the corrected source.

The [physical interior runbook](../planning/minnesota/interior-life/LAYOUTS.md)
records `pack_minnesota_interior_layouts BASE LAYOUTS_JSON OUTPUT`. The v04 story
parent and `layouts.json` v6 produce `minnesota-interior-layout-v06.crystalpack`,
with 24 room contracts and 25 readable details. Ely then publishes
`minnesota-interiors-ely-v03.crystalpack`; the
[St. Paul repair](../planning/minnesota/towns/st-paul-repair/README.md) applies
its explicit facade/river layout and native contract with
`recompose_authored_city`, producing `minnesota-st-paul-repair-v03.crystalpack`.
The [club continuation](../planning/minnesota/interior-life/CLUBS.md) applies
`club-layouts.json`, producing `minnesota-interior-clubs-v03.crystalpack` with
13 additional contracts and 16 details. Original actors, service programs, stairs,
door indices and river connections remain in place.

The [current composition runbook](../planning/minnesota/interior-life/RAIL-STOP-CORRECTION.md)
records the withdrawal of Red Wing's station by user direction. The preserved room branch,
`content-packs/minnesota-interiors-no-red-wing-v01.crystalpack`, uses the protected
Staples parent and corrects the Detroit Lakes and St. Paul native timetables to
list only the five approved stops. It contains 719 maps, 475 species, 270 moves,
377 audio programs and 217 non-gym interiors. The depot publisher and active
source/registration have been removed; rejected packs/renders remain historical.
The St. Paul building/waterfront repair, Staples' supplies, Split Rock's clinic/PC,
fishing homes, shore gate and Winona depot remain in the protected lineage.
The 719-map interior branch is now **preserved history, not an approved new
publication parent**: it retains the obsolete coast/Gunflint geometry. Current
interior publishers refuse it. See [the compact rebase](../planning/minnesota/interior-life/COMPACT-REBASE.md) for the protected room work, geometry conflicts
and pending physical entrance integration. No new stale-geometry pack was published.
 Canonical coast/Cedar and separate Ely
geography integration, the Staples ledger repair, five-stop passenger service
and regional room-quality review remain open.
The historical
[city renderer runbook](../planning/minnesota/interior-life/CITY-COAST-FOLLOW-UP.md)
records the subsequent facade/shoreline review. Packs, saves and every render
remain ignored. Use a fresh save for the resulting pack identity.

The [city-life runbook](../planning/minnesota/playable/city-life.md) records the
Rust `pack_minnesota_city_life BASE POPULATION_JSON OUTPUT` publisher and the
explicit `planning/minnesota/city-life.json` population contract. It adds eight
residents per small town and sixteen per major city, including one native trader
per installed town. Separate outputs preserve the compact-city, Ely/League and
State Fair parents. Generated packs and all review renders remain ignored.

## Original Minnesota species packs

The [lynx starter revision](../planning/minnesota/pokemon/sprites/mn-f125/DESIGN.md)
selects Fire → Fire → Fire/Ice and retains Cindore's family as ordinary active
species. Final native refinement11 has four colors in each of its six views.
The approved-family review pack is `content-packs/minnesota-lynx-review.crystalpack`
(260 species, including the original251 and three complete review families).
Its runbook preserves the earlier focused review and its then-current art blocker.
Packs remain ignored.

The current roster has 223 active regional species across 101 families. Its
[Fairy balance ruleset](northwoods-fairy.md) adds the eighteenth type, thirteen
regional retypes, thirteen returning retypes, five Fairy attacks and physical
Poison Jab. Follow that runbook's four-stage Rust pipeline, starting from the
existing local native pack. Current authored Fairy types require the Fairy base
overlay before `pack_minnesota_pokemon`.

The earlier Fairy baseline is `content-packs/northwoods-fairy-v2.crystalpack`: 471 total
species and 270 moves, with the modern physical/special split. The earlier
`northwoods-balanced-v1.crystalpack` and `northwoods-moves-v6.crystalpack` are
historical snapshots of earlier authoring. Keep generated packs ignored.

The current completed [sticky-note restoration](northwoods-sticky-notes.md) is
`content-packs/northwoods-sticky-v1.crystalpack`: 474 species and 270 moves. Its
runbook records the full Fairy-base/species/moves/animation pipeline and verified
native evolution, battle, audio-preservation and web checks.

The [roster audit](../planning/minnesota/pokemon/BALANCE.md) constructs profiles
in memory and exercises real battle and evolution rules. `audit_pokemon_balance
PACK planning/minnesota/pokemon --check-pack` additionally compares the completed
pack with current authoring, including both extension catalogs. This does not
establish earned encounter availability or full campaign pacing; regional
encounter placement remains separate work.

The 266-species aggregate and commands below describe the earlier catalog milestone.

The original [266-species Pokédex](../planning/minnesota/pokemon/README.md)
contains complete entries, stats, evolution methods, individual normal/shiny
palettes and level/TM/HM/tutor/egg move lists. The Rust
[`pack_minnesota_pokemon` publisher](../modpacks/minnesota-pokemon/README.md)
adds the reviewed native sprites and profiles to an existing verified local pack.
It preserves the source pack, its original species, maps, runtime files and audio.

The verified local base is `content-packs/minnesota-geography-review.crystalpack`.
It contains 471 maps and 251 original species. The aggregate species extension is
`content-packs/minnesota-pokemon.crystalpack`, with 517 species. Family outputs
live in `content-packs/minnesota-pokemon-families/`; each includes the original
game and one complete evolution family. These generated files remain ignored.

```sh
python3 -S planning/minnesota/tools/build_minnesota_pokedex.py
CARGO_TARGET_DIR=target/agent-minnesota-species cargo build --locked -p crystal-assets --bin pack_minnesota_pokemon --config 'profile.dev.package.crystal-assets.opt-level=0'
target/agent-minnesota-species/debug/pack_minnesota_pokemon \
  content-packs/minnesota-geography-review.crystalpack \
  planning/minnesota/pokemon target/minnesota-pokemon/native \
  planning/minnesota/pokemon/species-profiles.json \
  content-packs/minnesota-pokemon.crystalpack \
  --families-dir content-packs/minnesota-pokemon-families --jobs 4
target/runtime-fps/wasm-dev/verify_crystalpack content-packs/minnesota-pokemon.crystalpack --audio --desktop
```

The supplied-base catalog regression constructs all 266 species at levels 1, 50
and 100, checks their dex/party/Day Care/capture references, exercises every level
evolution, executes actual new-species battle turns and preserves original
audio/runtime bytes. The publisher reads back every output and matches its
identity. The detailed runbook includes the opt-in regression command.

New regional encounter placement and fossil-choice/revival services remain
separate map authoring. Front animation currently uses a valid static frame 0;
menu icons, footprints and cries explicitly reuse existing base references.

## Original Minnesota map tile items

The [State Fairgrounds counter map](../planning/minnesota/playable/state-fairgrounds.md)
uses exact original Crystal counter tiles and separate NPC vendors. Its Rust
`pack_state_fair` publisher adds the fair, three rooms and a guarded St Paul
walking entrance to a completed local pack. The runbook records the candidate
inputs, exact native captures, passing controller/preservation cases and all377
audio checks. Its local fair pack is separate from newer regional integration
lineages.

The current local fair crowd candidate is
`content-packs/minnesota-state-fair-maze-trainers-v7.crystalpack` (255 outdoor
characters). Rebuild with Rust `pack_state_fair` from
`content-packs/minnesota-fair-grass-base-v1.crystalpack` and the checked-in
`planning/minnesota/zones/state-fairgrounds.layout.json` / `state-fairgrounds.json`.
Use a fresh ignored output filename. The fair runbook records exact commands,
movement counts, exhibition behavior and verification status.

The [native tile-item workflow](../planning/minnesota/tiles/README.md) builds
an additive Johto-compatible tileset from original ImageGen PNG art and its
hash-pinned catalog using Rust `pack_minnesota_tiles`. Source crops, integer
offsets, palettes and all four collision quadrants are explicit. Original blocks,
runtime files, maps, species and audio are preserved. New tiles are available to
map authors in a separate ignored pack; active map layouts are not republished
by the art importer. The runbook contains the exact local inputs, build commands,
item IDs and review paths.

## Minnesota story review

### Smaller, tighter major cities

The660-map `content-packs/minnesota-three-cities-tight-final-v02.crystalpack`
publishes hand-authored64×48 Minneapolis, St Paul and Duluth from the543-map
Itasca/quality parent. Source contracts preserve old rooms/story programs and
add117 rooms, indexed doors/stairs, distinct marts and optional local activities.
The Rust `expand_authored_city PACK LAYOUT CONTRACT OUTPUT` command, exact
publication receipts, ignored pack hash, fast source-review commands and separate
native/controller evidence are documented in the
[major-city runbook](../planning/minnesota/playable/major-cities.md).
It is a separate reviewed lineage from the newer544-map North Shore successor
below; no merger of that successor or original-species/art work is implied.

### Grand Marais, native coast gate and Gunflint

The 544-map `content-packs/minnesota-northstar-north-shore-story.crystalpack`
is built from the exact 543-map Itasca story below. It adds the actual
IlexForestAzaleaGate room with paired lane warps, an ordinary two-lane Gunflint
connection and bounded native harbor reefs. Eight badges plus the Duluth
signal permit either outbound checkpoint; both inbound returns and native
care remain free. The optional spare-part/lamp repair replaces the old demo
starter/supply handout and grants no regional progress. Six local controller
checks, two preservation cases, three actual stdio replays, the full-bag keeper
regression and all377 audio checks pass; the production client builds. Both
regional clinics register actual blackout recovery, proved after healing,
Continue and played losses. A complete local Brainerd-to-Harbor-to-Boundary
Waters-and-home course also passes; initial six badges/Mew45/Cut remain setup.
[Frozen identities, Rust build/run commands and current evidence](../planning/minnesota/playable/north-shore-story.md).

### Ely rest camp, native League and postgame Continue

The `554`-map `content-packs/minnesota-northstar-ely-league.crystalpack` builds
from the frozen544-map shore parent above. File SHA-256:
`ab049e907b8712f5ee5f174b474c38fcc52460f272e60336aff17445d62cb6c4`.
It adds Ely's real R13 seam, clinic/PC/shop, authentic Ilex Forest gatehouse
registration, five sequential native trainer battles, a separate Hall of Fame
recording, real ceremony/credits, Ely postgame Continue and rematches.
Five controller cases, two preservation cases, native/source review and all377
audio checks pass. Initial eight badges, survey restoration, Mew100 and medicine
are explicit review fixtures. Fresh Winona progression and the Kettlurk set
piece remain unverified. The original544-map earned finale saves retain their
own identity; they are never relabeled for the new pack.
[Exact source contracts, Rust build/run, captures and stdio replay](../planning/minnesota/playable/ely-league.md).

### Earned chief, receiver and reopened League trail

The same544-map shore pack additionally passes the [earned northern
finale](../planning/minnesota/playable/northstar-finale.md): Continue from its
actually earned Boundary arrival, the real chief battle, separate receiver
restoration and complete R13 traversal. Two actual stdio replays pass. The
chief win alone cannot open the League gate. This is not an Ely publication
or a completed fresh-start campaign; those remain open.

### Itasca gatehouse, independent reading and Bemidji report

The 543-map `content-packs/minnesota-northstar-itasca-story.crystalpack` is built
from the shore parent below. SHA-256:
`75e31a904065d00275b4ac932d38c77346485112e856ca5222d29b50055f8fc1`.
It adds the actual IlexForestAzaleaGate room with two side-carpet lanes and
safe returns, the dry headwaters plaque, the separately acknowledged officer
comparison, Lake-only R14 and Pine/report-gated R09. Early visits grant no
reading; reading alone grants no report or Iron Range access. Inbound care
remains free. Five controller/two preservation cases, three actual stdio replays,
four exact exterior views and all 377 audio checks pass. Explicit prior badges,
partner and RNG are setup; the full earned campaign remains unfinished.
[Source, exact frozen input, Rust build/run, saves and replay commands](../planning/minnesota/playable/itasca-story.md).

The unchanged Itasca pack additionally passes the [continuous Pine-to-harbor
story course](../planning/minnesota/playable/northstar-iron-course.md): actual
Pine/report, mine victory and separate recovery, depot handover, Harbor and all
ten reveal pages. A real wild loss preserves earned custody through native care
and Continue. Four actual stdio earned-save replays pass. Six prior badges and
Mew45/Cut are setup; this does not prove the full Winona campaign. The frozen
parent has no Grand Marais regional links; the successor above adds them.
The separate Ely/League successor above now implements that destination; the full fresh campaign remains open.

### Leech Lake shore, Bemidji and the Pine retry

The541-map `content-packs/minnesota-northstar-leech-shore.crystalpack`, file
SHA-256 `03c9d073629c60debc66368f07a4170d0b305026c84fd3d5fdcfd96f95c60a97`,
adds the actual shore town and two cabins to the lake-country pack below.
Native R07/R08 links check Lake only; ranger Surf/report and courier completion
remain independent. Free care, both cabins' carpets, testimony, the closed pier,
Surf launch/coast/dismount and actual recovery at the new care cabin pass.
A continuous local course earns Pine after a played loss, native clinic recovery
and retry with an existing Fire move. Six controller/two preservation cases,
three actual stdio replays, source/native views and all377 audio checks pass.
Prior badges, review partner and deterministic RNG are setup. This parent
precedes the Itasca successor above; the full earned campaign remains open.
[Exact source, Rust build/run and replay commands](../planning/minnesota/playable/leech-shore.md).

### St Cloud, Brainerd and the ranger report

The538-map `content-packs/minnesota-northstar-lake-country.crystalpack`, file
SHA-256 `da27b381f69f64d6530383216077de0802c5b9dc42b12c316319cbc5daeb6d50`,
extends the courier pack below. Minneapolis's north checkpoint checks Current
and Capitol; St Cloud's checks Wind. Native R05/R06 crossings retain free inbound
travel and permit postponing the courier. The existing ranger's canonical two
report pages precede the successful once-only Surf gift and saved report flags.
Five local controller/two preservation cases, actual stdio road/ranger replays,
four exact native cameras and all377 PCM/frame/loop checks pass. Prior badges
and strong partner are explicit setup. R07/R15/R18 remain visibly closed until
their actual connections are published; the full earned campaign remains open.
[Exact Rust build/run and review commands](../planning/minnesota/playable/lake-country-story.md).

### St Paul courier, separate manifest and R04

The538-map `content-packs/minnesota-northstar-courier-story.crystalpack`, file
SHA-256 `37a569f7cd6cb46bca8c3d34d5deb096b108f8c2db6db38b07408e6add4d64c0`,
adds the native Current-only Minneapolis/R04 crossing and binds Union Depot's
existing courier. Current plus the ICE dispatch note permits his real
Magnemite23/Drowzee22 battle. Victory and separately acknowledging three
DEEP BORE manifest pages have distinct saved flags; neither grants a badge or
later road permission. Both refusal lanes, free inbound care, missing-note
refusal, gym access without courier completion, played loss and a continuous
local win/read/return pass. Two preservation cases, actual stdio, source/native
views and all377 PCM/frame/loop checks pass. Review party/prior badges/dispatch
are setup; earned regional progression and rail remain unfinished. This chapter
follows the progression contract: dispatch is a courier prerequisite, while
Current alone opens R04. The corrected fourth-gym v2 candidate below also follows the Current-only
road contract.
[Exact sources, Rust commands and replays](../planning/minnesota/playable/courier-story.md).

### Fourth-gym river approach

`content-packs/minnesota-gym-four-approach.crystalpack` extends the River Valley
candidate below and retains538 maps/all eight gyms. The new reciprocal
Minneapolis/R04 mouth reaches St Paul's existing facade. Both lanes require
the Current Badge alone, with free inbound return. Dispatch remains a separate
courier prerequisite.
Two preservation/rejection cases, three controller cases and actual stdio
crossing/facade/Start/return pass. A separate continuous course actually earns
the rescue/record, badges3/4 through their puzzles/trainers, restores spent PP
at the clinic and walks home; its initial level45 partner and two prior badges
are explicit setup. Both native views match source pixels and all377 audio
checks pass. The courier, north departure and complete earned journey remain
unfinished. [Exact identities, Rust build and evidence](../planning/minnesota/playable/gym-four-approach.md).

### River Valley city links and consecutive gyms

`content-packs/minnesota-northstar-river-story.crystalpack` extends the Prairie
Road chapter below, retaining538 maps and all eight current gyms. Its two native
R03 mouths link Mankato and Minneapolis; leaving Mankato north requires the
second badge, while inbound return is free. Six visible south-bank caps close
the partial candidate's stray floor exits. Two preservation/rejection cases
and five production-controller cases pass, including earning badges2/3 through
their puzzles/trainers and walking the complete route both ways. That continuous
local course starts with the first badge and a strong legal party; it does not
prove ordinary-party balance or a fresh earned regional journey. Matched native
city frames and all377 audio checks pass. The second continuous fixture walks
to the ICE battle, separately releases the captive and reads the dispatch, then
returns without badge3. Actual stdio road/office return and rescue/record checks
pass with byte-empty stderr. The earlier `river-cities` filename retains the
uncapped v1 candidate for historical comparison.
[Exact input, Rust publication command, coordinates and evidence](../planning/minnesota/playable/river-cities.md).

### Prairie story and the copied-reading notebook

`content-packs/minnesota-northstar-prairie-story.crystalpack` contains538 maps,
file SHA-256 `f7efd72c181143eef61834343c5a2b9fd2664a0d8f14cb250ed3721f8259ed8c`.
It binds native Rochester/R02/Mankato walking seams on a frozen current regional
gym input. Care alone opens departure; inbound return remains free. The garden
paper records optional MS02 after both pages are acknowledged. It awards no
item/badge and adds no Gym2 prerequisite. Two exact preservation/rejection
cases, three local controller cases, actual stdio and all377 PCM/frame/loop
checks pass. Source/native notebook pixels match exactly. Explicit local setup
does not prove earned progression; the strict New Game chapter audit remains
unresolved before R02. [Inputs, executed Rust commands, contracts and limits](../planning/minnesota/playable/prairie-story.md).

### Rochester delivery and R01 connections

The 526-map `content-packs/minnesota-northstar-rochester.crystalpack`, SHA-256
`51d455252b0b876a2a9d48a1b6666d72354f67bdb3cfc20f702e04382c421670`,
adds the city and reciprocal R01/Winona seams to the opening input below.
A New Game journey earns the starter/readings, walks the original trail,
delivers both acknowledged pages at the clinic and returns home. Both lanes
deny departure without a starter. Canonical Gym1 is explicitly refreshed and
bound to the city; its battles, badge, one TM, returns and Continue pass a
separate legal-partner combat fixture. One full New Game Cyndaquil/real-capture
journey now earns the first badge and TM and passes stdio Continue. A later
live-RNG run loses at the leader, so balance/retry coverage remains open alongside
an earned R02/Mankato journey. Two exact-data/uncached/rejection cases, actual stdio opening and
delivery, all 377 audio checks and shared controller/event regressions pass.
The core matcher recognizes native `SCENE_ALWAYS`/`-1`, required by the
serialized checkpoint. [Commands, evidence and limits](../planning/minnesota/playable/rochester.md).

### Winona New Game opening

The 521-map `content-packs/minnesota-northstar-winona.crystalpack`, SHA-256
`2f8c74a72a51affc94fc416763505fca5e8842bbb52b17f5662ee212e40eb2da`,
adds six Winona maps to the exact 515-map integrated input below. Native New
Game starts upstairs; actual stairs lead to the guardian's three-page scene.
All three level 5 starter choices, nickname choice/grid, acknowledged original
readings, five balls once and Continue pass from New Game. A separate full-
pocket fixture proves refusal/retry without losing or duplicating the reward.
Actual stdio MCP and all 377 audio checks pass. Original maps/art/audio stay
exact; HOME intentionally becomes Winona, with original house recovery retained
under an addon identity. R01 remains unbound and the regional journey is
unfinished. [Exact commands, contracts, limits and evidence](../planning/minnesota/playable/winona.md).

### Integrated story, Minneapolis and Ryan's House

The verified 515-map story candidate is
`content-packs/minnesota-northstar-city-story.crystalpack`, SHA-256
`fce69c6da8ad0d4579ef8aebc6b4922d8d6d2321c87891a572bde7b68150fb7d`.
It combines Minneapolis's ICE battle, separately acknowledged rescue and record
reading, the dispatcher's return home and the canonical Avrin switch gym with
the northern story, revised mine/hollows and Ryan's Baptism River cabin.
Guarded Grand Rapids/Duluth links and the harbor/chief/receiver drainage plot
remain intact. The Rust build first imports the pinned reviewed Gym3 into the
completed northern input, preserving unrelated content and native event numbers;
it then installs the city. It does not silently accept the obsolete gym.

Twenty chapter/travel/cabin controller cases, shared Mom and battle/PP checks,
actual MCP, byte-empty stderr and all 377 audio PCM/frame/loop checks pass on
this exact pack. The current single-gym import/city asset cases pass; the
independent all-eight-room fixture now passes on the current 480-map remake
pack. Its separate 488-map St. Paul successor preserves all four internal pad
pairs, binds all five public facades and verifies the reciprocal R04 crossing;
Mankato remains intact. The 492-map St. Cloud successor adds four facades,
the complete canonical wind course, services and reciprocal R05/R06 crossings;
see [St. Cloud's executed build and fixture scope](../planning/minnesota/playable/st-cloud.md).
Exact native build inputs, commands and local fixture
limits are in [the St. Paul runbook](../planning/minnesota/playable/st-paul.md)
and [the gym circuit](../planning/minnesota/gyms/README.md).

See [the exact integrated inputs, build commands and playable saves](../planning/minnesota/playable/minneapolis.md),
[the cabin's original native proof](../planning/minnesota/playable/ryans-house.md)
and [the retained northern map lineage](../planning/minnesota/playable/mine-and-hollows.md).
Generated packs, saves and native renders remain ignored.

### Earlier Duluth harbor reveal

The retained earlier local story candidate is
`content-packs/minnesota-northstar-harbor.crystalpack`, SHA-256
`c0526b238a9c2a8da74c69e22635b69ad9a0b27b2a60af154a5afb644acccacf`.
It retains the 502-map Grand Rapids candidate below and binds MS10's three
canonical text bodies to the existing harbor receiver. Its nine pages identify
Kettlurk and establish that Team Lode continued despite its own warnings.
The original eight-badge/depot gate and acknowledgment-before-signal script
remain exact. No prerequisite, item or other reward is supplied by this overlay.

Executed build, publication and verification:

```sh
CARGO_TARGET_DIR=target/northstar-story cargo test --profile wasm-dev --locked \
  --config 'profile.wasm-dev.package.crystal-assets.opt-level=0' \
  -p crystal-assets --test duluth_story --no-run
CRYSTAL_DULUTH_STORY_BASE_PACK="$PWD/content-packs/minnesota-northstar-midgame-cities.crystalpack" \
  target/northstar-story/wasm-dev/deps/duluth_story-2f4f4d8c4b3dda01 \
  --ignored --test-threads=1
target/northstar-story/wasm-dev/pack_duluth_story \
  content-packs/minnesota-northstar-midgame-cities.crystalpack \
  planning/minnesota/story.json content-packs/minnesota-northstar-harbor.crystalpack
target/northstar-story/wasm-dev/verify_crystalpack \
  content-packs/minnesota-northstar-harbor.crystalpack --audio --desktop
CARGO_TARGET_DIR=target/northstar-story cargo test --profile wasm-dev --locked \
  --config 'profile.wasm-dev.package.crystal-assets.opt-level=0' \
  --config 'profile.wasm-dev.package.crystal-bevy.opt-level=0' \
  -p crystal-bevy --lib duluth_story_controller_ --no-run
RUST_MIN_STACK=33554432 \
CRYSTAL_DULUTH_STORY_TEST_PACK="$PWD/content-packs/minnesota-northstar-harbor.crystalpack" \
CRYSTAL_DULUTH_STORY_SAVE_DIR="$PWD/.local/northstar-harbor-review-saves" \
  target/northstar-story/wasm-dev/deps/crystal_bevy-666c15187ce242ec \
  duluth_story_controller_ --ignored --test-threads=1
RUST_MIN_STACK=33554432 \
CRYSTAL_DULUTH_CITY_CONTROLLER_PACK="$PWD/content-packs/minnesota-northstar-harbor.crystalpack" \
  target/northstar-story/wasm-dev/deps/crystal_bevy-666c15187ce242ec \
  duluth_city_controller_q07_ --ignored --test-threads=1
CARGO_TARGET_DIR=target/northstar-story cargo build --profile wasm-dev --locked \
  --config 'profile.wasm-dev.package.crystal-assets.opt-level=0' \
  --config 'profile.wasm-dev.package.crystal-bevy.opt-level=0' -p geothite
```

All five targeted asset/controller cases pass, including every missing badge
and missing depot, all nine visible pages, movement ownership, final-page signal,
repeat and Continue. All 377 audio programs pass PCM/hash/frame/loop verification.
Compiled executable hashes in filenames can change after dependency edits;
the emitted paths above identify the actual checked build. At publication, source metadata and these three canonical text bodies agreed.
The later ten-page drainage/ICE revision is documented above.

The actual fullscreen client was run with the retained pre-reading fixture:

```sh
target/northstar-story/wasm-dev/geothite play \
  content-packs/minnesota-northstar-harbor.crystalpack \
  --load .local/northstar-harbor-review-saves/ms10-ready-82849-1793063368002897000.crystalsave
```

Press D to face the technician, then X to read. X advances each of nine pages.
The same command with `mcp` instead of `play` starts the checked stdio server;
its real JSON-RPC inputs read the reveal/repeat, open START and move the player.
Both actual clients keep stderr empty. This local fixture supplies initial
position, a legal partner, eight badges and upstream clearance; it does not
prove earning them or regional travel. Duluth's R10/R11 links, earlier earned
chapters, League completion and Kettlurk's encounter remain open. Broad lint
and formatting limitations remain those recorded in the Grand Rapids section.

### Grand Rapids and the repaired city composition

The current candidate is
`content-packs/minnesota-northstar-midgame-cities.crystalpack`: 502 maps.
Its frozen input is `content-packs/minnesota-northstar-cities-base.crystalpack`,
a copy of the repaired 498-map city pack with SHA-256
`37a09cd52d95b7425711237a4014ec387555a27cc3d4df61e246581b4d108cf6`.
The [city runbook](../planning/minnesota/playable/three-cities.md) records that
input's captured gym/town epoch. The overlay preserves it and adds Grand
Rapids, its native evidence handover and guarded reciprocal R09/R10 links.

The current text client and offscreen capture example were built with this
executed command. The per-package overrides apply only to the local
verification build; `location-tester` is required by the capture example:

```sh
CARGO_TARGET_DIR=target/northstar-story cargo build --profile wasm-dev --locked \
  --config 'profile.wasm-dev.package.crystal-assets.opt-level=0' \
  --config 'profile.wasm-dev.package.crystal-bevy.opt-level=0' \
  -p crystal-bevy -p geothite --features crystal-bevy/location-tester \
  --example render_at_location --bin geothite
target/northstar-story/wasm-dev/pack_grand_rapids \
  content-packs/minnesota-northstar-cities-base.crystalpack \
  planning/minnesota/towns/MnGrandRapids.json \
  planning/minnesota/towns/MnGrandRapids.layout.json planning/minnesota/story.json \
  content-packs/minnesota-northstar-midgame-cities.crystalpack --connect
target/northstar-story/wasm-dev/verify_crystalpack \
  content-packs/minnesota-northstar-midgame-cities.crystalpack --audio --desktop
```

The publisher was built by the `crystal-assets --test grand_rapids` Cargo
invocation. Final replays used the emitted executables below, so the final
JSON inputs and final city-based pack were checked without changing the
compiled controller epoch:

```sh
CRYSTAL_GRAND_RAPIDS_BASE_PACK="$PWD/content-packs/minnesota-northstar-cities-base.crystalpack" \
  target/northstar-story/wasm-dev/deps/grand_rapids-eb8f20e7ce56305c \
  --ignored --test-threads=1
RUST_MIN_STACK=33554432 \
CRYSTAL_GRAND_RAPIDS_TEST_PACK="$PWD/content-packs/minnesota-northstar-midgame-cities.crystalpack" \
CRYSTAL_GRAND_RAPIDS_SAVE_DIR="$PWD/.local/northstar-midgame-cities-review-saves" \
  target/northstar-story/wasm-dev/deps/crystal_bevy-666c15187ce242ec \
  grand_rapids_controller_ --ignored --test-threads=1
RUST_MIN_STACK=33554432 \
CRYSTAL_IRON_RANGE_STORY_TEST_PACK="$PWD/content-packs/minnesota-northstar-midgame-cities.crystalpack" \
CRYSTAL_BOUNDARY_BASECAMP_TEST_PACK="$PWD/content-packs/minnesota-northstar-midgame-cities.crystalpack" \
  target/northstar-story/wasm-dev/deps/crystal_bevy-666c15187ce242ec \
  story_controller_ --ignored --test-threads=1
```

All four asset, six Grand Rapids controller and seven earlier story cases
pass. All 377 audio comparisons pass. Fixture party, local placement, badges
and upstream flags are explicit setup; battle outcomes, pickups, the handover,
guarded crossings, services and Continue then use production input. This is
not a verified earned Winona-to-Ely journey. The Duluth walking/story link,
earlier chapters and Kettlurk's encounter remain open.

The actual retained before-handover review is runnable from this checkout.
Press Up then X to speak to the technician. Enter opens Start.

```sh
target/northstar-story/wasm-dev/geothite play \
  content-packs/minnesota-northstar-midgame-cities.crystalpack \
  --load .local/northstar-midgame-cities-review-saves/ms09-declined-73695-1793062236643993000.crystalsave
```

The real MCP client also loads the earned handover save, reads the repeat
direction and visible archive shelf, opens START/PACK and moves the
authoritative player. Keyboard/alternate-screen play opens the real ITEMS
pocket and exits normally. Both keep stderr byte-empty.

The native exterior/checkpoint views and office use original source pixels;
the office reference uses the native indoor palette. Every rejected pass,
original, conversion, crop and native readback is retained in
`planning/minnesota/renders/grand-rapids/`. The source review command is:

```sh
.local/minnesota-review-env/bin/python planning/minnesota/tools/review_grand_rapids.py \
  --pack content-packs/minnesota-northstar-midgame-cities.crystalpack \
  --connected --verify-published
```

Scoped Rust formatting passes. Workspace formatting retains the recorded
existing differences; strict affected-package all-target Clippy stops at
eleven existing `never_loop` errors in unchanged source files. These broad
checks are not reported as passing.

### Earlier mine-only review (retained)

The earlier `content-packs/minnesota-northstar-story.crystalpack` extends the
completed `content-packs/minnesota-prairie-review.crystalpack`. The source must
contain the authored R09 mine, Grand Marais and native Boundary Waters finale.
The Rust publisher adds the foreman/cache and refreshes existing dialogue;
it does not invent replacement rooms or grant a player's progression.

The following executed asset command builds the publishers and checks current
source/native preservation. The per-package override belongs to this local
verification build rather than distributable optimization settings:

```sh
CRYSTAL_IRON_RANGE_STORY_BASE_PACK="$PWD/content-packs/minnesota-prairie-review.crystalpack" \
CARGO_TARGET_DIR=target/northstar-story cargo test --profile wasm-dev --locked \
  --config 'profile.wasm-dev.package.crystal-assets.opt-level=0' \
  -p crystal-assets --test iron_range_story -- --ignored --test-threads=1
target/northstar-story/wasm-dev/pack_iron_range_story \
  content-packs/minnesota-prairie-review.crystalpack \
  planning/minnesota/routes/MN_R09.json planning/minnesota/story.json \
  content-packs/minnesota-northstar-story.crystalpack \
  --refresh-finale --grand-marais-dialogue planning/minnesota/playable/grand-marais.json
target/northstar-story/wasm-dev/verify_crystalpack \
  content-packs/minnesota-northstar-story.crystalpack --audio --desktop
```

All four asset cases and all 377 audio comparisons pass. The production
controller tests were built and run with:

```sh
RUST_MIN_STACK=33554432 \
CRYSTAL_IRON_RANGE_STORY_TEST_PACK="$PWD/content-packs/minnesota-northstar-story.crystalpack" \
CRYSTAL_BOUNDARY_BASECAMP_TEST_PACK="$PWD/content-packs/minnesota-northstar-story.crystalpack" \
CARGO_TARGET_DIR=target/northstar-story cargo test --profile wasm-dev --locked \
  --config 'profile.wasm-dev.package.crystal-assets.opt-level=0' \
  -p crystal-bevy --lib story_controller_ -- --ignored --test-threads=1
```

The emitted `crystal_bevy-8ddf5a560e93701b` executable was also replayed directly
against the final prairie-based candidate: all seven story cases and both R09
controller cases pass. The larger stack is a test-thread setting for this
verification profile. Badges, upstream events, local position and legal
partners are explicitly initialized; battles and recovery then use production
inputs. This does not establish an earned eight-badge Minnesota journey.

The production text client also passes stdio MCP and keyboard/alternate-screen
checks on the earned recovery save, with byte-empty stderr. The actual local
review can be opened with:

```sh
target/runtime-fps/wasm-dev/geothite play \
  content-packs/minnesota-northstar-story.crystalpack \
  --load .local/northstar-story-review-saves/q06-meter-recovered-38137-1793057500549669000.crystalsave
```

Packs, saves, captures and build products remain ignored. See
[Minnesota status](../planning/minnesota/STATUS.md) for the exact output hash,
the retained native/source image comparison and remaining chapter work.
Grand Rapids handover and Duluth activation are not implemented by the mine
binding. Workspace formatting and strict Clippy have the recorded pre-existing
failures; those broad checks are not passing.

## Desktop app packaging

The packaging commands consume the completed local native pack; they do not
re-export content or rebuild packs. The default is
`content-packs/core-modular.crystalpack`. Packs are copied only into ignored local
distribution output, never embedded into Rust source or tracked in Git.

```sh
just desktop-content     # Once: prepare external content, if missing
just desktop-build       # Compile and validate; no window or installation
just desktop             # Compile, validate and install for the current OS
just desktop-run         # Launch the installed copy without rebuilding
just desktop-package     # Compile and produce the native distributable
just desktop-repack      # Repackage the last successful build, no Cargo
just desktop-install     # Install the last successful build, no Cargo
just desktop-check       # Revalidate content and artwork, no window
```

The Unix implementation is `python3 tools/desktop.py`, requiring Python 3.9+.
Windows uses `tools/build-desktop.ps1`; its existing `-Pack`, `-InstallDirectory`
and `-Launch` options remain available, with `-Action` and `-SkipBuild` added.
All commands build for the current host OS and architecture. Windows/Linux
runners need native verification before claiming release support there.

The client and its validators share one Cargo build with pack authoring
disabled. The artwork validators parse the models without generating browser
archives. Windows Build and Check read the source pack and artwork in place
and stage the executable and two character rigs for the isolated client probe.
Packaging and installation still stage the complete playable app.
Windows can reuse an existing verified ZIP when the staged files, executable
timestamp, packaging code, archive and checksum match the private stamp in the
build cache. A cache miss follows the full packaging and extraction procedure.

The desktop recipes use the [shared release cache](agent-builds.md) and
the `release` profile by default. Direct platform scripts retain their
`CARGO_TARGET_DIR` override. For faster development builds, select
`GEOTHITE_DESKTOP_PROFILE=wasm-dev` (or pass the existing profile option). That
profile uses optimization level 1 for game crates, level 0 for the asset
catalog and level 2 for engine dependencies. Non-release
desktop builds keep an incremental cache in this dedicated target directory;
set `CARGO_INCREMENTAL=0` to disable it when disk space matters more than update
time. Keep the same profile when repackaging or installing with `--skip-build`.
The first toolchain/content/Bevy build is not a two-minute operation. Warm-cache
updates and repackaging avoid that work; the script reports actual elapsed time.
Each packaging run verifies the actual pack's desktop title/intro metadata.
The Rust scenery and people validators also parse the artwork;
all platforms load the staged production client with `--check-installation`
before publishing. This checks resources and performs a temporary write probe at
the save location, including atomic backup suffixes, without opening a window.
A package check alone does not certify gameplay; use the AGENTS.md controller,
battle, MCP and clean-stderr regressions when gameplay changes.

Verified on Apple Silicon on 2026-10-18: `just desktop-package` completed in
132.9 seconds with a warm cache, including incremental game-crate compilation,
Rust content/art validation, signing and DMG creation. `just desktop-install`
completed in 51.8 seconds. Initial compilation took over ten minutes. The DMG
was mounted read-only, its SHA-256 and app signature checked, and its actual
client passed `--check-installation` from `/tmp` with the artwork override unset.
The bundled pack matched the original byte-for-byte. The installed app opened
through Launch Services and reached trainer selection and the opening dialogue.

| Host | Installed app | Distribution under `.local/desktop-dist/` |
| --- | --- | --- |
| macOS | `~/Applications/Geothite.app` | `Geothite-VERSION-macos-ARCH.dmg` and `.sha256` |
| Windows | `%USERPROFILE%\Games\Geothite` and Desktop shortcut | `Geothite-VERSION-windows-ARCH.zip` and `.sha256` |
| Linux | `~/.local/opt/geothite` and application-menu entry | `Geothite-VERSION-linux-ARCH.tar.gz` and `.sha256` |

The macOS app uses `Contents/MacOS/Geothite`, `Contents/Resources` and an
`Info.plist`, with no shell launcher. Resources and artwork resolve relative to
the executable, including when opened from Finder or a mounted, read-only DMG.
Only system dynamic libraries are accepted. Packaging uses Apple's `sips`,
`iconutil`, `codesign`, `otool` and `hdiutil`, without an external bundler dependency.
The DMG has an Applications shortcut for drag-and-drop installation; `just desktop`
installs to the current user's Applications folder without administrator access.
The bundled game starts through the production title flow, not a location preview.

Packaged native clients (`desktop-app`, without `location-tester` or `dev-tools`)
play music and sound effects by default. Native developer clients remain muted,
including release builds of preview tools; `CRYSTAL_PREVIEW_SOUND` no longer
enables them. `CRYSTAL_PREVIEW_MUTE=1` can explicitly silence a packaged client.
Opt-in `CRYSTAL_AUDIO_TRACE=1` records the native sink volume and playback timing.
The Mac window's title-bar Settings button and native Settings menu expose
volume (0–100% in 10% steps), mute, the 2D/3D toggle, camera reset,
fullscreen and Reset Settings. The Minnesota outdoor camera looks down
at 55 degrees and frames a 38% wider view at the player's position than
the standard lens. Rotation is free. Zoom and pitch input cannot change
the outdoor framing. The Glacier Line crossing briefly lifts the angle
for clearance at the same distance. The lens fits a full turn for the
window size. Near a loaded edge the camera pans just enough to keep
the ground in view. See the
[distant scenery guide](northstar-distant-trees.md) for detail changes.
Minnesota 3D battles open on the lineup. While you choose a command,
the camera moves between the pair, individual close-ups and a wider
view of the field. Throws, attacks and reactions follow their visible
animations. Trainers appear for introductions, throws and results.
Set `GEOTHITE_REDUCED_MOTION=1` before launching the native client to
keep the wide view. See [battle shots](immersive-battles.md#location-scenery-and-battle-shots).
In singles, the opponent throws after the send-out message so the ball
can reach the partner's mark without pausing for dialogue.
Other regions also offer default, close and wide orbits.
Orbit uses the interpolated trainer footing as its pivot, so clamped indoor
viewports no longer rotate around the room center. These controls edit
presentation resources, while the production controller retains gameplay input.
The master gain scales music and sound effects separately from authored music
fades and fanfare suppression. Developer mute remains authoritative.
Preferences persist atomically in
`~/Library/Application Support/Geothite/settings.json`; camera changes are
debounced, and normal exit flushes pending settings. F3, mouse, controller and
fullscreen changes are mirrored back to both menus. `CRYSTAL_SETTINGS_TRACE=1`
records effective presentation preferences for live checks.
After building, `python3 tools/test_desktop_settings.py` checks preference
restoration, real AppKit target/action dispatch and Metal-layer preservation
using an offscreen window that is never shown.
Normal web play enables sound on its first trusted click, touch or keypress.
Browser previews, `?development=1` and embedded training views keep their master
gain muted while preserving source audio timing. A new `crystal.audio.preference` storage key
records only deliberate user choices; the old forced-mute value is ignored.

Audio-default verification on 2026-10-18 passed all 107 browser regressions and
all 377 PCM hash/frame/loop comparisons in each native and browser pack. The
installed Mac client started both title music and sound effects at sink volume
`1.0`. Its executable matched the rebuilt DMG, whose signature and checksum passed.
The commands used for the pack and browser checks were:

```sh
target/desktop-build/wasm-dev/verify_crystalpack content-packs/core-modular.crystalpack --desktop --audio
target/desktop-build/wasm-dev/verify_crystalpack content-packs/core-modular.browser.crystalpack --desktop --audio
npm run test:browser
```

New desktop saves use `~/Library/Application Support/Geothite/saves` on Mac,
`%LOCALAPPDATA%\Geothite\saves` on Windows, and `$XDG_DATA_HOME/geothite/saves`
(or `~/.local/share/geothite/saves`) on Linux. Usable existing portable saves beside the
pack continue to use that location. Overlong legacy filenames are copied to the
bounded user-data filename without deleting originals or replacing newer saves. Explicit `--save-path` now selects both the
save target and the title menu's Continue lookup. Startup errors from the Mac
GUI show a native alert and are recorded in `~/Library/Logs/Geothite/startup-error.log`.
`--check-installation` suppresses alerts for automated checks.
`just desktop-run` also captures normal launch output in
`~/Library/Logs/Geothite/game.log` on macOS.

Local Mac packages are ad-hoc signed and are not notarized. For public
Gatekeeper distribution, install a Developer ID Application signing identity and
configure an existing `notarytool` keychain profile. Then run:

```sh
GEOTHITE_SIGN_IDENTITY='Developer ID Application: Your configured identity' \
GEOTHITE_NOTARY_PROFILE='your-existing-keychain-profile' just desktop-release
```

That command uploads the signed DMG to Apple's notary service, waits for an
accepted result, then staples and validates its ticket. Normal build/install/
package commands do not upload anything. See
[Apple's notarization documentation](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution).
Mac releases support Apple Silicon only. Verify Windows and Linux separately.

## Initialize once

The single platform-selecting command is `just crystalpack`.

Install Git, Git LFS, and the Rust toolchain selected by `rust-toolchain.toml`.
The build environment also needs Bash, curl, tar, make, a C compiler, and
`sha1sum`/`sha256sum`. Windows uses the `Ubuntu-24.04` WSL distribution by default;
install these tools and Rust inside that distribution, plus Git LFS on Windows.
Native graphical play also needs the platform libraries listed in
[cold-start-3d.md](cold-start-3d.md).

On macOS, install Bison, pkgconf, and libpng with Homebrew. The initializer
builds the pinned RGBDS source outside the checkout, uses Homebrew's Bison
without changing shell configuration, and verifies the assembled ROM's SHA-1.

From the checkout, run on Windows:

```powershell
.\tools\build-crystalpack.ps1
```

On Linux x86_64:

```sh
bash tools/build-crystalpack.sh
```

The same Bash command runs on macOS. Paths and checksum verification do not
require GNU `realpath` or GNU checksum command options.

The external workspace defaults to `$HOME/.local/share/geothite/export-workspace`
inside the Linux build environment. The script selects the exact pret commit and
tree, downloads and checks RGBDS 1.0.4, and checks the assembled ROM identity.
It initializes Git LFS and verifies artwork, then runs the repository's Rust
exporters for game data, title and intro presentation, graphics, animation, and
audio. It generates the manifest and source provenance in the external workspace.

Both browser and TUI audio verification check every program's PCM hash, frame
count, and loop range. Controller tests exercise dialogue ownership, Mom, the
New Bark exit gate, production menus, and a battle turn with PP mutation. MCP
tests exercise the same input controller and require clean stderr. The local
packs are replaced only after these checks and the text client build pass.

The published files are:

| Client | Local pack |
| --- | --- |
| Native game | `content-packs/core-modular.crystalpack` |
| Browser | `content-packs/core-modular.browser.crystalpack` |
| Terminal and stdio MCP | `content-packs/text-tui.crystalpack` |

All three remain ignored by Git. The initializer applies the shared
[All Pokémon, solo](../modpacks/all-pokemon/README.md) mod to both source pack
formats before creating the TUI pack. All 251 species are catchable by default;
Celadon Department Store 4F sells all six evolution stones and a ¥2,100 Link
Cable. Use the cable from PACK on a trade-evolving Pokémon, holding its usual
trade item when required. Successful use consumes the cable and required held
item. This gives native, browser, TUI and MCP clients the same content policy.
The source-only exports in the external workspace retain vanilla tables.

To enhance an existing verified pack without rebuilding source exports:

```sh
cargo run --locked -p crystal-assets --bin pack_all_pokemon -- \
  content-packs/core-modular.crystalpack content-packs/all-pokemon.crystalpack
cargo run --locked -p crystal-assets --bin pack_all_pokemon -- \
  content-packs/core-modular.browser.crystalpack content-packs/all-pokemon.browser.crystalpack
cargo run --locked -p crystal-assets --bin pack_text_tui -- . \
  content-packs/all-pokemon.browser.crystalpack content-packs/all-pokemon.text-tui.crystalpack
```

These commands preserve the supplied pack's audio storage and leave its source
file intact. The additional manifest identities separate modded saves from
older saves; no save migration happens automatically. Rebuild clients from
this checkout for Link Cable held-item behavior.

### Targeted source-text repair on 2026-10-17

Battle Tower selects 120 greeting, win and loss messages from
`data/battle_tower/trainer_text.asm`, outside the usual source text directories.
The Rust exporter includes this file and rejects missing selected messages.
With the pinned source and an already prepared external workspace, the repair
used these `pack_core` stages (built with the `wasm-dev` profile):

```sh
workspace="$HOME/.local/share/geothite/export-workspace"
cargo run --locked --profile wasm-dev -p crystal-assets --bin pack_core -- \
  "$workspace" --export-asm-text
cargo run --locked --profile wasm-dev -p crystal-assets --bin pack_core -- \
  "$workspace" --pack-prepared-workspace
```

These stages produce vanilla source packs. Apply `pack_all_pokemon` and then
`pack_default_battles` to each format, derive the TUI pack with `pack_text_tui`,
and run the initializer's publication checks before replacing shared packs.
The verified repair added exactly 120 messages to each published pack; all old
texts, other game-data fields, runtime files and embedded audio were identical.
All 377 PCM hash/frame/loop checks passed for each pack. Twelve Tower controls,
early-game controller checks, earned Hall/Continue, MCP movement/menu and
clean-stderr checks passed. The new pack identities require matching saves;
existing saves were not rewritten.

### Additive native field-script repair on 2026-10-26

The pinned `engine/events/field_moves.asm` supplies the native Headbutt/Fly
animation routines and their local branches. The Rust global-script exporter
now retains these original bodies. In an **already prepared external
workspace**, the following stages successfully exported the global scripts and
compiled fresh native/browser source packs:

```sh
field_workspace="$HOME/.local/share/geothite/export-workspace"
target/runtime-fps/wasm-dev/pack_core "$field_workspace" --export-global-scripts
target/runtime-fps/wasm-dev/pack_core "$field_workspace" --pack-prepared-workspace
```

These are the built Rust tools from this checkout's warm `wasm-dev` target.
The first stage refreshes the external global-script catalogs; the second
compiles that workspace's existing prepared inputs into
`$field_workspace/content-packs/core-modular{,.browser}.crystalpack`. This is
targeted source creation, with the full initializer and its playable-core
publication checks remaining a separate workflow. The fresh external packs
retain vanilla source tables; existing modded packs remain the gameplay base.

The additive repair takes **BASE SOURCE OUTPUT**. The executed 450-map Boundary
Waters example used the existing local Minnesota pack as BASE and the fresh
external browser source pack as SOURCE:

```sh
target/runtime-fps/wasm-dev/pack_native_field_scripts \
  content-packs/minnesota-boundary-waters.crystalpack \
  "$field_workspace/content-packs/core-modular.browser.crystalpack" \
  content-packs/minnesota-boundary-waters-fields.crystalpack
target/runtime-fps/wasm-dev/verify_crystalpack \
  content-packs/minnesota-boundary-waters-fields.crystalpack --audio --desktop
```

The builder verifies both inputs, requires equality for every overlapping
OverworldEvents body, and adds only the 40 missing native field definitions to
the **existing** catalog. All 627 original bodies are preserved. Existing global
root order is preserved, with Headbutt entries and `Script_UsedWaterfall` retained
when absent. Native source certificates and the compiled Waterfall object,
runtime and control-command slots are checked before publishing a distinct
manifest/identity. Reapplying the repair is idempotent. Maps, art, encounters,
items, event constants, HOME/recovery, runtime files and audio remain unchanged;
BASE and SOURCE files remain intact. Outputs stay ignored under `content-packs/`.
The canonical native/browser/TUI packs are separate publication targets of the
full initializer, rather than destinations for these fresh source-only packs.

Executed evidence: the pinned-source animation-closure/timing regression and all
four repair tests passed, including native Headbutt `callasm` execution, complete
Waterfall-loop retention, preservation/idempotence and valid-schema overlapping
source/local-tail rejection. The published Boundary repair passed all **377**
audio PCM hashes, frame counts and loop ranges. These source/component results
do not establish menu-origin Headbutt fallthrough or a whole playable-core
rebuild; field input, animations and regional gameplay require their production
controller regressions. Source export/pack logs and the repair results are the
ignored `.local/field-move-source-{export,pack}.log` and
`.local/native-field-repair-assets.log` from this run.

### Solo-completion pack verification on 2026-10-16

The shared Rust overlay builder generated native, browser and text-client packs
from the existing verified local content. The native pack passed production
presentation validation. The TUI pack passed all 377 audio PCM hashes, frame
counts and loop ranges. The real-pack item tests passed purchases, all ten solo
trade evolutions, failed-use inventory preservation, 251-species encounter
coverage and round-trip preservation of unrelated content and audio.

This run reused content and build caches. Pack tools used
`target/solo-completion` with the `wasm-dev` profile and an assets optimization
override of 0. Client regressions use the standard optimized `wasm-dev` profile.
The standard controller suite passed all seven renderer-neutral regressions,
including cable use with a complete evolution confirmation, Mom/New Bark,
battle command menus and PP mutation, department-store clerks, running shoes,
Research Center and trainer rematches/save. The native earned Hall-of-Fame
ceremony, save and Continue regression also passed. MCP movement/Start-menu
and byte-empty stderr checks passed. The production TUI was launched with
`target/solo-completion/wasm-dev/geothite play content-packs/all-pokemon.text-tui.crystalpack`;
Enter opened its production Start menu and Ctrl-C exited cleanly.

The three canonical files in `content-packs/` were then atomically replaced
with the verified native, browser and TUI candidates. Byte comparisons matched
all three published files to those tested candidates. The independent
`all-pokemon.*.crystalpack` files remain available for explicit selection; all
packs stay ignored by Git. Existing saves retain their original identities.

The executed pack commands were:

```sh
target/solo-completion/wasm-dev/pack_all_pokemon \
  content-packs/core-modular.browser.crystalpack content-packs/all-pokemon.browser.crystalpack
target/solo-completion/wasm-dev/pack_text_tui . \
  content-packs/all-pokemon.browser.crystalpack content-packs/all-pokemon.text-tui.crystalpack
target/solo-completion/wasm-dev/pack_all_pokemon \
  content-packs/core-modular.crystalpack content-packs/all-pokemon.crystalpack
target/solo-completion/wasm-dev/verify_crystalpack \
  content-packs/all-pokemon.crystalpack --desktop
target/solo-completion/wasm-dev/verify_crystalpack \
  content-packs/all-pokemon.text-tui.crystalpack --audio --desktop
```

The independent radio oracle tests use external fixtures at runtime rather than
embedding files from another checkout into the test executable. To run those
opt-in comparisons, set `CRYSTAL_ORACLE_FIXTURE_ROOT` to their external fixture
directory and `CRYSTAL_RENDER_TEST_PACK` to a completed pack, then use
`cargo test --locked -p crystal-assets --lib radio_ -- --ignored`. Missing
configured inputs fail those tests; normal test compilation needs no sibling
repository or game-content fixtures.

Independent PC and Mailbox LCD references can be captured from the completed
external ROM and symbols with the optional [menu QA tool](menu-oracle.md).
Those tests use `GEOTHITE_ORACLE_FIXTURES`, separately from the radio fixture
setting. The emulator environment and all generated reference content remain
external; no pack, audio exporter, or shipped dependency changes are required.

### Fresh-source verification on 2026-10-13

Two independent fresh remote checkouts at `a55d3ea`, each with empty source,
export, Cargo registry and build caches, completed the default `just crystalpack`
command with exit code 0 and no prompts on macOS. Both initialized the pinned
pret source and RGBDS 1.0.4 and assembled the reference ROM successfully.

Each run certified the continuous production intro against all 28 pinned ROM
scenes, verified all 377 audio programs' PCM hashes, frame counts and loop
ranges, and passed the battle, Mom/New Bark, MCP movement/Start-menu and
byte-empty stderr regressions. All three published pack formats matched
byte-for-byte between both runs and the shared checkout. Packs remain ignored;
verification logs are external to the repository.

### Source rebuild verification on 2026-10-14

The follow-up source rebuild completed with exit code 0 using the existing
pinned external workspace and an isolated cache:

```sh
CRYSTAL_PACK_BUILD_PROFILE=wasm-dev \
CRYSTAL_PACK_BUILD_DIR="$HOME/.cache/geothite/agent-source-timing" \
just crystalpack
```

All 28 intro scenes and 377 audio programs passed certification. The actual
candidate passed battle execution, Mom/New Bark progression, Research Center
startup, MCP movement/Start-menu, and byte-empty stderr regressions before all
three canonical packs were published. The updated production TUI was launched
successfully. This reused source and build caches; the independent cold-start
proof remains the two runs described above.

The packs now contain 159 additional authored scene constants and the authored
Surf executable closure. Strict comparisons preserved every existing script
record, all unrelated game data, and every runtime/audio byte. No generated
packs or verification output are tracked.

## Play

### Wild Challenge and standalone variants

[Wild Challenge](../modpacks/wild-challenge/README.md) scales wild encounters
with the strongest three non-egg party members and builds legal competitive
movesets from the supplied pack. Standard packs enable it together with trainer
profiles. It preserves encounter species, authored level floors, unrelated
content and audio. Build a separate ignored terminal variant with:

```sh
cargo run --locked --profile wasm-dev -p crystal-assets --bin pack_wild_challenge -- \
  content-packs/text-tui.crystalpack content-packs/wild-challenge-tui.crystalpack
```

Use `core-modular.crystalpack` or `core-modular.browser.crystalpack` as the input
for the corresponding graphical format. The builder preserves storage format,
verifies the input and output, and rejects overwriting the input. Rebuild the
Rust client to use the rules. Modded saves have a distinct pack identity; choose
a separate save path. The mod's README describes the level curve, move selection
and external-pack regression command.

The native `wild-challenge.crystalpack`, browser
`wild-challenge.browser.crystalpack`, and terminal
`wild-challenge-tui.crystalpack` outputs have been built and reloaded locally.
The verified terminal workflow uses the optimized `wasm-dev` profile:

```sh
export CARGO_TARGET_DIR=target/agent-wild-challenge
cargo build --locked --profile wasm-dev -p geothite
"$CARGO_TARGET_DIR/wasm-dev/geothite" play content-packs/wild-challenge-tui.crystalpack
```

The Wild Challenge integration suite, required battle and Mom/New Bark
controller regressions, MCP movement/Start test, and clean-stderr regression
passed against the generated terminal pack. Interactive launch, Start-menu
input, and a scratch save/reload were also verified.

### Launch a client

The initialization script prints the built text executable's absolute path and
its play command. For a native Windows terminal build:

```powershell
cargo build --release --locked -p geothite
.\target\release\geothite.exe play content-packs/text-tui.crystalpack
```

The same executable supports the stdio MCP session:

```powershell
.\target\release\geothite.exe mcp content-packs/text-tui.crystalpack
```

Build and launch the graphical client with the production title and save flow:

On Windows, `just desktop` builds and installs the graphical executable with
an embedded icon, the validated native pack, model assets, and a Desktop
shortcut. Install `just`, the pinned Rust toolchain, and the Visual Studio C++
tools with Windows SDK first. Keep Git LFS artwork checked out. Use
`just desktop-content` to run the initializer above when native content has not
yet been generated. To select another completed native pack, use
`just desktop 'content-packs/outdoor-base-visual.crystalpack'` or pass its path.
The install lives in `%USERPROFILE%\Games\Geothite`; launch `Geothite.lnk` from the
Desktop. Saves stay in the install's `saves` directory across recipe updates.
The recipe rejects packs that fail the production presentation consumers,
including uncertified intro timing, before changing the install.
The installed app resolves its pack and models beside the executable, opens
without a console, and shows startup errors in a Windows dialog.

For a direct Cargo launch:

```sh
cargo run --release --locked -p crystal-bevy --features voxel-view -- \
  --pack content-packs/core-modular.crystalpack \
  --save-path content-packs/player.crystalsave
```

Press F3 to switch between 2D and 3D in this local build. The
[production site](deployment.md#requirements) offers both views against
the same hosted pack.

## Serve a prepared browser copy

`just serve` starts the Rust server on `127.0.0.1:3003` using the existing
ignored `.local/desktop-3d-runtime/crystal-web-server` executable and `web/`
bundle, including its local browser pack, Wasm modules, and model assets.
Server data stays under that runtime's `data/` directory. Open
[localhost:3003](http://localhost:3003/?multiplayer=off); Ctrl-C stops serving.
Use `just serve 3004` for another port, or `just serve 3004 /absolute/runtime`
for another prepared directory with the same layout.

This command reuses a prepared build. For source rebuilding, run
`sh scripts/cold-start-3d.sh setup-web` once, then
`CRYSTAL_PACK=content-packs/core-modular.browser.crystalpack sh scripts/cold-start-3d.sh web`.
The source path is documented in [the host runbook](cold-start-3d.md).
On 2026-10-13, the source-built loading test client completed three 3D
house-exit/re-entry cycles with production movement and Start-menu input in
Chromium/WebGPU, without rendering errors or context loss. A separate
WebKit/WebGL bundle also completed an exit/re-entry, movement and menu check
without render errors or context loss. Its 2D bedroom/house
renderer remains available; the captured 2D house frame matched the WebGL frame
pixel for pixel. The controller, battle/PP, stdio-MCP movement/menu and clean
stderr regressions passed against the external TUI pack. Browser memory is
reported as an observation; no fixed memory budget is an acceptance requirement. See the
[loading diagnostics](cold-start-3d.md#loading-waterfall-diagnostics) for commands
and the measured limits.

## Optional trainer rematches

The [trainer-rematches overlay](../modpacks/trainer-rematches/README.md) adds
repeat conversations and scaled battles to ordinary and scripted trainers.
Their standard dialogue plays before the short rematch line and battle.
Build it from the completed local pack without rerunning source export:

```sh
cargo run --locked -p crystal-assets --bin pack_trainer_rematches -- \
  content-packs/text-tui.crystalpack content-packs/trainer-rematches-tui.crystalpack
cargo run --locked -p geothite -- play content-packs/trainer-rematches-tui.crystalpack
```

The native/browser inputs use the same builder. Keep outputs ignored and use
the overlay's own saves. See the mod guide for scaling rules and regressions.

## Share packs and isolate builds

The initializer compiles the six required asset tools in one Cargo invocation
and reuses those executables throughout export and composition. The intro
and controller gates use the 2D client. The four modpack suites share the
`verify_crystalpack` test binary to avoid linking unrelated authoring tools.
For an ordinary Rust edit, keep the published packs and
[build the affected component](../README.md#building-one-component).

The initializer composes [competitive battles](../modpacks/competitive-battles/README.md)
and [Wild Challenge](../modpacks/wild-challenge/README.md) into its native,
browser, and text candidates before publication gates. Hosted pack preparation
uses the same Rust composition. Build a separate local variant from an existing
completed text pack with:

```sh
cargo run --locked -p crystal-assets --bin pack_default_battles -- \
  content-packs/text-tui.crystalpack content-packs/default-battles.crystalpack
```

The builder enables trainer-class profiles, per-move categories, scaled wild
encounters, legal wild movesets, and the shared wild move selector. It preserves
other content and audio, verifies and reloads its candidate before publishing,
and is idempotent. Live wild selection and mutation replay use the same method;
tutorial and contest battles retain their original rules. Native/browser inputs
use the same command. Source and output paths must differ.

The local standard native, browser, and text packs were refreshed from their
completed predecessors with this Rust builder. Their previous versions remain
ignored as `core-modular.before-default-battles.crystalpack`,
`core-modular.browser.before-default-battles.crystalpack`, and
`text-tui.before-default-battles.crystalpack` for existing saves. Use a new save
with the upgraded packs. Content/audio preservation and pack round trips passed
for both native and browser storage, along with the trainer/wild integration,
controller battle and Mom/New Bark, MCP movement/Start, and clean-stderr gates.
The refreshed release text client was launched and accepts real keyboard input:

```sh
./target/competitive-battles-release/release/geothite play content-packs/text-tui.crystalpack
```

The prepared native `just play-3d` client was rebuilt against these rules and
checked with movement and matching 2D/3D captures. This refresh composed the
existing external packs; it did not rerun the full source exporter.

The matching prepared browser runtime is `.local/default-battles-runtime`.
Its Rust server, WebGL/WebGPU clients, and terrain/actor workers were rebuilt.
Relaunch it with:

```sh
just serve 3006 .local/default-battles-runtime
```

Open `http://localhost:3006/?multiplayer=off`. Browser 2D checks exercised Start,
keyboard movement, and complete trainer/wild turns through the production
controller, including PP consumption and an actual trainer switch. A separate
headless outdoor 3D performance probe rendered New Bark and accepted Start,
but exceeded its 240-second host deadline; it is not a passing performance
result. The older server on port 3003 was left running separately.

Use the generated file as `CRYSTAL_RENDER_TEST_PACK` for the controller and stdio gates.
The full source initializer must complete its gates for a new canonical pack
publication.

Run `just build pack` once for the checkout. Agents use the completed packs
and the [shared queue](agent-builds.md). The initializer's
persistent cache defaults to `$HOME/.cache/geothite/pack-builder`; override it
with `CRYSTAL_PACK_BUILD_DIR`. `CRYSTAL_PACK_BUILD_PROFILE` accepts `release`
(default) or `wasm-dev`, and applies consistently to builders and tests. Windows
forwards these two settings into WSL. Keep all generated packs and captures ignored.

### Hall-of-Fame publication gate

The initializer also requires
`kanto_lance_controller_completes_earned_ceremony_and_continues_home` against
the verified native candidate before publication. This earns Lance's victory
through the production controller, runs the original Hall dialogue/machine
approach and ceremony, waits for THE END, returns to title and applies the
production Continue transaction. It checks that credits own movement/Start
input while their presentation clock advances. The source exporter binds
credits metadata to the pinned external source; packs without that operation
fail this gate even when their early-game controller checks pass.

On 2026-10-16 the initializer completed with exit zero on macOS using the
existing pinned source workspace and this task's isolated cache:

```sh
CRYSTAL_PACK_BUILD_PROFILE=wasm-dev \
CRYSTAL_PACK_BUILD_DIR="$PWD/target/kanto-resume" \
CARGO_BUILD_JOBS=1 bash tools/build-crystalpack.sh --jobs 1
```

The normal optimized earned ceremony gate passed without a stack override,
alongside all 28 intro scenes, 377 audio hash/frame/loop checks and the existing
controller/MCP/clean-stderr gates. All three canonical packs were published.
Non-title game data, all 4,915 runtime assets and audio fingerprints matched the
prior pack. The resulting client was launched with
`target/kanto-resume/wasm-dev/geothite play content-packs/text-tui.crystalpack`;
Start opened its production menu and the client exited cleanly. This reused
source and build caches and is not another cold-start proof.

## Natural controller movement

The 3D client defaults to continuous movement for existing and new packs;
arrows, WASD, D-pad, and left-stick movement follow the orbit camera,
with equal-speed keyboard diagonals. Native Q/E and controller
shoulders rotate continuously while held. 2D and the text client retain tile
controls. Existing Natural Movement packs need no regeneration. The optional Rust
`pack_natural_movement` builder records that choice explicitly in an external
pack, preserving all content and audio. See
[the movement modpack](../modpacks/natural-movement/README.md) for controls,
build arguments, and the `natural_movement: false` opt-out.

The verified outputs are `content-packs/natural-movement.crystalpack` and
`content-packs/natural-movement.browser.crystalpack`, built from the matching
core modular packs. Both remain ignored. Native validation used the production
`render_at_location` example in headless image mode; controller, battle, MCP,
and clean-stdio regressions use the completed external text pack.

## Grand Marais town overlay

The town-only Minnesota prototype reads the completed TUI pack and an original
hand-authored layout. Its Rust overlay retains the base maps, art and audio,
adds one town and six interiors, and redirects this demo's HOME spawn. The
pack stays ignored; this is not the complete Minnesota region.

Verified local build and full-town source-art render commands:

```sh
CARGO_TARGET_DIR=target/runtime-fps cargo build --profile wasm-dev --locked -p crystal-assets --bin pack_grand_marais
./target/runtime-fps/wasm-dev/pack_grand_marais \
  content-packs/text-tui.crystalpack \
  planning/minnesota/playable/grand-marais.json \
  content-packs/minnesota-grand-marais.crystalpack
.local/minnesota-review-env/bin/python planning/minnesota/tools/render_grand_marais_pack.py
```

The Python render requires Pillow and cbor2; it reads the published pack, checks
its layout and event anchors against the design, and renders the complete town.
It does not export packs. After building the production text client, run
`./target/runtime-fps/release/geothite play content-packs/minnesota-grand-marais.crystalpack --save .local/grand-marais.crystalsave`.
The [town runbook](../planning/minnesota/playable/README.md) contains the live
review loop, gameplay regressions, local story and current review scope.

## Historical standalone North Shore and Gunflint overlays

The standalone rectangular `pack_north_shore` and `pack_gunflint` installers
are retired. They reject publication rather than reconstruct the removed coast
connector or restore the longer Gunflint footprint. Their earlier layouts,
runbooks and render evidence remain available as history.

Use the compact Superior build and its verified descendants. The current
selection is `active_local_review_revision` in
[`world.json`](../planning/minnesota/world.json); preserve newer descendants
rather than selecting a pack by modification time or reverting to the compact
foundation. All native pack writers reject the retired connector, retired R12
chunks and obsolete coastal dimensions. Historical packs remain readable.

The legacy source-art review tools require an explicit `--pack`; their
rectangular canvases do not establish current connected native geography.
See the [compact revision evidence](../planning/minnesota/revisions/superior-gunflint-quality-v01/).

## League Approach native route overlay

The supplied ignored TUI pack is the input to the individually authored League
Approach overlay. No source checkout or exporter run is needed for this overlay.
The JSONs contain hand-selected terrain strokes and exact events; the Rust
publisher compiles all eighteen chunks and Cedar Shelter using unchanged Johto
art and ordinary production scripts.

```sh
CARGO_TARGET_DIR=target/runtime-fps cargo run --profile wasm-dev --locked \
  -p crystal-assets --bin pack_league_approach -- \
  content-packs/text-tui.crystalpack \
  planning/minnesota/routes/MN_R13.layout.json \
  planning/minnesota/routes/MN_R13.json \
  content-packs/minnesota-league-approach.crystalpack
.local/minnesota-review-env/bin/python planning/minnesota/tools/review_league_approach.py \
  --pack content-packs/minnesota-league-approach.crystalpack --verify-published
```

The executed build publishes a 407-map pack with original HOME/recovery, source
maps, art and audio preserved. All 13,824 route metatiles and native event/room
anchors match the editor. Desktop validation and all 377 audio PCM hashes,
frame counts and loop ranges pass. A composition regression preserves North
Shore and Gunflint when all three overlays are applied together.

The source-art loop uses `review_league_approach.py --serve` at port 8768; it
rerenders JSON edits without Cargo or publishing a pack. The separate native
controller fixture tests late-route movement, interactions, shelter, Cut,
battle PP and saved flags. Its placement, level-60 party and badges are explicit
test setup. Actual Boundary Waters/Ely ports, Q08 gates and earned progression
remain pending. See [the League Approach runbook](../planning/minnesota/routes/MN_R13.md)
for exact test, review-save and local client commands. Packs remain ignored.

## Headwaters native route overlay

Headwaters adds all nine individually authored chunks to the supplied ignored
TUI pack, retaining the original world, HOME/recovery destinations and audio.
The Rust publisher adds a bounded derived Johto tileset with three native pier
recipes. No glyphs are painted or recolored; original Johto water animation is
retained beneath the wooden rail. There are no buildings or extra interiors.

```sh
CARGO_TARGET_DIR=target/runtime-fps cargo run --profile wasm-dev --locked \
  -p crystal-assets --bin pack_headwaters -- \
  content-packs/text-tui.crystalpack \
  planning/minnesota/routes/MN_R14.layout.json \
  planning/minnesota/routes/MN_R14.json \
  content-packs/minnesota-headwaters.crystalpack
.local/minnesota-review-env/bin/python planning/minnesota/tools/review_headwaters.py \
  --pack content-packs/minnesota-headwaters.crystalpack --verify-published
```

The executed build publishes a 397-map pack. All 6,912 terrain metatiles,
sixteen objects, signs, parties, dialogue and all 131 source/derived block images
match the authoring/native PNG. Desktop validation and all 377 audio PCM hashes,
frame counts and loop ranges pass. All four authored overlays compose together
without replacing source/earlier maps, files, recovery or audio.

The live JSON review is `review_headwaters.py --serve` at port 8769; it needs no
Cargo build or pack publication for each edit. Native controller checks pass
the five circuits, both boardwalk rows both ways, interactions, Cut, trainer
battle/PP and saved flags; native Johto animation frames/timing and clean-stdio
MCP also pass. The fixture explicitly supplies placement, a level-45 party and
six badge bits. Real Bemidji/Itasca hub ports and the earned Q05 journey remain
pending. See [the Headwaters runbook](../planning/minnesota/routes/MN_R14.md)
for exact test, source-art recipe, review-save and interactive client commands.
Packs and generated renders remain ignored.

## Compact Central Lakes review overlay

The user rejected the giant route direction. Central Lakes now adds one
32×18-metatile exterior and one small cabin, rather than nine exterior chunks.
It uses unchanged Kanto source art, a short required grass crossing, a directional
meadow ledge, a railed bridge and one gated dock. It preserves original HOME,
source maps, recovery and audio. Visual acceptance and regional progression
remain open.

Build the ignored native overlay with the verified command:

```sh
CARGO_TARGET_DIR=target/runtime-fps cargo run --profile wasm-dev --locked \
  -p crystal-assets --bin pack_central_lakes -- \
  content-packs/text-tui.crystalpack \
  planning/minnesota/routes/MN_R15.layout.json \
  planning/minnesota/routes/MN_R15.json \
  content-packs/minnesota-central-lakes.crystalpack
```

See [the compact map, exact connections and review/test commands](../planning/minnesota/routes/MN_R15.md).
The JSON review at port 8770 refreshes the whole map and player-scale views
without a pack build. The published overlay contains 390 maps; all 377 audio
programs retain their verified PCM hashes, frame counts and loop ranges.


## Compact Driftless review overlay

Driftless now adds one 32×20-metatile exterior and two interiors to the ignored
source pack. Its native Johto ramp climbs the limestone bench; a HOP_DOWN ledge
returns westbound traffic to the meadow and rejects reverse ascent. The central
grass road is the short alternative, and the shared eastern grass gate remains
mandatory. The dock uses actual directional rails and a closed end.

```sh
CARGO_TARGET_DIR=target/runtime-fps cargo run --profile wasm-dev --locked \
  -p crystal-assets --bin pack_driftless -- \
  content-packs/text-tui.crystalpack \
  planning/minnesota/routes/MN_R01.layout.json \
  planning/minnesota/routes/MN_R01.json \
  content-packs/minnesota-driftless.crystalpack
```

The resulting pack contains 391 maps; exact publication and all 377 audio checks
pass. See [the map, physical contract and native test commands](../planning/minnesota/routes/MN_R01.md).
The geometry fixture uses explicit placement with an empty party. Real
Winona/Rochester ports, trainer/encounter balance and the earned Q01 journey
remain integration work. Do not describe the isolated pack as a playable region.


## Compact Prairie Farm review overlay

Prairie Farm Road adds one 30×22 exterior, Lind Farm and a native workshop.
Its west-facing ledge is a real HOP_LEFT transition: the nursery shortcut works
westbound, while the reverse trip uses the southern lane. A fenced drainage
channel has one railed bridge, and the western pasture grass is unavoidable.

```sh
CARGO_TARGET_DIR=target/runtime-fps cargo run --profile wasm-dev --locked \
  -p crystal-assets --bin pack_prairie_farm -- \
  content-packs/text-tui.crystalpack \
  planning/minnesota/routes/MN_R02.layout.json \
  planning/minnesota/routes/MN_R02.json \
  content-packs/minnesota-prairie-farm.crystalpack
```

The isolated pack has 391 maps and passes exact block/event publication and
all 377 audio checks. See [the whole map, native captures and test commands](../planning/minnesota/routes/MN_R02.md).
The populated-party fixture uses source-created Cyndaquil 12/Mareep 9 and one
badge as explicit setup. Real Rochester/Mankato ports and earned Q02 progression
remain integration work. Packs and derived renders stay ignored.


## Compact Minnesota River Valley overlay

River Valley adds two 24-metatile-wide maps (heights 24 and 8) and an 8×6 cave.
The two timber bridges are both necessary, the lower-bank habitat is required,
and an optional ramp/ledge terrace supplies an Ether and battle. It reuses the
bounded native Headwaters rail extension and preserves every original Johto
metatile and audio program.

```sh
CARGO_TARGET_DIR=target/runtime-fps cargo run --profile wasm-dev --locked \
  -p crystal-assets --bin pack_river_valley -- \
  content-packs/text-tui.crystalpack \
  planning/minnesota/routes/MN_R03.layout.json \
  planning/minnesota/routes/MN_R03.json \
  content-packs/minnesota-river-valley.crystalpack
```

The isolated pack has 391 maps. Geometry and populated-party controller
fixtures pass, including both bridges, native map seam, cave return, four
trainer battles/PP and save/reload. The party, two badges and replay clock are
explicit fixture setup. Real Mankato/Minneapolis ports and earned Q02 remain
integration work. See [the whole map, native captures and exact test commands](../planning/minnesota/routes/MN_R03.md).


The River Valley journey verifies the bridge's Super Potion through the
production Pack, including HP restoration, consumption and saved pickup flag.
The shared controller uses a compiled HP-effect capability from the runtime
item snapshot; the supplied item catalog is unchanged. The route runbook also
records a separate failing runtime battle-fixture setup test.

## Twin Cities park review overlay

The hand-authored crossing adds one 28×18 native exterior. It uses original
Park art plus four bounded source-row recipes for paved gold rails and straight
retaining banks. A dry trainer lane and a four-step grass alternative work in
both directions; a protected bridge and picnic habitat provide distinct
features. Map sizes remain individual design choices.

```sh
CARGO_TARGET_DIR=target/runtime-fps cargo run --profile wasm-dev --locked \
  -p crystal-assets --bin pack_twin_cities -- \
  content-packs/text-tui.crystalpack planning/minnesota/routes/MN_R04.layout.json \
  planning/minnesota/routes/MN_R04.json content-packs/minnesota-twin-cities.crystalpack
```

The isolated 389-map pack passes exact terrain/events, native geometry,
populated-party battles/PP, Ether use, save/reload and all 377 audio checks.
Explicit third-badge placement/party setup is separate from earned Q03 and real
Minneapolis/Saint Paul ports. See [the map, native captures and local review
commands](../planning/minnesota/routes/MN_R04.md). Generated packs stay ignored.

## Composed Minnesota map review

The verified local `content-packs/minnesota-region-review.crystalpack` contains
469 maps: all twenty current route layouts, Grand Marais and the preserve/cabin,
in addition to the original game. See the [executed Rust composition commands](../planning/minnesota/playable/region-review.md).
All previous450 map modules and runtime files, existing trainers, source
catalogs, audio and the full HOME/recovery table are preserved. The added town
uses `pack_grand_marais ... --preserve-home`; the isolated demo remains available
without that option. Native verification and all 377audio checks pass.

This is a review pack. Planned regional hub links are not playable connections,
Safari admission remains closed, and local party/badge fixtures do not establish
earned progression. The atlas can compare every current native slice against
this one artifact with `render_progress_atlas.py --region-pack`.

## Connected Boundary Waters basecamp

The additive 471-map `content-packs/minnesota-boundary-basecamp-connected.crystalpack`
publishes the hand-authored 32×24 free town, 8×6 Survey Shelter and three guarded
native walking links to Gunflint, League Approach and Voyageurs. The verified
content hash is `9cb8936dbd1afeeae3abe69e237aeddf12d5c8bccb3a8eb9f8b7ed53bdb45841`.
The publisher preserves existing content, art, audio and HOME/recovery while
adding the town/room and explicit checkpoint/connection bindings; no route
terrain changes or port Floor warps are required.

```sh
CARGO_TARGET_DIR=target/runtime-fps cargo run --profile wasm-dev --locked \
  -p crystal-assets --bin pack_boundary_basecamp -- \
  content-packs/minnesota-region-review.crystalpack \
  planning/minnesota/towns/MnBoundaryWaters.json \
  planning/minnesota/towns/MnBoundaryWaters.layout.json \
  content-packs/minnesota-boundary-basecamp-connected.crystalpack --connect-routes
target/runtime-fps/wasm-dev/verify_crystalpack \
  content-packs/minnesota-boundary-basecamp-connected.crystalpack --audio --desktop
```

The CLI writes and strictly reads back the full CBOR file. Twenty asset/core
tests, all nine fresh production-controller cases and all 377 audio PCM
hash/frame-count/loop-range checks pass. Real inputs traverse both lanes of all
three seams in both directions, exercise28 prerequisite refusals, preserve
unqualified inward/transverse access to free healing, and verify Surf boundaries
and Continue. The Q07 case plays the chief victory, separately acknowledges the
receiver, walks the unlocked South seam to `MnR13C00R00(30,0)` and Continues.
No post-setup restoration injection is used.

The legal level 80 Mew review partner, eight badges, upstream lighthouse signal and
initial location remain explicit fixture setup. The complete earned regional
journey and optional Safari capture expeditions remain open; admission is closed
and charges nothing. Both bare-town and connected earned-save MCP/TUI input are
verified with empty stderr; connected MCP walks the South seam in both directions.
See the [current town runbook](../planning/minnesota/playable/boundary-basecamp.md)
for commands, local logs and exact coverage. All full-resolution renders,
preconversion originals, conversions, crops, previews and rejected passes remain
archived for reuse. Generated packs stay external and ignored.

### Revising installed authored terrain

The current `content-packs/minnesota-quality-review.crystalpack` retains the
471-map connected baseline and changes only R05's upper-ridge cleft and R08's
pine peninsula. The Rust `revise_authored_route` command requires the exact
previous layout, revised layout and existing dossier. It verifies installed
typed/base64 terrain, source/native anchors and full revised geometry, preserves
events/connections/art/catalogs/HOME, and strictly reads back its written pack.
It does not generate terrain or install dialogue/story edits. Source-art recipe
changes require the separate art/publication path.

All seven revision tests pass with explicit and default pack inputs. Three R05
and two R08 production-controller cases pass on the resulting pack, along with
both actual-save MCP checks and all 377 audio hashes/frame counts/loop ranges.
The complete before/after source inputs and every render stage remain saved.
See the [executed revision commands and exact preservation report](../planning/minnesota/playable/terrain-quality-revisions.md).
The full twenty-route visual and earned regional progression work remains open.

### Original Minnesota cry overlay

The [cry authoring and export runbook](../planning/minnesota/pokemon/CRIES.md)
documents the verified Rust gallery and `pack_minnesota_cries` commands. The
publisher reads the current active roster and original `cry-designs.json`, adds
224 finite MIDI cry programs and replaces those species' cry references in a
separate ignored pack. It preserves the input pack's original audio and all
unrelated content. WAV listening exports stay outside the checkout.

The earlier 223-species publication from `minnesota-city-life-fair-v3.crystalpack` produced
`content-packs/minnesota-cries.crystalpack` with 664 maps, 474 species, 270 moves
and 600 verified audio programs. The current 224-species revision is the separate
`minnesota-cries-v4.crystalpack` candidate described above, with 693 maps,
475 species and 601 verified audio programs. Reading authored programs requires the current
Rust audio implementation, which supports their opt-in output release envelope;
legacy programs retain their original PCM. This verifies audio publication and
runtime decoding, not a new gameplay or auditory-acceptance milestone.

## Northstar character-driven story candidate

The [character-story runbook](../planning/minnesota/playable/northstar-character-story.md)
records the executed Rust ICE, drilling and regional-cast publication commands
and their required frozen local parents. The final ignored pack is
`content-packs/minnesota-northstar-character-story-v5.crystalpack` (559 maps).
Keep its parents and scene saves attached to their original identities; do not
overwrite them or copy a save to another pack identity.

This candidate adds Reed's ICE recruitment and mine obstruction, two maze
chapters with separate controls, witnessed drilling and crew recovery, spoken
character quests and an optional Gillpup egg. The regional binder runs last,
uses active Minnesota species only, and validates native faction moves and
evolution levels. Original audio and source-region content remain preserved.
Nine native story/balance tests, the asset preservation/legality suites and two
final-pack stdio quest replays passed. The runbook identifies the declared
later-chapter fixtures and the limits of that acceptance.

The rebuilt production stdio client was exercised with the real quest saves:

```sh
RUST_MIN_STACK=67108864 target/northstar-story/wasm-dev/geothite mcp \
  content-packs/minnesota-northstar-character-story-v5.crystalpack \
  --load .local/northstar-character-v5-final-drill-saves/ice-drill-stopped.crystalsave
```

Those saves are verification output, remain ignored, and are not distributed.
See the runbook for source inputs and chapter checks rather than treating a
pack dump as gameplay evidence.

### Cross-floor ICE headquarters successor

The [ICE headquarters runbook](../planning/minnesota/playable/ice-headquarters.md)
records the subsequent Silph-inspired navigation revision. Apply its Rust
`pack_northstar_ice_headquarters` publisher to the immutable unbound
`minnesota-northstar-drill-lair-v4.crystalpack`, then run the regional caster
last. The final local output is
`content-packs/minnesota-northstar-complex-story-v5.crystalpack` (563 maps).
Do not apply the overlay to an already regionally bound pack or migrate a save.

Four new floors bring the ICE dungeon to six floors plus the public office.
Eight native panel pairs and six individually persistent card doors create
cross-floor compartment access and useful returns. Optional staff recovery,
supplies and a second captive remain separate from Reed, holding shutdown,
the enforcer and Ellis's release. A local native-art variant adds real warp
collision without changing original facility behavior or source art files.
All original audio remains unchanged.

The full native course, strict preservation and final-parent regional audits,
actual clean-stdio card replay, and paired native scene review pass. The runbook
contains the exact executed publication/replay commands and declares the
prior-access/party fixtures; the larger gauntlet is not an unboosted full-game
balance or Hall of Fame acceptance claim.


### Interleaved Iron Range successor

The [mine-workings runbook](../planning/minnesota/playable/iron-workings.md)
records the later Rust `pack_northstar_iron_workings` overlay. Apply it to the
unbound `minnesota-northstar-ice-headquarters-v5.crystalpack`, publish
`minnesota-northstar-iron-workings-v3.crystalpack`, then run the regional caster
last to produce the ignored
`content-packs/minnesota-northstar-complex-story-v6.crystalpack` (566 maps).
All three commands were executed and both outputs runtime-verified. Preserve
the immutable inputs and use same-pack saves.

The mine now has seven levels including its public entry: three added shaft
levels interleave eight reciprocal ladder pairs. Two independent native valve
actions each open a local crosscut, and both are needed for the sump shutter.
They cannot grant the original feed, rival, drill, rescue or meter flags.
The native course follows the actual foreman win through all shafts, controls,
Continue, witnessed piston, Reed battle, drive stop, Finn quest and return.
The separate ICE intended-level course uses four level-22/23 Minnesota partners
and real recovery/resources, rather than the level-45 geometry fixture. See the
runbook for exact evidence and limits.

## Minnesota route berries and specialty balls

Look along paths and side trails on Routes 1–20. Face a fruiting tree and
press **A**. Most trees yield two berries per game day. Silver Buffaloberry,
Lingonberry, Arctic Raspberry and Cloudberry yield one. Any fruit that
won't fit stays on the tree. A picked tree shows buds until the next daily
reset, even if you save or switch views.

The [North Shore Pie Shop guide](../planning/minnesota/north-shore-pies.md)
lists all 24 berries, 36 two-berry pies and eight house recipes. On Route 11,
choose **Bake** at the counter. The shop supplies the Pie Iron and accepts
any team. A pie costs ¥100 for matching flavors, ¥150 for a mixed pair
after the Lake Badge, or ¥250 for a house recipe after the Harbor Badge.
Select **Give** to let a partner eat a pie automatically in battle, once
per holder per battle. **Use** feeds it immediately for the manual effect.

The current Minnesota runtime installs the [authored route sites](../crates/crystal-assets/src/route_berries/plantings.rs)
after the routes and their events are in place. The native fruit-tree script
stores each harvest separately. No separate fruit pack is needed.

Existing Marts and outfitters carry different selections. These bonuses
apply to the catch rate before the usual HP and status adjustments.

| Ball | Bonus | Where to look |
| --- | --- | --- |
| Lure | 3× on a fishing encounter | Winona or Brainerd |
| Net | 3.5× on Water or Bug types | Winona or Cedar Tackle |
| Dive | 3.5× while fishing or traveling on water | Brainerd or the Detroit Lakes canoe cabin |
| Quick | 5× on the first turn | Rochester or Minneapolis |
| Timer | Starts at 1× and reaches 4× after ten turns | Mankato or St. Paul |
| Dusk | 3× in caves or outdoors at night | Mankato or Ely |
| Repeat | 3.5× on a species already caught | Rochester or St. Paul |
| Dream | 4× on a sleeping target | Minneapolis or St. Cloud |

## Frozen lakes

The [compact river overlay](../planning/minnesota/fruit-groves/README.md)
has its own pinned pack parent and two twenty-trainer Mississippi routes.
For that pack, apply `pack_frozen_water` afterward. Its
[runbook](../planning/minnesota/regions/ice/FROZEN-WATER.md) records the seven
inland winter map revisions, original cave-rock art and solid boundary checks.
North Shore stays warm. The obsolete shore-gate and icy-coast descendants are
retired and cannot be used for new publication.

## Ryan's cabin

Ryan lives just east of the Baptism River falls on Route 11. Visit before
the League for his invitation. After your first Hall of Fame entry he offers
an optional six-partner battle. His nonlegendary Minnesota team starts at
levels 86–94. Beat him and the cabin guest remembers the match. You can
challenge Ryan again by talking to him. See the
[team and scaling rules](../planning/minnesota/playable/ryans-house.md).

## Minnesota fishing outings

Bring a rod from a fishing guru, face water on foot or from a canoe,
and open **Start → Outings → Fishing**. The Pack and registered rod
shortcut still make a classic cast. Both paths share water, equipment
and encounter checks. A local swarm or a change from day to night can
change the school. A huge shadow moving against the current hints at
the falls north of Grand Marais. It never takes the bait.

1. Use **Left/Right** to choose a carried rod and **Up/Down** to pick a
   lure. Spoon allows extra time to set the hook. Berry spends one Berry
   on launch and attracts Pokémon from farther away. Land 2, 5 and 10
   catches to unlock Jig, Glow and Prism. Jig holds its depth in a current,
   Glow gets bites faster in deep or dark water, and Prism improves the
   chance of seeing a rare species on your rod’s own table.
2. Press **A** to aim. **Select** opens **Here Now**, a field guide for
   this water, time of day and rod. Use **Left/Right** to compare species,
   depth, preferred tackle, fighting style and personal records. **A** fits
   a favorite lure if available and sets the preferred depth when possible.
   The visible school and your manual aim stay in place. **B** returns
   without changing tackle. Every species
   takes the basic Spoon, even if another lure attracts it faster.
3. Use **Up/Down** for depth. Time the sweep or use **Left/Right** to stop
   the marker and aim manually. Press **A** to cast. In winter on sheltered
   lakes the drill opens a hole and the line moves vertically. Move the
   lure near a silhouette. For mayflies, skaters and other surface feeders,
   raise the lure with **Up** until **Surface** appears. They follow a
   floating lure along the waterline or the edge of the ice hole and
   ignore sinking tackle. Tap **A** to jig, then wait through the nibble.
   Press **A** at **Hook Now**. One early tap gives a warning and a second
   pulls the lure away.
4. Tap or hold **A** to reel, **B** to ease tension. Release **A** at
   **Brace** and lean in the displayed direction during the run. **Up**
   firms the drag for a faster retrieve. **Down** lightens it for powerful
   swimmers. Keep tension out of the red. The small gold meter shows the
   Pokémon’s remaining energy. Tired swimmers take shorter runs.
   **Start** pauses the line. **Left/Right** changes between Calm, Steady
   and Sport. **A** resumes. Steady gives about two seconds to hook,
   or 2.75 seconds with the Spoon. Calm gives about three or four seconds.
   In a text client use **Select** to wait one decision after casting.
5. The water shows only a silhouette. Its shadow follows the same pose
   and facing, with a longer offset near the surface. Landing reveals the
   Pokémon in full color, its species and level. **A** starts an encounter with
   that Pokémon even at a day or swarm change. Use a Ball to try to catch
   it. **B** asks about releasing it, then **A** releases it or **B**
   goes back. Both choices record length and derby score. The large
   upstream silhouette is a story sighting and never takes the lure.

From the tackle page **Select** opens personal bests by species. Press
**A** there to read the rod guide or **Select** for Here Now. The 36
regional rod catches include six on the Old Rod, 20 on the Good Rod and
34 on the Super Rod, with some appearing on several rods. Time slots
include Reverloon at night on Route 7 and Dartduck by day on Route 15.
**Start** on the tackle page opens the weekly statewide
derby. There is one class per rod. Each Sunday brings three new local
rival scores per class. Size relative to the species, accurate placement,
a quick hook and keeping the tension in the green all count. Beat or tie
each rival once per week to earn a Great Ball, Lure Ball and Rare Candy
in order. Press **A** in the derby to collect. Unclaimed items carry
over if the Pack is full. Use the usual Save command after leaving.

## Minnesota fishing guru houses

The [fishing progression runbook](../planning/minnesota/playable/fishing-rods.md)
records the Rust `pack_minnesota_fishing_rods PACK OUTPUT` builder and the exact
three-house source contract. The earlier fishing and field-progression packs are historical: their
shore-gate/furnished-home lineage retained obsolete northern geometry. Do not
branch new packs from those outputs. New publication must preserve the
[canonical compact geography](../planning/minnesota/revisions/superior-gunflint-quality-v01/VERIFICATION.md).
The fishing stage adds Old/Good/Super Rod
houses on Driftless Trail, River Valley and Pine Country Road, plus guru
directions after all 27 installed Minnesota fisherman battles. All three rod
controller regressions passed, covering real doors, both exits, gifts, Continue,
pocket retry and an earned fisherman victory. Native 2D is the composition
reference. Additional paired exterior 3D captures passed after fixing native
house/sign model recognition for the Headwaters atlas.
The protected-lineage [fishing-home composition](../planning/minnesota/interior-life/FISHING-HOUSES.md)
uses gate v04, gives all three interiors distinct native layouts and six local
family details, and verifies services, furniture, preservation and native 2D
frames on `minnesota-interiors-fishing-life-v02.crystalpack`.

The [HM progression runbook](../planning/minnesota/playable/hm-progression.md)
records historical build receipts and the withdrawn v03 hash. Current
publication awaits a verified compact/furnished-home parent. Its seven handoffs
follow native badge permissions, with gym directions and 18 visit-unlocked Fly
hubs. All five HM controller tests passed, including the shared production Fly
clock and actual St Cloud-to-Winona menu-driven flight. Original native Fly
ordering and both rod/HM preservation regressions passed.


## Recurring rival and physical intake candidate

The [rival arc runbook](../planning/minnesota/playable/rival-arc.md) contains the
executed Rust publication commands, frozen inputs and validation status for
`content-packs/minnesota-northstar-story-arc-v8.crystalpack` (567 maps), retained
only as historical story evidence. Its outdoor lineage predates the compact
canonical coast; new story publication from that parent is now rejected.
Build `pack_northstar_rival_arc` against the unbound interleaved-mine parent
with reviewed native Kettlurk/Gillpup banks, then apply
`pack_northstar_regional_cast` last. Never apply the binder twice or migrate a
save between pack identities.

This revision has six Reed battles, a St Cloud worker intervention, personal
return dialogue and separate chief/link/rival/shutdown/escape/crew actions.
The physical intake is authored from native facility and cave blocks. The
source, topology and original-pixel checks pass; native scene acceptance and
an ordinary-party New Game through Hall of Fame review remain in progress.
Chapter fixtures do not count as an earned campaign.

## Ely snowfall, pines and the Split Rock back route

The [Ely back-route runbook](../planning/minnesota/revisions/ely-backroute-v01/README.md)
and [executed verification](../planning/minnesota/revisions/ely-backroute-v01/VERIFICATION.md)
record the Rust `build_ely_shore_pass BASE CONTRACT SHA256 NEW_OUTPUT` publisher.
Its compact-Superior child is the ignored
`content-packs/minnesota-ely-snow-shore-pass-v01.crystalpack` (691 maps).
Ely has native snowy pines and falling snow, a reciprocal wooded pass reaches
the North Shore, and a working Pokémon Center stands south of Split Rock.
Both production-controller tests, native-art preservation, byte-identical replay
and all 377 audio checks passed. Final headless 2D captures were inspected;
final 3D visual acceptance and an earned full campaign are unverified.

The [pine-knoll quality successor](../planning/minnesota/revisions/ely-trail-quality-v02/README.md)
is the ignored `content-packs/minnesota-ely-pine-knolls-v02.crystalpack`.
It replaces the straight clinic approach with a winding grass climb and real
westbound ledge return, retains snowy pine Ely and the compact coast, and uses
the native curated Minnesota species/move pipeline. The final two controller
checks, original pass seams/north exit, stdio clinic/ledge/encounter replays and
377 audio checks pass. Its [publication record](../planning/minnesota/revisions/ely-trail-quality-v02/PUBLICATION.md)
contains exact commands, fixture scope and reached captures. The actual 97-map
exterior atlas has no footprint overlaps and identifies remaining regional gaps;
it is not a completed Surf/campaign or full-map-quality claim.

## Minneapolis waterfront native frontages

The [waterfront runbook](../planning/minnesota/revisions/minneapolis-waterfront-v01/README.md)
and [executed publication](../planning/minnesota/revisions/minneapolis-waterfront-v01/PUBLICATION.md)
document `pack_minneapolis_waterfront BASE CONTRACT REVIEWED_SHA256 NEW_OUTPUT`.
The ignored `content-packs/minnesota-waterfront-frontages-v01.crystalpack` is a
691-map child of the pine-knoll candidate. Four complete waterfront fronts use
exact native art while retaining all city collision, doors, rooms, story,
species and audio. Paired native 2D captures, strict readback, the focused
preservation/mutation tests, waterfall/static-art animation tests and377 audio
checks pass. Source epochs and every render remain saved. This is a local
exterior revision; wider map quality and branch integration remain open.

The [current native river review](../planning/minnesota/connections/current-river-v01/README.md)
verifies that same waterfront candidate from Winona to St Cloud and back.
The1,247-action itinerary each way includes all seven bridge passages, native
Waterfall/current and Continue beneath a bridge; the ordinary road above stays
walkable. Five additional Falls/seam/badge checks pass. The explicit initial
fixture uses legal regional SLIDEWAKE; it is not earned campaign progression.
The whole26-map corridor, exact native itinerary, proof,45 reached checkpoints
and eight inspected headless 2D frames are retained. This review does not
republish terrain or audio and does not certify every other lake or map.

## R10 rock gallery on the compact-coast lineage

The [current Iron Range cave runbook](../planning/minnesota/caves/current-iron-v01/README.md)
composes the existing hand-authored R10 gallery into the waterfront parent with
`revise_authored_cave BASE PREVIOUS_ROOM REVISED_ROOM OUTPUT`. The ignored
`content-packs/minnesota-r10-rock-gallery-v01.crystalpack` retains691 maps and
all690 other modules, including the compact coast, snowy pine Ely and river
geometry. It changes139 cave metatiles and the rock border, retaining the
original reader, Revive, four stairs, two drop lanes and mouth pair.

The current Rust publisher's replay is byte-identical. Complete residual
preservation, four controller cases, nine full-frame source/native comparisons,
three reached native captures and377 audio checks pass. The
[publication record](../planning/minnesota/caves/current-iron-v01/PUBLICATION.md)
contains the exact inputs, commands, rejected mutations and repository check
limits. Only this cave is composed here; the other eight cave revisions and
full regional/campaign quality remain open.


### Selected Minnesota outdoor review — 2026-10-28

The [Minnesota script repair](../planning/minnesota/trainers/README.md#missing-battle-return-commands)
documents the verified Rust commands for restoring omitted map-command records
from an existing local pack. The ignored
`content-packs/minnesota-scripts-repaired-r15-v01.crystalpack` restores all 18
Minneapolis cyclist battle returns and retains all 377 verified audio programs.

The verified game build is
`content-packs/minnesota-progression-rewards-v04.crystalpack` (705 maps), recorded
as `progression_rewards_revision` in `planning/minnesota/world.json`. Its parent
is the [accepted R11 terrain](../planning/minnesota/revisions/route-grass-v01/current-r11-v01/README.md).
Follow `active_local_review_revision` for later terrain successors.

The Minneapolis tool workshop gives a rebuilt bicycle, with native PACK
registration and SELECT riding. Tamarack awards one Master Ball after Boundary
Waters restoration. The Winona aide awards Great Balls, Itemfinder, Exp. Share,
Lucky Egg and Rare Candies for caught Minnesota species milestones. Grand Marais
can recover a failed Machine Part delivery without giving another starter.

Five native reward cases, the earned opening, three byte-clean production stdio
replays and all 377 audio checks pass on this exact identity. All terrain,
actors, warps, teams and encounters are preserved; 701 parent map modules are
exact. The [full story](../planning/minnesota/revisions/current-story-v01/README.md),
complex lairs, six rival battles, 24 added grunts and written League remain.

```sh
./target/northstar-story/wasm-dev/geothite play content-packs/minnesota-progression-rewards-v04.crystalpack
```

Use this newly built client for the regional caught-count query. See the
[verified reward build/run receipt](../planning/minnesota/revisions/comprehensive-game-v01/README.md)
and [full completion requirements](../planning/minnesota/revisions/comprehensive-game-v01/requirements.json).
The comprehensive-game goal remains active: HM/fishing integration, missing
species acquisition paths and an uninterrupted full campaign still need work.
Packs, reached saves and renders remain ignored.


## Minnesota Town Map and Fly atlas

The [verified native atlas](../planning/minnesota/town-map/README.md) uses the
original Johto tile sheet and palettes in both Town Map and Fly. The Rust
`pack_minnesota_flight_atlas` stage registered 16 visit-unlocked dry landings on
the compact R13 parent and verified
`content-packs/minnesota-town-map-flights-v01.crystalpack` by readback. The runbook
records exact inputs, hashes, build commands, four passing atlas/controller
checks and inspected production renders. Source artwork/audio are preserved;
the pack and render history remain ignored.

## Tamarack and Team ICE trainer sprites

The [native sprite runbook](../planning/minnesota/npcs/tamarack-ice/README.md)
records the executed Rust encoding/publication commands, concrete Castorock/
Cedar R20 parent and combined pack, normal Crystal six-pose field bases, all
17 ICE variants and eight new trainer encounters. Use
`tools/build-tamarack-ice-sprites.sh` after building the listed Rust tools.
It preserves the parent and requires a fresh ignored output name. The runbook
also gives the concrete production play/MCP commands, preservation/audio
results, actual controller evidence and declared test-fixture limits.

### Comprehensive research and Gunflint grotto review (V21)

The unselected V21 campaign was built from exact V20 content identity
`8c847f3ae7628d8117bebe571fb14a437fbe3108186dd88cfa6ae79054c995af`.
The focused Rust adapter pins the original grotto source and contract and runs
the original research and grotto builders. It produces a research-only
intermediate so both complete-parent preservation audits can run independently.

The executed build and check commands, serialized under the shared Cargo slot,
were:

```sh
CARGO_TARGET_DIR=target/verdigrim-scene RUST_MIN_STACK=67108864 \
  cargo build --locked -p crystal-assets --bin integrate_comprehensive_research_grotto
CARGO_TARGET_DIR=target/verdigrim-scene RUST_MIN_STACK=67108864 \
  cargo clippy --locked -p crystal-assets --all-targets
```

The actual frozen executable then published both fresh ignored outputs:

```sh
.local/comprehensive-research-grotto-build-v01/integrate_comprehensive_research_grotto \
  content-packs/minnesota-comprehensive-native-review-v20.crystalpack \
  content-packs/minnesota-comprehensive-research-stage-v01.crystalpack \
  content-packs/minnesota-comprehensive-native-review-v21.crystalpack
```

V21 SHA-256 is
`f4300b54e4af14db80742744147880fd759821979ce8b62d80aec079dc024617`;
content identity is
`9bb329910b5d111550d792b3297d3b05aca381fe6aa098f8a41e576dd3e30f05`.
The intermediate SHA-256 is
`e0ae7ba09a68fcb59293cba7e0999e202305e1da06e6680267301c594648395c`.
Original inputs remain unchanged. Reusing either output path is rejected;
choose new ignored filenames for a replay. An executed second publication is
byte-identical for both stages, and a stale V18 parent is rejected before output.

Independent audits preserve 740 unrelated maps in the research step and742
in the grotto step. Runtime/geography/readback,225-species regional placement
policy and all602 audio PCM hashes/frame counts/loop ranges pass. Build and
all-target Clippy exit0 with existing workspace warnings; owned Rust formatting
passes and workspace formatting still reports unrelated existing differences.
Native transactions, current-pack production acceptance, the newer selected
Iron crosscut, final earned campaign and selection remain open. This is an
unselected review candidate, not the completed playable release.

### Comprehensive fitted crosscut review (V22)

The current unselected V22 review adds the accepted fitted Iron Range approach
through `integrate_comprehensive_iron_crosscut`, preserving V21 research and
Gunflint content. Exact authored before/after/contract bytes and the complete
V21 content identity are pinned. The original Rust geometry and anchor guards
remain active. The executed commands were:

```sh
CARGO_TARGET_DIR=target/verdigrim-scene RUST_MIN_STACK=67108864 \
  cargo build --locked -p crystal-assets --bin integrate_comprehensive_iron_crosscut
CARGO_TARGET_DIR=target/verdigrim-scene RUST_MIN_STACK=67108864 \
  cargo clippy --locked -p crystal-assets --all-targets
.local/comprehensive-crosscut-build-v01/integrate_comprehensive_iron_crosscut \
  content-packs/minnesota-comprehensive-native-review-v21.crystalpack \
  content-packs/minnesota-comprehensive-native-review-v22.crystalpack
```

Both build commands exit0 with existing workspace warnings; owned formatting
passes and workspace formatting retains unrelated failures. The ignored child
SHA-256 is
`90adb2950d0de274ab8a5c56931d6b735a12e50c31f66ee04bdf9f466fb5b033`;
content identity is
`dcb19c6e85835fb0e93ba7e44aa31a443c29b6018c9e182abf7f76ba9f3d9275`.
Actual second publication is byte-identical, and a stale V18 parent fails before
output. Independent complete-map preservation confirms742 other maps, all
programs/actors/warps/trainers/wildlife/art/audio exact, both cache body states,
and a real21-command lip return versus38 ordinary steps. Regional225 policy,
all602 PCM hashes/frame counts/loop ranges and local WebSocket identity/presence
checks pass. Native movement/battles/items, production cameras, final earned
journey and active selection remain separate pending acceptance.

The River Bluffs North [wooded-terrace revision](../planning/minnesota/routes/r05-wooded-terraces-v01/README.md)
was selected locally as `content-packs/minnesota-reviewed-maps-v10.crystalpack`
and is preserved by v11.
Winding two-tile trails and pine/grass pockets replace bare terrace shoulders;
continuous native cliff faces replace boulder rims and interior rocks sit back
from the edges. All five stairs, both cave mouths and early fishing pass. Eight
native courses, 929 terrace stdio calls plus the cave course, ten exact native
frames and three played views verify the local revision. All other maps and
existing programs, regional fauna, fishing, art/audio and attributes stay exact.
The twenty-one-stage source build reproduces v09 as well. Broader map quality
and earned regional progression remain open.

The [Pine Country fork revision](../planning/minnesota/routes/r06-pine-fork-v01/README.md) built
`content-packs/minnesota-reviewed-maps-v11.crystalpack`, the parent of the current
local spawn revision. Its native dry downhill
hop, closed pine flanks and six-grass uphill choices give the lake road a distinct
return trip. The original northern hop, Cut-gated Ether/stair, cabins, Super Rod
guru, bridge and pier remain intact; the lookout rim is continuous. Seven native
courses, 938 actual stdio calls, ten exact complete native frames and four played
views pass. All 742 other maps and existing programs, fauna/fishing, rooms,
attributes and art/audio stay exact. The twenty-two-stage source build reproduces
v10 as well. Broader map quality and earned regional progression remain open.

## Minnesota walking encounters

The [spawn location plan](../planning/minnesota/pokemon/acquisition-v01/spawn-locations-v01.json)
first targeted six existing grass and cave tables on the R06 v11 lineage.
That stage built `content-packs/minnesota-spawn-locations-v01.crystalpack`. Tesslarv and
Hushiss are easier to find in the opening limestone cave. The river valley has
Chorip on the cave floor and in the eastern grass after dark. Pine Country
has Pitchwick, the northern woodland edge has Bristub, and the Prairie Forest
Link has Tapacitor. The six tables use the active roster and retain their levels,
rates, slot weights and terrain.

```sh
RUST_MIN_STACK=67108864 CARGO_INCREMENTAL=0 cargo run --locked -p crystal-assets \
  --bin pack_minnesota_spawn_locations -- \
  "$PWD/content-packs/minnesota-reviewed-maps-v11.crystalpack" \
  planning/minnesota/pokemon/acquisition-v01/spawn-locations-v01.json \
  "$PWD/content-packs/minnesota-spawn-locations-v01.crystalpack"
```

Each habitat passed an encounter, capture and Continue using the production
controller from a local position and party fixture. The pack audit matched
all game data outside the 53 edited slots and verified all 602 audio programs.
The hosted game and existing saves were not migrated.

## Region-wide Minnesota encounters

The [regional ecology runbook](../planning/minnesota/pokemon/acquisition-v01/region-ecology-v01/README.md)
records the native species installation, 47 journey habitat assignments, and
walk, Surf, rod, Headbutt, and Safari verification. The full 225-species active
roster has an authored acquisition path outside paid Safari. The selected local
pack is `content-packs/minnesota-region-ecology-v02.crystalpack`.

## November 3 Minnesota sprite candidate

The [native-art integration runbook](../planning/minnesota/pokemon/NATIVE-ART-20261103.md)
records the executed local build and verification for 52 revised species. It
explicitly restores Mudnip/Bankmaw before refreshing graphics for 26 installed
families, preserving maps, scripts and audio. The ignored candidate is
`target/native-integration-20261103/reviewed-sprites.crystalpack`; it is not the
current `world.json` selection or a public deployment.


## Mothlight Lodge

The custom native 2D lodge north of Grand Marais adds two rooms to the exact
Crossings parent. The private atlases include original indexed murals, stonework,
cedar architecture and furniture. Existing source art, maps outside Cedar
Approach and audio remain intact. See the [landmark runbook](../planning/minnesota/landmarks/mothlight-lodge/README.md)
for door coordinates, activities, review status and art sources.

Verified pack build and audio audit:

```sh
CARGO_INCREMENTAL=0 cargo run --locked -p crystal-assets --bin pack_mothlight_lodge -- \
  content-packs/minnesota-crossings-v01.crystalpack \
  content-packs/minnesota-mothlight-v10.crystalpack
target/debug/verify_crystalpack content-packs/minnesota-mothlight-v10.crystalpack --audio --desktop
```

Choose a fresh ignored output when rebuilding. This locally selected revision is separate from
the deployed Crossings pack and does not rewrite player saves.

The [battle café overlay](../planning/minnesota/landmarks/mothlight-lodge/README.md#battle-café)
adds the cook's optional daily battle on the newer Northern Trails lodge lineage.
It preserves the cake quest and native artwork. The runbook includes pack build,
production-controller journeys, full-Pack recovery and daily-reset verification.
