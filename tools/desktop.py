#!/usr/bin/env python3
"""Native desktop packaging. All products stay in ignored local directories."""
import argparse
import gzip
import hashlib
import math
import os
from pathlib import Path
import platform
import plistlib
import re
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import time
import zlib

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / ".local/desktop-dist"
APP_ID = "com.geothite.game"


# Set up a launcher *after* extraction, when the player's actual path is known.
# The same helper serves portable downloads and "just desktop".
LINUX_MENU = r'''#!/bin/sh
set -eu
app=$(CDPATH= cd -P -- "$(dirname -- "$0")" && pwd)
if [ ! -x "$app/Geothite" ] || [ ! -f "$app/core-modular.crystalpack" ]; then
    echo "Extract the complete Geothite folder before installing the menu entry." >&2
    exit 1
fi
case "$app" in
    *[[:cntrl:]]*) echo "Move Geothite to a folder without control characters." >&2; exit 1 ;;
esac
case "${XDG_DATA_HOME:-}" in
    /*) data=$XDG_DATA_HOME ;;
    *) data=$HOME/.local/share ;;
esac
menu="$data/applications"
mkdir -p -- "$menu"
entry=$(mktemp "$menu/.geothite.XXXXXXXX")
trap 'rm -f -- "$entry"' EXIT
# Exec uses quoted argument escapes, desktop string escapes and field codes.
exec_path=$(printf '%s' "$app" | sed 's/[\\`"$]/\\&/g; s/\\/\\\\/g; s/%/%%/g')
icon_path=$(printf '%s' "$app" | sed 's/\\/\\\\/g')
cat > "$entry" <<EOF
[Desktop Entry]
Type=Application
Name=Geothite
Exec="$exec_path/Geothite"
Icon=$icon_path/geothite.png
Terminal=false
Categories=Game;RolePlaying;
EOF
mv -fT -- "$entry" "$menu/geothite.desktop"
printf 'Open Geothite from your applications menu.\n'
'''


LINUX_README = """Geothite for Linux

Extract the entire Geothite folder to a permanent location. Open a terminal
in that folder and run ./Geothite. Keep the extracted files together.

For an applications menu shortcut, run sh ./install-menu.sh from this folder.
It registers the current location for your account. No administrator access
is needed. Run it again if you move the folder.

Steam Deck
Switch to Desktop Mode and extract the whole folder. In Steam, choose
Add a Game > Add a Non-Steam Game and browse to the Geothite executable
inside that folder. Return to Gaming Mode and find it under Library >
Non-Steam. Use a Gamepad layout. Move with the D-pad or left stick,
confirm with A, cancel with B and open the menu with Start.

Updating
Quit the game, unpack the update in a fresh folder and run the menu helper
from the new folder. Keep the previous copy until you confirm Continue works.

Saves
Back up ~/.local/share/geothite/saves, or $XDG_DATA_HOME/geothite/saves if
you use a custom data location. Keep any older saves folder beside the pack
as well. A different game pack can use a separate save slot.

Troubleshooting
Run ./Geothite --check-installation to check the game files without opening
a window. A compatible Linux system, graphics drivers, ALSA, udev and X11
libraries are required. This build targets the host architecture and ABI.
"""


MAC_README = """Geothite for Mac

Drag Geothite.app to the Applications shortcut, eject the disk image, then
open Geothite from Applications. For a personal install, drag the app to
the Applications folder in your home directory instead.

To update, quit Geothite before replacing the app in the same folder.
Back up your saves first. In Finder, choose Go > Go to Folder and enter
~/Library/Application Support/Geothite/saves
A different game pack can use a separate save slot.

For startup errors, check ~/Library/Logs/Geothite/startup-error.log.
"""


def run(*args, **kwargs):
    print("+", " ".join(map(str, args)), flush=True)
    return subprocess.run(list(map(str, args)), check=True, **kwargs)


