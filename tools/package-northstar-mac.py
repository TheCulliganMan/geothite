#!/usr/bin/env python3
"""Package the offline browser player and its universal macOS launcher."""
import argparse
from pathlib import Path
import plistlib
import shutil
import struct
import subprocess
import sys
import tempfile
import zipfile

import desktop


README = """North Star for Mac

Unzip the download and move North Star.app to Applications. Open it to
play offline in your default browser. The game is included. You need a
WebGL 2 browser on an Intel or Apple Silicon Mac running macOS 12 or newer.

Choose Continue at the title to resume. Save from the Start menu before
closing the game, then choose Quit in the North Star dialog. Reopen Game
opens another tab, so close the previous one first.

Saves belong to the browser profile on this Mac. Use Save games to make
a backup before changing browsers or clearing website data. This download
is separate from the hosted website and the native desktop edition.

This build is ad hoc signed and has not been notarized by Apple.
"""


def copy_player(site, player, pixels_only=False):
    """Include the game only. Never recurse into downloads or server data."""
    player.mkdir()
    for path in site.iterdir():
        if path.name.startswith("flygon") or path.is_symlink():
            continue
        if path.suffix in (".js", ".css", ".wasm") or path.name in (
            "renderer-bundles.json", "open-models.json", "open-people.json",
            "realtime-clock.browser.crystalpack",
        ):
            shutil.copyfile(path, player / path.name)
    # WebGL-only builds omit the optional renderer selection manifest.
    manifest = player / "renderer-bundles.json"
    if not manifest.exists():
        manifest.write_text("{}\n", encoding="ascii")
    for name in ("crystal-bevy.js", "crystal-bevy_bg.wasm", "crystal-audio.js",
                 "crystal-audio_bg.wasm", "open-models.json", "open-people.json",
                 "realtime-clock.browser.crystalpack", "renderer-bundles.json"):
        if not (player / name).stat().st_size:
            raise ValueError(f"Empty player resource: {name}")
    # The standalone template links to the public Pokédex. The homepage's
    # embedded player would instead send that shortcut to a missing iframe.
    if pixels_only:
        page = (site / "player.html").read_text(encoding="utf-8")
        if "data-pixels-only" not in page or 'data-view="tui"' in page:
            raise ValueError("Expected the staged 2D player")
        page = page.replace('href="/#pokedex"', 'href="https://geothite.ryanculligan.com/#pokedex"')
        (player / "index.html").write_text(page, encoding="utf-8")
        return
    shutil.copyfile(desktop.ROOT / "web-client/index.html", player / "index.html")
    (player / "tui").mkdir()
    for name in ("ascii-frame.js", "ascii-mount.js", "ASCII-LICENSE.txt", "bridge.js",
                 "browser.css", "browser.js", "geothite.js", "geothite_bg.wasm", "session.js"):
        shutil.copyfile(site / "tui" / name, player / "tui" / name)


def package(args, scratch):
    app = scratch / "North Star.app"
    contents = app / "Contents"
    resources = contents / "Resources"
    executable = contents / "MacOS/NorthStar"
    executable.parent.mkdir(parents=True)
    resources.mkdir()
    desktop.run(args.rcodesign, "macho-universal-create", "-o", executable,
                args.intel, args.arm)
    executable.chmod(0o755)
    metadata = desktop.plist("1.0")
    metadata.update(CFBundleName="North Star", CFBundleDisplayName="North Star",
                    CFBundleIdentifier="com.geothite.northstar.offline",
                    CFBundleExecutable=executable.name, LSUIElement=True)
    (contents / "Info.plist").write_bytes(plistlib.dumps(metadata))
    icon = scratch / "icon.png"
    desktop.icon(icon, 512)
    png = icon.read_bytes()
    (resources / "Geothite.icns").write_bytes(
        struct.pack(">4sI4sI", b"icns", len(png) + 16, b"ic09", len(png) + 8) + png)
    shutil.copyfile(desktop.ROOT / "LICENSE", resources / "LICENSE")
    copy_player(args.site, resources / "player", args.pixels_only)
    desktop.run(args.rcodesign, "sign", app)
    # rcodesign 0.29's verify expects a CMS certificate even for ad hoc
    # signatures. Check both slices and their bundle digests on cross builds.
    if sys.platform == "darwin":
        desktop.run("codesign", "--verify", "--strict", app)
    else:
        info = subprocess.check_output(
            [args.rcodesign, "print-signature-info", executable], text=True)
        for value in ("flags: CodeSignatureFlags(ADHOC)",
                      desktop.sha256(contents / "Info.plist"),
                      desktop.sha256(contents / "_CodeSignature/CodeResources")):
            if info.count(value) != 2:
                raise ValueError(f"Missing Mac signature or bundle digest: {value}")
    archive = scratch / "Geothite-macOS.zip"
    with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=3) as out:
        out.writestr("Read me.txt", README)
        for source in sorted(path for path in app.rglob("*") if path.is_file()):
            entry = zipfile.ZipInfo.from_file(source, source.relative_to(scratch).as_posix())
            entry.create_system = 3
            entry.external_attr = (0o100755 if source == executable else 0o100644) << 16
            entry.compress_type = zipfile.ZIP_DEFLATED
            with source.open("rb") as data, out.open(entry, "w") as target:
                shutil.copyfileobj(data, target)
    with zipfile.ZipFile(archive) as saved:
        if saved.testzip() is not None:
            raise ValueError("Invalid Mac ZIP")
        program = saved.getinfo(executable.relative_to(scratch).as_posix())
        if (program.external_attr >> 16) & 0o777 != 0o755:
            raise ValueError("Missing executable mode")
    checksum = archive.with_suffix(".zip.sha256")
    checksum.write_text(f"{desktop.sha256(archive)}  {archive.name}\n", encoding="ascii")
    desktop.replace_outputs([(path, args.output / path.name) for path in (archive, checksum)])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ("site", "intel", "arm", "output"):
        parser.add_argument(argument, type=Path)
    parser.add_argument("--rcodesign", default="rcodesign")
    parser.add_argument("--pixels-only", action="store_true")
    options = parser.parse_args()
    options.output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=options.output) as directory:
        package(options, Path(directory))
