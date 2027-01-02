"""Materialize the selected working files only for the lifetime of a queued build."""

from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import time

from build_state import InputsChanged, ROOT, STATE, lock, read_json, write_json


# Select the workspace, including build.rs inputs outside crates/. Runtime model
# files are read from the checkout by native clients. Only the bundlers need them here.
INPUTS = [
    ".cargo/config.toml", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml",
    "crates", "planning/minnesota", "modpacks", "assets/terrain",
    "art/battles/arena-palettes.json", "pret-source.lock.json",
    "tools/build-crystalpack.ps1", "tools/build-crystalpack.sh",
    "tools/build_inputs.py", "tools/build_queue.py", "tools/build_state.py", "tools/iterate.py",
    "tools/web_build.py", "tools/northstar-release.json",
]
PACKS = ("core-modular.crystalpack", "core-modular.browser.crystalpack", "text-tui.crystalpack")


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def paths(component):
    roots = INPUTS.copy()
    if component in ("web-voxel", "web-browser"):
        roots.append("assets/open-models")
    if component == "pack":
        roots += ["web-client/pokedex", "audio"]
    raw = subprocess.check_output(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", *roots],
        cwd=ROOT,
    )
    for entry in sorted(set(raw.split(b"\0")) - {b""}):
        name = entry.decode("utf-8")
        # Classic packages never link the voxel crate. Keep its manifest
        # and target roots for Cargo without hashing or copying its models.
        if component == "desktop-2d" and name.startswith("crates/crystal-voxel-view/models/"):
            continue
        if name.startswith("planning/") and name.endswith((".md", ".py", ".patch")):
            continue
        # Small library requests should never wait for unrelated map or Bevy
        # edits. Preserve workspace manifests and auto-discovered target roots.
        if component in ("audio", "web-audio", "core", "net"):
            if name.startswith("planning/") and not name.endswith(".rs"):
                continue
            if name.startswith("crates/") and name.count("/") >= 2:
                _, crate, relative = name.split("/", 2)
                if (crate not in {"crystal-audio", "crystal-core", "crystal-net"}
                        and relative not in {"Cargo.toml", "src/main.rs", "src/lib.rs", "build.rs"}
                        and not relative.startswith(("src/bin/", "examples/", "tests/", "benches/"))):
                    continue
        source = ROOT / name
        if source.is_symlink():
            raise ValueError(f"Build inputs must be regular files: {name}")
        if source.is_file():  # A tracked file can have a pending deletion.
            yield name


def identify(component, settings):
    try:
        files = {name: sha256(ROOT / name) for name in paths(component)}
    except FileNotFoundError as error:
        if error.filename == "git":
            raise
        raise InputsChanged from error
    key = hashlib.sha256(json.dumps([component, settings, files], sort_keys=True).encode())
    return files, key.hexdigest()


def space(directory):
    usage = shutil.disk_usage(directory)
    if usage.free < usage.total * 0.15 or (usage.total >= 500 * 2**30 and usage.free < 100 * 2**30):
        raise RuntimeError(f"Insufficient build space at {directory} ({usage.free / 2**30:.1f} GiB free)")


def managed_root():
    """Use a short stable path. Never adopt an existing directory for cleanup."""
    config = read_json(ROOT / ".local/build-config.json", {})
    base = Path(config.get("directory", ROOT / "target"))
    if not base.is_absolute():
        raise ValueError("Build directory must be absolute")
    directory = base.resolve() / "geothite-builds"
    if directory.is_relative_to(ROOT) and not directory.is_relative_to(ROOT / "target"):
        raise ValueError("Managed caches inside the checkout must be under target/")
    if config.get("native_cache") and Path(config["native_cache"]).resolve().is_relative_to(directory):
        raise ValueError("An adopted native cache must be outside the managed directory")
    marker = directory / "owner.json"
    with lock("state"):
        if not directory.exists():
            directory.mkdir(parents=True)
            write_json(marker, {"checkout": str(ROOT)})
        if directory.resolve() != directory or read_json(marker) != {"checkout": str(ROOT)}:
            raise ValueError(f"Unmanaged build directory: {directory}")
    return directory


def cache_path(directory, lane):
    # An explicitly adopted native Cargo cache may also contain review work.
    # It is never a cleanup target, even if it is inside target/.
    config = read_json(ROOT / ".local/build-config.json", {})
    if lane == "native" and config.get("native_cache"):
        cache = Path(config["native_cache"])
        if not cache.is_absolute() or not (cache / ".rustc_info.json").is_file():
            raise ValueError(f"Expected an existing absolute Cargo cache at {cache}")
        return cache.resolve()
    return directory / "cargo" / lane


def remove_owned(directory, name):
    path = directory / name
    if path.parent != directory or path.resolve() != path or path.is_symlink():
        raise ValueError(f"Unsafe build cleanup path: {path}")
    if path.exists():
        shutil.rmtree(path)


@contextmanager
def frozen(directory, component, files, lane):
    """Keep Cargo paths and unchanged input timestamps stable across requests."""
    source = directory / "inputs"
    if source.exists():
        raise RuntimeError("Interrupted build inputs remain. Run just build-clean when idle.")
    manifest = STATE / f"timestamps-{lane}.json"
    previous = read_json(manifest, {})
    current = {}
    now = time.time_ns()
    source.mkdir()
    try:
        parents = set()
        # Capture active edits first. Otherwise an editor can repeatedly
        # invalidate a late-sorting source while the unchanged tree copies.
        # Only the copy order changes. Identity, hashes and path census still
        # use the entire requested set in its original deterministic order.
        def unchanged(name):
            prior = previous.get(name)
            return prior is not None and prior[0] == files[name]

        for name in sorted(files, key=unchanged):
            digest = files[name]
            original = ROOT / name
            dest = source / name
            if dest.parent not in parents:
                dest.parent.mkdir(parents=True, exist_ok=True)
                parents.add(dest.parent)
            try:
                shutil.copyfile(original, dest)
            except FileNotFoundError as error:
                raise InputsChanged from error
            if sha256(dest) != digest:
                raise InputsChanged
            prior = previous.get(name)
            stamp = prior[1] if prior and prior[0] == digest else now
            os.utime(dest, ns=(stamp, stamp))
            current[name] = [digest, stamp]
        if list(paths(component)) != list(files):
            raise InputsChanged
        # Verify the *copy* above. Later writes to the working checkout cannot
        # leak into the compiler's view or require a lock on the editor.
        write_json(manifest, current)
        yield source
    finally:
        remove_owned(directory, "inputs")
