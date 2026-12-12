#!/usr/bin/env python3
"""Check Minnesota pickups against compiled maps without a game session or a save.

Run with uv run --with cbor2 --with pillow python -B check-pickups.py PACK
and either --parent GYMS_PACK for a revision or --baseline for Gyms itself.
"""

import argparse
from collections import Counter
from itertools import product
import json
from pathlib import Path
import runpy

HERE = Path(__file__).resolve().parent
REVISIONS = HERE.parents[1] / "revisions"
nav = runpy.run_path(str(REVISIONS / "trail-battles-v01/check-trainers.py"))
load_pack, require, instructions = (nav[k] for k in ("load_pack", "require", "instructions"))
coords, adjacent, quadrant = (nav[k] for k in ("coords", "adjacent", "quadrant"))
anchors, approaches, rivers = (nav[k] for k in ("anchors", "approaches", "river_entries"))
read_branch, native_pages = (nav["navigation"][k] for k in ("read_branch", "native_pages"))

# Installed gates in the Gyms edition, including the relocated Survey Fracture.
EXISTING = {
    "MN_R06_ITEM_04": ("Cut", (29, 32)),
    "MN_R07_ITEM_04": ("Cut", (15, 23)),
    "MN_R08_ITEM_02": ("Cut", (6, 21)),
    "MN_R09_ITEM_04": ("Cut", (12, 9)),
    "MN_R10_CROWN_SUPPLY": ("Cut", (20, 10)),
    "MN_R12_ITEM_01": ("Cut", (14, 17)),
    "MN_R13_ITEM_04": ("Cut", (18, 7)),
    "MN_R18_ERRATIC_STONE": ("Cut", (4, 15)),
    "MN_R10_STAR_SEAM": ("Rock Smash", (18, 7)),
    "MN_LEECH_EDDY_CACHE": ("Whirlpool", (60, 20)),
}


def patrols(room):
    """Include the entire clockwise perimeter, even when its actor starts elsewhere."""
    for obj in room["objects"]:
        if obj["spritemovedata"].startswith("SPRITEMOVEDATA_PATROL_CLOCKWISE"):
            x, y = coords(obj)
            w, h = obj["move_range_x"], obj["move_range_y"]
            for i in range(w + 1):
                for j in range(h + 1):
                    if i in (0, w) or j in (0, h):
                        yield x + i, y + j


def inventory(data):
    flags = data["story_event_script_constants"]["global"]
    signatures, receipts, counts = {}, set(), Counter()
    for name, room in data["maps"].items():
        if not name.startswith("Mn"):
            continue
        events = room["events"]
        balls = [o for o in room["objects"] if o["object_type"] == "OBJECTTYPE_ITEMBALL"]
        hidden = [e for e in events["bg_events"] if e["event_type"] == "BGEVENT_ITEM"]
        rows = room["script_field_pickups"]
        require(len(rows) == len(balls) + len(hidden), f"{name} orphaned pickup")
        traffic = Counter(coords(o) for o in room["objects"] + events["bg_events"]
                          + events["coord_events"] + events["warps"])
        traffic.update(patrols(room))
        for event in balls + hidden:
            pos, label = coords(event), event["script"]
            require(traffic[pos] == 1, f"{name} {label} overlaps another event or patrol")
            require(label not in signatures, f"reused pickup {label}")
            [row] = [r for r in rows if r["source_script"] == label]
            item, qty, flag = row["item_id"], row["quantity"], row["event_flag"]
            require(item in data["items"] and qty > 0 and flags[flag] not in receipts,
                    f"{label} invalid reward or duplicate receipt")
            receipts.add(flags[flag])
            program = instructions(room, label)
            if event in balls:
                kind, wire = "itemball", "object_event"
                require(event["event_flag"] == flag and event["sprite"] == "SPRITE_POKE_BALL"
                        and quadrant(data, name, *pos) in ("FLOOR", "TALL_GRASS")
                        and (program == [(kind, item, str(qty))] or
                             (qty == 1 and program == [(kind, item)])), f"{label} item ball")
            else:
                kind, wire = "hiddenitem", "bg_event"
                require(qty == 1 and program == [(kind, item, flag)], f"{label} hidden reward")
            require(row["command"] == kind and room["scripts"][label] == data["map_scripts"][label],
                    f"{label} inconsistent installed scripts")
            [entry] = [q["args"] for q in room["map_event_section_commands"]
                       if q["command"] == wire and label in q["args"]]
            require(entry[:2] == list(map(str, pos)), f"{label} stale event coordinates")
            signatures[label] = (name, event.get("object_identifier"), row, program, flags[flag])
            counts[kind] += 1
    require(counts == {"itemball": 123, "hiddenitem": 59}, f"unexpected pickups {counts}")
    return signatures


