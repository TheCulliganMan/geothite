#!/usr/bin/env python3
"""Drive the private builders from a local checkout without a remote Git service."""
import argparse
from contextlib import contextmanager
from copy import deepcopy
from datetime import datetime, timezone
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tarfile
import tempfile

from desktop import replace_outputs, sha256, windows_icon
from native_job import DMG, create_launcher, updates

ROOT = Path(__file__).resolve().parent.parent
TOOLS = ROOT / "tools"
BUILDER = ROOT / "docker/native-release"
CONFIG = ROOT / ".local/native-release.json"
OUTPUT = ROOT / "target/native-release"
IMAGE_FILES = ("Dockerfile", "guest.sh", "run.sh", "sdk.py")
JOB_FILES = ("desktop.py", "northstar-installers.sh", "northstar-updates.py",
             "native_job.py", "northstar-update.rs", "northstar-windows.nsi")
SOURCE = ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "LICENSE", ".cargo/config.toml",
          "crates", "modpacks", "art/battles/arena-palettes.json", "assets/terrain",
          "assets/open-models/interiors", "assets/open-models/people/kenney",
          "assets/open-models/people/npc-textures", "planning/minnesota")


def config():
    options = json.loads(CONFIG.read_bytes()) if CONFIG.exists() else {}
    for key in ("server", "host_key_alias", "expected_host", "root", "pack", "signing_key"):
        if "NORTHSTAR_" + key.upper() in os.environ:
            options[key] = os.environ["NORTHSTAR_" + key.upper()]
    return options


def builder_context():
    # An explicit allowlist also keeps locally ignored files out of BuildKit.
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w") as archive:
        for name in IMAGE_FILES:
            data = (BUILDER / name).read_bytes().replace(b"\r\n", b"\n")
            info = tarfile.TarInfo(name)
            info.size = len(data)
            archive.addfile(info, io.BytesIO(data))
    return buffer.getvalue()


def host_command(opts, action, *args):
    host = opts.get("server")
    if not host and platform.system() != "Linux":
        raise ValueError("Configure NORTHSTAR_SERVER for an x86-64 Linux Docker host")
    script = (TOOLS / "native-host.sh").read_text(encoding="utf-8")
    command = ["bash", "-c", script, "native-host", action,
               opts.get("root", ""), opts.get("expected_host", ""),
               hashlib.sha256(builder_context()).hexdigest(), *args]
    if not host:
        return command
    ssh = ["ssh", "-T", "-o", "StrictHostKeyChecking=yes", "-o", "BatchMode=yes",
           "-o", "ConnectTimeout=8", "-o", "ServerAliveInterval=30", "-o", "ForwardAgent=no"]
    if opts.get("host_key_alias"):
        ssh.extend(["-o", "HostKeyAlias=" + opts["host_key_alias"]])
    return [*ssh, "--", host, shlex.join(command)]


def add_bytes(archive, name, data):
    info = tarfile.TarInfo(name)
    info.size = len(data)
    archive.addfile(info, io.BytesIO(data))


def digest(data):
    return hashlib.sha256(data).hexdigest()


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, env=dict(os.environ, GIT_NO_LAZY_FETCH="1"),
                                   text=True).strip()


