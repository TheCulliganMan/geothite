#!/usr/bin/env python3
"""Audit all eight compiled Northstar walking courses without a game or a save.

The graph assumes wins, a Cut user in Bemidji and the previous badge (parcel
and Josie's bluff match in Rochester). It retains trainer approach
positions and checks the other branches of the leader scripts separately.
"""

import argparse
import base64
from collections import defaultdict, deque
from functools import cache
import json
from pathlib import Path
import runpy
import sys

REGION = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REGION / "tools"))
from audit_story_flow import instructions, native_pages, read_branch, require
from render_reference import SourceArt, load_pack

lanes = runpy.run_path(str(REGION / "revisions/trail-battles-v01/check-trainers.py"))
coords, adjacent, quadrant, run = (lanes[k] for k in ("coords", "adjacent", "quadrant", "run"))
D = lanes["D"]
LAND = {"FLOOR", "ICE", "WARP_PANEL", "WARP_CARPET_DOWN", "WALK_LEFT", "WALK_RIGHT", "HOP_DOWN"}
SOLID = {"WALL", "WATER", "WINDOW", "BOOKSHELF", "HEADBUTT_TREE", "CUT_TREE"}

# Every trainer counts, regardless of the order in which they are beaten.
COURSES = [
    ("Rochester", "ZEPHYR", "HEADBUTT"),
    ("Mankato", "HIVE", "MUD_SLAP"),
    ("Minneapolis", "PLAIN", "THUNDERPUNCH"),
    ("StPaul", "FOG", "STEEL_WING"),
    ("StCloud", "STORM", "SWIFT"),
    ("Brainerd", "MINERAL", "RAIN_DANCE"),
    ("Bemidji", "GLACIER", "GIGA_DRAIN"),
    ("Duluth", "RISING", "ICY_WIND"),
]


