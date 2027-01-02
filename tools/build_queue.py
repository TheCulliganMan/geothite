"""Coordinate Geothite builds without locking the working tree or running a daemon."""

import argparse
from contextlib import contextmanager, nullcontext
import csv
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import uuid

import build_inputs as inputs
from build_state import ROOT, STATE, claims, lock, read_json, slot, status, write_json
import iterate
import web_build


NATIVE = ("game", "2d", *iterate.TARGETS)
WEB = ("renderer", "audio", "voxel", "browser")
EXE = ".exe" if os.name == "nt" else ""
READY = STATE / "ready"


def run(*args, cwd=ROOT, **kwargs):
    subprocess.run(args, cwd=cwd, check=True, **kwargs)


@contextmanager
def environment(cache):
    """Keep the job limit and compilation settings independent of the caller."""
    saved = os.environ.copy()
    try:
        for name in saved:
            if name.startswith(("CARGO_PROFILE_", "CARGO_TARGET_", "CARGO_BUILD_")) or name in {
                "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_INCREMENTAL", "RUSTC",
                "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "RUSTUP_TOOLCHAIN",
            }:
                del os.environ[name]
        os.environ.update(CARGO_TARGET_DIR=str(cache), CARGO_BUILD_JOBS="2")
        yield
    finally:
        os.environ.clear()
        os.environ.update(saved)


def build_pack(source):
    if os.name == "nt":
        run("powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
            "tools/build-crystalpack.ps1", "-PreparedSource", cwd=source)
    else:
        run("bash", "tools/build-crystalpack.sh", "--prepared-source", cwd=source)
    return [source / "content-packs" / name for name in inputs.PACKS]


def native_product(component, cache):
    if component == "battle-preview":
        return cache / "debug" / "examples" / ("immersive_battle_3d" + EXE)
    binaries = {"game": "crystal-bevy", "2d": "crystal-bevy", "renderer": "capture-map",
                "tui": "geothite", "server": "crystal-web-server"}
    if component in binaries:
        return cache / "debug" / (binaries[component] + EXE)
    crate = iterate.TARGETS[component][1].replace("-", "_")
    return cache / "debug" / f"lib{crate}.rlib"


def compile_product(component, source, cache, check):
    if component == "pack":
        return build_pack(source)
    if component.startswith("web-"):
        parts = (web_build.components("browser", preview=True) if component == "web-preview"
                 else web_build.components(component[4:]))
        output = web_build.compile_wasm(parts, "wasm-dev", source)
        names = [web_build.MODULES[part][0] for part in parts]
        if "voxel" in parts:
            names.extend(web_build.MODELS)
        return [output / name for name in names]
    run(*iterate.command("check" if check else "build", component), cwd=source)
    return [] if check else [native_product(component, cache)]


def publish(component, directory, products, key):
    # Cargo reuses output filenames across feature sets. No consumer executes
    # a linker destination, and later WebGPU builds can't replace a 2D result.
    ready = ROOT / "content-packs" if component == "pack" else directory / "ready" / component
    ready.mkdir(parents=True, exist_ok=True)
    product = ready if component.startswith("web-") or component == "pack" else ready / products[0].name
    receipt = {"key": key, "path": str(product), "files": {}}
    # Prepare on the destination volume. The pack exporter can be in WSL
    # and the native Cargo cache can be on a different drive.
    with tempfile.TemporaryDirectory(dir=ready) as temporary:
        for path in products:
            staged = Path(temporary) / path.name
            shutil.copy2(path, staged)
            receipt["files"][str(ready / path.name)] = inputs.sha256(staged)
        with lock("graphics" if component in ("renderer", "pack") else "publish"):
            for path in products:
                (Path(temporary) / path.name).replace(ready / path.name)
            with lock("state"):
                write_json(READY / (component + ".json"), receipt)
    return receipt


def intact(receipt):
    return receipt and receipt["files"] and all(
        Path(path).is_file() and inputs.sha256(Path(path)) == digest
        for path, digest in receipt["files"].items()
    )