def game_source(archive, commit):
    """Export committed game inputs. Never ask an LFS server to resolve a pointer."""
    lfs_objects = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir")) / "lfs/objects"
    env = dict(os.environ, GIT_LFS_SKIP_SMUDGE="1", GIT_NO_LAZY_FETCH="1")
    cmd = ["git", "-c", "core.autocrlf=false", "-c", "core.eol=lf",
           "-c", "filter.lfs.process=", "-c", "filter.lfs.smudge=", "-c", "filter.lfs.required=false",
           "archive", "--format=tar", commit, "--", *SOURCE]
    with subprocess.Popen(cmd, cwd=ROOT, env=env, stdout=subprocess.PIPE) as process:
        try:
            with tarfile.open(fileobj=process.stdout, mode="r|", bufsize=1024 * 1024) as source:
                for entry in source:
                    name = entry.name
                    if entry.isdir():
                        continue
                    if name.startswith("planning/") and not (
                        name.endswith((".json", ".txt", ".pal", "/panels.generated.rs"))
                        or (name.startswith("planning/minnesota/regions/arrowhead/") and name.endswith(".rs"))
                        or (name.startswith("planning/minnesota/pokemon/overworld/") and name.endswith(".png"))
                    ):
                        continue
                    if name.startswith("assets/open-models/") and not name.endswith((".png", ".glb", ".mesh.json")):
                        continue
                    if (not entry.isfile() or "target" in Path(name).parts or ".crystalpack" in name
                            or ".crystalsave" in name or name.endswith((".gb", ".gbc"))):
                        raise ValueError(f"Unexpected native source input {name}")
                    stream = source.extractfile(entry)
                    if name == "Cargo.lock":
                        lock = stream.read()
                        if re.search(rb'^source\s*=\s*"git\+', lock, re.M):
                            raise ValueError("Native releases need registry or local dependencies, not a Git fetch")
                        stream = io.BytesIO(lock)
                    if name.startswith("assets/open-models/") and entry.size < 1024:
                        blob = stream.read()
                        match = re.search(rb"^oid sha256:([0-9a-f]{64})\nsize (\d+)$", blob, re.M)
                        if match:
                            oid = match[1].decode()
                            paths = (ROOT / name, lfs_objects / oid[:2] / oid[2:4] / oid)
                            path = next((p for p in paths if not p.is_symlink() and p.is_file()
                                         and p.stat().st_size == int(match[2]) and sha256(p) == oid), None)
                            if not path:
                                raise ValueError(f"Missing or changed local LFS artwork for {commit}: {name}")
                            item = tarfile.TarInfo("source/" + name)
                            item.size = int(match[2])
                            with path.open("rb") as asset:
                                archive.addfile(item, asset)
                            continue
                        if blob.startswith(b"version https://git-lfs"):
                            raise ValueError(f"Malformed LFS pointer for {name}")
                        stream = io.BytesIO(blob)
                    item = tarfile.TarInfo("source/" + name)
                    item.mode, item.size = entry.mode, entry.size
                    archive.addfile(item, stream)
            # The archive reader can stop before Git writes its final padding.
            while process.stdout.read(65536):
                pass
        finally:
            process.stdout.close()
        if process.wait():
            raise ValueError("Failed to read local Git objects for the release")


def read_current(opts):
    """Read only the three small signed manifests and public checksum list."""
    if not opts.get("root"):
        return {}
    data = subprocess.check_output(host_command(opts, "current"))
    live = {}
    with tarfile.open(fileobj=io.BytesIO(data)) as archive:
        sums = archive.extractfile("SHA256SUMS.txt").read().decode().splitlines()
        for platform, name in updates.INSTALLERS.items():
            raw = archive.extractfile(f"updates/{platform}.signed").read()
            item = updates.read_manifest(raw, platform)
            if sums.count(item["installer"] + "  " + name) != 1:
                raise ValueError(f"Unmatched live installer for {platform}")
            live[platform] = dict(item, manifestSha256=digest(raw))
    return live


def release_plan(live, version=None):
    plan = deepcopy(updates.PLAN)
    desktop = plan["desktop"]
    if desktop["views"] != ["2d", "3d"] or desktop["raw"] != plan["raw"]:
        raise ValueError("The desktop plan must select both views and the same source pack")
    if live:
        if any(m["files"][1] != desktop["raw"] or m["hosted"] != plan["hosted"] for m in live.values()):
            raise ValueError("A new pack requires a verified save migration and matched site release")
        latest = max(item["version"] for item in live.values())
        next_version = max(latest + 1, int(datetime.now(timezone.utc).strftime("%Y%m%d01")))
        if version is None:
            version = desktop["version"] if desktop["version"] > latest else next_version
        if version <= latest or version < desktop["version"]:
            raise ValueError("The candidate was superseded by a newer release")
        desktop.update(version=version, previousVersion=latest, previousPack=desktop["raw"])
        desktop.pop("retained", None)
        desktop.pop("checksums", None)
    if not 1_000_000_000 <= desktop["previousVersion"] < desktop["version"] < 10_000_000_000:
        raise ValueError("Invalid desktop release version")
    return plan


def job_inputs(plan, live, action):
    if action == "dmg":
        if not live:
            raise ValueError("Set NORTHSTAR_ROOT to the directory containing the live releases")
        mac = live["macos"]
        return dict(platform=action, version=mac["version"], raw=mac["files"][1], installer=mac["installer"])
    commit, tree = git("log", "-1", "--format=%H %T").split()
    return dict(source_commit=commit, source_tree=tree, raw=plan["desktop"]["raw"],
                version=plan["desktop"]["version"], builder=digest(builder_context()),
                tools={name: digest((TOOLS / name).read_bytes().replace(b"\r\n", b"\n")) for name in JOB_FILES},
                plan=digest(json.dumps(plan, sort_keys=True).encode()),
                parent={p: m["manifestSha256"] for p, m in live.items()})