def check_hall_plan(pack, room, number, plan, inlays):
    """Compare each authored room with both copies of the compiled geometry."""
    data = pack["data"]
    name, attrs = room["id"], room["attributes"]
    key = attrs["map_constant"]
    rows = [line.split() for line in plan["rows"]]
    size = {"width": len(rows[0]), "height": len(rows)}
    require(all(len(row) == size["width"] for row in rows)
            and data["map_dimensions"][key] == size and data["map_attributes"][name] == attrs
            and all(attrs[k] == data["runtime_map_metadata"][key][k] == v for k, v in size.items()),
            f"{name}: stale hall dimensions")
    # Moving passages are published in their closed position. The remaining
    # blocks, including all wall marks and static scenery, come from the plan.
    blocks = [int(code, 16) for row in rows for code in row]
    for change in room["script_block_changes"]:
        if change["source_script"] == name + "PuzzlePassage":
            blocks[change["y"] // 2 * size["width"] + change["x"] // 2] = change["block_id"]
    bank = attrs["tileset_name"]
    collision = data["tilesets"][bank]["collision"]
    inks = data["tilesets"][bank]["palette_map"]
    atlas = pack["runtime_files"][f"data/tilesets/{bank}_metatiles.bin"]
    pixels = pack["runtime_files"][f"gfx/tilesets/{bank}.2bpp"]
    marks = {(x, y): tile for tile in inlays.values() for x, y in tile["at"]}
    require(len(marks) == sum(len(tile["at"]) for tile in inlays.values()), f"{name}: duplicate inlay")
    for i, (original, painted) in enumerate(zip(blocks, room["blocks"], strict=True)):
        x, y = i % size["width"] * 2, i // size["width"] * 2
        require(collision[f"{original:02x}"] == collision[f"{painted:02x}"],
                f"{name}: changed footing at {x},{y}")
        for q in range(4):
            at = x + q % 2, y + q // 2
            mark = marks.pop(at, None)
            for part in range(4):
                dx, dy = part % 2 * 8, part // 2 * 8
                offset = q // 2 * 8 + q % 2 * 2 + dy // 2 + dx // 8
                glyph = atlas[painted * 16 + offset]
                if not mark:
                    require(glyph == atlas[original * 16 + offset], f"{name}: unexpected art at {at}")
                    continue
                require(inks[glyph] & 7 == mark["ink"], f"{name}: wrong ink at {at}")
                for line in range(8):
                    start = glyph * 16 + line * 2
                    lo, hi = pixels[start:start + 2]
                    shades = "".join(".ox#"[(lo >> b & 1) + 2 * (hi >> b & 1)] for b in reversed(range(8)))
                    require(shades == mark["rows"][dy + line][dx:dx + 8], f"{name}: bad inlay at {at}")
    require(not marks and base64.b64decode(data["map_blocks"][attrs["blocks_label"]]) == bytes(room["blocks"]),
            f"{name}: stale hall blocks")
    actors = {name + "Guide": plan["guide"], name + "Leader": plan["leader"]}
    actors.update({f"MN_GYM_{number}_TRAINER_{i}": at for i, at in enumerate(plan["trainers"], 1)})
    require(data["npcs"][name] == room["objects"]
            and {o["script"]: list(coords(o)) for o in room["objects"]} == actors,
            f"{name}: stale hall cast")


def check_scripts(data, room):
    """The graph follows native programs. Require matching compiled tables."""
    name = room["id"]
    commands = {}
    for label, rows in room["scripts"].items():
        require(rows == data["map_scripts"][label], f"{name}: stale global script {label}")
        for index, op in enumerate(instructions(room, label)):
            commands[label, index] = op

    def match(table, ops, decode):
        expected = {k: v for k, v in commands.items() if v[0] in ops}
        rows = room[table]
        actual = {(r["source_script"], r["command_index"]): decode(r) for r in rows}
        require(len(actual) == len(rows) and actual == expected, f"{name}: stale {table}")

    match("script_flag_commands", {"checkevent", "setevent", "clearevent", "checkflag", "setflag"},
          lambda r: (r["command"], r["flag_id"]))
    match("script_block_changes", {"changeblock"},
          lambda r: ("changeblock", str(r["x"]), str(r["y"]), str(r["block_id"])))
    match("script_control_commands", {"scall", "sjump", "iftrue", "iffalse", "ifequal", "end"},
          lambda r: tuple(x for x in (r["command"], r["compare_value"], r["resolved_target_script"])
                          if x is not None))
    match("script_item_grants", {"giveitem"},
          lambda r: (r["command"], r["item_id"], str(r["quantity"])))


def check_dialogue(room, dialogue):
    """Trace references from the installed speakers and consoles, not orphan text."""
    pending = [o["script"] for o in room["objects"] + room["events"]["bg_events"]]
    reached = set()
    while pending:
        label = pending.pop()
        if label in reached or label not in room["scripts"]:
            continue
        reached.add(label)
        pending.extend(arg for row in room["scripts"][label] for arg in row["args"])
    require(dialogue and dialogue.keys() <= reached, f"{room['id']}: unused text {dialogue.keys() - reached}")
    for label, pages in dialogue.items():
        native = room["scripts"][label]
        typed = room["script_text_bodies"][label]["commands"]
        require(native[-1]["command"] == typed[-1]["command"] == "done"
                and native_pages(native) == pages == native_pages(typed)
                and all(1 <= len(page) <= 2 and all(line.isascii() and 1 <= len(line) <= 18
                                                   for line in page) for page in pages),
                f"{label}: missing, stale or overflowing dialogue")


def entrances(data, room):
    name = room["id"]
    city = data["maps"][name.removesuffix("Gym")]
    city_warps = {w["index"]: w for w in city["events"]["warps"]}
    warps = {w["index"]: w for w in room["events"]["warps"]}
    home = room["attributes"]["map_constant"]
    door, = [w for w in city_warps.values() if w["target_map_constant"] == home
             and quadrant(data, city["id"], *coords(w)) == "DOOR"]
    start = coords(warps[door["target_warp_id"]])
    front = door["x"], door["y"] + 1
    require(quadrant(data, city["id"], *front) == "FLOOR"
            and front not in {coords(o) for o in city["objects"]}, f"{name}: blocked street return")
    lifts, exits = {}, set()
    for w in warps.values():
        if w["target_map_constant"] == home:
            lifts[coords(w)] = coords(warps[w["target_warp_id"]])
        elif coords(w) != start:
            require(w["target_map_constant"] == city["attributes"]["map_constant"]
                    and coords(city_warps[w["target_warp_id"]]) == front, f"{name}: bad city return")
            exits.add(coords(w))
    require(len(exits) == 2 and len(lifts) == (8 if name == "MnStPaulGym" else 0)
            and all(a != b and lifts[b] == a for a, b in lifts.items()), f"{name}: carpet or lift")
    return start, exits, lifts


def check_leader(data, room, number, previous, badge, prize, refresh):
    """Check actual denials and successful binding, then the full-pocket retry."""
    name = room["id"]
    team = f"MN_GYM_{number}"
    win, court, gift = [f"EVENT_{team}_{suffix}" for suffix in ("DEFEATED", "COURT_OPEN", "TM_RECEIVED")]
    label = name + "Leader"
    qualified = {previous, court}
    if number == 1:
        # Each prerequisite must still work independently of the others.
        josie = "EVENT_MN_JOSIE_BLUFF_WON"
        qualified.add(josie)
        for missing, denial in ((previous, name + "RequirementsText"),
                                (josie, "MnJosieGymTrailText"),
                                (court, name + "CourtRequirementsText")):
            actions, texts, _ = read_branch(room, label, qualified - {missing})
            require(("startbattle",) not in actions and texts == [denial],
                    f"{name}: failed to check {missing}")
    for state in (set(), {court}, {previous}, {win}, {win, gift}):
        actions, texts, _ = read_branch(room, label, state)
        require(("startbattle",) not in actions and texts, f"{name}: invalid denial/revisit {state}")
        require((("giveitem", prize, "1") in actions) == (state == {win}), f"{name}: retry {state}")
    body = instructions(room, label)
    require(body[0] == ("scall", name + "CheckTeam")
            and instructions(room, name + "CheckTeam") == [
                ("faceplayer",), ("scall", refresh), ("end",)
            ], f"{name}: recheck trainer wins before a challenge")
    opponents = {row["event_flag"] for row in room["trainer_scripts"].values()}
    if number == 3:
        qualified.update(f"EVENT_{team}_V2_{side}_FEED_ON" for side in ("WEST", "EAST"))
    for mask in range(1 << len(opponents)):
        wins = {token for i, token in enumerate(sorted(opponents)) if mask & (1 << i)}
        for badge_won in (True, False):
            stale = qualified | wins
            if badge_won:
                stale.add(win)
            run(room, refresh, stale, room["blocks"].copy())
            actions, _, _ = read_branch(room, label, stale)
            require((court in stale) == (badge_won or wins == opponents)
                    and (("startbattle",) in actions) == (not badge_won and wins == opponents),
                    f"{name}: incomplete team bypass or lost prior badge for {stale}")
            if number == 6 and not badge_won:
                for accept in (False, True):
                    guide, _, _ = read_branch(room, name + "Guide", stale, accept)
                    require((("special", "HealParty") in guide) == (accept and wins == opponents),
                            "Brainerd: heal requires both shore wins and consent")
    qualified.update(opponents)
    trainer_class = data["trainers"]["trainers"][team]["trainer_class"]
    battle = body.index(("startbattle",))
    require(("startbattle",) in read_branch(room, label, qualified)[0]
            and body[battle - 1] == ("loadtrainer", trainer_class, team)
            and body[battle + 1:] == [("reloadmapafterbattle",), ("setflag", badge),
                                     ("setevent", win), ("scall", refresh), ("sjump", label + "Reward")],
            f"{name}: challenge or badge sequence")
    require(instructions(room, label + "Reward")[:5] == [
        ("checkevent", gift), ("iftrue", label + "After"), ("giveitem", prize, "1"),
        ("iffalse", label + "Full"), ("setevent", gift),
    ] and instructions(room, label + "Full") == [("jumptext", label + "FullText")],
            f"{name}: failed TM grant must remain claimable")
    for accept in (False, True):
        actions, _, final = read_branch(room, label, {win, gift, "EVENT_MN_LEAGUE_CHAMPION"}, accept)
        require((("startbattle",) in actions) == accept
                and (("loadtrainer", trainer_class, team + "_REMATCH") in actions) == accept
                and (f"EVENT_{team}_REMATCH_WON" in final) == accept
                and ("giveitem", prize, "1") not in actions, f"{name}: rematch choice or duplicate TM")
    return win, court


def ancestors(reverse, destinations):
    reachable = set(destinations)
    queue = deque(reachable)
    while queue:
        for earlier in reverse[queue.popleft()]:
            if earlier not in reachable:
                reachable.add(earlier)
                queue.append(earlier)
    return reachable


def check_indicators(art, room, collision, states, win, placements):
    """Observe the actual block under each indicator, including the unlit state."""
    name = room["id"]
    attrs = room["attributes"]
    paintings = art.blocks(attrs["tileset_name"])
    events = set()
    for placement in placements:
        if not (signal := placement.get("signal")):
            continue
        event = signal["event"]
        events.add(event)
        x, y = placement["at"]
        i = y * attrs["width"] + x
        dark = room["blocks"][i]
        off, on = ({blocks[i] for flags, blocks in states.items() if (event in flags) == lit}
                   for lit in (False, True))
        require(off == {dark} and len(on) == 1, f"{name}: unreachable or stale {event} at {x},{y}")
        bright, = on
        require(collision[f"{dark:02x}"] == collision[f"{bright:02x}"]
                and paintings[dark].tobytes() != paintings[bright].tobytes(),
                f"{name}: invisible or obstructing {event} at {x},{y}")
    require(win in events, f"{name}: no victory signal")


def approach(actor, pos, at, ground, bodies):
    """Only the endpoint of a fixed gym sightline may be ice or a lift."""
    dx, dy = D[actor["sightline_direction_override"]]
    for _ in range(actor["radius"]):
        target = pos[0] + dx, pos[1] + dy
        if target == at:
            return pos
        if target in bodies or ground.get(target) != "FLOOR":
            break
        pos = target
    return None


def check_gates(city, ground, flags, tokens, win, court):
    """A working long way around must not mask a broken shortcut."""
    def gate(x, y, opened, closed="WALL", active="FLOOR"):
        expected = active if opened else closed
        require(ground[x, y] == expected, f"{city}: expected {expected} at {(x, y)} for {flags}")

    if city == "Rochester":
        gate(12, 12, tokens[0] in flags)
        for x in (8, 9):
            gate(x, 7, win in flags)
            gate(x, 8, win in flags)
    elif city == "Mankato":
        gate(2, 14, tokens[0] in flags)
        gate(12, 6, court in flags)
    elif city == "Minneapolis":
        for x, side in ((4, "WEST"), (8, "EAST")):
            gate(x, 10, win in flags or f"EVENT_MN_GYM_3_V2_{side}_FEED_ON" in flags)
        gate(4, 4, court in flags)
    elif city == "StPaul":
        gate(14, 6, court in flags)
        gate(14, 10, court in flags)
    elif city == "StCloud":
        for x in range(4, 12):
            gate(x, 6, win in flags or tokens[1] in flags)
        for x in range(8, 12):
            for y in (2, 3, 10, 11):
                east = "EVENT_MN_GYM_5_V2_RELAY_EAST" in flags
                gate(x, y, east, "WALK_LEFT", "WALK_RIGHT")
    elif city == "Brainerd":
        gate(4, 3, court in flags, "WATER")
        for x in range(5, 10):
            gate(x, 6, court in flags, "WATER")
    elif city == "Bemidji":
        gate(6, 12, win in flags)
        gate(5, 8, tokens[2] in flags and "EVENT_MN_GYM_7_CUT_SOUTH_HEDGE_PRUNED" in flags,
             "HEADBUTT_TREE")
    elif city == "Duluth":
        gate(10, 10, tokens[0] in flags)
        gate(7, 8, court in flags, "ICE")
        gate(3, 11, True)
        gate(6, 4, court in flags)
        gate(2, 8, win in flags)
        for x, y in ((2, 10), (3, 16), (4, 16), (5, 16)):
            gate(x, y, win in flags, "FLOOR", "ICE")


def inscriptions(data, room, plan):
    """Separate the three read-only wall inscriptions from course controls."""
    name = room["id"]
    stations = list(map(tuple, plan["stations"]))
    blocks = {(x // 2, y // 2) for x, y in stations}
    require(len(stations) == len(blocks) == 3, f"{name}: need three independent inscriptions")
    bg = room["events"]["bg_events"]
    controls = {coords(e): e["script"] for e in bg}
    require(len(controls) == len(bg) and all(e["event_type"] == "BGEVENT_READ" for e in bg),
            f"{name}: duplicate or invalid course control")
    for suffix, p in zip(("Sun", "Moon", "Star"), stations, strict=True):
        label = name + suffix
        require(quadrant(data, name, *p) == "WALL" and controls.pop(p, None) == label
                and instructions(room, label) == [("jumptext", label + "Text")],
                f"{name}: missing or interactive inscription {label} at {p}")
    occupied = set(controls) | {coords(e) for k in ("warps", "coord_events") for e in room["events"][k]}
    require(blocks.isdisjoint((x // 2, y // 2) for x, y in occupied),
            f"{name}: station overlaps a course mechanism")
    return controls, stations


def check_lights(room, stations, states, collision, art, signals):
    """Check both native drawings and the receipts that light each mark."""
    name = room["id"]
    attrs = room["attributes"]
    paintings = art.blocks(attrs["tileset_name"])
    for event, (x, y) in zip(signals, stations, strict=True):
        index = y // 2 * attrs["width"] + x // 2
        off = room["blocks"][index]
        variants = {e["block_id"] for e in room["script_block_changes"]
                    if (e["x"] // 2, e["y"] // 2) == (x // 2, y // 2)}
        require(len(variants) == 2 and off in variants, f"{name}: missing light variants at {(x, y)}")
        on, = variants - {off}
        left, top = x % 2 * 16, y % 2 * 16
        box = left, top, left + 16, top + 16
        require(collision[f"{off:02x}"] == collision[f"{on:02x}"]
                and paintings[off].crop(box).tobytes() != paintings[on].crop(box).tobytes(),
                f"{name}: invisible or obstructing wall light at {(x, y)}")
        signal = f"{name}Signal{x // 2 * 2}At{y // 2 * 2}"
        require(instructions(room, signal)[0] == ("checkevent", event)
                and {event in flags for flags in states} == {False, True}
                and all(blocks[index] == (on if event in flags else off)
                        for flags, blocks in states.items()),
                f"{name}: wrong inscription light for {event} at {(x, y)}")


def audit_room(data, number, previous, art, designs, plan, sight_only):
    city, engine, move = COURSES[number - 1]
    routes = {(1, 2, 3) if number >= 7 else (1, 2)}
    name, badge = f"Mn{city}Gym", f"ENGINE_{engine}BADGE"
    room = data["maps"][name]
    check_scripts(data, room)
    start, exits, lifts = entrances(data, room)
    refresh, = [c["args"][1] for c in room["map_script_section_commands"]
                if c["command"] == "callback" and c["args"][0] == "MAPCALLBACK_TILES"]
    win, court = check_leader(data, room, number, previous, badge, "TM_" + move, refresh)
    static = {o["script"]: coords(o) for o in room["objects"] if o["object_type"] == "OBJECTTYPE_SCRIPT"}
    leader = static[name + "Leader"]
    students = {o["script"]: o for o in room["objects"] if o["object_type"] == "OBJECTTYPE_TRAINER"}
    ids = [f"MN_GYM_{number}_TRAINER_{i}" for i in range(1, 4 if number >= 7 else 3)]
    require(students.keys() == room["trainer_scripts"].keys() == set(ids)
            and static.keys() == {name + "Guide", name + "Leader"} and len(room["objects"]) == len(ids) + 2
            and all((o["hram_x"], o["hram_y"], o["event_flag"]) == (-1, -1, "-1")
                    for o in room["objects"]), f"{name}: missing or hidden actor")
    tokens = [f"EVENT_{s}_DEFEATED" for s in ids]
    for label, token in zip(ids, tokens):
        t = room["trainer_scripts"][label]
        require(t["trainer_id"] == label and t["event_flag"] == token
                and token in data["story_event_script_constants"]["global"]
                and instructions(room, label) == [("trainer", t["trainer_class"], label, token,
                                                  t["seen_text"], t["win_text"], t["loss_text"], t["callback"])],
                f"{name}: lost trainer binding {label}")
    controls, stations = inscriptions(data, room, plan)
    hedges = {coords(e): e["script_name"] for e in room["events"]["coord_events"]}
    require(len(set(controls.values())) == {"Minneapolis": 2, "StCloud": 4}.get(city, 0)
            and len(hedges) == (2 if city == "Bemidji" else 0), f"{name}: missing course control")
    attrs = room["attributes"]
    tileset = attrs["tileset_name"]
    collision = data["tilesets"][tileset]["collision"]

    @cache
    def refresh_map(flags):
        blocks, result = room["blocks"].copy(), set(flags)
        run(room, refresh, result, blocks)
        return frozenset(result), tuple(blocks)

    def victories(flags):
        return tuple(i for i, token in enumerate(tokens, 1) if token in flags)

    @cache
    def terrain(flags):
        result, blocks = refresh_map(flags)
        require(result == flags and refresh_map(flags ^ {court}) == (result, blocks),
                f"{name}: stale court on reentry")
        if win not in flags:
            expected = victories(flags) in routes
            if city == "Minneapolis":
                expected &= all(f"EVENT_MN_GYM_3_V2_{side}_FEED_ON" in flags for side in ("WEST", "EAST"))
            require((court in flags) == expected, f"{name}: incorrect court eligibility {flags}")
        else:
            require(court in flags, f"{name}: court closed after victory")
        surface = {(x, y): collision[f"{blocks[y//2*attrs['width'] + x//2]:02x}"][2*(y%2) + x%2]
                   for x in range(2 * attrs["width"]) for y in range(2 * attrs["height"])}
        require(set(surface.values()) <= LAND | SOLID and surface[start] == "FLOOR"
                and exits == {p for p, t in surface.items() if t == "WARP_CARPET_DOWN"}
                and lifts.keys() == {p for p, t in surface.items() if t == "WARP_PANEL"},
                f"{name}: unsupported terrain or stale warp")
        check_gates(city, surface, flags, tokens, win, court)
        require(all(surface[p] == "WALL" for p in stations), f"{name}: station wall changed for {flags}")
        return surface

    @cache
    def apply(flags, label, choice=1, receipt=None):
        result, blocks = set(flags), list(refresh_map(flags)[1])
        if receipt:
            result.add(receipt)
        run(room, label, result, blocks, choice)
        result = frozenset(result)
        require((result, tuple(blocks)) == refresh_map(result), f"{name}: {label} differs after reentry")
        return result

    initial = start, refresh_map(frozenset())[0], tuple(coords(students[s]) for s in ids), None
    arrivals = {initial}
    # Older editions allowed fewer trainer wins. Keep their cleared courts
    # accessible without adding a victory the player never earned.
    if city == "Brainerd":
        arrivals.add((start, refresh_map(frozenset({win}))[0], initial[2], None))
    seen, queue = set(arrivals), deque(arrivals)
    reverse, returns = defaultdict(list), defaultdict(set)
    caught, used, earned, audience = set(), set(), set(), set()
    approached = set()
    approaches = {p: set() for p in stations}
    guide_reachable = False
    while queue:
        node = queue.popleft()
        at, flags, positions, heading = node
        ground = terrain(flags)
        bodies = set(static.values()) | set(positions)
        require(at not in bodies and ground[at] in LAND and len(bodies) == len(room["objects"])
                and all(ground[b] == "FLOOR" for b in bodies), f"{name}: blocked footing {node}")

        def edge(dest, state=flags, actors=positions, direction=None):
            target = dest, state, actors, direction
            if win in flags or win not in state:
                # A return may never rely on beating the leader.
                reverse[target].append(node)
            if target not in seen:
                queue.append(target)
                seen.add(target)

        def defeat(i, stop):
            label = ids[i]
            changed = apply(flags, room["trainer_scripts"][label]["callback"], receipt=tokens[i])
            edge(at, changed, positions[:i] + (stop,) + positions[i+1:], heading)

        # An active sightline owns the square before any voluntary action.
        intercepted = False
        for i, (label, pos) in enumerate(zip(ids, positions)):
            if tokens[i] in flags:
                continue
            stop = approach(students[label], pos, at, ground, bodies)
            if stop is not None:
                caught.add(label)
                distance = abs(at[0] - pos[0]) + abs(at[1] - pos[1])
                if win not in flags and distance == students[label]["radius"] >= 2:
                    approached.add(label)
                defeat(i, stop)
                intercepted = True
                break
        if intercepted:
            continue

        # Resolve slides and fans one tile at a time, including any sight
        # encounter in the middle. Only a blocked ice slide can stop early.
        for direction, (dx, dy) in D.items():
            if heading and heading != direction:
                continue
            stride = 2 if direction == "DOWN" and ground[at] == "HOP_DOWN" else 1
            dest = at[0] + dx * stride, at[1] + dy * stride
            role = ground.get(dest)
            if role == "CUT_TREE" and not heading:
                index = dest[1] // 2 * attrs["width"] + dest[0] // 2
                block = refresh_map(flags)[1][index]
                cut = data["field_moves"]["cut"]["replacements"][tileset][block]
                changed = apply(flags, hedges[dest])
                replacement = refresh_map(changed)[1][index]
                require(cut == {"variant": "tree", "replacement_block_id": replacement},
                        f"{name}: Cut does not match permanent opening")
                edge(dest, changed)
            elif dest in bodies or role not in LAND:
                if heading:
                    require(ground[at] == "ICE", f"{name}: fan points into obstacle")
                    edge(at)
            elif dest in exits:
                returns[dest].add(node)
                # A new visit can restore the actors to their home tiles.
                # Never use a trip outside as part of an indoor escape path.
                arrival = start, flags, initial[2], None
                arrivals.add(arrival)
                if arrival not in seen:
                    queue.append(arrival)
                    seen.add(arrival)
            else:
                forced = direction if role == "ICE" else role[5:] if role.startswith("WALK_") else None
                edge(lifts.get(dest, dest), direction=forced)
        if heading:
            continue
        neighbors = adjacent(at)
        if win in flags and ground[at] == "FLOOR":
            for p in neighbors & approaches.keys():
                if p[1] <= at[1]:  # Require a side or upward read on stable footing.
                    approaches[p].add(node)
        if flags == initial[1] and static[name + "Guide"] in neighbors:
            guide_reachable = True
        for i, pos in enumerate(positions):
            if not sight_only and pos in neighbors and tokens[i] not in flags:
                defeat(i, pos)
        for p in neighbors & controls.keys():
            for choice in (1, 2):
                changed = apply(flags, controls[p], choice)
                if changed != flags:
                    used.add(controls[p])
                    edge(at, changed)
        if leader in neighbors and court in flags:
            audience.add(node)
            if win not in flags:
                earned.add(victories(flags))
                edge(at, apply(flags, refresh, receipt=win))

    require(guide_reachable, f"{name}: no guide access before the first fight")
    require(approached == set(ids), f"{name}: no full-range pre-badge challenge from {set(ids) - approached}")
    require(caught == set(ids) and used == set(controls.values()), f"{name}: lost sight or switch")
    require(routes == earned, f"{name}: unexpected qualifying wins {earned}, expected {routes}")
    missing = arrivals - ancestors(reverse, audience)
    require(not missing and any(win in state[1] for state in arrivals),
            f"{name}: cannot revisit leader from {next(iter(missing), None)}")
    # Cover every post-badge arrival and every reading position, including
    # alternate trainer landings. No solution may rely on resetting the room.
    postbadge = {node for node in seen if win in node[1]}
    for step, p in enumerate(stations, 1):
        missing = postbadge - ancestors(reverse, approaches[p])
        require(not missing, f"{name}: wall mark {step} at {p} inaccessible from {next(iter(missing), None)}")
    for exit_tile in exits:
        missing = seen - ancestors(reverse, returns[exit_tile])
        require(not missing, f"{name}: stranded before {exit_tile} from {next(iter(missing), None)}")
    states = {flags: refresh_map(flags)[1] for flags in {node[1] for node in seen}}
    check_lights(room, stations, states, collision, art, (tokens[0], tokens[1], win))
    check_indicators(art, room, collision, states, win, designs[name]["placements"])
    mode = "sight only" if sight_only else "sight or talk"
    print(f"{city} ({mode}): {len(seen)} states, {len(caught)} sightlines, qualifying wins {sorted(earned)}, "
          f"three stations from {len(postbadge)} post-badge states, both returns.")
    return badge


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pack", type=Path)
    parser.add_argument("--sheet", type=Path, help="render all eight starting rooms with their actors")
    args = parser.parse_args()
    pack = load_pack(args.pack)
    art = SourceArt(pack)
    designs = json.loads(Path(__file__).with_name("spotlight.json").read_text(encoding="utf-8"))["rooms"]
    require("northstar-halls-v1" in pack["identity"]["runtime_modpack_id"].split("+"), "Expected Northstar Halls")
    plans = json.loads(Path(__file__).with_name("halls.json").read_text(encoding="utf-8"))
    inlays = json.loads(Path(__file__).with_name("hall-inlays.json").read_text(encoding="utf-8"))
    require(plans.keys() == inlays.keys() == {f"Mn{city}Gym" for city, *_ in COURSES}, "Missing or extra hall")
    dialogue = json.loads((REGION / "story.json").read_text(encoding="utf-8"))["gym_halls_dialogue"]
    previous = "EVENT_MN_DELIVERED_ROCHESTER_PARCEL"
    for number, (city, *_) in enumerate(COURSES, 1):
        name = f"Mn{city}Gym"
        room = pack["data"]["maps"][name]
        town = name.removesuffix("Gym")
        check_hall_plan(pack, room, number, plans[name], inlays[name])
        check_dialogue(pack["data"]["maps"][town], dialogue[town])
        check_dialogue(room, dialogue[name])
        audit_room(pack["data"], number, previous, art, designs, plans[name], sight_only=True)
        previous = audit_room(pack["data"], number, previous, art, designs, plans[name], sight_only=False)
    if args.sheet:
        from render_archive import save_render
        from render_progress_atlas import native_room
        from render_reference import room_sheet

        rooms = []
        for number, (city, *_) in enumerate(COURSES, 1):
            room = pack["data"]["maps"][f"Mn{city}Gym"]
            image = native_room(room, pack, native_origin=True)
            rooms.append((f"{number:02}   {city.replace('St', 'St. ')}", image))
        save_render(room_sheet(rooms, columns=2), args.sheet)
