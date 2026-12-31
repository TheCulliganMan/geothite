"""Collect paired native Minnesota views or compare two scoped art passes."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

from PIL import Image, ImageChops

PLAN = Path(__file__).resolve().parents[1]
ROOT = PLAN.parents[1]
VIEWS = ("2d", "3d")


def sha(path):
    with path.open("rb") as stream:
        digest = hashlib.sha256()
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
        return digest.hexdigest()


def selected(path, ids):
    with path.open(newline="", encoding="utf-8") as stream:
        rows = list(csv.DictReader(stream))
    by_id = {row["id"]: row for row in rows}
    if len(by_id) != len(rows) or len(ids) != len(set(ids)):
        raise ValueError("Duplicate viewpoint")
    for key in ids:
        if key not in by_id or not re.fullmatch("[a-z0-9_-]+", key):
            raise ValueError(f"Invalid viewpoint {key}")
    return {key: {k: by_id[key][k] for k in ("map", "x", "y", "rotation", "pitch")}
            for key in ids}


def render(args, key, shot):
    env = {k: v for k, v in os.environ.items() if not k.startswith("CRYSTAL_RENDER_TEST_")}
    env.update(CRYSTAL_RENDER_TEST_HEADLESS="1", CRYSTAL_RENDER_TEST_CAPTURE_TARGET="image",
               CRYSTAL_RENDER_TEST_CAPTURE_TIMEOUT_SECS="180",
               CRYSTAL_RENDER_TEST_CAMERA="1 {rotation} {pitch} 1".format(**shot))
    stem = key
    with tempfile.TemporaryDirectory(dir=args.out) as folder:
        image = Path(folder) / f"{stem}.png"
        cmd = [str(args.binary.resolve()), "--pack", str(args.pack.resolve()),
               "--map", shot["map"], "--x", shot["x"], "--y", shot["y"],
               "--view", "both", "--date", args.date, "--hour", str(args.hour),
               "--screenshot", str(image)]
        log = args.out / f"{stem}.log"
        with log.open("wb") as stream:
            result = subprocess.run(cmd, cwd=ROOT, env=env, stdout=stream,
                                    stderr=subprocess.STDOUT, timeout=220)
        text = log.read_text(errors="replace")
        where = "rendering {map} at ({x}, {y}) in ".format(**shot) + "2D + 3D"
        if result.returncode or where not in text or text.count("verified visible Bevy screenshot") < 2:
            raise RuntimeError(f"Invalid capture. See {log}")
        files = {}
        for view, suffix in (("2d", "2d"), ("3d", "2.5d")):
            source = Path(folder) / f"{key}-{suffix}.png"
            with Image.open(source) as frame:
                frame.load()
            dest = args.out / f"{key}-{view}.png"
            source.replace(dest)
            files[dest.name] = sha(dest)
        return files


def capture(args):
    shots = selected(args.views, args.ids)
    args.out = args.out.resolve()
    args.out.mkdir(parents=True, exist_ok=False)
    record = dict(pack=sha(args.pack), binary=sha(args.binary), date=args.date,
                  hour=args.hour, shots=shots, files={})
    for key, shot in shots.items():
        print(key, flush=True)
        record["files"].update(render(args, key, shot))
    (args.out / "receipt.json").write_text(json.dumps(record, indent=2))


def compare(args):
    folders = (args.before, args.after)
    a, b = records = [json.loads((p / "receipt.json").read_text()) for p in folders]
    if not a["shots"] or any(a[k] != b[k] for k in ("pack", "date", "hour", "shots")):
        raise ValueError("Use identical pack, time and viewpoints for renderer comparisons")
    changed = []
    for key in a["shots"]:
        if not re.fullmatch("[a-z0-9_-]+", key):
            raise ValueError(key)
        for view in VIEWS:
            name = f"{key}-{view}.png"
            frames = []
            for folder, record in zip(folders, records):
                path = folder / name
                if sha(path) != record["files"][name]:
                    raise ValueError(f"Image differs from receipt: {path}")
                with Image.open(path) as image:
                    frames.append(image.convert("RGBA"))
            if frames[0].size != frames[1].size:
                raise ValueError(f"Resolution changed for {name}")
            channels = ImageChops.difference(*frames).split()
            mask = channels[0]
            for channel in channels[1:]:
                mask = ImageChops.lighter(mask, channel)
            count = sum(mask.histogram()[1:])
            print(f"{name}: {count} changed pixels")
            if view == "2d" and count:
                changed.append(key)
                if args.differences:
                    args.differences.mkdir(parents=True, exist_ok=True)
                    mask.save(args.differences / f"{key}-2d-difference.png")
    if changed:
        raise SystemExit("Review native 2D changes in " + ", ".join(changed))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(required=True)
    run = commands.add_parser("capture")
    run.add_argument("--binary", type=Path, required=True)
    run.add_argument("--pack", type=Path, required=True)
    run.add_argument("--out", type=Path, required=True)
    run.add_argument("--views", type=Path, default=PLAN / "first-person.csv")
    run.add_argument("--date", default="2026-07-15")
    run.add_argument("--hour", type=int, default=14)
    run.add_argument("ids", nargs="+")
    run.set_defaults(action=capture)
    diff = commands.add_parser("compare")
    diff.add_argument("before", type=Path)
    diff.add_argument("after", type=Path)
    diff.add_argument("--differences", type=Path)
    diff.set_defaults(action=compare)
    args = parser.parse_args()
    args.action(args)


if __name__ == "__main__":
    main()
