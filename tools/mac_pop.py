"""Publish a verified Mac candidate using Pop's existing guarded service transaction."""

import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time

from mac_layers import build

LIVE = "homelab-geothite-1"
PKG = "Northstar-macOS.pkg"
PUBLIC = "https://geothite.ryanculligan.com/"
# Fail closed if a web deployment replaces the reviewed Pop transaction.
GUARDS = {
    "deploy.py": "af70022fe2f957bd7b215ba90931ca119ae85e0a64c8a9ee840ce42572d81da4",
    "rollout-web.py": "2e02f8f0a632dacfaaa7737fd60a1b6624ca648232d895129b1342816c3fb8ea",
    "secure-candidate.py": "30816e66e1ef3d0dcbc32531d1d5e638676c10e7beafc34f5a81c0b6fcf053d8",
}


def read(path):
    return json.loads(path.read_bytes())


def inspect(name):
    return json.loads(subprocess.check_output(["docker", "inspect", name]))[0]


def require(ok, message):
    if not ok:
        raise ValueError(message)


def replace(path, data):
    # All unchanged files are links to the current release. Never write through one.
    path.unlink(missing_ok=True)
    path.write_bytes(data)


def prepare(old, stage, new, job, plan, pre):
    for name, digest in GUARDS.items():
        require(hashlib.sha256((old / name).read_bytes()).hexdigest() == digest, name)
        shutil.copyfile(old / name, new / name)
    for name in (
        "input.crystalpack",
        "hosted.crystalpack",
        "crystal-web-server",
        "source.json",
        "server-build.json",
        "renderer.json",
        "bundle.json",
        "audio-retention-receipt.json",
    ):
        os.link(old / name, new / name)
    for name in ("content", "image"):
        shutil.copytree(old / name, new / name, copy_function=os.link, symlinks=True)
    image = new / "image"
    web = image / "web"
    shutil.rmtree(web / "downloads")
    shutil.copytree(stage / "downloads", web / "downloads", copy_function=os.link)
    shutil.copyfile(stage / "northstar-release.json", new / "northstar-release.json")
    shutil.copyfile(stage / "source.json", new / "desktop-build.json")
    for page in web.rglob("*.html"):
        before = page.read_bytes()
        after = re.sub(rb"Northstar-macOS\.pkg\?v=\d{10}", f"{PKG}?v={job['version']}".encode(), before)
        if before != after:
            replace(page, after)
            compressed = page.with_suffix(".html.gz")
            if compressed.exists():
                replace(compressed, gzip.compress(after, mtime=0))
    # Web-only rollouts retain the compiled site and its server receipt, not build sources.
    policy_path = image / "input/policy.json"
    record_path = image / "input/release.json"
    record = read(record_path)
    source = record["source"]
    require(record["release"]["rendererSha256"] == plan["rendererSha256"], "Renderer changed")
    require(hashlib.sha256(policy_path.read_bytes()).hexdigest() == record["policySha256"], "Policy changed")
    policy = read(policy_path)
    assets = {k: v for k, v in record["assets"].items() if not k.startswith("downloads/")}
    for path in web.rglob("*"):
        if not path.is_file():
            continue
        name = path.relative_to(web).as_posix()
        if name.startswith("downloads/") or name.endswith((".html", ".html.gz")):
            with path.open("rb") as stream:
                digest = hashlib.sha256()
                for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                    digest.update(chunk)
                assets[name] = digest.hexdigest()
    require(set(assets) == {p.relative_to(web).as_posix() for p in web.rglob("*") if p.is_file()},
            "Unexpected site files")
    policy["files"] = sorted("/" + name for name in assets if not name.endswith(".gz"))
    replace(policy_path, json.dumps(policy, separators=(",", ":")).encode())
    record["policySha256"] = hashlib.sha256(policy_path.read_bytes()).hexdigest()
    record["release"]["desktop"] = plan["desktop"]
    record["release"]["installers"]["macos"] = assets["downloads/" + PKG]
    record["assets"] = dict(sorted(assets.items()))
    encoded = json.dumps(record["assets"], ensure_ascii=False, separators=(",", ":")).encode()
    record["assetsSha256"] = hashlib.sha256(encoded).hexdigest()
    replace(record_path, json.dumps(record, separators=(",", ":")).encode())
    labels = inspect(pre["Image"])["Config"]["Labels"].copy()
    labels.update(
        {
            "io.geothite.macos-release": new.name,
            "io.geothite.macos-revision": job["source_commit"],
            "org.opencontainers.image.version": new.name,
        }
    )
    docker = image / "Dockerfile"
    header = docker.read_text().split("\nLABEL ")[0]
    replace(
        docker,
        (header + "\nLABEL " + " ".join(k + "=" + json.dumps(v) for k, v in labels.items()) + "\n").encode(),
    )
    values = dict(
        RELEASE=new.name,
        PREVIOUS=old.name,
        OLD_IMAGE=pre["Config"]["Image"],
        OLD_ID=pre["Image"],
        COMMIT=source["commit"],
        TREE=source["tree"],
        HOSTED=plan["hosted"],
        CONTENT=plan["content"],
        MAC=job["source_commit"],
        LABELS=labels,
    )
    (new / "identify.py").write_text("".join(f"{k}={v!r}\n" for k, v in values.items()))


