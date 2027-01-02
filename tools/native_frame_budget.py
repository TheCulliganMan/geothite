"""Check isolated 2560x1600 native 3D profiles against the 60 Hz target."""

import argparse
import json
import math
from pathlib import Path


def fields(path):
    return dict(line.split("=", 1) for line in path.read_text().splitlines() if "=" in line)


def assess(directory):
    measurement = directory / "measurement"
    validation = fields(measurement / "validated-warmup.txt")
    if validation.get("validated_gpu_readback") != "true":
        raise ValueError("missing successful GPU validation")
    gpu = fields(measurement / "gpu-completions.txt")
    start, end = int(gpu["submitted_start"]), int(gpu["submitted_end"])
    seconds = float(gpu["observation_seconds"])
    if not math.isfinite(seconds) or seconds <= 0 or end <= start:
        raise ValueError("no timed GPU interval")
    rate = int(gpu["completed_in_interval"]) / seconds
    frames = {}
    with (directory / "profile.jsonl").open(encoding="utf-8") as lines:
        for line in lines:
            row = json.loads(line)
            if row["type"] == "frame" and start < row["id"] <= end:
                if row["id"] in frames:
                    raise ValueError("duplicate frame ID")
                frames[row["id"]] = row
    if len(frames) != end - start:
        raise ValueError("missing timed frames")
    rows = frames.values()
    if any(r["window_px"] != [2560, 1600] or r["dropped_frames"] for r in rows):
        raise ValueError("wrong output dimensions or dropped profile frames")
    if not any(r["draws_3d"] for r in rows):
        raise ValueError("missing native 3D draws")
    times = sorted(float(r["interval_ms"]) for r in rows)
    if any(not math.isfinite(t) or t <= 0 for t in times):
        raise ValueError("invalid frame interval")
    events = json.loads((directory / "loading.json").read_bytes())["traceEvents"]
    inventory = {e["args"]["frame"]: e["args"] for e in events
                 if e["name"] == "render.pipeline_inventory_after"}
    if start not in inventory or not frames.keys() <= inventory.keys():
        raise ValueError("incomplete pipeline inventory")
    baseline = inventory[start]["published_count"]
    new = max(inventory[i]["published_count"] for i in frames) - baseline
    errors = max(inventory[i]["error_count"] for i in frames)
    waiting = sum(bool(r["pipelines_waiting"]) for r in rows)
    hits = sum(e["name"] == "region.compiled_hit" for e in events)
    workers = sum(e["name"] == "region.worker" for e in events)
    rebuilt = sum(e["name"] == "region.build_source" for e in events)
    p95, p99 = (times[math.ceil(q * len(times)) - 1] for q in (0.95, 0.99))
    print(f"{directory}  {rate:.2f} GPU completions/s  {len(times)} frames  "
          f"p95 {p95:.2f}  p99 {p99:.2f}  worst {times[-1]:.2f} ms  "
          f"{hits}/{workers} compiled  {rebuilt} rebuilt  "
          f"{new} new pipelines  {waiting} frames waiting")
    failures = []
    if int(gpu["poll_errors"]) or rate < 60:
        failures.append("GPU completion budget")
    if p99 > 1000 / 60 or times[-1] >= 100:
        failures.append("frame budget")
    if new or errors or waiting:
        failures.append("shader warmup")
    if rebuilt or hits != workers or (not workers and any(r["scene"] == "field" for r in rows)):
        failures.append("compiled terrain coverage")
    if failures:
        raise ValueError(", ".join(failures))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profiles", nargs="+", type=Path)
    failed = False
    for directory in parser.parse_args().profiles:
        try:
            assess(directory)
        except (OSError, ValueError, TypeError, KeyError) as error:
            print(f"FAIL {directory}  {error}")
            failed = True
        else:
            print(f"PASS {directory}")
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
