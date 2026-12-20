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


class CounterItem(ct.Structure):
    # PDH_FMT_COUNTERVALUE_ITEM_W with the PDH_FMT_LARGE union member.
    _fields_ = [("name", ct.c_wchar_p), ("status", ct.c_uint32), ("value", ct.c_int64)]


class GpuMemory:
    """Sample per-adapter WDDM process counters. Missing counters stay blank."""

    def __init__(self):
        self.pdh = ct.WinDLL("pdh")
        self.query = ct.c_void_p()
        self.counters = []
        if self.pdh.PdhOpenQueryW(None, 0, ct.byref(self.query)):
            return
        for kind in ("Dedicated", "Shared"):
            counter = ct.c_void_p()
            path = rf"\GPU Process Memory(*)\{kind} Usage"
            if self.pdh.PdhAddEnglishCounterW(self.query, path, 0, ct.byref(counter)):
                return
            self.counters.append(counter)

    def read(self, pid):
        if len(self.counters) != 2 or self.pdh.PdhCollectQueryData(self.query):
            return None, None
        return tuple(self.total(counter, f"pid_{pid}_") for counter in self.counters)

    def total(self, counter, prefix):
        size, count = ct.c_uint32(), ct.c_uint32()
        args = counter, 0x400, ct.byref(size), ct.byref(count)
        self.pdh.PdhGetFormattedCounterArrayW(*args, None)
        if not size.value:
            return None
        buffer = ct.create_string_buffer(size.value)
        if self.pdh.PdhGetFormattedCounterArrayW(*args, buffer):
            return None
        items = (CounterItem * count.value).from_buffer(buffer)
        values = [i.value for i in items if i.status in (0, 1) and i.name.startswith(prefix)]
        return sum(values) if values else None

    def close(self):
        if self.query:
            self.pdh.PdhCloseQuery(self.query)


def timing(trace, launch_ns, seconds):
    if not trace.exists():
        return {"frame_trace": "unavailable, verify startup independently"}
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
            if kind in ("main", "render"):
                continue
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
    first_title = next((ms for ms, scene, _ in changes if scene == "title"), None)
    return {
        "stage_edges_ms": stages,
        "scene_changes_ms": changes,
        "first_update_ms": frames[0][0],
        "first_title_state_ms": first_title,
        "image_samples_ms_count_cpu_bytes": images,
        "last_5s_intervals": len(intervals),
        "last_5s_frame_ms": {
            f"p{p}": intervals[math.ceil(len(intervals) * p / 100) - 1]
            for p in (50, 95, 99)
        },
    }


def door_key(pid, direction, pressed):
    """Send an isolated arrow message only to this capture's Northstar window."""
    user = ct.WinDLL("user32", use_last_error=True)
    user.FindWindowExW.restype = ct.c_void_p
    window = None
    while True:
        window = user.FindWindowExW(None, ct.c_void_p(window), None, "Northstar")
        if not window:
            raise RuntimeError("missing fixture window")
        owner = ct.c_uint32()
        user.GetWindowThreadProcessId(ct.c_void_p(window), ct.byref(owner))
        if owner.value == pid:
            key, scan = {"up": (0x26, 0x48), "down": (0x28, 0x50)}[direction]
            flags = (0x01000001 if pressed else 0xC1000001) | (scan << 16)
            if not user.PostMessageW(ct.c_void_p(window), 0x100 if pressed else 0x101, key, flags):
                raise ct.WinError(ct.get_last_error())
            return


def latest_scene(trace):
    """Read a bounded tail, ignoring incomplete lines and timing markers."""
    if not trace.exists():
        return None
    with trace.open("rb") as stream:
        stream.seek(max(0, stream.seek(0, 2) - 8192))
        for line in reversed(stream.read().split(b"\n")[:-1]):
            if line.startswith(b"frame,"):
                return line.split(b",", 4)[2:4]
    return None