def icon(path, size=1024):
    """Render the web header's 32-unit Northstar mark on a midnight tile."""
    pixels = bytearray()
    radius = size * .20
    for y in range(size):
        row = bytearray(size * 4)
        dy = max(radius - y - .5, y + .5 - (size - radius), 0)
        inset = math.ceil(radius - math.sqrt(max(radius * radius - dy * dy, 0)))
        for x in range(inset, size - inset):
            # Four grid units of padding surround the web favicon.
            dx = abs((x + .5) * 40 / size - 20)
            dy = abs((y + .5) * 40 / size - 20)
            a, b = sorted((dx, dy))
            color = b"\x16\x22\x3a"
            if b < 2 or (10 <= a < 13 and b < 13):
                color = b"\xff\xf0\xa8"
            elif not (a < 2 and b < 6) and (
                (a < 2 and b < 16) or (a < 4 and b < 10) or b < 6
            ):
                color = b"\x72\xef\xc4"
            row[x * 4:x * 4 + 4] = color + b"\xff"
        pixels.extend(b"\0" + row)

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
                     + chunk(b"IDAT", zlib.compress(pixels)) + chunk(b"IEND", b""))


def windows_icon(path):
    """Package native pixel sizes for shortcuts, Explorer and the installer."""
    images = []
    with tempfile.TemporaryDirectory() as scratch:
        png = Path(scratch) / "icon.png"
        for size in (16, 24, 32, 48, 64, 128, 256):
            icon(png, size)
            images.append((size, png.read_bytes()))
    offset = 6 + 16 * len(images)
    with path.open("wb") as out:
        out.write(struct.pack("<HHH", 0, 1, len(images)))
        for size, image in images:
            out.write(struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(image), offset))
            offset += len(image)
        for _, image in images:
            out.write(image)


def copy_artwork(source, destination):
    required = [source / "people/kenney/human-male.glb", source / "people/kenney/human-female.glb"]
    if not all(path.is_file() for path in required):
        raise RuntimeError("Missing character artwork. Run git lfs pull first.")
    for path in source.rglob("*"):
        if path.is_symlink():
            raise RuntimeError(f"Artwork must not contain symlinks: {path}")
        if not path.is_file() or path.suffix.lower() not in {".glb", ".png", ".jpg", ".jpeg", ".json", ".txt", ".md"}:
            continue
        with path.open("rb") as stream:
            if stream.read(80).startswith(b"version https://git-lfs.github.com/spec/v1"):
                raise RuntimeError(f"Git LFS pointer instead of artwork: {path}; run git lfs pull")
        output = destination / path.relative_to(source)
        output.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, output)


def plist(version):
    return {
        "CFBundleName": "Geothite", "CFBundleDisplayName": "Geothite",
        "CFBundleIdentifier": APP_ID, "CFBundleExecutable": "Geothite",
        "CFBundlePackageType": "APPL", "CFBundleIconFile": "Geothite.icns",
        "CFBundleInfoDictionaryVersion": "6.0", "CFBundleDevelopmentRegion": "en",
        "CFBundleShortVersionString": version, "CFBundleVersion": version,
        "LSApplicationCategoryType": "public.app-category.role-playing-games",
        "LSMinimumSystemVersion": "12.0", "NSHighResolutionCapable": True,
        "NSSupportsAutomaticGraphicsSwitching": True,
        "NSHumanReadableCopyright": "Geothite contributors. ISC license.",
    }


def build(target, profile, jobs, workspace=ROOT, *, only_2d=False):
    features = ["crystal-bevy/fullscreen-scaling", "crystal-bevy/desktop-app"]
    models = []
    if not only_2d:
        features.append("crystal-bevy/voxel-view")
        models = ["-p", "crystal-voxel-view", "--bin", "bundle_open_models",
                  "--bin", "bundle_open_people"]
    run("cargo", "build", "--locked", "--profile", profile, "--jobs", jobs,
        "-p", "crystal-bevy", "-p", "crystal-assets", *models,
        # Selecting crystal-assets for its verifier must not pull in pack authoring.
        "--no-default-features",
        "--features", ",".join(features),
        "--bin", "crystal-bevy", "--bin", "verify_crystalpack",
        cwd=workspace, env={**os.environ, "CARGO_TARGET_DIR": str(target)})


