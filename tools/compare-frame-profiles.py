"""Summarize native frame captures and compare matching scenes across builds."""

import argparse
from collections import defaultdict, deque
import heapq
import json
import math
from pathlib import Path
import sys


BUDGET = 1000 / 60


def records(path):
    with path.open(encoding="utf-8") as source:
        for number, line in enumerate(source, 1):
            try:
                yield json.loads(line)
            except json.JSONDecodeError as error:
                raise ValueError(f"{path} line {number} contains incomplete JSON") from error


def scene(row):
    def size(key):
        return "x".join(map(str, row.get(key) or []))

    return " ".join(filter(None, (row["map"], row["scene"], size("window_px"), size("battle_target_px"))))


def percentile(sorted_values, rank):
    return sorted_values[math.ceil(len(sorted_values) * rank / 100) - 1]


def summarize(path, options):
    groups = defaultdict(list)
    entries = defaultdict(list)
    waits = defaultdict(list)
    preparation = defaultdict(list)
    terrain_cells = defaultdict(lambda: [0, 0])
    worst = []
    adapter = None
    lost = (0, 0)
    last_frame = None
    peak_dispatch = 0
    for index, row in enumerate(records(path)):
        if row["type"] == "adapter":
            adapter = (row["name"], row["backend"])
        elif row["type"] == "battle_entry":
            if not options.map or options.map == row["map"]:
                # The writer emits this summary immediately after its end
                # frame. Never attribute a dropped or interrupted reveal.
                if (last_frame and last_frame["id"] == row.get("end_frame")
                        and last_frame["scene"] in ("battle", "battle_source")
                        and last_frame["interval_ms"] is not None):
                    row["reveal_ms"] = last_frame["interval_ms"]
                    row["reveal_field_ms"] = last_frame.get("main_phases_ms", {}).get("frame.playfield", 0)
                    row["reveal_views_ms"] = last_frame.get("render_phases_ms", {}).get("render.prepare_views", 0)
                    if peak_dispatch:
                        row["peak_dispatch_ms"] = peak_dispatch
                entries[(row["map"], row["outcome"])].append(row)
        elif row["type"] == "operation" and row["name"] == "battle.worker_wait":
            # Dispatch can precede the first entry frame. A wait has no reliable
            # map or scene identity, so only aggregate it for an unfiltered run.
            if not options.map and not options.scene:
                job = (row.get("detail") or {}).get("kind", "unknown")
                waits[job].append(row["duration_ms"])
        elif row["type"] == "operation" and not options.scene:
            # Jobs can cross several scenes. Only attribute jobs to a map
            # when the producer explicitly provided the name.
            detail = row.get("detail") or {}
            if options.map and detail.get("map") != options.map:
                continue
            name = row["name"]
            if name in ("world.source_atlas", "world.prepare_window", "world.tileset_decode",
                        "world.projection_wait", "world.project_preload", "world.bind_preload",
                        "world.resolve_drawings"):
                name += " / " + detail.get("kind", "unknown")
            elif name in ("world.source_pixels", "world.publish_tiles"):
                cells = detail.get("cells", 0)
                updated = detail.get("updated", cells)
                if cells:
                    name += " / " + detail.get("kind", "slide" if updated < cells else "full")
                    terrain_cells[name][0] += updated
                    terrain_cells[name][1] += cells
            elif name not in ("audio.prepare", "battle.wild_hold",
                              "world.present_source_atlas", "world.tileset_publish", "world.room_catalog",
                              "world.release_tiles", "region.grade", "region.installed_grade",
                              "region.grade_evidence", "region.grade_connected", "region.grade_sources",
                              "region.resolve_legacy_terraces", "battle.prepare_stage",
                              "battle.species_prewarm", "battle.cold_sheet", "battle.preview_trainer",
                              "battle.prepare_models", "battle.prepare_pictures", "battle.species_build",
                              "battle.paint_overlay",
                              "battle.prefetch_mesh", "battle.prepare_mesh", "battle.establish_camera"):
                continue
            preparation[name].append(row["duration_ms"])
        elif row["type"] == "frame":
            if not last_frame or last_frame["scene"] not in ("battle_entry", "battle_ready"):
                peak_dispatch = 0
            peak_dispatch = max(peak_dispatch, row.get("main_phases_ms", {}).get("frame.audio_dispatch", 0))
            last_frame = row
            lost = (row["dropped_frames"], row.get("dropped_events", 0))
            gap = row["interval_ms"]
            if gap is None or (options.map and options.map != row["map"]):
                continue
            if options.scene and options.scene != row["scene"]:
                continue
            groups[scene(row)].append(gap)
            item = (gap, index, row)
            if len(worst) < options.worst:
                heapq.heappush(worst, item)
            elif worst and gap > worst[0][0]:
                heapq.heapreplace(worst, item)
    if not groups:
        raise ValueError(f"{path} has no matching render intervals")
    if any(lost):
        print(f"Warning — {path} dropped {lost[0]} frame rows and {lost[1]} events", file=sys.stderr)
    for values in groups.values():
        values.sort()
    frames = [row for _, _, row in sorted(worst, reverse=True)]
    return adapter, groups, entries, waits, preparation, terrain_cells, frames


