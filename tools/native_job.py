"""Build an offline Northstar desktop target and its signed-update entry point."""
import importlib.util
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import struct
import subprocess
import sys
import tempfile

from desktop import icon, plist, run, sha256

TOOLS = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("northstar_updates", TOOLS / "northstar-updates.py")
updates = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(updates)
DARWIN = ("aarch64-apple-darwin", "x86_64-apple-darwin")
LINUX = "x86_64-unknown-linux-gnu"
WINDOWS = "x86_64-pc-windows-msvc"
DMG = "Northstar-macOS.dmg"
SDK = "/opt/MacOSX15.5.sdk"


def environment(target, version):
    env = dict(os.environ, NORTHSTAR_RELEASE=str(version), CARGO_INCREMENTAL="0",
               CARGO_PROFILE_RELEASE_OPT_LEVEL="2", CARGO_PROFILE_RELEASE_LTO="false",
               CARGO_PROFILE_RELEASE_CODEGEN_UNITS="16", CARGO_BUILD_JOBS="2")
    if target in DARWIN:
        name = target.replace("-", "_")
        env.update(SDKROOT=SDK, COREAUDIO_SDK_PATH=SDK, MACOSX_DEPLOYMENT_TARGET="12.0",
                   LIBCLANG_PATH="/usr/lib/llvm-15/lib")
        env["CARGO_TARGET_" + name.upper() + "_LINKER"] = "rust-lld"
        env["CC_" + name] = "clang"
        env["CXX_" + name] = "clang++"
        env["AR_" + name] = "llvm-ar"
        env["RANLIB_" + name] = "llvm-ranlib"
        env["CFLAGS_" + name] = f"-isysroot {SDK}"
        env["BINDGEN_EXTRA_CLANG_ARGS_" + name] = f"--target={target} -isysroot {SDK}"
    return env


def compile_client(target, version, work):
    env = environment(target, version)
    disk = shutil.disk_usage(work)
    if disk.free < disk.total * 0.15:
        raise ValueError("Low free space on guest build volume")
    run("df", "-h", ".")
    run("cargo", "desktop", "--release", "--target", target, "--message-format", "short", env=env)
    directory = Path(env["CARGO_TARGET_DIR"]) / target
    binary = work / target
    (directory / "release/crystal-bevy").rename(binary)
    # All target-specific objects belong to this one offline job.
    shutil.rmtree(directory)
    return binary


def sign_app(app):
    run("rcodesign", "sign", app)
    run("llvm-lipo", app / "Contents/MacOS/Northstar", "-verify_arch", "arm64", "x86_64")


def create_launcher(out, platform, version, work):
    """Keep all pins inside the binary authenticated by the client's existing feed."""
    mac = platform == "macos"
    installer = out / updates.INSTALLERS[platform]
    names = updates.FILES[platform]
    hashes = {name.removeprefix("Northstar.app/"): sha256(out / name) for name in names}
    pins = dict(packageHash=sha256(installer), packageSize=installer.stat().st_size,
                releaseNumber=str(version), appHashes=hashes)
    dest = out / ("update" if mac else platform + "-update")
    dest.mkdir()
    if mac:
        shutil.copytree(out / "Northstar.app", dest / "Northstar.app",
                        ignore=shutil.ignore_patterns("Northstar", "_CodeSignature"))
        (dest / "pins.json").write_text(json.dumps(pins, indent=2))
    else:
        shutil.copyfile(out / updates.PACK, dest / updates.PACK)
    slices = []
    for target in {"macos": DARWIN, "linux": (LINUX,), "windows": (WINDOWS,)}[platform]:
        env = environment(target, version)
        env.update(NORTHSTAR_INSTALLER=installer.name, NORTHSTAR_INSTALLER_HASH=pins["packageHash"],
                   NORTHSTAR_INSTALLER_SIZE=str(pins["packageSize"]),
                   NORTHSTAR_FILE_HASHES="".join(f"{h}  {p}\n" for p, h in hashes.items()))
        executable = work / (target + "-launcher") if mac else dest / names[0]
        run("rustc", "--edition=2024", "--target", target, "-C", "strip=symbols", "-O",
            *(["-C", "linker=rust-lld"] if mac else []), TOOLS / "northstar-update.rs",
            "-o", executable, env=env)
        slices.append(executable)
    if mac:
        run("llvm-lipo", "-create", *slices, "-output", dest / names[0])
        (dest / names[0]).chmod(0o755)
        sign_app(dest / "Northstar.app")
        updates.verify_mac_update(out, version)
    else:
        updates.verify_launcher(out, version, platform)
        env = dict(os.environ, NORTHSTAR_OFFLINE_INSTALLER=str(installer), LOCALAPPDATA=str(work),
                   HOME=str(work), XDG_DATA_HOME=str(work / "data"))
        run(dest / names[0], "--check-installation", env=env)


def build_linux(out, pack, version, work):
    binary = compile_client(LINUX, version, work)
    binary.rename(out / "Northstar")
    shutil.copyfile(pack, out / updates.PACK)
    updates.check_client(out / "Northstar", "linux", version)
    shutil.copyfile("LICENSE", out / "LICENSE")
    icon(out / "geothite.png")
    inputs = ["Northstar", updates.PACK, "LICENSE", "geothite.png"]
    (out / "SHA256SUMS.txt").write_text("".join(f"{sha256(out / name)}  {name}\n" for name in inputs))
    run("bash", TOOLS / "northstar-installers.sh", out, out, version, "--linux-only")
    # The installer itself runs --check-installation and checks both markers.
    env = dict(os.environ, HOME=str(work), XDG_DATA_HOME=str(work / "install"))
    run("sh", out / updates.INSTALLERS["linux"], env=env)
    for name in inputs:
        if sha256(work / "install/northstar" / name) != sha256(out / name):
            raise ValueError(f"Linux installer changed {name}")
    (out / "geothite.png").unlink()
    (out / "LICENSE").unlink()
    if (out / "Northstar").stat().st_size > updates.LEGACY_LAUNCHER_THRESHOLD:
        create_launcher(out, "linux", version, work)