def validate(binary_dir, pack, art, scratch):
    required = ["crystal-bevy", "verify_crystalpack"]
    if art is not None:
        required.extend(["bundle_open_models", "bundle_open_people"])
    for name in required:
        if not (binary_dir / name).is_file():
            raise RuntimeError(f"Missing {binary_dir / name}. Run just desktop-build first.")
    run(binary_dir / "verify_crystalpack", pack, "--desktop")
    if art is None:
        return
    # Older prebuilt validators still need writable output paths.
    env = dict(os.environ, GEOTHITE_VALIDATE_ART_ONLY="1")
    run(binary_dir / "bundle_open_models", art, scratch / "scenery.json", env=env)
    run(binary_dir / "bundle_open_people", art, scratch / "people.json", env=env)


def sign(app, identity):
    arguments = ["codesign", "--force", "--sign", identity]
    if identity != "-":
        arguments += ["--options", "runtime", "--timestamp"]
    run(*arguments, app)
    run("codesign", "--verify", "--deep", "--strict", app)


def stage_macos(scratch, binary_dir, pack, art, version, identity):
    app = scratch / "Geothite.app"
    resources = app / "Contents/Resources"
    executable = app / "Contents/MacOS/Geothite"
    executable.parent.mkdir(parents=True)
    resources.mkdir()
    shutil.copy2(binary_dir / "crystal-bevy", executable)
    executable.chmod(0o755)
    shutil.copy2(pack, resources / "core-modular.crystalpack")
    if art is not None:
        copy_artwork(art, resources / "assets/open-models")
    shutil.copy2(ROOT / "LICENSE", resources / "LICENSE")
    metadata = plist(version)
    load_commands = subprocess.check_output(["otool", "-l", executable], text=True)
    minimum = re.search(r"\bminos\s+(\d+(?:\.\d+)+)", load_commands)
    if minimum is None:
        minimum = re.search(r"LC_VERSION_MIN_MACOSX\s+cmdsize\s+\d+\s+version\s+(\d+(?:\.\d+)+)", load_commands)
    if minimum is None:
        raise RuntimeError("Cannot determine the executable's minimum macOS version.")
    metadata["LSMinimumSystemVersion"] = minimum[1]
    (app / "Contents/Info.plist").write_bytes(plistlib.dumps(metadata))
    (app / "Contents/PkgInfo").write_bytes(b"APPL????")
    png = scratch / "geothite.png"
    icon(png)
    iconset = scratch / "Geothite.iconset"
    iconset.mkdir()
    for size in [16, 32, 128, 256, 512]:
        for scale in [1, 2]:
            suffix = "@2x" if scale == 2 else ""
            run("sips", "-z", size * scale, size * scale, png, "--out", iconset / f"icon_{size}x{size}{suffix}.png", stdout=subprocess.DEVNULL)
    run("iconutil", "-c", "icns", iconset, "-o", resources / "Geothite.icns")
    # Reject Homebrew/build-machine dylibs rather than shipping a broken app.
    dependencies = subprocess.check_output(["otool", "-L", executable], text=True)
    for line in dependencies.splitlines()[1:]:
        library = line.strip().split(" (", 1)[0]
        if not library.startswith(("/System/Library/", "/usr/lib/")):
            raise RuntimeError(f"Non-system dynamic library needs bundling: {library}")
    sign(app, identity)
    return app, executable


def stage_linux(scratch, binary_dir, pack, art):
    directory = scratch / "Geothite"
    directory.mkdir()
    executable = directory / "Geothite"
    shutil.copy2(binary_dir / "crystal-bevy", executable)
    executable.chmod(0o755)
    shutil.copy2(pack, directory / "core-modular.crystalpack")
    if art is not None:
        copy_artwork(art, directory / "assets/open-models")
    shutil.copy2(ROOT / "LICENSE", directory / "LICENSE")
    icon(directory / "geothite.png", 256)
    menu = directory / "install-menu.sh"
    menu.write_bytes(LINUX_MENU.encode())
    menu.chmod(0o755)
    (directory / "README.txt").write_bytes(LINUX_README.encode())
    return directory, executable


def check_installation(executable):
    """Check packaged resources without touching a player's data or opening a window."""
    with tempfile.TemporaryDirectory(prefix="geothite-check-") as home:
        env = dict(os.environ, HOME=home, XDG_DATA_HOME=str(Path(home) / "data"))
        env.pop("CRYSTAL_OPEN_MODEL_ROOT", None)
        run(executable, "--check-installation", cwd=home, env=env)


