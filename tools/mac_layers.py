"""Cache the unchanged Pop site separately from replaceable Mac downloads."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time


def split_site(root):
    receipt = json.loads((root / "input/release.json").read_bytes())
    assets = receipt["assets"]
    # All download blobs move together. No previous updater survives in the base.
    changing = {
        name for name in assets if name.startswith("downloads/") or name.endswith((".html", ".html.gz"))
    }
    # Linux and Windows installers are immutable across a Mac release.
    changing -= {"downloads/Northstar-Linux-x86_64.run", "downloads/Northstar-Windows.exe"}
    fixed = {name: value for name, value in assets.items() if name not in changing}
    docker = (root / "Dockerfile").read_text()
    prefix, sep, suffix = docker.partition("COPY --chown=65532:65532 input/ /srv/crystal/input/")
    if not sep or not suffix.startswith(
        "\nCOPY --chown=65532:65532 web/ /srv/crystal/web/\nUSER nonroot:nonroot\nLABEL "
    ):
        raise ValueError("Unexpected production Docker layout")
    base = prefix + "COPY --chown=65532:65532 web/ /srv/crystal/web/\n"
    identity = json.dumps([base, receipt["serverSha256"], fixed], sort_keys=True).encode()
    tag = "geothite-mac-site:" + hashlib.sha256(identity).hexdigest()
    return tag, fixed, changing, base, "FROM " + tag + "\n" + sep + suffix


def layer(root, files, docker, tag, extra):
    start = time.monotonic()
    with tempfile.TemporaryDirectory(dir=root.parent) as temp:
        directory = Path(temp)
        for name in files:
            if Path(name).is_absolute() or ".." in Path(name).parts:
                raise ValueError("Unsafe site path")
            src = root / "web" / name
            dst = directory / "web" / name
            dst.parent.mkdir(parents=True, exist_ok=True)
            if src.is_symlink() or not src.is_file():
                raise ValueError(name)
            os.link(src, dst)
        if extra == "input":
            shutil.copytree(root / extra, directory / extra, copy_function=os.link)
        else:
            os.link(root / extra, directory / extra)
        (directory / "Dockerfile").write_text(docker)
        subprocess.run(["docker", "build", "--progress=plain", "-t", tag, temp], check=True)
    print(f"{tag} built in {time.monotonic() - start:.1f}s", flush=True)


def build(root, image=None):
    tag, fixed, changing, base, overlay = split_site(root)
    if subprocess.run(
        ["docker", "image", "inspect", tag], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL
    ).returncode:
        layer(root, fixed, base, tag, "crystal-web-server")
    if image:
        layer(root, changing, overlay, image, "input")
    print(tag, flush=True)


if __name__ == "__main__":
    build(Path.cwd() / "image", *sys.argv[1:])