def request(component, *, check=False, preview=None):
    lane = ("web" if component.startswith("web-") else
            "pack" if component == "pack" else "native")
    label = ("check-" if check else "") + component
    receipt_path = READY / (label + ".json")
    settings = [label, sys.platform, os.getenv("CRYSTAL_PACK_BUILD_PROFILE", "release"),
                os.getenv("CRYSTAL_PACK_BUILD_DIR"), os.getenv("CARGO_HOME"),
                read_json(ROOT / ".local/build-config.json", {})]
    # Every waiter identifies its requested bytes before joining. If files
    # change before the owner can copy them, re-enter with the new identity.
    for attempt in range(3):
        try:
            files, key = inputs.identify(component, settings)
            with slot(label, key) as owner:
                directory = inputs.managed_root()
                cache = inputs.cache_path(directory, lane)
                receipt = read_json(receipt_path)
                if check and not owner:
                    return
                if receipt and receipt["key"] == key and intact(receipt):
                    print(f"Reusing {label} {key[:12]}", flush=True)
                else:
                    if not owner:
                        raise RuntimeError(f"Shared result unavailable for {label}")
                    inputs.space(directory)
                    if component == "pack":
                        inputs.space(ROOT)
                        for args in (("install", "--local"), ("pull",), ("fsck",)):
                            run("git", "lfs", *args)
                    else:
                        cache.mkdir(parents=True, exist_ok=True)
                        inputs.space(cache)
                    print(f"Building {label} {key[:12]}", flush=True)
                    with inputs.frozen(directory, component, files, lane) as source, environment(cache):
                        products = compile_product(component, source, cache, check)
                        if check:
                            return
                        receipt = publish(component, directory, products, key)
                if preview:
                    with lock("publish"):
                        selected = "browser" if component == "web-preview" else component[4:]
                        web_build.refresh(web_build.components(selected, True), preview, Path(receipt["path"]))
                print(receipt["path"])
                return
        except inputs.InputsChanged:
            if attempt == 2:
                raise RuntimeError("Inputs kept changing during staging. No mixed build was started.")
            print("Inputs changed before compilation. Rejoining with the latest files.", flush=True)


def release(component, artifact):
    """Keep clean-tree release checks in web_build, even when compiling elsewhere."""
    with slot("package-" + component):
        args = ["package", component]
        if artifact:
            web_build.main([*args, "--from-artifact", str(artifact)])
            return
        expected = web_build.release_inputs()
        directory = inputs.managed_root()
        cache = inputs.cache_path(directory, "release")
        inputs.space(directory)
        files, _ = inputs.identify("web-" + component, expected)
        with inputs.frozen(directory, "web-" + component, files, "release") as source, environment(cache):
            web_build.main(args, workspace=source, expected=expected)


def desktop(args):
    """Serialize local desktop preparation, retaining the platform's install transaction."""
    if args.only_2d and (args.operation != "package" or args.skip_build):
        raise ValueError("The 2D package requires a fresh selection of desktop features.")
    with slot("desktop-" + args.operation):
        directory = inputs.managed_root()
        cache = inputs.cache_path(directory, "release")
        prepare = not args.skip_build and args.operation != "check"
        if prepare:
            inputs.space(directory)
            component = "desktop-2d" if args.only_2d else "desktop"
            files, _ = inputs.identify(component, [])
            workspace = inputs.frozen(directory, component, files, "release")
        else:
            workspace = nullcontext(ROOT)
        with workspace as source, environment(cache):
            # Both feature selections link to crystal-bevy. Reject a stale
            # binary even when the next operation only repackages it.
            os.environ["GEOTHITE_PACKAGE_VIEWS"] = "2d" if args.only_2d else "both"
            if os.name == "nt":
                run("powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
                    "tools/build-desktop.ps1", "-Action", args.operation, "-Pack", args.pack,
                    "-CargoWorkspace", source, *(["-SkipBuild"] if args.skip_build else []),
                    *(["-Only2D"] if args.only_2d else []))
            else:
                import desktop as installer
                options = [args.operation, "--pack", str(args.pack)]
                if args.only_2d:
                    options.append("--only-2d")
                if args.skip_build:
                    options.append("--skip-build")
                if args.notarize:
                    options.append("--notarize")
                installer.main(options, workspace=source)