def sha256(path):
    checksum = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            checksum.update(block)
    return checksum.hexdigest()


def linux_mode(name, directory):
    if directory or name in {"Geothite/Geothite", "Geothite/install-menu.sh"}:
        return 0o755
    return 0o644


def linux_metadata(entry):
    """Exclude the builder's user, group, timestamps and local umask."""
    if not (entry.isfile() or entry.isdir()):
        raise RuntimeError(f"Unexpected file type in Linux package: {entry.name}")
    entry.uid = entry.gid = entry.mtime = 0
    entry.uname = entry.gname = ""
    entry.mode = linux_mode(entry.name, entry.isdir())
    return entry


def verify_linux_archive(archive, staged):
    """Reopen the finished bytes. Only write known staged paths, never tar paths."""
    expected = {path.relative_to(staged.parent).as_posix(): path
                for path in [staged, *staged.rglob("*")]}
    with tempfile.TemporaryDirectory(prefix=".verify-", dir=archive.parent) as temporary:
        root = Path(temporary)
        with gzip.open(archive, "rb") as compressed:
            with tarfile.open(fileobj=compressed, mode="r:") as stream:
                for entry in stream:
                    original = expected.pop(entry.name, None)
                    if original is None or original.is_symlink():
                        raise RuntimeError(f"Unexpected or duplicate archive path: {entry.name}")
                    path = root / original.relative_to(staged.parent)
                    if entry.mode != linux_mode(entry.name, original.is_dir()):
                        raise RuntimeError(f"Incorrect permissions in archive: {entry.name}")
                    if entry.isdir() and original.is_dir():
                        path.mkdir()
                        continue
                    if not entry.isfile() or not original.is_file() or entry.size != original.stat().st_size:
                        raise RuntimeError(f"Incorrect file type or size in archive: {entry.name}")
                    with stream.extractfile(entry) as source, path.open("xb") as output:
                        shutil.copyfileobj(source, output)
                    if sha256(path) != sha256(original):
                        raise RuntimeError(f"Archive differs from staged file: {entry.name}")
                    path.chmod(entry.mode)
            # tarfile stops at the end marker, before gzip checks its CRC and size.
            for block in iter(lambda: compressed.read(65536), b""):
                if any(block):
                    raise RuntimeError("Unexpected data after the tar archive")
        if expected:
            raise RuntimeError(f"Missing archive path: {next(iter(expected))}")
        check_installation(root / "Geothite/Geothite")


def package_linux(staged, version, scratch):
    archive = scratch / f"Geothite-{version}-linux-{platform.machine()}.tar.gz"
    with archive.open("wb") as output:
        with gzip.GzipFile(filename="", mode="wb", compresslevel=1, fileobj=output, mtime=0) as compressed:
            with tarfile.open(mode="w", fileobj=compressed) as stream:
                stream.add(staged, arcname="Geothite", filter=linux_metadata)
    verify_linux_archive(archive, staged)
    return archive


def preserve_portable_saves(app):
    """Keep old portable slots private and out of the incoming release."""
    if app.is_symlink() or not app.is_dir():
        return
    mac = app.name == "Geothite.app"
    saves = app / ("Contents/Resources/saves" if mac else "saves")
    if not saves.is_dir() or saves.is_symlink() or not any(saves.iterdir()):
        return
    if mac:
        data = Path.home() / "Library/Application Support/Geothite"
    else:
        xdg = Path(os.environ.get("XDG_DATA_HOME", ""))
        data = (xdg if xdg.is_absolute() else Path.home() / ".local/share") / "geothite"
    data.mkdir(parents=True, exist_ok=True)
    backup = Path(tempfile.mkdtemp(prefix="portable-backup-", dir=data)) / "saves"
    shutil.copytree(saves, backup, symlinks=True)
    print(f"Legacy portable saves backed up to {backup}. Use --load-save to open a saved game.")


