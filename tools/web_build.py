#!/usr/bin/env python3
"""Build browser components or package a matching CI artifact offline."""

import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile


ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "target/web-dist"
MODULES = {
    "voxel": ("crystal-bevy-voxel.wasm", "crystal-bevy-voxel"),
    "webgpu": ("crystal-bevy-webgpu.wasm", "crystal-bevy-webgpu"),
    "terrain": ("crystal_terrain_worker.wasm", "crystal-terrain-worker"),
    "actor": ("crystal_actor_worker.wasm", "crystal-actor-worker"),
    "renderer": ("crystal-bevy.wasm", "crystal-bevy"),
    "audio": ("crystal_audio.wasm", "crystal-audio"),
}
SCENE = ("voxel", "webgpu", "terrain", "actor")
MODELS = ("open-models.json", "open-people.json")
METADATA = ("source.json", "identity.json")


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as file:
        for chunk in iter(lambda: file.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def release_inputs():
    if git("status", "--porcelain"):
        raise ValueError("Release metadata requires a clean checkout. Use build for local edits.")
    commit, tree = git("log", "-1", "--format=%H %T").split()
    plan = json.loads((ROOT / "tools/northstar-release.json").read_bytes())
    identity = {key: plan[key] for key in ("edition", "raw", "hosted", "content")}
    if plan["version"] <= plan["previousVersion"] or not all(
        re.fullmatch("[a-f0-9]{64}", plan[key]) for key in ("raw", "hosted", "content")
    ):
        raise ValueError("Invalid web release version or pack digests")
    return {"source.json": {"source_commit": commit, "source_tree": tree}, "identity.json": identity}


def compile_wasm(parts, profile, workspace=ROOT):
    target = Path(os.environ.get("CARGO_TARGET_DIR") or "target").resolve()
    output = target / "wasm32-unknown-unknown" / profile

    def build(alias, *options):
        subprocess.run(
            ["cargo", "web-" + alias, *options, "--target-dir", target],
            cwd=workspace, check=True,
        )

    if "voxel" in parts:
        build("workers", "--profile", profile)
        # All three renderer configurations write crystal-bevy.wasm. Preserve
        # each 3D variant immediately and build the classic renderer last.
        for part, flags in [("voxel", []), ("webgpu", ["--features", "browser-webgpu"])]:
            build("voxel", "--profile", profile, *flags)
            shutil.copyfile(output / "crystal-bevy.wasm", output / MODULES[part][0])
        build("models", "--release")
        for name in MODELS:
            tool = "bundle_" + Path(name).stem.replace("-", "_")
            binary = target / "release" / (tool + (".exe" if os.name == "nt" else ""))
            subprocess.run([binary, workspace / "assets/open-models", output / name],
                           env={**os.environ, "GEOTHITE_VALIDATE_ART_ONLY": "0"}, check=True)
    for part in parts:
        if part not in SCENE:
            build(part, "--profile", profile)
    return output


def write_receipt(directory, names, metadata):
    for name, value in metadata.items():
        (directory / name).write_bytes((json.dumps(value, sort_keys=True) + "\n").encode())
    sums = "".join(f"{sha256(directory / name)}  {name}\n" for name in (*names, *METADATA))
    (directory / "SHA256SUMS").write_bytes(sums.encode("ascii"))


def require_receipt(directory, names, metadata):
    # Read only the requested, known filenames. A manifest never supplies paths.
    sums = (directory / "SHA256SUMS").read_text(encoding="ascii").splitlines()
    for name in (*names, *METADATA):
        path = directory / name
        if path.is_symlink() or not path.is_file() or not path.stat().st_size:
            raise ValueError(f"Missing regular artifact file {path}")
        if f"{sha256(path)}  {name}" not in sums:
            raise ValueError(f"Checksum mismatch for {path}")
    for name, value in metadata.items():
        if json.loads((directory / name).read_bytes()) != value:
            raise ValueError(f"{name} differs from the checkout or release plan")


def bindgen_cli():
    lock = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
    version, = re.findall(r'^name = "wasm-bindgen"\nversion = "([^"]+)"', lock, re.M)
    cli = os.environ.get("WASM_BINDGEN", "wasm-bindgen")
    if subprocess.check_output([cli, "--version"], text=True).strip() != "wasm-bindgen " + version:
        raise ValueError(f"Set WASM_BINDGEN to the wasm-bindgen-cli {version} executable")
    return cli


def generate_bindings(parts, source, output):
    cli = bindgen_cli()
    files = []
    for part in parts:
        raw, stem = MODULES[part]
        subprocess.run([
            cli, "--target", "web", "--no-typescript", "--remove-name-section",
            "--out-dir", output, "--out-name", stem, source / raw,
        ], check=True)
        files.extend([stem + ".js", stem + "_bg.wasm"])
    if {p.name for p in output.iterdir()} != set(files):
        raise ValueError("Unexpected bindgen output. Review the browser bundle inputs.")
    return files


def refresh(parts, directory, source=None):
    """Replace only selected bindings in an existing unversioned local preview."""
    directory = directory.resolve()
    if not directory.is_relative_to(ROOT / "target") or (directory / "renderer-bundles.json").exists():
        raise ValueError("Choose an unversioned 2D preview under target/")
    for part in parts:
        _, stem = MODULES[part]
        for name in (stem + ".js", stem + "_bg.wasm"):
            if not (directory / name).is_file():
                raise ValueError(f"Missing {name}. Prepare the local preview first.")
    if source is None:
        source = compile_wasm(parts, "wasm-dev")
    with tempfile.TemporaryDirectory(dir=directory.parent) as temporary:
        scratch = Path(temporary)
        files = generate_bindings(parts, source, scratch)
        for name in files:
            (scratch / name).replace(directory / name)
    print(directory)


def package(parts, source, output):
    with tempfile.TemporaryDirectory(dir=output) as scratch:
        files = generate_bindings(parts, source, Path(scratch))
        # Keep the existing 2D transfer layout. Stage the optional renderer,
        # CPU workers and validated model bundles together under wasm3d/.
        if "voxel" in parts:
            files.extend(MODELS)
        with (output / "browser.tgz").open("xb") as file:
            with gzip.GzipFile(filename="", fileobj=file, mode="wb", mtime=0, compresslevel=6) as gz:
                with tarfile.open(fileobj=gz, mode="w|") as archive:
                    for name in sorted(files):
                        path = (source if name in MODELS else Path(scratch)) / name
                        scene = name in MODELS or name.startswith(tuple(MODULES[p][1] for p in SCENE))
                        entry = tarfile.TarInfo(("wasm3d/" if scene else "wasm2d/") + name)
                        entry.size = path.stat().st_size
                        with path.open("rb") as stream:
                            archive.addfile(entry, stream)


def components(component, preview=False):
    if component == "browser":
        return ["renderer", "audio"] if preview else list(MODULES)
    if component == "voxel":
        return list(SCENE)
    return [component]


def main(argv=None, *, workspace=ROOT, expected=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["build", "artifact", "package"])
    parser.add_argument("component", choices=["renderer", "audio", "voxel", "browser"])
    parser.add_argument("--preview", type=Path, help="Refresh bindings in a prepared 2D preview")
    parser.add_argument("--from-artifact", type=Path, help="Package an extracted CI artifact without Cargo")
    parser.add_argument("--output", type=Path, help="Fresh directory for a raw CI artifact")
    args = parser.parse_args(argv)
    if args.preview and args.action != "build":
        parser.error("--preview requires build")
    if args.preview and args.component == "voxel":
        parser.error("Use tools/new-bark-3d-web.sh to stage an unversioned 3D preview")
    if args.from_artifact and args.action != "package":
        parser.error("--from-artifact requires package")
    if (args.action == "artifact") != bool(args.output):
        parser.error("Only artifact takes and requires --output")
    parts = components(args.component, args.preview)
    names = [MODULES[part][0] for part in parts]
    if "voxel" in parts:
        names.extend(MODELS)
    if args.action == "build":
        if args.preview:
            refresh(parts, args.preview)
        else:
            print(compile_wasm(parts, "wasm-dev"))
        return

    metadata = release_inputs()
    if expected is not None and metadata != expected:
        raise ValueError("Release inputs changed before compilation")
    if args.from_artifact:
        source = args.from_artifact.resolve()
        require_receipt(source, names, metadata)
    else:
        source = compile_wasm(parts, "web-release", workspace)
    if args.action == "artifact":
        destination = args.output.resolve()
        products = names
    else:
        # Key the package by the actual compiler output. A different build
        # configuration at the same commit cannot silently reuse another WASM.
        commit = metadata["source.json"]["source_commit"]
        key = hashlib.sha256("".join(sha256(source / name) for name in names).encode()).hexdigest()
        destination = DIST / commit / f"{args.component}-{key}"
        products = ["browser.tgz"]
        if destination.exists():
            require_receipt(destination, products, metadata)
            print(f"Reusing {destination}")
            return

    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as temporary:
        pending = Path(temporary) / "product"
        pending.mkdir()
        if args.action == "artifact":
            for name in names:
                shutil.copyfile(source / name, pending / name)
        else:
            package(parts, source, pending)
        if release_inputs() != metadata:
            raise ValueError("Release inputs changed during the build")
        write_receipt(pending, products, metadata)
        pending.rename(destination)
    print(destination)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(f"Browser build failed: {error}")