def local_pack(opts, expected):
    if opts.get("pack"):
        source = Path(opts["pack"]).expanduser()
    else:
        source = ROOT / "content-packs" / (updates.PLAN["edition"] + ".crystalpack")
    if source.is_symlink() or not source.is_file() or sha256(source) != expected:
        raise ValueError(f"Set NORTHSTAR_PACK to the external raw pack with SHA-256 {expected}")
    return source


def transfer(opts, job, plan, work):
    payload = work / "request.tar.gz"
    with tarfile.open(payload, "w:gz", compresslevel=1) as archive:
        if "source_commit" in job:
            print(f'Building local commit {job["source_commit"]} as {job["version"]}. '
                  "Uncommitted game edits are excluded.", flush=True)
            if opts.get("pack") or not opts.get("root"):
                archive.add(local_pack(opts, job["raw"]), updates.PACK, recursive=False)
            game_source(archive, job["source_commit"])
        for name in JOB_FILES:
            data = (TOOLS / name).read_bytes().replace(b"\r\n", b"\n")
            if "tools" in job and job["tools"][name] != digest(data):
                raise ValueError(f"Packaging tool changed during source export: {name}")
            add_bytes(archive, "source/tools/" + name, data)
        add_bytes(archive, "source/tools/northstar-release.json", json.dumps(plan).encode())
        add_bytes(archive, "source/job.json", json.dumps(job).encode())
    return payload


def output_files(action, oversized=False):
    names = {"receipt.json", "SHA256SUMS.txt"}
    if action == "dmg":
        return names | {DMG}
    names.add(updates.INSTALLERS[action])
    names.update(updates.FILES[action])
    if action == "macos":
        names.update("update/" + name for name in updates.FILES[action])
        names.update([DMG, "update/pins.json"])
    elif oversized:
        names.update("linux-update/" + name for name in updates.FILES[action])
    return names


def verify_output(root, job, *, pkg_only=False):
    action = job["platform"]
    files = output_files(action, (root / "linux-update").exists())
    if pkg_only and action == "macos":
        files.remove(DMG)
    actual = {p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file() or p.is_symlink()}
    if actual != files or any((root / name).is_symlink() for name in actual):
        raise ValueError(f"Unexpected files for {action}: {sorted(actual ^ files)}")
    receipt = json.loads((root / "receipt.json").read_bytes())
    if receipt["job"] != job or set(receipt["files"]) != files - {"receipt.json"}:
        raise ValueError(f"Stale or incomplete {action} release receipt")
    for name, expected in receipt["files"].items():
        if sha256(root / name) != expected:
            raise ValueError(f"Transfer checksum failed for {name}")
    installers = [] if action == "dmg" else [updates.INSTALLERS[action]]
    if action == "dmg" or (action == "macos" and not pkg_only):
        installers.append(DMG)
    expected = [receipt["files"][name] + "  " + name for name in installers]
    if (root / "SHA256SUMS.txt").read_text().splitlines() != expected:
        raise ValueError(f"Incorrect {action} installer checksum list")
    if action == "macos":
        updates.verify_mac_update(root, job["version"])
    if action == "linux":
        updates.check_client(root / "Northstar", action, job["version"])
        if sha256(root / updates.PACK) != job["raw"]:
            raise ValueError("Wrong Linux pack")
        if (root / "linux-update").exists():
            updates.verify_launcher(root, job["version"], action)