def replace_outputs(outputs, finish=None):
    """Publish same-filesystem outputs in order. The last one is the completion marker."""
    previous = []
    preserve_portable_saves(outputs[0][1])
    try:
        # Remove the old checksum first. Never advertise a stale hash for a new archive.
        for pending, destination in reversed(outputs):
            if destination.exists() or destination.is_symlink():
                backup = pending.with_name(".previous-" + pending.name)
                previous.append((backup, destination))
                destination.replace(backup)
        for pending, destination in outputs:
            pending.replace(destination)
        if finish:
            finish()
    except BaseException:
        # Include Ctrl+C between renames, even if a rename just completed.
        for pending, destination in reversed(outputs):
            if not pending.exists() and destination.exists():
                destination.rename(pending)
        for backup, destination in reversed(previous):
            if backup.exists() or backup.is_symlink():
                backup.rename(destination)
        raise


def publish_package(staged, archive, output):
    """Prepare the checksum before replacing any previously published files."""
    checksum = archive.with_name(archive.name + ".sha256")
    with archive.open("r+b") as stream:
        os.fsync(stream.fileno())
    with checksum.open("xb") as stream:
        stream.write(f"{sha256(archive)}  {archive.name}\n".encode())
        stream.flush()
        os.fsync(stream.fileno())
    files = [(path, output / path.name) for path in (staged, archive, checksum)]
    replace_outputs(files)
    return output / archive.name


def install_desktop(staged, distribution, destination, finish=None):
    """Copy once to the install volume and promote the staged app by rename."""
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".geothite-", dir=destination.parent) as temporary:
        pending = Path(temporary) / destination.name
        shutil.copytree(staged, pending)
        preserve_portable_saves(destination)
        replace_outputs([(staged, distribution), (pending, destination)], finish)


def installed_path(host):
    if host == "macos":
        return Path.home() / "Applications/Geothite.app"
    return Path.home() / ".local/opt/geothite"


def launch(host):
    installed = installed_path(host)
    if not installed.exists():
        raise RuntimeError("No installed desktop copy. Run just desktop first.")
    if host == "macos":
        log = Path.home() / "Library/Logs/Geothite/game.log"
        log.parent.mkdir(parents=True, exist_ok=True)
        run("open", "--stdout", log, "--stderr", log, installed)
        print(f"Launch log: {log}")
    else:
        state = Path(os.environ.get("XDG_STATE_HOME", ""))
        log = (state if state.is_absolute() else Path.home() / ".local/state") / "geothite"
        log.mkdir(parents=True, exist_ok=True)
        with (log / "game.log").open("ab") as output:
            subprocess.Popen([str(installed / "Geothite")], cwd=installed, start_new_session=True,
                             stdin=subprocess.DEVNULL, stdout=output, stderr=subprocess.STDOUT)
        print(f"Launch log: {log / 'game.log'}")


def package_macos(app, version, identity, notary_profile, scratch):
    image_root = scratch / "image"
    image_root.mkdir()
    (image_root / "Applications").symlink_to("/Applications")
    (image_root / "README.txt").write_bytes(MAC_README.encode())
    name = f"Geothite-{version}-macos-{platform.machine()}.dmg"
    pending = scratch / name
    # Both folders are private to this invocation and on the same volume.
    image_app = app.rename(image_root / app.name)
    try:
        run("codesign", "--verify", "--deep", "--strict", image_app)
        run("hdiutil", "create", "-quiet", "-volname", "Geothite", "-srcfolder", image_root,
            "-format", "UDZO", "-ov", pending)
    finally:
        image_app.rename(app)
    if notary_profile:
        if identity == "-":
            raise RuntimeError("Notarization requires GEOTHITE_SIGN_IDENTITY (Developer ID Application).")
        run("codesign", "--sign", identity, "--timestamp", pending)
        run("xcrun", "notarytool", "submit", pending, "--keychain-profile", notary_profile, "--wait")
        run("xcrun", "stapler", "staple", pending)
        run("xcrun", "stapler", "validate", pending)
    run("hdiutil", "verify", "-quiet", pending)
    return pending


