#!/usr/bin/env python3
"""Sign platform-specific Northstar updates. Keep the signing key outside Git."""
import argparse
import json
import mmap
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tempfile

from desktop import replace_outputs, sha256

PUBLIC = bytes.fromhex("930d10b22be07279833860323829f49ff79bd8100b18cc21f09197263a710ff7")
PACK = "core-modular.crystalpack"
UPDATE_FILE_LIMIT = 1 << 30
# Older installed clients download the launcher when the game exceeds this size.
LEGACY_LAUNCHER_THRESHOLD = 512 << 20
# The raw archive selects the desktop save slot. Only promote a release after
# checking the exact previous and new packs with the runtime migration test.
PLAN = json.loads(Path(__file__).with_name("northstar-release.json").read_text())
RELEASE = PLAN["desktop"]
SAVE_COMPATIBLE_PACK = RELEASE["raw"]
FILES = {
    "windows": ["Northstar.exe", PACK],
    "linux": ["Northstar", PACK],
    "macos": ["Northstar.app/Contents/" + path for path in [
        "MacOS/Northstar", "Resources/" + PACK, "Info.plist",
        "Resources/Geothite.icns", "_CodeSignature/CodeResources",
    ]],
}
INSTALLERS = {
    "linux": "Northstar-Linux-x86_64.run",
    "macos": "Northstar-macOS.pkg",
    "windows": "Northstar-Windows.exe",
}


def openssl(*args):
    executable = shutil.which("openssl")
    if not executable and os.name == "nt":
        executable = Path(os.environ["ProgramFiles"]) / "Git/usr/bin/openssl.exe"
    return subprocess.check_output([executable or "openssl", *args])


def read_manifest(data, platform):
    """Authenticate installer and file identities before retaining a platform."""
    if not 64 < len(data) <= 4096:
        raise ValueError(f"Invalid {platform} manifest length")
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        (root / "key").write_bytes(bytes.fromhex("302a300506032b6570032100") + PUBLIC)
        (root / "signature").write_bytes(data[:64])
        (root / "body").write_bytes(data[64:])
        openssl("pkeyutl", "-verify", "-rawin", "-pubin", "-keyform", "DER",
                "-inkey", root / "key", "-sigfile", root / "signature", "-in", root / "body")
    item = json.loads(data[64:])
    if (item.get("platform") != platform or type(item.get("version")) is not int
            or not 1_000_000_000 <= item["version"] < 10_000_000_000
            or not isinstance(item.get("files"), list) or len(item["files"]) != len(FILES[platform])
            or item.get("views") not in (None, ["2d", "3d"])
            or not all(isinstance(h, str) and re.fullmatch("[a-f0-9]{64}", h)
                       for h in [*item["files"], item.get("installer"), item.get("rendererSha256"),
                                 item.get("hosted")])):
        raise ValueError(f"Malformed {platform} release")
    return item


def mac_slices(data):
    """Read the two Mach-O ranges from lipo's big-endian universal header."""
    # FAT_MAGIC and FAT_MAGIC_64 use different widths for offsets and lengths.
    magic = int.from_bytes(data[:4], "big")
    count = int.from_bytes(data[4:8], "big")
    layout = {0xCAFEBABE: struct.Struct(">IIIII"), 0xCAFEBABF: struct.Struct(">IIQQII")}.get(magic)
    if not layout or count != 2 or len(data) < 8 + count * layout.size:
        raise ValueError("Expected a universal Northstar Mac executable")
    expected = {0x01000007, 0x0100000C}  # CPU_TYPE_X86_64 and CPU_TYPE_ARM64
    ranges = []
    for index in range(count):
        cpu, _, start, size, *_ = layout.unpack_from(data, 8 + index * layout.size)
        if cpu not in expected or size < 32 or start + size > len(data):
            raise ValueError("Expected native Intel and Apple Silicon Mac executables")
        # The inner 64-bit Mach-O header must name the advertised CPU and MH_EXECUTE.
        if struct.unpack_from("<II4xI", data, start) != (0xFEEDFACF, cpu, 2):
            raise ValueError("Mac executable slice does not match the universal header")
        expected.remove(cpu)
        ranges.append((start, start + size))
    ranges.sort()
    if ranges[0][0] < 8 + count * layout.size or ranges[0][1] > ranges[1][0]:
        raise ValueError("Invalid Mac executable boundaries")
    return ranges