def build(opts, job, payload, destination):
    action = job["platform"]
    extra = [job["installer"]] if action == "dmg" else []
    if action != "dmg" and opts.get("root") and not opts.get("pack"):
        extra = [job["raw"]]
    command = host_command(opts, action, *extra)
    destination.mkdir()
    print(f"Starting {action} on the server with {payload.stat().st_size / (1 << 20):.1f} MiB of inputs.",
          flush=True)
    allowed = output_files(action, True)
    with payload.open("rb") as stream, tempfile.TemporaryFile(dir=destination.parent) as result:
        subprocess.run(command, stdin=stream, stdout=result, check=True)
        result.seek(0)
        with tarfile.open(fileobj=result, mode="r|", bufsize=1024 * 1024) as archive:
            for item in archive:
                if item.isdir():
                    continue
                name = item.name.removeprefix("./")
                if name not in allowed or not item.isfile() or not 0 < item.size <= 4 << 30:
                    raise ValueError(f"Unexpected job result {name}")
                path = destination / name
                path.parent.mkdir(parents=True, exist_ok=True)
                with path.open("xb") as output:
                    shutil.copyfileobj(archive.extractfile(item), output, 1024 * 1024)
                if item.mode & 0o111:
                    path.chmod(0o755)
    print(f"Checking the {action} files against the build receipt.", flush=True)
    verify_output(destination, job)


def package_windows(source, executable, version):
    """Pair the local Windows build with the already verified Linux pack."""
    if os.name != "nt" or executable.is_symlink() or not executable.is_file():
        raise ValueError("Use the Windows signing PC and the local cargo desktop executable")
    compiler = os.environ.get("MAKENSIS") or shutil.which("makensis")
    if not compiler:
        raise ValueError("Set MAKENSIS to the path of the NSIS compiler")
    game = source / "Northstar.exe"
    shutil.copyfile(executable, game)
    updates.check_client(game, "windows", version)
    files = source / "Geothite"
    files.mkdir()
    os.link(game, files / game.name)
    os.link(source / updates.PACK, files / updates.PACK)
    shutil.copyfile(ROOT / "LICENSE", files / "LICENSE")
    windows_icon(files / "geothite.ico")
    script = "northstar-windows.nsi"
    shutil.copyfile(TOOLS / script, source / script)
    subprocess.run([compiler, "/V2", f"/DVERSION={version}", script], cwd=source, check=True)
    # Use a short temporary profile for the legacy NSIS path length limit.
    with tempfile.TemporaryDirectory() as temp:
        if game.stat().st_size > updates.LEGACY_LAUNCHER_THRESHOLD:
            create_launcher(source, "windows", version, Path(temp))
        else:
            subprocess.run([game, "--check-installation"], env=dict(os.environ, LOCALAPPDATA=temp),
                           check=True)


def stage(opts, live, platforms, work, windows_exe, renderer, *, pkg_only=False):
    if not live:
        raise ValueError("Staging requires the active release directory on the server")
    key = Path(os.environ.get("SIGNING_KEY") or opts.get("signing_key", "~/.northstar-signing/updates.pem"))
    key = key.expanduser().resolve()
    if not key.is_file() or key.is_relative_to(ROOT) or not opts.get("server"):
        raise ValueError("Run staging on the signing PC with SIGNING_KEY outside the checkout")
    first = json.loads((OUTPUT / platforms[0] / "receipt.json").read_bytes())
    version = first["job"]["version"]
    plan = release_plan(live, version)
    job = job_inputs(plan, live, "stage")
    source = work / "source"
    source.mkdir()
    pending = work / "candidate"
    downloads = pending / "downloads"
    downloads.mkdir(parents=True)
    hashes = {p: item["installer"] for p, item in live.items()}
    kept = {}
    for platform, name in updates.INSTALLERS.items():
        if platform not in platforms:
            item = live[platform]
            kept[platform] = {k: item[k] for k in ("version", "manifestSha256", "rendererSha256", "views")
                              if k in item}
            continue
        if platform == "windows":
            package_windows(source, windows_exe, version)
            job["windowsSha256"] = sha256(source / "Northstar.exe")
        else:
            root = OUTPUT / platform
            verify_output(root, dict(job, platform=platform), pkg_only=pkg_only)
            # Same-filesystem links are private and only live through signing.
            for file in root.iterdir():
                if file.name in ("receipt.json", "SHA256SUMS.txt", DMG):
                    continue
                if file.is_dir():
                    shutil.copytree(file, source / file.name, copy_function=os.link)
                else:
                    os.link(file, source / file.name)
        os.link(source / name, downloads / name)
        hashes[platform] = sha256(downloads / name)
    if renderer:
        # The content-addressed web filename becomes available after compilation.
        # Leave the original job plan digest intact for both guest receipts.
        if version <= plan["version"]:
            raise ValueError("The new web version must advance the published browser release")
        plan.update(previousVersion=plan["version"], version=version, rendererSha256=renderer)
        job["rendererSha256"] = renderer
    sums = downloads / "SHA256SUMS.txt"
    lines = {p: f"{hashes[p]}  {n}\n" for p, n in updates.INSTALLERS.items()}
    sums.write_bytes("".join(lines[p] for p in platforms).encode())
    updates.publish(source, downloads / "updates", key, version, downloads, platforms=platforms, plan=plan)
    sums.write_bytes("".join(lines.values()).encode())
    plan["desktop"].update(checksums=sha256(sums), retained=kept)
    (pending / "northstar-release.json").write_bytes((json.dumps(plan, indent=2) + "\n").encode())
    (pending / "source.json").write_text(json.dumps(dict(job, platforms=platforms), indent=2) + "\n")
    # The server has the same pinned pack. Send only changed installer and feed bytes.
    (downloads / "updates" / job["raw"]).unlink()
    with tempfile.TemporaryFile(dir=work) as stream:
        with tarfile.open(fileobj=stream, mode="w") as archive:
            archive.add(pending, "candidate")
            for name in ("desktop.py", "native_stage.py", "northstar-updates.py"):
                archive.add(TOOLS / name, name)
        stream.seek(0)
        subprocess.run(host_command(opts, "stage"), stdin=stream, check=True)
    print(f"Private native candidate {version} staged. Public downloads are unchanged.")


