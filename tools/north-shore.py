"""Measure an isolated native North Shore walk. Output must be a fresh directory."""
import argparse
import json
import math
import os
from pathlib import Path
import subprocess
import time


def distribution(samples):
    values = sorted(samples)
    if not values:
        return None
    return [round(values[math.ceil(p * len(values)) - 1], 3) for p in (.5, .95, .99, 1)]


def working_set(pid):
    """Sample the Windows peak working set without instrumenting game threads."""
    if os.name != "nt":
        return None
    import ctypes as c
    from ctypes import wintypes as w

    class Counters(c.Structure):
        _fields_ = [("size", w.DWORD), ("faults", w.DWORD), ("peak", c.c_size_t),
                    ("remaining", c.c_size_t * 7)]

    kernel = c.WinDLL("kernel32")
    kernel.OpenProcess.restype = w.HANDLE
    handle = kernel.OpenProcess(0x1000 | 0x10, False, pid)
    if not handle:
        return None
    try:
        info = Counters()
        if kernel.K32GetProcessMemoryInfo(w.HANDLE(handle), c.byref(info), c.sizeof(info)):
            return info.peak
    finally:
        kernel.CloseHandle(w.HANDLE(handle))
    return None


def report(path, reverse=False):
    trace = json.loads(path.read_bytes())
    if trace["droppedEvents"]:
        raise ValueError("incomplete loading trace")
    events = sorted(trace["traceEvents"], key=lambda e: e["ts"])

    def select(name):
        return [e for e in events if e["name"] == name]

    surface = select("startup.first_surface")[0]["ts"]
    walk = select("movement.sample")
    last = walk[-1]["args"]
    frames = [e for e in select("presentation.frame") if e["args"]["map"]]
    crossings = [(b["ts"] - a["ts"]) / 1000 for a, b in zip(frames, frames[1:])
                 if a["args"]["map"] != b["args"]["map"]]
    goal = ("MnDuluth", [64, 8]) if reverse else ("MnGrandMarais", [4, 9])
    if len(crossings) != 6 or (last["map"], last["core_tile"]) != goal:
        raise ValueError(f"unexpected walk {last}, crossings {crossings}")
    states = [e for e in walk if e["args"]["terrain_active"] and not e["args"]["progressive"]]
    detail = [e for e in states if e["ts"] >= surface]
    passes = {}
    for event in select("gpu.receipt"):
        for name, value in event["args"].items():
            if name.endswith("/elapsed_gpu"):
                passes.setdefault(name, []).append(value)
    detailed_readbacks = select("startup.detailed_readback")
    budget = [e["args"] for e in select("region.mesh_budget")]
    return dict(
        detailed_readback_ms=detailed_readbacks[-1]["ts"] / 1000 if detailed_readbacks else None,
        controller_tile_change_ms=next((e["ts"] / 1000 for e in walk
                                        if e["args"]["core_tile"] != [64, 8]), None),
        preparation_ms=distribution(e["args"]["seconds"] * 1000
                                    for e in select("world.preparation_latency")),
        grade_worker_ms=sum(e["dur"] for e in select("region.grade")) / 1000,
        installed_grades=len(select("region.installed_grade")),
        grade_jobs=len(select("region.grade")),
        camera_hzb=any(e["args"]["camera"] for e in select("gpu.hzb_enabled")),
        mesh_admission_us=distribution(b["cpu_us"] for b in budget),
        peak_admitted_bytes=max((b["bytes"] for b in budget), default=None),
        launch_to_trace_ms=select("startup.process")[0]["args"]["launch_to_trace_ms"],
        entry_thread=select("startup.entry_thread_total")[0]["args"],
        pack_open_ms=select("pack.verify")[0]["dur"] / 1000,
        runtime_ms=select("pack.load_runtime")[0]["dur"] / 1000,
        trace_readback_ms=surface / 1000,
        trace_detail_state_ms=states[0]["ts"] / 1000,
        detailed_ms=distribution(e["args"]["frame_ms"] for e in detail),
        all_ms=distribution(e["args"]["frame_ms"] for e in walk),
        crossings_ms=crossings,
        returns=sum(not a["args"]["progressive"] and b["args"]["progressive"]
                    for a, b in zip(walk, walk[1:])),
        held=sum(e["args"]["scene_held"] for e in frames),
        reused_draws=sum(e["args"]["reused"] for e in select("region.chunk_residency")),
        new_draws=sum(e["args"]["new"] for e in select("region.chunk_residency")),
        staged_bytes=sum(e["args"]["bytes"] for e in select("region.stage_gpu_meshes")),
        peak_mesh_slab_bytes=max((e["args"]["allocator_owned_bytes"]
                                  for e in select("gpu.mesh_buffers")), default=None),
        publish_call_ms=distribution(e["dur"] / 1000 for e in select("region.publish_cpu")),
        gpu_pass_ms={k: distribution(v) for k, v in passes.items()},
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("client", type=Path)
    parser.add_argument("pack", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--gpu", action="store_true")
    parser.add_argument("--reverse", action="store_true",
                        help="cross the Duluth boundary and return three times")
    parser.add_argument("--running", action="store_true")
    parser.add_argument("--camera-culling", action="store_true")
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True)
    trace = output / "walk.json"
    env = dict(os.environ, CRYSTAL_RENDER_QUALITY="high", CRYSTAL_RENDER_TEST_HEADLESS="1",
               CRYSTAL_RENDER_TEST_CAPTURE_TARGET="image", CRYSTAL_MEASURE_3D_VALIDATION="on",
               CRYSTAL_RENDER_TEST_UPDATE_POLICY="focused", CRYSTAL_RENDER_TEST_WALK_INPUT="synthetic",
               CRYSTAL_RENDER_TEST_WALK_STEPS="1", CRYSTAL_RENDER_TEST_ASYNC_WALK_PIPELINES="1",
               CRYSTAL_TRACE_PIPELINE_INVENTORY="1", CRYSTAL_MEASURE_PROGRESSIVE="1",
               CRYSTAL_LOADING_TRACE=str(trace),
               CRYSTAL_LOADING_TRACE_PREFIX="startup.,movement.,pack.,region.,world.preparation_latency,gpu.,presentation.frame,render.pipeline_inventory,render.frame")
    if args.running:
        env["CRYSTAL_RENDER_TEST_RUN"] = "1"
    if args.camera_culling:
        env.update(CRYSTAL_GPU_CULLING="camera", CRYSTAL_GPU_CULLING_TRACE="on",
                   CRYSTAL_TREE_DEPTH_PREPASS="on")
    if args.gpu:
        env["CRYSTAL_WALK_DIAGNOSTICS"] = "1"
    command = [args.client.resolve(), args.pack.resolve(), "--map", "MnDuluth", "--x", "64",
               "--y", "8", "--orbit", "0", "--hour", "12", "--date", "2026-07-15",
               "--size", "2560x1600", "--measure", output, "--seconds", "6", "--walk", "north-shore"]
    if args.reverse:
        command[-1] = ("U" * 12 + "D" * 12) * 3
    png = output / "first-surface.png"
    start = time.perf_counter()
    env["CRYSTAL_LAUNCH_NS"] = str(time.time_ns())
    with subprocess.Popen(command, env=env, stdout=subprocess.DEVNULL) as process:
        while process.poll() is None and not png.exists():
            time.sleep(.002)
        first = (time.perf_counter() - start) * 1000 if png.exists() else None
        peak = 0
        while process.poll() is None:
            peak = max(peak, working_set(process.pid) or 0)
            time.sleep(.2)
        if process.returncode:
            raise SystemExit(process.returncode)
    metrics = report(trace, args.reverse)
    if args.camera_culling and not metrics["camera_hzb"]:
        raise ValueError("camera culling was requested but did not activate")
    summary = json.dumps(dict(launch_to_png_creation_ms=first,
                              sampled_peak_working_set_bytes=peak or None, **metrics), indent=2)
    (output / "summary.json").write_text(summary, encoding="utf-8")
    print(summary)


if __name__ == "__main__":
    main()