def capture_pack(args):
    explicit = args.pack or os.getenv("CRYSTAL_RENDER_TEST_PACK")
    if explicit or not args.map.startswith("Mn"):
        path = Path(explicit or ROOT / "content-packs/core-modular.crystalpack").resolve(strict=True)
        return path, inputs.sha256(path)
    plan = read_json(ROOT / "tools/northstar-release.json")
    config = read_json(ROOT / ".local/build-config.json", {})
    options = [ROOT / "content-packs" / (plan["edition"] + suffix)
               for suffix in (".hosted.crystalpack", ".crystalpack")]
    if config.get("minnesota_pack"):
        options.insert(0, Path(config["minnesota_pack"]))
    for path in options:
        if path.is_file():
            digest = inputs.sha256(path)
            if digest in (plan["hosted"], plan["raw"]):
                return path.resolve(), digest
    raise ValueError("No Minnesota pack matches the release plan. Pass a completed pack explicitly.")


def ready_renderer():
    binary = inputs.managed_root() / "ready" / "renderer" / ("capture-map" + EXE)
    receipt = read_json(READY / "renderer.json")
    if (not receipt or receipt["path"] != str(binary)
            or set(receipt["files"]) != {str(binary)} or not intact(receipt)):
        raise RuntimeError("No intact shared renderer. Request just build renderer first.")
    return binary, receipt


def compile_levels(args):
    if args.sources.endswith(".json"):
        selection = ["--windows", Path(args.sources).resolve(strict=True)]
    elif all(re.fullmatch(r"Mn[A-Za-z0-9_]+", name) for name in args.sources.split(",")):
        selection = ["--maps", args.sources]
    else:
        raise ValueError("Specify Minnesota map IDs separated by commas or a window JSON path.")
    request("renderer")
    with lock("graphics"):
        binary, receipt = ready_renderer()
        pack, digest = capture_pack(args)
        output = Path(os.environ.get("CRYSTAL_COMPILED_LEVELS", ROOT / "content-packs/compiled-levels"))
        output.mkdir(parents=True, exist_ok=True)
        inputs.space(output)
        env = {k: v for k, v in os.environ.items() if not k.startswith("CRYSTAL_RENDER_TEST_")}
        env.setdefault("CRYSTAL_OPEN_MODEL_ROOT", str(ROOT / "assets/open-models"))
        print(f"Compiling with {receipt['key'][:12]} and {pack} ({digest[:12]})", flush=True)
        run(binary, "--pack", pack, "--compile-levels", output, *selection, env=env)


def render(args):
    if not re.fullmatch(r"[A-Za-z0-9_-]+", args.map):
        raise ValueError("Expected a map identifier")
    output = args.output or ROOT / "target" / "captures" / uuid.uuid4().hex[:12] / (args.map + ".png")
    output = output.resolve()
    if not output.is_relative_to(ROOT / "target") or output.suffix.lower() != ".png":
        raise ValueError("Choose an unused .png output under target/")
    with lock("graphics"):
        binary, receipt = ready_renderer()
        pack, digest = capture_pack(args)
        if any(output.parent.glob(output.stem + "*.png")):
            raise ValueError(f"Choose a new capture name: {output}")
        output.parent.mkdir(parents=True, exist_ok=True)
        env = {k: v for k, v in os.environ.items() if not k.startswith("CRYSTAL_RENDER_TEST_")}
        env.update(CRYSTAL_RENDER_TEST_HEADLESS="1", CRYSTAL_RENDER_TEST_CAPTURE_TARGET="image")
        if os.getenv("GEOTHITE_AGENT") == "center-upstairs":
            for option in ("CAMERA", "FOV_DEGREES", "WINDOW_SIZE", "CAPTURE_TIMEOUT_SECS"):
                name = "CRYSTAL_RENDER_TEST_" + option
                if name in os.environ:
                    env[name] = os.environ[name]
        env.setdefault("CRYSTAL_OPEN_MODEL_ROOT", str(ROOT / "assets/open-models"))
        print(f"Using completed renderer {receipt['key'][:12]} with {pack} ({digest[:12]})", flush=True)
        run(binary, "--pack", pack, "--map", args.map, "--x", str(args.x),
            "--y", str(args.y), "--hour", str(args.hour), "--view", args.view,
            "--screenshot", output, env=env)
        print(output.parent)


