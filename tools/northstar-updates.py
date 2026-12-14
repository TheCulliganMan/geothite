#!/usr/bin/env python3
"""Sign platform-specific Northstar updates. Keep the signing key outside Git."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

from desktop import sha256

PUBLIC = bytes.fromhex("930d10b22be07279833860323829f49ff79bd8100b18cc21f09197263a710ff7")
PACK = "core-modular.crystalpack"
# Save slots include this digest. Certify migration before changing the baseline.
SAVE_COMPATIBLE_PACK = "a38f549379599d5643bd42b76ccbd75a1a38ae95718fb8f50add96e63daeb234"
FILES = {
    "windows": ["Northstar.exe", PACK],
    "linux": ["Northstar", PACK],
    "macos": ["Northstar.app/Contents/" + path for path in [
        "MacOS/Northstar", "Resources/" + PACK, "Info.plist",
        "Resources/Geothite.icns", "_CodeSignature/CodeResources",
    ]],
}


def openssl(*args):
    return subprocess.check_output(["openssl", *args])


def publish(source, destination, key, version):
    if sha256(source / PACK) != SAVE_COMPATIBLE_PACK:
        raise ValueError("New save identity requires a verified migration before publishing")
    if len(str(version)) != 10 or version < 1:
        raise ValueError("Use the ten-digit NORTHSTAR_RELEASE compiled into the game")
    public = openssl("pkey", "-in", key, "-pubout", "-outform", "DER")
    if public[-32:] != PUBLIC:
        raise ValueError("Key does not match the installed Northstar clients")
    if sha256(source / PACK) != sha256(source / FILES["macos"][1]):
        raise ValueError("Mac and desktop game packs differ")
    app = source / "Northstar.app"
    actual = {str(p.relative_to(source).as_posix()) for p in app.rglob("*") if p.is_file()}
    if actual != set(FILES["macos"]):
        raise ValueError("Mac signature must cover exactly the shipped app resources")
    destination.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination) as tmp:
        body = Path(tmp) / "manifest"
        for platform, names in FILES.items():
            hashes = []
            for name in names:
                file = source / name
                if not file.is_file() or file.is_symlink() or not 0 < file.stat().st_size <= 512 << 20:
                    raise ValueError(f"Invalid release input: {name}")
                digest = sha256(file)
                blob = destination / digest
                if not blob.exists():
                    shutil.copyfile(file, blob)
                if sha256(blob) != digest:
                    raise ValueError(f"Update blob failed verification: {name}")
                hashes.append(digest)
            data = json.dumps(dict(version=version, platform=platform, files=hashes),
                              separators=(",", ":")).encode("ascii")
            body.write_bytes(data)
            signature = openssl("pkeyutl", "-sign", "-rawin", "-inkey", key, "-in", body)
            if len(signature) != 64:
                raise ValueError("Expected Ed25519 signature")
            body.write_bytes(signature + data)
            body.replace(destination / (platform + ".signed"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("key", type=Path)
    parser.add_argument("version", type=int)
    args = parser.parse_args()
    publish(args.source, args.destination, args.key, args.version)
