"""Prepare or publish the current GitHub main revision on an Apple Silicon Mac."""

import argparse
import io
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tarfile
import time

import native_job
import native_release as release
from desktop import replace_outputs, run, sha256

ROOT = release.ROOT
PKG = release.updates.INSTALLERS["macos"]
START = time.monotonic()


def note(message):
    print(f"[{time.monotonic() - START:.1f}s] {message}", flush=True)


def check_source(commit):
    if release.git("rev-parse", "HEAD") != commit or release.git(
        "status",
        "--porcelain",
        "--untracked-files=normal",
        "--",
        *release.SOURCE,
        "tools",
        "docker/native-release",
    ):
        raise ValueError("Release requires unchanged committed game and packaging inputs")


def prepare(opts, live, work):
    plan = release.release_plan(live)
    job = dict(release.job_inputs(plan, live, "macos"), platform="macos")
    commit = job["source_commit"]
    check_source(commit)
    destination = release.OUTPUT / "macos"
    receipt = destination / "receipt.json"
    if destination.is_symlink() or (destination.exists() and not receipt.is_file()):
        raise ValueError("Unmanaged Mac output directory")
    if receipt.exists() and json.loads(receipt.read_bytes())["job"] == job:
        release.verify_output(destination, job, pkg_only=True)
        note("Verified prepared package for this commit and live parent")
        return job
    pack = release.local_pack(opts, job["raw"])
    version = job["version"]
    env = native_job.environment(native_job.DARWIN, version)
    # Retain Cargo's release dependencies and incremental workspace crates in place.
    env.pop("CARGO_INCREMENTAL", None)
    env["CARGO_PROFILE_RELEASE_INCREMENTAL"] = "true"
    cache = Path(opts.get("cargo_target", ROOT / "target")).expanduser().resolve()
    if not cache.is_relative_to(ROOT / "target"):
        raise ValueError("Use an existing project-local Cargo cache")
    env["CARGO_TARGET_DIR"] = str(cache)
    note(f"Compiling {commit} for Apple Silicon, version {version}")
    run("cargo", "desktop", "--release", "--target", native_job.DARWIN, cwd=ROOT, env=env)
    binary = cache / native_job.DARWIN / "release/crystal-bevy"
    check_source(commit)
    note("Packaging the game and updater")
    out = work / "macos"
    out.mkdir()
    native_job.package_mac(binary, out, pack, version, work)
    (out / "SHA256SUMS.txt").write_text(f"{sha256(out / PKG)}  {PKG}\n")
    files = {p.relative_to(out).as_posix(): sha256(p) for p in out.rglob("*") if p.is_file()}
    (out / "receipt.json").write_text(json.dumps(dict(job=job, files=files)))
    release.verify_output(out, job, pkg_only=True)
    check_source(commit)
    replace_outputs([(out, destination)])
    note("Verified installer and update launcher")
    return job


def promote(opts, job):
    payload = io.BytesIO()
    with tarfile.open(fileobj=payload, mode="w") as archive:
        for name in ("mac_pop.py", "mac_layers.py"):
            archive.add(release.TOOLS / name, name)
    run_args = (
        release.host_command(opts, "rehearse-mac")
        if job is None
        else release.host_command(opts, "promote-mac", job["source_commit"], str(job["version"]))
    )
    subprocess.run(run_args, input=payload.getvalue(), check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["prepare", "publish", "rehearse"])
    args = parser.parse_args()
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        parser.error("Use native Python on an Apple Silicon Mac")
    os.chdir(ROOT)
    for prefix in ("/opt/homebrew/opt/openssl@3/bin", "/opt/homebrew/opt/openssl/bin"):
        if Path(prefix, "openssl").is_file():
            os.environ["PATH"] = prefix + os.pathsep + os.environ["PATH"]
            break
    opts = release.config()
    if not all(opts.get(key) for key in ("root", "server", "expected_host")):
        parser.error("Set the Pop connection in .local/native-release.json")
    if args.action == "rehearse":
        promote(opts, None)
        return
    if release.git("branch", "--show-current") != "main":
        parser.error("Run from the main checkout")
    run("git", "fetch", "origin", "main")
    commit = release.git("rev-parse", "origin/main")
    if release.git("rev-parse", "HEAD") != commit:
        if os.environ.get("NORTHSTAR_FAST_FORWARDED") or release.git("status", "--porcelain", "-uno"):
            parser.error("Main advanced again or the checkout has edits. Nothing published.")
        run("git", "merge", "--ff-only", "--quiet", commit)
        os.environ["NORTHSTAR_FAST_FORWARDED"] = "1"
        os.execv(sys.executable, [sys.executable, "-B", __file__, args.action])
    if args.action == "publish":
        key = Path(
            os.environ.get("SIGNING_KEY") or opts.get("signing_key", "~/.northstar-signing/updates.pem")
        ).expanduser()
        if not key.is_file() or key.resolve().is_relative_to(ROOT):
            parser.error("Missing external Northstar signing key")
        if (
            release.updates.openssl("pkey", "-in", key, "-pubout", "-outform", "DER")[-32:]
            != release.updates.PUBLIC
        ):
            parser.error("Wrong Northstar signing key")
    with release.workspace("macos") as work:
        live = release.read_current(opts)
        job = prepare(opts, live, work)
        if job["source_commit"] != commit:
            raise ValueError("Checkout changed while preparing the release")
        if args.action == "publish":
            check_source(commit)
            note("Signing and staging on Pop")
            release.stage(opts, live, ["macos"], work, None, None, pkg_only=True)
            note("Starting guarded Pop rollout")
            promote(opts, job)
            current = release.read_current(opts)["macos"]
            if current["version"] != job["version"] or current["installer"] != sha256(
                release.OUTPUT / "macos" / PKG
            ):
                raise ValueError("Pop and local package identities differ")
            shutil.rmtree(release.OUTPUT / "macos")
            note("Published and verified the signed Mac release")


if __name__ == "__main__":
    main()
