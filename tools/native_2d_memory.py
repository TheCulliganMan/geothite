"""Sample one Windows client, using only a disposable title slot or fixture copy."""

import argparse
import csv
import ctypes as ct
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import tempfile
import time


class Memory(ct.Structure):
    # PROCESS_MEMORY_COUNTERS_EX2 (64-bit Windows).
    _fields_ = [
        ("cb", ct.c_uint32),
        ("faults", ct.c_uint32),
        ("peak_ws", ct.c_size_t),
        ("ws", ct.c_size_t),
        ("quota", ct.c_size_t * 4),
        ("pagefile", ct.c_size_t),
        ("peak_pagefile", ct.c_size_t),
        ("private", ct.c_size_t),
        ("private_ws", ct.c_size_t),
        ("shared_commit", ct.c_uint64),
    ]


def timing(trace, launch_ns, seconds):
    if not trace.exists():
        return {"frame_trace": "unavailable"}
    frames = []
    stages = []
    images = []
    with trace.open(encoding="utf-8") as stream:
        origin = int(next(stream).strip().split(",")[1]) - launch_ns
        for line in stream:
            if not line.endswith("\n"):
                break  # Termination may interrupt the last write.
            kind, ns, payload = line.rstrip().split(",", 2)
            ms = (origin + int(ns)) / 1e6
            if kind != "frame":
                stages.append([ms, kind, payload])
                continue
            scene, rest = payload.split(",", 1)
            area, count, pixels, index = rest.rsplit(",", 3)
            if int(index) != len(frames):
                raise ValueError("missing frame records")
            if int(index) % 60 == 0:
                images.append([ms, int(count), int(pixels)])
            frames.append((ms, scene, area))
    if not frames or frames[-1][0] < seconds * 1000 - 1000:
        raise ValueError("incomplete frame trace")
    changes = []
    intervals = []
    previous = None
    for frame in frames:
        if previous is None or frame[1:] != previous[1:]:
            changes.append(frame)
        elif previous[0] >= (seconds - 5) * 1000:
            intervals.append(frame[0] - previous[0])
        previous = frame
    intervals.sort()
    if not intervals or changes[-1][0] > (seconds - 5) * 1000:
        raise ValueError("no stable final five-second scene")
    return {
        "stage_edges_ms": stages,
        "scene_changes_ms": changes,
        "image_samples_ms_count_cpu_bytes": images,
        "last_5s_intervals": len(intervals),
        "last_5s_frame_ms": {
            f"p{p}": intervals[math.ceil(len(intervals) * p / 100) - 1]
            for p in (50, 95, 99)
        },
    }


def sample(command, output, seconds, scratch, warp):
    kernel = ct.WinDLL("kernel32", use_last_error=True)
    read = kernel.K32GetProcessMemoryInfo
    read.argtypes = [ct.c_void_p, ct.POINTER(Memory), ct.c_uint32]
    counters = Memory(cb=ct.sizeof(Memory))
    times = kernel.GetProcessTimes
    times.argtypes = [ct.c_void_p] + [ct.POINTER(ct.c_uint64)] * 4
    clocks = [ct.c_uint64() for _ in range(4)]
    trace = output.with_suffix(".frames")
    if trace.exists():
        raise FileExistsError(trace)
    env = dict(os.environ, GEOTHITE_2D_TRACE=str(trace.resolve()), TEMP=scratch, TMP=scratch)
    env.pop("GEOTHITE_2D_FIXTURES", None)
    env.pop("GEOTHITE_2D_WARP", None)
    if warp:
        env["GEOTHITE_2D_WARP"] = "1"
    rows = []
    with output.open("x", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["elapsed_s", "private_bytes", "private_ws_bytes", "ws_bytes", "cpu_s"])
        launch_ns = time.time_ns()
        start = time.perf_counter()
        with subprocess.Popen(command, env=env, stdout=subprocess.DEVNULL) as client:
            try:
                while (elapsed := time.perf_counter() - start) < seconds:
                    if client.poll() is not None:
                        raise RuntimeError(f"early exit {client.returncode}")
                    if not read(int(client._handle), ct.byref(counters), ct.sizeof(counters)):
                        raise ct.WinError(ct.get_last_error())
                    if not times(int(client._handle), *clocks):
                        raise ct.WinError(ct.get_last_error())
                    cpu = (clocks[2].value + clocks[3].value) / 1e7
                    row = elapsed, counters.private, counters.private_ws, counters.ws, cpu
                    rows.append(row)
                    writer.writerow(row)
                    time.sleep(0.02)
            finally:
                if client.poll() is None:
                    client.terminate()
    if not rows or not rows[-1][2]:
        raise RuntimeError("private working set unavailable, requires EX2 support")
    tail = [row for row in rows if row[0] >= seconds - 5]
    result = {
        "pid": client.pid,
        "samples": len(rows),
        "cpu_s": rows[-1][4],
        "last_5s_cpu_cores": (tail[-1][4] - tail[0][4]) / (tail[-1][0] - tail[0][0]),
        **timing(trace, launch_ns, seconds),
    }
    for index, name in enumerate(("private", "private_ws", "ws"), 1):
        result[name + "_sampled_peak_mib"] = max(r[index] for r in rows) / 2**20
        result[name + "_last_5s_median_mib"] = statistics.median(r[index] for r in tail) / 2**20
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    parser.add_argument("pack", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--fixture", type=Path)
    parser.add_argument("--warp", action="store_true", help="enter the Duluth fixture door")
    parser.add_argument("--seconds", type=int, default=30, choices=range(10, 121), metavar="10..120")
    args = parser.parse_args()
    if args.warp and not args.fixture:
        parser.error("--warp requires a fixture")
    with tempfile.TemporaryDirectory() as scratch:
        slot = Path(scratch) / "profile.crystalsave"
        command = [args.exe.resolve(), "--pack", args.pack.resolve(), "--save-path", slot]
        if args.fixture:
            shutil.copyfile(args.fixture, slot)
            command.extend(["--load-save", slot])
        result = sample(command, args.output, args.seconds, scratch, args.warp)
    changes = result.get("scene_changes_ms", [])
    if args.warp and not any(row[2] == "MnDuluthHillHouse" for row in changes):
        raise ValueError(f"expected Duluth Hill House arrival, observed {changes}")
    # Hash after sampling to avoid warming the filesystem before launch.
    for key in ("exe", "pack", "fixture"):
        path = getattr(args, key)
        if path:
            with path.open("rb") as source:
                result[key + "_sha256"] = hashlib.file_digest(source, "sha256").hexdigest()
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