def linux_executable(data):
    """Check ELF64 architecture and an entry point backed by executable bytes."""
    if len(data) < 64 or data[:7] != b"\x7fELF\2\1\1" or data[7] not in (0, 3):
        return False
    kind, machine, version, entry, offset = struct.unpack_from("<HHIQQ", data, 16)
    # Both fixed and PIE executables are valid on the Steam Deck.
    if kind not in (2, 3) or machine != 62 or version != 1 or not entry:
        return False
    size, count = struct.unpack_from("<HH", data, 54)
    if size != 56 or offset < 64 or offset + size * count > len(data):
        return False
    for index in range(count):
        segment, flags, start, address, _, length = struct.unpack_from("<IIQQQQ", data, offset + index * size)
        if segment == 1 and flags & 1 and address <= entry < address + length:  # PT_LOAD, PF_X
            return start + length <= len(data)
    return False


def windows_executable(data):
    offset = int.from_bytes(data[60:64], "little")
    return data[:2] == b"MZ" and data[offset:offset + 6] == b"PE\0\0\x64\x86"


def check_client(path, platform, version):
    """Validate the exact bytes to be signed without running foreign executables."""
    with path.open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
        ranges = [(0, len(data))]
        if platform == "linux" and not linux_executable(data):
            raise ValueError("Expected a native Linux x86-64 executable for Steam Deck")
        elif platform == "macos":
            ranges = mac_slices(data)
        elif platform == "windows" and not windows_executable(data):
            raise ValueError("Expected a native Windows x64 executable")
        marker = re.compile(rb"Northstar release: ([0-9]+)\n")
        for start, end in ranges:
            if set(marker.findall(data, start, end)) != {str(version).encode("ascii")}:
                raise ValueError(f"{platform} client must embed NORTHSTAR_RELEASE {version}")
            if data.find(b"Northstar views: 2D + 3D\n", start, end) < 0:
                raise ValueError(f"{platform} client must include both views and their artwork")


def stage_release(source, destination, staging, version, platforms=FILES):
    """Check all platforms and their content-addressed copies before signing any."""
    releases = {}
    blobs = {}
    for platform in platforms:
        names = FILES[platform]
        root = source
        if platform == "macos" and (source / "update").exists():
            root = source / "update"
            verify_mac_update(source, version)
        if platform in ("linux", "windows") and (source / (platform + "-update")).exists():
            root = source / (platform + "-update")
            verify_launcher(source, version, platform)
        hashes = []
        for name in names:
            file = root / name
            if not file.is_file() or file.is_symlink() or not 0 < file.stat().st_size <= UPDATE_FILE_LIMIT:
                raise ValueError(f"Invalid release input: {name}")
            digest = sha256(file)
            if digest not in blobs:
                blob = destination / digest
                if blob.is_symlink():
                    raise ValueError(f"Unexpected link for update blob: {name}")
                if not blob.exists():
                    blob = staging / digest
                    shutil.copyfile(file, blob)
                if not blob.is_file() or sha256(blob) != digest:
                    raise ValueError(f"Update blob failed verification: {name}")
                blobs[digest] = blob
            hashes.append(digest)
        if root == source:
            check_client(blobs[hashes[0]], platform, version)
        if hashes[1] != SAVE_COMPATIBLE_PACK:
            raise ValueError("New save identity requires a verified migration before publishing")
        releases[platform] = dict(version=version, platform=platform, files=hashes)
    return releases


def verify_mac_update(source, version):
    """Bind both launcher architectures to the checked universal app and PKG."""
    update = source / "update"
    pins = json.loads((update / "pins.json").read_text())
    package = source / INSTALLERS["macos"]
    names = FILES["macos"]
    check_client(source / names[0], "macos", version)
    hashes = {name.removeprefix("Northstar.app/"): sha256(source / name) for name in names}
    if pins != dict(packageHash=sha256(package), packageSize=package.stat().st_size,
                    appHashes=hashes, releaseNumber=str(version)):
        raise ValueError("Mac update does not match the packaged game")
    if sha256(source / names[1]) != SAVE_COMPATIBLE_PACK:
        raise ValueError("Wrong game pack inside Mac installer")
    actual = {p.relative_to(update).as_posix() for p in (update / "Northstar.app").rglob("*")
              if p.is_file() or p.is_symlink()}
    if actual != set(names):
        raise ValueError("Unexpected files in Mac update")
    with (update / names[0]).open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
        for start, end in mac_slices(data):
            for value in [pins["packageHash"], *hashes.values()]:
                if data.find(value.encode("ascii"), start, end) < 0:
                    raise ValueError("Mac launcher is missing a verified package or resource digest")


def verify_launcher(source, version, platform):
    """For oversized executables, bind the small launcher to the installer and game."""
    root = source / (platform + "-update")
    package = source / INSTALLERS[platform]
    name = FILES[platform][0]
    check_client(source / name, platform, version)
    launcher = (root / name).read_bytes()
    valid = {"linux": linux_executable, "windows": windows_executable}[platform]
    if not valid(launcher):
        raise ValueError(f"Expected a native {platform} update launcher")
    for file in (package, source / name, source / PACK):
        if sha256(file).encode("ascii") not in launcher:
            raise ValueError(f"{platform} launcher does not match the installer or game")


