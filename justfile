# Desktop commands select the current host. Products remain ignored.
set windows-shell := ["powershell.exe", "-NoProfile", "-Command"]
python := if os() == "windows" { "py -3" } else { "python3" }

# A single local queue owns compilation. Editing and rendering need no Cargo lock.
builds:
    {{python}} -B tools/build_queue.py builds

# Show advisory file claims, including expiry.
agents:
    {{python}} -B tools/build_queue.py agents

# Claim a file or directory. Repeating the command adds paths and renews the lease.
claim agent path:
    {{python}} -B tools/build_queue.py claim {{quote(agent)}} {{quote(path)}}

# Release all claims for this task.
unclaim agent:
    {{python}} -B tools/build_queue.py unclaim {{quote(agent)}}

# Request renderer, battle-preview, pack, game, 2d, core, runtime, net, assets, authoring, audio, voxel, tui or server.
build component="game":
    {{python}} -B tools/build_queue.py build {{quote(component)}}

alias compile := build

# Keep the verified pack workflow behind the same single writer.
crystalpack: (build "pack")

alias desktop-content := crystalpack

# Compile the two native landscapes in one CPU process, using the shared queue.
levels sources pack="":
    {{python}} -B tools/build_queue.py levels {{quote(sources)}} {{if pack == "" { "" } else { "--pack " + quote(pack) }}}

# Evaluate existing real-time measurements. Does not launch a client or build.
frame-budget profile:
    {{python}} -B tools/native_frame_budget.py {{quote(profile)}}

# Consume the completed renderer without compiling. The default output directory is unique.
render map x y output="" pack="" view="both" hour="12":
    {{python}} -B tools/build_queue.py render {{quote(map)}} {{quote(x)}} {{quote(y)}} --view {{quote(view)}} --hour {{quote(hour)}} {{if output == "" { "" } else { "--output " + quote(output) }}} {{if pack == "" { "" } else { "--pack " + quote(pack) }}}

# Remove only inactive coordinator-owned build output.
build-clean:
    {{python}} -B tools/build_queue.py clean

# Type-check a single native component.
code component="game":
    {{python}} -B tools/build_queue.py check {{quote(component)}}

# Build the 2D renderer, voxel, audio or full browser.
web-build component="renderer":
    {{python}} -B tools/build_queue.py web {{quote(component)}}

# Refresh bindings in an existing local preview, keeping packs and server.
web-refresh directory component="renderer":
    {{python}} -B tools/build_queue.py web {{quote(component)}} --preview {{quote(directory)}}

# Keep release compilation separate from development.
web-package component="renderer":
    {{python}} -B tools/build_queue.py package {{quote(component)}}

# Package an extracted Northstar workflow artifact without running Cargo.
web-repack artifact component="renderer":
    {{python}} -B tools/build_queue.py package {{quote(component)}} --from-artifact {{quote(artifact)}}

# Install the isolated QEMU toolchain on the configured Docker server.
release-setup:
    {{python}} -B tools/native_release.py setup

# Build the Linux installer and Apple Silicon Mac DMG, PKG and update launcher.
release:
    {{python}} -B tools/native_release.py both

# Build the Linux / Steam Deck .run only, under KVM.
release-linux:
    {{python}} -B tools/native_release.py linux

# On this Mac, prepare a verified PKG for GitHub main and retain Cargo caches.
release-mac:
    {{python}} -B tools/mac_release.py prepare

# Reuse a matching preparation or build it here, then sign and deploy on Pop.
publish-mac:
    {{python}} -B tools/mac_release.py publish

# Time Pop packaging and isolated checks without changing the public version.
rehearse-mac:
    {{python}} -B tools/mac_release.py rehearse

# Explicit offline builder for non-Mac signing hosts.
release-mac-offline:
    {{python}} -B tools/native_release.py macos

# Make a drag-install DMG from the current authenticated Mac installer.
release-dmg:
    {{python}} -B tools/native_release.py dmg

# Sign the requested candidate locally and stage its private server handoff.
release-stage platform:
    {{python}} -B tools/native_release.py stage {{quote(platform)}}

# Build, validate and install the native desktop app. Preserves saves.
desktop pack="content-packs/core-modular.crystalpack":
    {{python}} -B tools/build_queue.py desktop install {{quote(pack)}}

# Compile and validate without installing or opening windows.
desktop-build pack="content-packs/core-modular.crystalpack":
    {{python}} -B tools/build_queue.py desktop build {{quote(pack)}}

# Build a DMG (Mac), ZIP (Windows), or tar.gz (Linux) in .local/desktop-dist.
desktop-package pack="content-packs/core-modular.crystalpack":
    {{python}} -B tools/build_queue.py desktop package {{quote(pack)}}

# Portable classic-only client, with no 3D renderer, artwork or updater.
desktop-package-2d pack="content-packs/core-modular.crystalpack":
    {{python}} -B tools/build_queue.py desktop package {{quote(pack)}} --only-2d

# Repackage the last successful desktop build; do not invoke Cargo.
desktop-repack pack="content-packs/core-modular.crystalpack":
    {{python}} -B tools/build_queue.py desktop package {{quote(pack)}} --skip-build

# Install the last successful desktop build without recompiling.
desktop-install pack="content-packs/core-modular.crystalpack":
    {{python}} -B tools/build_queue.py desktop install {{quote(pack)}} --skip-build

# Open the installed desktop copy immediately; never rebuild.
desktop-run:
    {{if os() == "windows" { "powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/build-desktop.ps1 -Action Run" } else { "python3 tools/desktop.py run" }}}

# Validate the last build and supplied content without opening a window.
desktop-check pack="content-packs/core-modular.crystalpack":
    {{python}} -B tools/build_queue.py desktop check {{quote(pack)}}

# Test packaging and rollback with temporary files. No build or game session.
desktop-test:
    {{if os() == "windows" { "powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/test-desktop-windows.ps1" } else { "python3 -B tools/test_desktop.py" }}}

# Developer ID-signed, notarized DMG; requires configured keychain credentials.
[macos]
desktop-release pack="content-packs/core-modular.crystalpack":
    {{python}} -B tools/build_queue.py desktop package {{quote(pack)}} --notarize

# Quickly serve the prepared local browser copy; Ctrl-C stops the server.
serve port="3003" runtime=".local/desktop-3d-runtime":
    @echo 'Open http://localhost:{{port}}/?multiplayer=off'
    CRYSTAL_DATA_DIR='{{runtime}}/data' '{{runtime}}/crystal-web-server' --dir '{{runtime}}/web' --host 127.0.0.1 --port '{{port}}'

# Launch the prepared native 3D client in the bedroom, without the intro.
play-3d runtime=".local/desktop-3d-runtime":
    CRYSTAL_CLUSTERING="${CRYSTAL_CLUSTERING:-cpu}" '{{runtime}}/new_bark_3d' content-packs/core-modular.browser.crystalpack --map PlayersHouse2F --x 3 --y 3 --save-path content-packs/desktop-3d-test.crystalsave

# Capture every render stage and regional load while playing the native client.
trace-3d trace=".local/loading-trace.json" runtime=".local/desktop-3d-runtime":
    CRYSTAL_CLUSTERING="${CRYSTAL_CLUSTERING:-cpu}" CRYSTAL_LOADING_TRACE='{{trace}}' '{{runtime}}/new_bark_3d' content-packs/core-modular.browser.crystalpack --map PlayersHouse2F --x 3 --y 3