def active_tools():
    if os.name == "nt":
        rows = subprocess.check_output(["tasklist.exe", "/fo", "csv", "/nh"], text=True, errors="replace")
        names = [row[0] for row in csv.reader(rows.splitlines()) if row]
    else:
        names = subprocess.check_output(["ps", "-A", "-o", "comm="], text=True).splitlines()
    prefixes = ("cargo", "rustc", "rustdoc", "pack_", "export_", "verify_crystalpack",
                "render_", "capture-map", "crystal-", "geothite", "wasm-bindgen")
    return sorted({Path(name.strip()).stem for name in names
                   if Path(name.strip()).stem.lower().startswith(prefixes)})


def clean():
    with slot("clean", immediate=True), lock("graphics", wait=False) as idle:
        busy = active_tools()
        if not idle or busy:
            raise RuntimeError("Build or review tools still active. Nothing removed. " + ", ".join(busy))
        directory = inputs.managed_root()
        before = shutil.disk_usage(directory).free
        for name in ("inputs", "cargo", "ready"):
            inputs.remove_owned(directory, name)
        with lock("state"):
            for path in READY.glob("*.json"):
                if path.stem != "pack":
                    path.unlink()
            for path in STATE.glob("timestamps-*.json"):
                path.unlink()
        after = shutil.disk_usage(directory).free
        print(f"Recovered {(after - before) / 2**30:.1f} GiB. Free {after / 2**30:.1f} GiB.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    for name in ("builds", "agents", "clean"):
        commands.add_parser(name)
    claim = commands.add_parser("claim")
    claim.add_argument("agent")
    claim.add_argument("paths", nargs="+")
    commands.add_parser("unclaim").add_argument("agent")
    commands.add_parser("build").add_argument("component", choices=(*NATIVE, "pack"))
    commands.add_parser("check").add_argument("component", choices=NATIVE)
    web = commands.add_parser("web")
    web.add_argument("component", choices=WEB)
    web.add_argument("--preview", type=Path)
    package = commands.add_parser("package")
    package.add_argument("component", choices=WEB)
    package.add_argument("--from-artifact", type=Path)
    app = commands.add_parser("desktop")
    app.add_argument("operation", choices=("install", "build", "package", "check"))
    app.add_argument("pack", type=Path)
    app.add_argument("--skip-build", action="store_true")
    app.add_argument("--notarize", action="store_true")
    app.add_argument("--only-2d", action="store_true")
    levels = commands.add_parser("levels")
    levels.add_argument("sources")
    levels.add_argument("--pack", type=Path)
    levels.set_defaults(map="Mn")
    capture = commands.add_parser("render")
    capture.add_argument("map")
    capture.add_argument("x", type=int)
    capture.add_argument("y", type=int)
    capture.add_argument("--output", type=Path)
    capture.add_argument("--pack", type=Path)
    capture.add_argument("--view", choices=("2d", "3d", "both"), default="both")
    capture.add_argument("--hour", type=int, choices=range(24), default=12)
    args = parser.parse_args()
    if args.action == "builds":
        status()
    elif args.action == "agents":
        claims()
    elif args.action == "claim":
        claims(args.agent, args.paths)
    elif args.action == "unclaim":
        claims(args.agent, release=True)
    elif args.action == "clean":
        clean()
    elif args.action == "render":
        render(args)
    elif args.action == "levels":
        compile_levels(args)
    elif args.action == "package":
        release(args.component, args.from_artifact)
    elif args.action == "desktop":
        desktop(args)
    elif args.action == "web":
        if args.component == "voxel" and args.preview:
            parser.error("Use tools/new-bark-3d-web.sh for a 3D preview")
        target = "preview" if args.preview and args.component == "browser" else args.component
        request("web-" + target, preview=args.preview)
    else:
        request(args.component, check=args.action == "check")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError, subprocess.CalledProcessError, inputs.InputsChanged) as error:
        sys.exit(f"Build coordinator: {error or 'source changed during staging'}")