def explain(path, frames):
    if not frames:
        return
    by_id = {frame["id"]: frame for frame in frames}
    work = defaultdict(list)
    for row in records(path):
        kind = row["type"]
        if kind in ("passes", "queue") and row["id"] in by_id:
            by_id[row["id"]][kind] = row
        elif kind in ("operation", "system"):
            start = row["start_ms"]
            end = start + row["duration_ms"]
            for frame in frames:
                right = frame["elapsed_ms"]
                overlap = min(right, end) - max(right - frame["interval_ms"], start)
                if overlap > 0:
                    detail = row.get("detail") or {}
                    item = (detail.get("species") or detail.get("map") or detail.get("lineup")
                            or detail.get("asset") or detail.get("kind") or "")
                    label = row["name"] + (" commands" if row.get("commands") else "")
                    work[frame["id"], kind].append((overlap, label, str(item)))
    print("\nSlowest frames and overlapping work (ms)")
    for frame in frames:
        frame_id = frame["id"]
        print(f"\n#{frame_id}  {scene(frame)}  {frame['interval_ms']:.2f} ms"
              f"    main {frame['main_ms']:.2f}    render {frame['render_ms']:.2f}"
              f"    outside {frame['outside_render_ms']:.2f}")
        for kind, key in (("main", "main_phases_ms"), ("render", "render_phases_ms"), ("GPU", "gpu_ms")):
            phases = frame.get("passes", {}) if kind == "GPU" else frame
            ranked = sorted(((ms, name) for name, ms in phases.get(key, {}).items()
                             if name not in ("frame.main", "render.frame")), reverse=True)
            if ranked:
                print(f"  {kind:<10}" + "    ".join(f"{name} {ms:.2f}" for ms, name in ranked[:4]))
        for kind in ("system", "operation"):
            events = sorted(work[frame_id, kind], reverse=True)[:4]
            if events:
                print(f"  {kind:<10}" + "    ".join(f"{name} {item} {ms:.2f}" for ms, name, item in events))
        staged = frame.get("terrain_uploads", {})
        print(f"  terrain   {staged.get('bytes', 0) / 1024:.0f} KiB staged"
              f"    {staged.get('reused', 0)} reused    {frame.get('pipelines_waiting', 0)} pipelines waiting")
        if frame.get("allocations"):
            traffic = frame["allocations"]
            print(f"  heap      {traffic['allocations']} allocations    {traffic['allocated_bytes'] / 1024:.0f} KiB")
        if "queue" in frame:
            print(f"  callback  {frame['queue']['callback_ms']:.2f} ms")


def timing_summary(values, previous, rank):
    current = percentile(sorted(values), rank)
    if not previous:
        return f"p{rank} {current:.2f}"
    delta = current - percentile(sorted(previous), rank)
    return f"p{rank} {current:.2f}  Δp{rank} {delta:+.2f}"


def report_entries(entries, old_entries):
    print("\nBattle entry including animation (ms). Dependency times can overlap.")
    for key, rows in sorted(entries.items()):
        old = old_entries.get(key, [])
        durations = [row["duration_ms"] for row in rows]
        total = timing_summary(durations, [row["duration_ms"] for row in old], 50)
        print(f"  {key[0]} → {key[1]}    n {len(rows)}  {total}  max {max(durations):.2f}")
        worst = max(rows, key=lambda row: row.get("max_ms", 0))
        if "worst_frame" in worst and "max_ms" in worst:
            print(f"    worst interval {worst['max_ms']:.2f} at frame #{worst['worst_frame']}")
        dependencies = []
        for name in ("models_pending", "trainers", "terrain", "camera", "meshes", "stage",
                     "ready_field_on", "ready_field_off",
                     "reveal", "reveal_field", "reveal_views", "peak_dispatch"):
            field = name + "_ms"
            values = [row[field] for row in rows if field in row]
            previous = [row[field] for row in old if field in row]
            if values and (name.startswith("ready_field_") or any(values) or any(previous)):
                dependencies.append((percentile(sorted(values), 95), name, values, previous))
        for _, name, values, previous in sorted(dependencies, reverse=True):
            print(f"    {name:<16} {timing_summary(values, previous, 95)}  max {max(values):.2f}")