def main(argv=None, *, workspace=ROOT):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["build", "install", "package", "run", "check"])
    parser.add_argument("--pack", type=Path, default=ROOT / "content-packs/core-modular.crystalpack")
    parser.add_argument("--target-dir", type=Path, default=Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target/desktop-build")))
    parser.add_argument("--profile", choices=["dev", "wasm-dev", "release"], default=os.environ.get("GEOTHITE_DESKTOP_PROFILE", "release"))
    parser.add_argument("--jobs", default=os.environ.get("CARGO_BUILD_JOBS", "2"))
    parser.add_argument("--only-2d", action="store_true")
    parser.add_argument("--skip-build", action="store_true", help="Repackage the last successful build without invoking Cargo")
    parser.add_argument("--notarize", action="store_true", help="Use configured Developer ID and notarytool keychain profile")
    args = parser.parse_args(argv)
    if args.only_2d and (args.action != "package" or args.skip_build):
        parser.error("Use --only-2d with a fresh package build.")
    host = {"Darwin": "macos", "Linux": "linux"}.get(platform.system())
    if host is None:
        parser.error("On Windows use tools/build-desktop.ps1 (or just desktop).")
    if args.action == "run":
        launch(host)
        return
    pack = args.pack.resolve()
    if not pack.is_file() or pack.suffix != ".crystalpack":
        parser.error(f"Missing local content pack {pack}. Run just desktop-content first.")
    identity = os.environ.get("GEOTHITE_SIGN_IDENTITY", "-")
    notary_profile = os.environ.get("GEOTHITE_NOTARY_PROFILE") if args.notarize else None
    if host == "macos" and platform.machine() != "arm64":
        parser.error("Mac builds require Apple Silicon and native arm64 Python.")
    if args.notarize and (host != "macos" or not notary_profile or identity == "-"):
        parser.error("Set GEOTHITE_SIGN_IDENTITY and GEOTHITE_NOTARY_PROFILE on macOS before notarizing.")
    target = args.target_dir.resolve()
    binary_dir = target / ("debug" if args.profile == "dev" else args.profile)
    started = time.monotonic()
    if not args.skip_build and args.action != "check":
        build(target, args.profile, args.jobs, workspace, only_2d=args.only_2d)
    distribution = DIST / "2d" if args.only_2d else DIST
    distribution.mkdir(parents=True, exist_ok=True)
    art = None if args.only_2d else Path(os.environ.get("CRYSTAL_OPEN_MODEL_ROOT", ROOT / "assets/open-models")).resolve()
    with tempfile.TemporaryDirectory(prefix=".stage-", dir=distribution) as temporary:
        scratch = Path(temporary)
        validate(binary_dir, pack, art, scratch)
        if args.action in {"build", "check"}:
            print(f"Desktop build and content verified ({time.monotonic() - started:.1f}s).")
            return
        version = re.search(r'^version = "([^"]+)"', (ROOT / "crates/crystal-bevy/Cargo.toml").read_text(), re.M)[1]
        if host == "macos":
            staged, executable = stage_macos(scratch, binary_dir, pack, art, version, identity)
        else:
            staged, executable = stage_linux(scratch, binary_dir, pack, art)
        if args.action == "install" or host == "macos":
            check_installation(executable)
        if args.action == "install":
            installed = installed_path(host)

            def register_menu():
                run("sh", installed / "install-menu.sh")

            install_desktop(staged, DIST / staged.name, installed, register_menu if host == "linux" else None)
            print(f"Installed {installed}. Launch with just desktop-run.")
        else:
            label = version + "-2d" if args.only_2d else version
            if host == "macos":
                pending = package_macos(staged, label, identity, notary_profile, scratch)
            else:
                pending = package_linux(staged, label, scratch)
            archive = publish_package(staged, pending, distribution)
            print(f"Created {archive}\nChecksum: {archive}.sha256")
            if host == "macos":
                print("Open the DMG and drag Geothite.app to Applications.")
            else:
                print("Extract the archive, open the Geothite folder and run ./Geothite.")
            if host == "macos" and not notary_profile:
                print("Local package; not notarized. Use just desktop-release with Developer ID credentials for public distribution.")
    print(f"Finished in {time.monotonic() - started:.1f}s.")


if __name__ == "__main__":
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, OSError, EOFError, tarfile.TarError, zlib.error) as error:
        sys.exit(f"Desktop packaging failed: {error}")
