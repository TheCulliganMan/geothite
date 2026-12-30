"""Complete a private native candidate under the server's Geothite build lock."""
import importlib.util
import json
import os
from pathlib import Path
import sys

from desktop import replace_outputs, sha256


def require(condition, message):
    if not condition:
        raise ValueError(message)


def stage(live, root):
    candidate = Path("candidate").resolve()
    manifest = candidate / "northstar-release.json"
    # Run the existing verification code with the freshly generated release plan.
    os.link(manifest, "northstar-release.json")
    spec = importlib.util.spec_from_file_location("northstar_updates", "northstar-updates.py")
    updates = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(updates)
    plan = updates.PLAN
    desktop = plan["desktop"]
    parent = json.loads((live / "northstar-release.json").read_bytes())
    job = json.loads((candidate / "source.json").read_bytes())
    for field in ("raw", "hosted", "content", "edition"):
        require(plan[field] == parent[field], f"Wrong live {field}")
    require(job["raw"] == desktop["raw"] == plan["raw"], "Wrong native pack")
    require(desktop["previousVersion"] == parent["desktop"]["version"], "Wrong parent release")
    require(job["version"] == desktop["version"] > desktop["previousVersion"], "Stale version")
    platforms = set(job["platforms"])
    require(platforms in ({"linux"}, {"macos"}, {"linux", "macos"}, set(updates.INSTALLERS)),
            "Wrong targets")
    if "rendererSha256" in job:
        require(platforms == set(updates.INSTALLERS) and plan["rendererSha256"] == job["rendererSha256"],
                "A new browser renderer needs all three signed feeds")
        require(plan["version"] == desktop["version"] > plan["previousVersion"] == parent["version"],
                "Stale browser release")
    else:
        require(plan["rendererSha256"] == parent["rendererSha256"] and plan["version"] == parent["version"],
                "Changed browser identity in desktop-only release")
    origin = live / "image/web/downloads"
    downloads = candidate / "downloads"
    feeds = downloads / "updates"
    sums = downloads / "SHA256SUMS.txt"
    require(sha256(sums) == desktop["checksums"], "Wrong desktop checksum list")
    require(set(desktop["retained"]) == set(updates.INSTALLERS) - set(job["platforms"]),
            "Unmatched retained platforms")
    lines = sums.read_text().splitlines()
    require(len(lines) == len(updates.INSTALLERS), "Unexpected installer count")
    expected = set()
    for platform, filename in updates.INSTALLERS.items():
        signed = platform + ".signed"
        old = origin / "updates" / signed
        require(sha256(old) == job["parent"][platform], "Live manifest changed during packaging")
        if platform not in job["platforms"]:
            os.link(old, feeds / signed)
            os.link(origin / filename, downloads / filename)
            retained = desktop["retained"][platform]
            require(sha256(old) == retained["manifestSha256"], "Incorrect retained manifest")
        else:
            retained = desktop
        item = updates.read_manifest((feeds / signed).read_bytes(), platform)
        require(item["version"] == retained["version"] and item.get("views") == retained.get("views"),
                f"Wrong version or views for {platform}")
        require(item["rendererSha256"] == retained.get("rendererSha256", plan["rendererSha256"])
                and item["files"][1] == plan["raw"] and item["hosted"] == plan["hosted"],
                f"Unpaired web inputs for {platform}")
        require(sha256(downloads / filename) == item["installer"]
                and lines.count(item["installer"] + "  " + filename) == 1, f"Bad installer {filename}")
        expected.add(signed)
        for blob in item["files"]:
            if blob in expected:
                continue
            target = feeds / blob
            if not target.exists() and (platform not in job["platforms"] or blob == plan["raw"]):
                os.link(origin / "updates" / blob, target)
            require(0 < target.stat().st_size <= updates.UPDATE_FILE_LIMIT and sha256(target) == blob, f"Bad update blob {blob}")
            expected.add(blob)
    require({p.name for p in feeds.iterdir()} == expected, "Unexpected update file")
    require({p.name for p in downloads.iterdir()} == {*updates.INSTALLERS.values(), "updates", sums.name},
            "Unexpected public file")
    require(not any(p.is_symlink() for p in candidate.rglob("*")), "Unexpected link in candidate")
    destination = root / "native-candidate"
    if destination.exists() or destination.is_symlink():
        require(not destination.is_symlink() and (destination / "source.json").is_file()
                and "parent" in json.loads((destination / "source.json").read_bytes()),
                "Refusing to replace an unmanaged directory")
    replace_outputs([(candidate, destination)])
    print(destination)


if __name__ == "__main__":
    stage(Path(sys.argv[1]), Path(sys.argv[2]))