def publish(source, destination, key, version, installers, *, platforms=None, mac_only=False, plan=None):
    if mac_only:
        platforms = ["macos"]
    if platforms is None:
        platforms = list(INSTALLERS)
    if not platforms or len(set(platforms)) != len(platforms) or not set(platforms) <= INSTALLERS.keys():
        raise ValueError("Select each requested desktop platform once")
    release_plan = RELEASE if plan is None else plan["desktop"]
    renderer = (plan or PLAN)["rendererSha256"]
    if plan is not None and (release_plan["raw"] != SAVE_COMPATIBLE_PACK or
                             any(plan[k] != PLAN[k] for k in ("hosted", "raw", "content", "edition"))):
        raise ValueError("Native handoff cannot change the pack identity")
    if renderer != PLAN["rendererSha256"] and not (
            set(platforms) == set(INSTALLERS) and re.fullmatch("[a-f0-9]{64}", renderer)
            and plan["version"] == version > plan["previousVersion"] == PLAN["version"]):
        raise ValueError("A new renderer requires a complete matched web and desktop release")
    if not 1_000_000_000 <= version < 10_000_000_000:
        raise ValueError("Use the ten-digit NORTHSTAR_RELEASE compiled into the game")
    if version != release_plan["version"] or version <= release_plan["previousVersion"]:
        raise ValueError("NORTHSTAR_RELEASE must match the new release and advance the previous version")
    if release_plan.get("views") != ["2d", "3d"]:
        raise ValueError('Set desktop.views to ["2d", "3d"] in the new Northstar release plan before signing')
    public = openssl("pkey", "-in", key, "-pubout", "-outform", "DER")
    if public[-32:] != PUBLIC:
        raise ValueError("Key does not match the installed Northstar clients")
    app = source / "Northstar.app"
    actual = {p.relative_to(source).as_posix() for p in app.rglob("*") if p.is_file() or p.is_symlink()}
    if "macos" in platforms and actual != set(FILES["macos"]):
        raise ValueError("Mac signature must cover exactly the shipped app resources")
    # Bind the exact installer downloads to the same release as automatic
    # updates. Existing clients ignore the extra signed JSON field.
    sums = (installers / "SHA256SUMS.txt").read_text().splitlines()
    hashes = {}
    for platform in platforms:
        name = INSTALLERS[platform]
        file = installers / name
        limit = 3 << 30
        if file.is_symlink() or not file.is_file() or not 0 < file.stat().st_size <= limit:
            raise ValueError(f"Invalid installer: {name}")
        hashes[platform] = sha256(file)
        if sums.count(f"{hashes[platform]}  {name}") != 1:
            raise ValueError(f"Installer checksum mismatch: {name}")
    if len(sums) != len(platforms) or ("macos" in hashes and hashes["macos"] != sha256(source / INSTALLERS["macos"])):
        raise ValueError("Unmatched installer set")
    for platform in ("linux", "windows"):
        if (platform in hashes and (source / (platform + "-update")).exists()
                and hashes[platform] != sha256(source / INSTALLERS[platform])):
            raise ValueError(f"{platform} launcher installer mismatch")
    destination.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination) as tmp:
        staging = Path(tmp)
        releases = stage_release(source, destination, staging, version, platforms)
        outputs = [(blob, destination / blob.name) for blob in staging.iterdir()]
        for platform, release in releases.items():
            # Older clients ignore the website fields. Production staging requires
            # them on every platform before it can promote the browser bundle.
            release["rendererSha256"] = renderer
            release["views"] = release_plan["views"]
            release["hosted"] = PLAN["hosted"]
            release["installer"] = hashes[platform]
            body = staging / (platform + ".signed")
            target = destination / body.name
            if target.is_symlink() or (target.exists() and not target.is_file()):
                raise ValueError(f"Invalid manifest destination: {target}")
            data = json.dumps(release, separators=(",", ":")).encode("ascii")
            body.write_bytes(data)
            signature = openssl("pkeyutl", "-sign", "-rawin", "-inkey", key, "-in", body)
            if len(signature) != 64:
                raise ValueError("Expected Ed25519 signature")
            body.write_bytes(signature + data)
            outputs.append((body, target))
        replace_outputs(outputs)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("key", type=Path)
    parser.add_argument("version", type=int)
    parser.add_argument("--installers", required=True, type=Path)
    selection = parser.add_mutually_exclusive_group()
    selection.add_argument("--mac-only", action="store_true", help="Sign only the Mac installer and update")
    selection.add_argument("--platform", choices=INSTALLERS, action="append", help="Repeat for a subset of platforms")
    args = parser.parse_args()
    publish(args.source, args.destination, args.key, args.version, args.installers,
            platforms=args.platform, mac_only=args.mac_only)