def sample(command, output, seconds, scratch, warp, revisit, gpu_counters, cpu_only):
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
    env.pop("GEOTHITE_2D_WARP", None)  # The instrumented baseline had an internal driver.
    env.pop("GEOTHITE_2D_CPU_ONLY", None)
    if cpu_only:
        env["GEOTHITE_2D_CPU_ONLY"] = "revisit" if revisit else "idle"
    door_at = None
    route = [(b"MnDuluth", "up")] if warp else []
    if cpu_only:
        route.clear()
    elif revisit:
        route.extend([(b"MnDuluthHillHouse", "down"), (b"MnDuluth", "up")])
    presses = []
    held = None
    rows = []
    with output.open("x", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["elapsed_s", "private_bytes", "private_ws_bytes", "ws_bytes", "cpu_s",
                         "gpu_dedicated_bytes", "gpu_shared_bytes"])
        gpu = GpuMemory() if gpu_counters else None
        next_gpu = 0
        launch_ns = time.time_ns()
        start = time.perf_counter()
        client = subprocess.Popen(command, env=env, stdout=subprocess.DEVNULL)
        try:
            while (elapsed := time.perf_counter() - start) < seconds:
                if client.poll() is not None:
                    raise RuntimeError(f"early exit {client.returncode}")
                if held is not None and elapsed >= presses[-1] + 0.4:
                    door_key(client.pid, held, False)
                    held = None
                if held is None and route and (door_at is None or elapsed >= door_at):
                    expected, direction = route[0]
                    if latest_scene(trace) != [b"field", expected]:
                        door_at = None
                    elif door_at is None:
                        door_at = elapsed + 1
                    else:
                        presses.append(time.perf_counter() - start)
                        door_key(client.pid, direction, True)
                        held = direction
                        route.pop(0)
                        door_at = None
                if not read(int(client._handle), ct.byref(counters), ct.sizeof(counters)):
                    raise ct.WinError(ct.get_last_error())
                if not times(int(client._handle), *clocks):
                    raise ct.WinError(ct.get_last_error())
                cpu = (clocks[2].value + clocks[3].value) / 1e7
                usage = (None, None)
                if gpu is not None and elapsed >= next_gpu:
                    usage = gpu.read(client.pid)
                    next_gpu = elapsed + 0.5
                row = elapsed, counters.private, counters.private_ws, counters.ws, cpu, *usage
                rows.append(row)
                writer.writerow(row)
                time.sleep(0.02)
        finally:
            if client.poll() is None:
                client.terminate()
            if gpu is not None:
                gpu.close()
            # Popen's context manager waits indefinitely when a driver
            # stalls during process teardown. Keep failed captures bounded.
            client.wait(timeout=5)
    if not rows or not rows[-1][2]:
        raise RuntimeError("private working set unavailable, requires EX2 support")
    tail = [row for row in rows if row[0] >= seconds - 5]
    trace_data = timing(trace, launch_ns, seconds)
    if cpu_only:
        edges = trace_data.get("stage_edges_ms", [])
        if not any(name == "cpu.only" for _, _, name in edges):
            raise ValueError("missing CPU-only marker")
        presses = [ms / 1000 for ms, _, name in edges if name == "fixture.press"]
    result = {
        "cpu_only": cpu_only,
        "pid": client.pid,
        "samples": len(rows),
        "door_input_s": presses[0] if presses else None,
        "door_inputs_s": presses,
        "cpu_s": rows[-1][4],
        "last_5s_cpu_cores": (tail[-1][4] - tail[0][4]) / (tail[-1][0] - tail[0][0]),
        **trace_data,
    }
    for index, name in enumerate(("private", "private_ws", "ws"), 1):
        result[name + "_sampled_peak_mib"] = max(r[index] for r in rows) / 2**20
        result[name + "_last_5s_median_mib"] = statistics.median(r[index] for r in tail) / 2**20
    for index, name in enumerate(("gpu_dedicated", "gpu_shared"), 5):
        values = [r[index] for r in rows if r[index] is not None]
        steady = [r[index] for r in tail if r[index] is not None]
        result[name + "_sampled_peak_mib"] = max(values) / 2**20 if values else None
        result[name + "_last_5s_median_mib"] = statistics.median(steady) / 2**20 if steady else None
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    parser.add_argument("pack", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--fixture", type=Path)
    parser.add_argument("--warp", action="store_true", help="enter the Duluth fixture door")
    parser.add_argument("--no-gpu-counters", action="store_true",
                        help="omit optional GPU counters on hosts with unavailable WDDM sampling")
    parser.add_argument("--revisit", action="store_true", help="exit and reenter the same fixture door once")
    parser.add_argument("--seconds", type=int, default=30, choices=range(10, 121), metavar="10..120")
    parser.add_argument("--cpu-only", action="store_true",
                        help="drive main-world composition without a window or GPU")
    args = parser.parse_args()
    if args.cpu_only and args.warp and not args.revisit:
        parser.error("CPU-only door capture requires --warp --revisit")
    if args.warp and not args.fixture:
        parser.error("--warp requires a fixture")
    if args.revisit and (not args.warp or args.seconds < 15):
        parser.error("--revisit requires --warp, its disposable fixture and at least 15 seconds")
    with tempfile.TemporaryDirectory() as scratch:
        slot = Path(scratch) / "profile.crystalsave"
        command = [args.exe.resolve(), "--pack", args.pack.resolve(), "--save-path", slot]
        if args.fixture:
            shutil.copyfile(args.fixture, slot)
            command.extend(["--load-save", slot])
        result = sample(command, args.output, args.seconds, scratch, args.warp, args.revisit,
                        not (args.no_gpu_counters or args.cpu_only), args.cpu_only)
    changes = result.get("scene_changes_ms", [])
    if args.warp:
        if not changes or changes[-1][2] != "MnDuluthHillHouse" or result["door_input_s"] is None:
            raise ValueError(f"expected Duluth Hill House arrival, observed {changes}")
        first_house = next(ms for ms, _, area in changes if area == "MnDuluthHillHouse")
        result["door_to_house_ms"] = first_house - 1000 * result["door_input_s"]
    if args.revisit:
        presses = result["door_inputs_s"]
        expected = ["MnDuluth", "MnDuluthHillHouse"] * 2
        if len(presses) != 3 or [area for _, _, area in changes] != expected:
            raise ValueError(f"expected exactly one Duluth house revisit, observed {changes}")
        result["revisit_to_house_ms"] = changes[-1][0] - 1000 * presses[-1]
        hits = [ms for ms, edge, name in result["stage_edges_ms"]
                if name == "room.restore" and edge == "end"
                and presses[-1] * 1000 <= ms <= changes[-1][0]]
        result["revisit_cache_hit"] = bool(hits)
    # Hash after sampling to avoid warming the filesystem before launch.
    for key in ("exe", "pack", "fixture"):
        path = getattr(args, key)
        if path:
            with path.open("rb") as source:
                result[key + "_sha256"] = hashlib.file_digest(source, "sha256").hexdigest()
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