def stage(data, name, step, stand):
    """Apply the installed field replacement or move just the specified actor."""
    room = data["maps"][name]
    kind, at = step["kind"], tuple(step["at"])
    x, y = at
    require(stand in adjacent(at), f"{name} {kind} from {stand} cannot face {at}")
    if kind in ("Cut", "Whirlpool"):
        role = "CUT_TREE" if kind == "Cut" else "WHIRLPOOL"
        require(quadrant(data, name, x, y) == role, f"{name} missing {role} at {at}")
        a, blocks = room["attributes"], room["blocks"].copy()
        i = (y // 2) * a["width"] + x // 2
        repl = data["field_moves"][kind.lower()]["replacements"][a["tileset_name"]][blocks[i]]
        blocks[i] = repl["replacement_block_id"]
        room = dict(room, blocks=blocks)
    else:
        movement, script = {
            "Strength": ("STRENGTH_BOULDER", "StrengthBoulderScript"),
            "Rock Smash": ("SMASHABLE_ROCK", "SmashRockScript"),
        }[kind]
        objects = room["objects"].copy()
        [rock] = [o for o in objects if coords(o) == at]
        require(rock["spritemovedata"] == "SPRITEMOVEDATA_" + movement
                and instructions(room, rock["script"]) == [("jumpstd", script)],
                f"{name} wrong {kind} binding at {at}")
        objects.remove(rock)
        if kind == "Strength":
            dx, dy = x - stand[0], y - stand[1]
            require(step["pushes"] > 0, f"{name} no pushes")
            blocked = {coords(o) for o in objects + room["events"]["warps"]
                       + room["events"]["coord_events"] + room["events"]["bg_events"]}
            for _ in range(step["pushes"]):
                stand = x, y
                x, y = x + dx, y + dy
                require((x, y) not in blocked and quadrant(data, name, x, y) == "FLOOR",
                        f"{name} blocked push into {(x, y)}")
            objects.append(dict(rock, x=x, y=y))
        room = dict(room, objects=objects)
    return dict(data, maps={**data["maps"], name: room}), stand


def reset_exit(data, name, stand, dry):
    """Follow ledges from the reset pocket to the public path, including R19's two hops."""
    pending, seen = {stand}, set()
    while pending:
        origin = pending.pop()
        seen.add(origin)
        for x, y in approaches(data, name, {origin}, "Walk"):
            role = quadrant(data, name, x, y)
            if not role.startswith("HOP_"):
                continue
            for direction in role.split("_")[1:]:
                dx, dy = nav["D"][direction]
                landing = x + 2 * dx, y + 2 * dy
                if quadrant(data, name, *landing) not in ("FLOOR", "TALL_GRASS"):
                    continue
                if landing in dry:
                    return True
                if landing not in seen:
                    pending.add(landing)
    return False


def check_puzzle(data, name, site, label, steps, starts, water, *, reset=False):
    mode = "Surf" if steps[0]["kind"] == "Whirlpool" else "Walk"
    entrances = water if mode == "Surf" else starts
    origin = entrances
    closed = data
    for step in steps:
        require(not adjacent(site) & approaches(data, name, water, "Surf"),
                f"{label} bypasses {step['kind']}")
        possible = adjacent(tuple(step["at"])) & approaches(data, name, origin, mode)
        require(possible, f"{label} cannot operate {step}")
        stand = tuple(step["from"]) if "from" in step else min(possible)
        require(stand in possible, f"{label} unreachable operating position {stand}")
        data, stand = stage(data, name, step, stand)
        origin = {stand}
    # No teleporting to the other side of a gate. Start at the actual last
    # operating square and require an exit via an installed warp or seam too.
    found = adjacent(site) & approaches(data, name, origin, mode)
    found &= approaches(data, name, entrances, mode)
    require(found, f"{label} no round trip")
    if reset:
        dry = approaches(closed, name, starts, "Walk")
        require(all(reset_exit(closed, name, pos, dry) for pos in found),
                f"{label} cannot escape the pocket after a reset")
    return " + ".join(s["kind"] for s in steps)


def check_neighbors(parent, name, starts, water, dry, wet):
    """Keep existing approaches to NPCs, signs, passages and entry tiles open."""
    room = parent["maps"][name]
    events = room["events"]
    visits = [o for o in room["objects"] if o["object_type"] != "OBJECTTYPE_ITEMBALL"]
    visits += [o for o in events["bg_events"] if o["event_type"] != "BGEVENT_ITEM"]
    visits += events["warps"]
    for mode, origins, after in [("Walk", starts, dry), ("Surf", water, wet)]:
        before = approaches(parent, name, origins, mode)
        require(not (origins & before - after), f"{name} blocked {mode} entrance")
        for visit in visits:
            near = adjacent(coords(visit))
            require(not near & before or near & after,
                    f"{name} blocked {mode} access to {coords(visit)}")


def check_board(before, room, label, order, flags, hints):
    """For every receipt combination, keep the sign plus just the first pending note."""
    [(op, title)] = instructions(before, label)
    require(op == "jumptext" and before["scripts"][title] == room["scripts"][title],
            f"{label} lost its original text")
    for mask in product((False, True), repeat=len(order)):
        found = {flags[q] for q, taken in zip(order, mask) if taken}
        pending = next((q for q in order if flags[q] not in found), None)
        _, texts, after = read_branch(room, label, found)
        require(after == found and texts[0] == title and len(texts) == (2 if pending else 1),
                f"{label} wrong sign branch for {found}")
        if pending:
            require(native_pages(room["scripts"][texts[1]]) == hints[pending],
                    f"{label} wrong clue for {pending}")


def marker_art(pack):
    """Read the four native tile indices under each hidden pickup."""
    data = pack["data"]
    art = {}
    for name, room in data["maps"].items():
        if not name.startswith("Mn"):
            continue
        for e in room["events"]["bg_events"]:
            if e["event_type"] != "BGEVENT_ITEM":
                continue
            x, y = coords(e)
            tileset = room["attributes"]["tileset_name"]
            atlas = pack["runtime_files"][f"data/tilesets/{tileset}_metatiles.bin"]
            block = room["blocks"][y // 2 * room["attributes"]["width"] + x // 2]
            start = block * 16 + 8 * (y % 2) + 2 * (x % 2)
            art[e["script"]] = tuple(atlas[start + i] for i in (0, 1, 4, 5))
    return art


def check_terrain(parent, data, before, after, puzzles):
    edits = {p["map"]: p["edits"] for p in puzzles.values()}
    markers = set()
    for name, old in parent["maps"].items():
        room = data["maps"][name]
        expected = old["blocks"].copy()
        width = room["attributes"]["width"]
        for x, y, prior, new in edits.get(name, []):
            i = y * width + x
            require(expected[i] == prior, f"{name} wrong starting terrain at {x},{y}")
            expected[i] = new
        for e in room["events"]["bg_events"]:
            label = e["script"]
            if label not in before or label in puzzles or before[label] == after[label]:
                continue
            x, y = coords(e)
            i = y // 2 * width + x // 2
            expected[i] = room["blocks"][i]
            for q in range(4):
                pos = (x // 2 * 2 + q % 2, y // 2 * 2 + q // 2)
                require(quadrant(parent, name, *pos) == quadrant(data, name, *pos),
                        f"{name} marker changed traversal at {pos}")
            markers.add(label)
        require(expected == room["blocks"], f"{name} unexpected terrain edit")
    require(len(markers) == 11, f"expected eleven visible search marks, got {markers}")
    print("Verified 11 search marks and all seven terrain layouts.")


def audit(data, puzzles, boards, moves, parent):
    entrances, counts, done, read = anchors(data), Counter(), set(), Counter()
    flags = {r["source_script"]: r["event_flag"] for name, room in data["maps"].items()
             if name.startswith("Mn") for r in room["script_field_pickups"]}
    hints = {}
    if boards:
        for file in ("hints.json", "ball-hints.json"):
            hints.update(json.loads((HERE / file).read_text()))
    for name, room in data["maps"].items():
        signs = [e for e in room["events"]["bg_events"] if e["script"] in boards]
        if not name.startswith("Mn") or not (room["script_field_pickups"] or signs):
            continue
        starts = entrances[name]
        water = starts | rivers(data, name)
        dry = approaches(data, name, starts, "Walk")
        wet = approaches(data, name, water, "Surf")
        sites = {o["script"]: coords(o) for o in room["objects"] + room["events"]["bg_events"]}
        if parent and (moves.keys() | puzzles.keys()) & sites.keys():
            check_neighbors(parent, name, starts, water, dry, wet)
        for sign in signs:
            label = sign["script"]
            require(sign["event_type"] == "BGEVENT_READ" and adjacent(coords(sign)) & dry
                    and all(coords(o) != coords(sign) for o in room["objects"]),
                    f"{name} cannot read {label} on foot")
            check_board(parent["maps"][name], room, label, boards[label], flags, hints)
            read[label] += 1
        for row in room["script_field_pickups"]:
            label = row["source_script"]
            site = sites[label]
            if label in moves:
                require(site == tuple(moves[label]), f"{label} wrong location")
            if label in puzzles:
                puzzle = puzzles[label]
                require(name == puzzle["map"] and site == tuple(puzzle["to"]),
                        f"{label} wrong destination")
                steps = puzzle["steps"]
            elif label in EXISTING:
                kind, at = EXISTING[label]
                steps = [{"kind": kind, "at": at}]
            else:
                steps = []
            if steps:
                method = check_puzzle(data, name, site, label, steps, starts, water,
                                      reset=label in puzzles)
            elif adjacent(site) & dry:
                method = "Walk"
            else:
                require(adjacent(site) & wet, f"{name} {label} at {site} unreachable")
                method = "Surf"
            counts[method] += 1
            done.add(label)
    require(puzzles.keys() | EXISTING.keys() | moves.keys() <= done, "unknown pickup")
    if parent:
        require(read == Counter(boards.keys()), "missing or duplicate sign")
        require(Counter(q for group in boards.values() for q in group) == Counter(done),
                "missing or duplicate pickup clue")
        branches = sum(2 ** len(group) for group in boards.values())
        print(f"{len(read)} signs accessible on foot. Checked {branches} receipt combinations.")
    print(f"{len(done)} round trips with actors at authored positions. {dict(counts)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pack", type=Path)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--baseline", action="store_true")
    group.add_argument("--parent", type=Path)
    args = parser.parse_args()
    parent = None
    if args.parent:
        pack = load_pack(args.parent)
        parent, before, audio = pack["data"], marker_art(pack), pack["audio_manifest"]
        del pack
    pack = load_pack(args.pack)
    data = pack["data"]
    actual = inventory(data)
    require(parent is None or inventory(parent) == actual, "pickup identity, flag, script or reward changed")
    spec = [] if args.baseline else json.loads((HERE / "puzzles.json").read_text())
    puzzles = {p["pickup"]: p for p in spec}
    require(len(puzzles) == len(spec), "duplicate puzzle")
    if parent:
        require(pack["audio_manifest"] == audio, "audio manifest changed")
        check_terrain(parent, data, before, marker_art(pack), puzzles)
    boards = {} if args.baseline else json.loads((HERE / "boards.json").read_text())
    moves = {} if args.baseline else json.loads((HERE / "locations.json").read_text())
    audit(data, puzzles, boards, moves, parent)
