#!/usr/bin/env python3
"""Build a native universal Northstar app and flat Apple installer on macOS."""
import argparse
from pathlib import Path
import plistlib
import shutil
import tempfile

import desktop


def package(source, pack, out, version):
    app = out / "Northstar.app"
    contents = app / "Contents"
    resources = contents / "Resources"
    executable = contents / "MacOS/Northstar"
    executable.parent.mkdir(parents=True)
    resources.mkdir()
    desktop.run("lipo", "-create", source / "aarch64-apple-darwin",
                source / "x86_64-apple-darwin", "-output", executable)
    executable.chmod(0o755)
    metadata = desktop.plist(version)
    metadata.update(CFBundleName="Northstar", CFBundleDisplayName="Northstar",
                    CFBundleExecutable="Northstar", CFBundleIdentifier="com.geothite.northstar.offline")
    (contents / "Info.plist").write_bytes(plistlib.dumps(metadata))
    shutil.copyfile(pack, resources / "core-modular.crystalpack")
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        icons = work / "Northstar.iconset"
        icons.mkdir()
        for size in (16, 32, 128, 256, 512):
            for scale, suffix in [(1, ""), (2, "@2x")]:
                desktop.icon(icons / f"icon_{size}x{size}{suffix}.png", size * scale)
        desktop.run("iconutil", "-c", "icns", icons, "-o", resources / "Geothite.icns")
        desktop.run("codesign", "--force", "--sign", "-", app)
        desktop.run("codesign", "--verify", "--strict", app)
        desktop.run(executable, "--check-installation")
        root = work / "root"
        shutil.copytree(app, root / app.name)
        components = work / "components.plist"
        desktop.run("pkgbuild", "--analyze", "--root", root, components)
        desktop.run("plutil", "-replace", "0.BundleIsRelocatable", "-bool", "NO", components)
        desktop.run("plutil", "-replace", "0.BundleOverwriteAction", "-string", "upgrade", components)
        desktop.run("pkgbuild", "--root", root, "--component-plist", components,
                    "--install-location", "/Applications", "--ownership", "recommended",
                    "--identifier", "com.ryanculligan.northstar", "--version", version,
                    work / "component.pkg")
        desktop.run("productbuild", "--package", work / "component.pkg", out / "Northstar-macOS.pkg")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="Directory containing both native target binaries")
    parser.add_argument("pack", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("version")
    args = parser.parse_args()
    package(args.source.resolve(), args.pack.resolve(), args.output.resolve(), args.version)