def public_check(new, version):
    web = new / "image/web"
    pkg = web / "downloads" / PKG
    link = f"downloads/{PKG}?v={version}"
    curl = ["curl", "-fsS", "--connect-timeout", "8", "--max-time", "45"]
    for attempt in range(3):
        try:
            home = subprocess.check_output([*curl, PUBLIC])
            require(link.encode() in home, "Wrong public installer link")
            manifest = "downloads/updates/macos.signed"
            signed = subprocess.check_output([*curl, PUBLIC + manifest])
            require(signed == (web / manifest).read_bytes(), "Wrong public signature")
            response = subprocess.check_output(
                [
                    *curl,
                    "--range",
                    "0-65535",
                    "--max-filesize",
                    "65536",
                    "--dump-header",
                    "-",
                    PUBLIC + link,
                ]
            )
            headers = response[:-65536].decode("iso-8859-1").lower().splitlines()
            with pkg.open("rb") as local:
                require(
                    any(line.startswith("http/") and line.split()[1:2] == ["206"] for line in headers)
                    and f"content-range: bytes 0-65535/{pkg.stat().st_size}" in headers
                    and response[-65536:] == local.read(65536),
                    "Wrong public installer range",
                )
            return
        except (OSError, ValueError, subprocess.CalledProcessError):
            if attempt == 2:
                raise
            time.sleep(3)


def main(old, commit, version):
    start = time.monotonic()
    stage = old.parent.parent / "native-candidate"
    job = read(stage / "source.json")
    plan = read(stage / "northstar-release.json")
    require(re.fullmatch("[a-f0-9]{40}", commit) and re.fullmatch("[0-9]{10}", version), "Invalid identity")
    require(
        job["source_commit"] == commit and str(job["version"]) == version and job["platforms"] == ["macos"],
        "Different staged candidate",
    )
    for platform, digest in job["parent"].items():
        parent = old / "image/web/downloads/updates" / (platform + ".signed")
        require(hashlib.sha256(parent.read_bytes()).hexdigest() == digest, "Live release changed")
    pre = inspect(LIVE)
    require(pre["Image"] == read(old / "web-rollout.json")["image_id"], "Unexpected live image")
    new = old.parent / f"northstar-mac-{version}-{commit[:8]}"
    tag = f"geothite:{new.name}-final"
    new.mkdir(mode=0o700)
    try:
        prepare(old, stage, new, job, plan, pre)
        print(f"Site validated in {time.monotonic() - start:.1f}s", flush=True)
        build(new / "image", tag)
        subprocess.run(["python3", "-B", "secure-candidate.py"], cwd=new, check=True)
        subprocess.run(["python3", "-B", "rollout-web.py", "rollout"], cwd=new, check=True)
        try:
            public_check(new, version)
        except BaseException:
            subprocess.run(["python3", "-B", "rollout-web.py", "rollback"], cwd=new, check=True)
            raise
    except BaseException:
        if (
            inspect(LIVE)["Image"] == pre["Image"]
            and str(new) not in Path("/mnt/homelab/docker-compose.yml").read_text()
        ):
            shutil.rmtree(new)
            subprocess.run(["docker", "image", "rm", tag], check=False)
        raise
    current = inspect(LIVE)
    compose = Path("/mnt/homelab/docker-compose.yml").read_text()
    require(
        current["State"]["Health"]["Status"] == "healthy"
        and current["Image"] == inspect(tag)["Id"]
        and str(old) not in compose
        and str(new / "image") in compose
        and all(not m["Source"].startswith(str(old)) for m in current["Mounts"]),
        "Cleanup blocked",
    )
    subprocess.run(["docker", "image", "rm", pre["Config"]["Image"]], check=True)
    shutil.rmtree(old)
    shutil.rmtree(stage)
    (new / "original-service.yaml").unlink()
    print(f"Pop release verified in {time.monotonic() - start:.1f}s")


def rehearse(old):
    """Exercise packaging, isolated service checks and public reads without switching."""
    start = time.monotonic()
    job = read(old / "desktop-build.json")
    plan = read(old / "northstar-release.json")
    pre = inspect(LIVE)
    with tempfile.TemporaryDirectory(dir=old.parent, prefix="mac-rehearsal-") as directory:
        new = Path(directory)
        stage = new / "stage"
        stage.mkdir()
        os.link(old / "desktop-build.json", stage / "source.json")
        os.link(old / "northstar-release.json", stage / "northstar-release.json")
        shutil.copytree(old / "image/web/downloads", stage / "downloads", copy_function=os.link)
        prepare(old, stage, new, job, plan, pre)
        print(f"Site validated in {time.monotonic() - start:.1f}s", flush=True)
        tag = f"geothite:{new.name}-final"
        build(new / "image", tag)
        try:
            subprocess.run(["python3", "-B", "secure-candidate.py"], cwd=new, check=True)
            public_check(new, str(job["version"]))
            require(inspect(LIVE)["Id"] == pre["Id"], "Production changed during rehearsal")
        finally:
            subprocess.run(["docker", "image", "rm", tag], check=True)
    print(f"Pop rehearsal verified in {time.monotonic() - start:.1f}s")


if __name__ == "__main__":
    if sys.argv[2] == "rehearse-mac":
        rehearse(Path(sys.argv[1]))
    elif sys.argv[2] == "promote-mac":
        main(Path(sys.argv[1]), *sys.argv[3:])
    else:
        raise ValueError("Unknown transaction")