@contextmanager
def workspace(action):
    if OUTPUT.is_symlink():
        raise ValueError("Refusing to write through a native-release symlink")
    OUTPUT.mkdir(parents=True, exist_ok=True)
    disk = shutil.disk_usage(OUTPUT)
    reserve = max(disk.total * 0.15, 100 << 30 if disk.total >= 500 << 30 else 0)
    required = {"dmg": 3, "stage": 12, "linux": 12, "macos": 20, "both": 24}[action]
    if disk.free < reserve + (required << 30):
        raise ValueError(f"Need {required} GiB above the free-space reserve on {OUTPUT.anchor}")
    lock = OUTPUT / ".lock"
    try:
        handle = lock.open("x")
    except FileExistsError:
        raise ValueError(f"Another native release owns {lock}") from None
    try:
        with tempfile.TemporaryDirectory(dir=OUTPUT) as tmp:
            yield Path(tmp)
    finally:
        handle.close()
        lock.unlink()


def run_release(opts, args):
    with workspace(args.action) as work:
        live = read_current(opts)
        selection = args.selection or args.action
        platforms = {"both": ["linux", "macos"], "all": list(updates.INSTALLERS)}.get(selection, [selection])
        if args.action == "stage":
            stage(opts, live, platforms, work, args.windows_exe, args.renderer_sha256)
            return
        plan = release_plan(live) if args.action != "dmg" else updates.PLAN
        job = job_inputs(plan, live, args.action)
        payload = transfer(opts, job, plan, work)
        outputs = []
        for name in platforms:
            destination = OUTPUT / name
            if destination.is_symlink() or (destination.exists() and not (destination / "receipt.json").is_file()):
                raise ValueError(f"Refusing to replace unmanaged output {destination}")
            build(opts, dict(job, platform=name), payload, work / name)
            outputs.append((work / name, destination))
        replace_outputs(outputs)
        for _, destination in outputs:
            print(destination)
            print((destination / "SHA256SUMS.txt").read_text().strip())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["setup", "linux", "macos", "both", "dmg", "stage"])
    parser.add_argument("selection", nargs="?", choices=["linux", "macos", "both", "all"])
    parser.add_argument("--windows-exe", type=Path, help="Local cargo desktop executable for stage all")
    parser.add_argument("--renderer-sha256", help="Classic web bundle digest for a complete release")
    args = parser.parse_args()
    if (args.action == "stage") != bool(args.selection):
        parser.error("Only stage takes a platform (linux, macos, both or all)")
    if (args.selection == "all") != bool(args.windows_exe):
        parser.error("Only stage all requires --windows-exe")
    if args.renderer_sha256 is not None and (
            args.selection != "all" or not re.fullmatch("[a-f0-9]{64}", args.renderer_sha256)):
        parser.error("--renderer-sha256 requires stage all and a lowercase SHA-256 digest")
    opts = config()
    if args.action == "setup":
        subprocess.run(host_command(opts, "setup"), input=builder_context(), check=True)
        return
    run_release(opts, args)


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(f"Native release command {error.cmd[0]} failed ({error.returncode})")
    except (ValueError, OSError, tarfile.TarError) as error:
        sys.exit(str(error))
