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


def report(path):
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
    if len(crossings) != 6 or (last["map"], last["core_tile"]) != ("MnGrandMarais", [4, 9]):
        raise ValueError(f"unexpected walk {last}, crossings {crossings}")
    states = [e for e in walk if e["args"]["terrain_active"] and not e["args"]["progressive"]]
    detail = [e for e in states if e["ts"] >= surface]
    passes = {}
    for event in select("gpu.receipt"):
        for name, value in event["args"].items():
            if name.endswith("/elapsed_gpu"):
                passes.setdefault(name, []).append(value)
    return dict(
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
               CRYSTAL_LOADING_TRACE_PREFIX="startup.,movement.,pack.,region.,gpu.,presentation.frame,render.pipeline_inventory,render.frame")
    if args.gpu:
        env["CRYSTAL_WALK_DIAGNOSTICS"] = "1"
    command = [args.client.resolve(), args.pack.resolve(), "--map", "MnDuluth", "--x", "64",
               "--y", "8", "--orbit", "0", "--hour", "12", "--date", "2026-07-15",
               "--size", "2560x1600", "--measure", output, "--seconds", "6", "--walk", "north-shore"]
    png = output / "first-surface.png"
    start = time.perf_counter()
    env["CRYSTAL_LAUNCH_NS"] = str(time.time_ns())
    with subprocess.Popen(command, env=env, stdout=subprocess.DEVNULL) as process:
        while process.poll() is None and not png.exists():
            time.sleep(.002)
        first = (time.perf_counter() - start) * 1000 if png.exists() else None
        if process.wait():
            raise SystemExit(process.returncode)
    summary = json.dumps(dict(launch_to_png_creation_ms=first, **report(trace)), indent=2)
    (output / "summary.json").write_text(summary, encoding="utf-8")
    print(summary)


if __name__ == "__main__":
    main()