def write_icon(resources, work):
    # Standard PNG-backed ICNS entries, including the Retina representations.
    chunks = []
    for kind, size in (("icp4", 16), ("icp5", 32), ("ic07", 128), ("ic08", 256),
                       ("ic09", 512), ("ic10", 1024), ("ic11", 32), ("ic12", 64),
                       ("ic13", 256), ("ic14", 512)):
        png = work / f"{size}.png"
        if not png.exists():
            icon(png, size)
        data = png.read_bytes()
        chunks.append(struct.pack(">4sI", kind.encode(), 8 + len(data)) + data)
    body = b"".join(chunks)
    (resources / "Geothite.icns").write_bytes(struct.pack(">4sI", b"icns", 8 + len(body)) + body)


def unpack_package(package, work):
    entries = subprocess.check_output(["bsdtar", "-tf", package], text=True).splitlines()
    payload, = [name for name in entries if Path(name).name == "Payload"]
    expanded = work / "expanded"
    expanded.mkdir()
    with subprocess.Popen(["bsdtar", "-xOf", package, payload], stdout=subprocess.PIPE) as reader:
        run("bsdtar", "--no-same-owner", "-xf", "-", "-C", expanded, stdin=reader.stdout)
        if reader.wait():
            raise ValueError("Cannot read Mac package payload")
    app, = expanded.rglob("Northstar.app")
    return app


def create_dmg(app, out, work):
    dmg = out / DMG
    run("zapp", "dmg", "--no-config", "--app", app, "--title", "Northstar",
        "--icon", app / "Contents/Resources/Geothite.icns", "--out", dmg,
        env=dict(os.environ, GOMEMLIMIT="2500MiB"))
    with dmg.open("rb") as image:
        image.seek(-512, os.SEEK_END)
        if image.read(4) != b"koly":
            raise ValueError("Expected a UDIF Mac disk image")
    run("dmg2img", "-s", dmg, work / "disk.img")


def build_mac(out, pack, version, work):
    binaries = [compile_client(target, version, work) for target in DARWIN]
    app = out / "Northstar.app"
    executable = app / "Contents/MacOS/Northstar"
    resources = app / "Contents/Resources"
    executable.parent.mkdir(parents=True)
    resources.mkdir()
    run("llvm-lipo", "-create", *binaries, "-output", executable)
    executable.chmod(0o755)
    number = str(version)
    dotted = ".".join((number[:4], number[4:6], number[6:8], number[8:]))
    info = plist(dotted)
    info.update(CFBundleName="Northstar", CFBundleDisplayName="Northstar",
                CFBundleExecutable="Northstar", CFBundleIdentifier="com.geothite.northstar.offline")
    (app / "Contents/Info.plist").write_bytes(plistlib.dumps(info))
    shutil.copyfile(pack, resources / updates.PACK)
    write_icon(resources, work)
    sign_app(app)
    updates.check_client(executable, "macos", version)
    package = out / updates.INSTALLERS["macos"]
    run("zapp", "pkg", "--no-config", "--app", app, "--version", dotted,
        "--identifier", "com.ryanculligan.northstar", "--out", package)
    expanded = unpack_package(package, work)
    run("diff", "-qr", app, expanded)
    create_dmg(app, out, work)
    create_launcher(out, "macos", version, work)


def build(action, pack, out):
    job = json.loads(Path("job.json").read_bytes())
    version = job["version"]
    job["platform"] = action
    out.mkdir()
    with tempfile.TemporaryDirectory(dir=out.parent) as directory:
        work = Path(directory)
        if action == "dmg":
            package = out.parent / "installer.pkg"
            if sha256(package) != job["installer"]:
                raise ValueError("Installer differs from the authenticated Mac manifest")
            app = unpack_package(package, work)
            updates.check_client(app / "Contents/MacOS/Northstar", "macos", version)
            if sha256(app / "Contents/Resources" / updates.PACK) != job["raw"]:
                raise ValueError("Wrong pack inside Mac installer")
            create_dmg(app, out, work)
        else:
            pin = re.search(r'^channel\s*=\s*"([^"]+)"', Path("rust-toolchain.toml").read_text(), re.M)
            rust = subprocess.check_output(["rustc", "--version"], text=True).split()[1]
            if not pin or pin[1] != rust:
                raise ValueError(f"Guest Rust {rust} differs from the source toolchain. Update the builder.")
            if (version != updates.RELEASE["version"] or job["raw"] != updates.RELEASE["raw"]
                    or sha256(pack) != job["raw"] or updates.RELEASE["views"] != ["2d", "3d"]):
                raise ValueError("Wrong version, pack or views for this release")
            {"linux": build_linux, "macos": build_mac}[action](out, pack, version, work)
    names = [DMG] if action == "dmg" else [updates.INSTALLERS[action]]
    if action == "macos":
        names.append(DMG)
    (out / "SHA256SUMS.txt").write_text("".join(f"{sha256(out / name)}  {name}\n" for name in names))
    files = {p.relative_to(out).as_posix(): sha256(p) for p in out.rglob("*") if p.is_file()}
    (out / "receipt.json").write_text(json.dumps(dict(job=job, files=files), indent=2))


if __name__ == "__main__":
    build(sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3]))