def crossings(path, selected_map):
    """Keep the two sides of a field transition distinct from the first render interval."""
    recent = deque()
    results = defaultdict(list)
    active = None
    for row in records(path):
        if row["type"] != "frame":
            continue
        if row["scene"] != "field" or not row["map"] or row["interval_ms"] is None:
            recent.clear()
            active = None
            continue
        now = row["elapsed_ms"]
        if recent and recent[-1]["map"] != row["map"]:
            previous = recent[-1]
            active = None
            if (not selected_map or selected_map == row["map"]) and previous["id"] + 1 == row["id"]:
                # Anchor the approach to the last outdoor interval. A long first
                # frame should not push all of the approach out of the sample.
                key = (previous["map"], row["map"], tuple(row.get("window_px") or ()))
                # The controller can commit before the rendered map changes.
                # Include the first destination frame in both phase searches.
                phases = [frame["main_phases_ms"] for frame in recent]
                phases.append(row["main_phases_ms"])
                active = {
                    "id": row["id"], "start": now, "first": row["interval_ms"],
                    "before": max(frame["interval_ms"] for frame in recent),
                    "preload": max(frame["main_phases_ms"].get("world.prepare_sources", 0)
                                   for frame in recent),
                    "scan": row["main_phases_ms"].get("frame.visual_source_scan", 0),
                    "depart": max(p.get("frame.departure_scene", 0) for p in phases),
                    "arrival": max((p["world.arrival"] for p in phases if "world.arrival" in p),
                                   default=None),
                    "after": None,
                }
                results[key].append(active)
            recent.clear()
        elif active:
            if now - row["interval_ms"] >= active["start"] + 500:
                active = None
            else:
                active["after"] = max(active["after"] or 0, row["interval_ms"])
                if "world.arrival" in row["main_phases_ms"]:
                    active["arrival"] = max(active["arrival"] or 0, row["main_phases_ms"]["world.arrival"])
        recent.append(row)
        while now - recent[0]["elapsed_ms"] > 750:
            recent.popleft()
    return results


def report_crossings(options):
    current = crossings(options.capture, options.map)
    if not current:
        return
    previous = crossings(options.baseline, options.map) if options.baseline else {}
    print("\nMap changes in ms   approach and following columns show maximum intervals")
    print("   frame   approach   first   following   preload   depart   arrival   scan   Δfirst   route")
    for key, events in current.items():
        old = previous.get(key, [])
        for index, event in enumerate(events):
            delta = f"{event['first'] - old[index]['first']:+.2f}" if index < len(old) else "—"
            after = f"{event['after']:.2f}" if event["after"] is not None else "—"
            arrival = f"{event['arrival']:.2f}" if event["arrival"] is not None else "—"
            print(f"{event['id']:8} {event['before']:10.2f} {event['first']:7.2f} {after:>11}"
                  f" {event['preload']:9.2f} {event['depart']:8.2f} {arrival:>9}"
                  f" {event['scan']:6.2f} {delta:>8}   {key[0]} → {key[1]}")


def report(options):
    adapter, groups, entries, waits, preparation, terrain_cells, worst = summarize(options.capture, options)
    baseline = {}
    old_entries = {}
    old_waits = {}
    old_preparation = {}
    if options.baseline:
        previous, baseline, old_entries, old_waits, old_preparation, _, _ = summarize(options.baseline, options)
        if previous != adapter:
            print("Warning — GPU or backend differs between runs", file=sys.stderr)
    print("Render intervals in ms   " + "   ".join(adapter or ("unknown GPU",)))
    print("      n      p50      p95      p99      max    >16.67     >50    Δp99   map / scene / pixels")
    for key, values in sorted(groups.items()):
        median, p95, p99 = (percentile(values, rank) for rank in (50, 95, 99))
        misses = sum(gap > BUDGET for gap in values) / len(values)
        severe = sum(gap > 50 for gap in values)
        delta = f"{p99 - percentile(baseline[key], 99):+.2f}" if key in baseline else "—"
        print(f"{len(values):7} {median:8.2f} {p95:8.2f} {p99:8.2f} {values[-1]:8.2f}"
              f" {misses:9.1%} {severe:7} {delta:>8}   {key}")
    if options.crossings and options.scene in (None, "field"):
        report_crossings(options)
    if entries and options.scene in (None, "battle_entry", "battle_ready"):
        report_entries(entries, old_entries)
    if waits:
        print("\nBattle worker dispatch delays across capture (ms)")
        for job, values in sorted(waits.items()):
            timing = timing_summary(values, old_waits.get(job), 95)
            print(f"  {job:<12} n {len(values)}  {timing}  max {max(values):.2f}")
    if preparation:
        print("\nPreparation and terrain texture operations (ms). Intervals can overlap.")
        for name, values in sorted(preparation.items()):
            timing = timing_summary(values, old_preparation.get(name), 95)
            coverage = ""
            if name in terrain_cells:
                updated, cells = terrain_cells[name]
                coverage = f"  updated {updated:,}/{cells:,} cells ({updated / cells:.1%})"
            print(f"  {name:<36} n {len(values)}  {timing}  max {max(values):.2f}{coverage}")
    explain(options.capture, worst)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--map")
    parser.add_argument("--scene")
    parser.add_argument("--crossings", action="store_true", help="show field transitions into the selected map")
    parser.add_argument("--worst", type=int, default=5, help="number of intervals to explain, zero for summaries only")
    args = parser.parse_args()
    if args.worst < 0:
        parser.error("--worst must be nonnegative")
    try:
        report(args)
    except (OSError, ValueError, KeyError) as error:
        parser.error(str(error))
