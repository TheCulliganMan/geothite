#!/usr/bin/env python3
"""Audit all eight compiled Northstar walking courses without a game or a save.

The graph assumes wins, a Cut user in Bemidji and the previous badge (parcel in
Rochester). It retains trainer approach positions and checks the other branches
of the leader scripts separately. This is a topology test, not a combat test.
"""

import argparse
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

# Every listed combination must reach the leader. Include both the bypasses
# and the routes that take the optional fights.
COURSES = [
    ("Rochester", "ZEPHYR", "HEADBUTT", {(1,), (1, 2)}),
    ("Mankato", "HIVE", "MUD_SLAP", {(1, 2)}),
    ("Minneapolis", "PLAIN", "THUNDERPUNCH", {(1, 2)}),
    ("StPaul", "FOG", "STEEL_WING", {(1,), (2,), (1, 2)}),
    ("StCloud", "STORM", "SWIFT", {(1,), (1, 2)}),
    ("Brainerd", "MINERAL", "RAIN_DANCE", {(1,), (2,), (1, 2)}),
    ("Bemidji", "GLACIER", "GIGA_DRAIN", {(1, 2), (1, 2, 3)}),
    ("Duluth", "RISING", "ICY_WIND", {(1, 2), (1, 2, 3)}),
]

# Wall order is Sun, Moon, Star. Unused marks stay dark until the trial.
PUZZLE_LAMPS = {
    "Rochester": ("CLOCK", "MOON", "STAR"),
    "Mankato": (None, "LOADED", "BALANCED"),
    "Minneapolis": (None, "ISOLATED", None),
    "StPaul": ("MINTED", "DIE", "BLANK"),
    "StCloud": (None, "CROSSED", None),
    "Brainerd": (None, "WEST_LOCK", "EAST_LOCK"),
    "Bemidji": ("SUN", "MOON", "STAR"),
    "Duluth": (None, "BEACON", None),
}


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


def check_masters(room, number, trial, course, puzzles):
    """Inspect the native menu branches and rewards, independent of the walking graph."""
    name = room["id"]
    base = f"EVENT_MN_GYM_{number}"
    menus = {v["source_script"]: v for v in room["script_vertical_menus"].values()}
    for station in (1, 2, 3):
        label = f"{name}Trial{station}"
        switch = name + f"PuzzleWall{station}"
        target = switch if puzzles and switch in room["scripts"] else name + "TrialLocked"
        expected = [("checkevent", base + "_DEFEATED"), ("iffalse", target)]
        for step, target in enumerate(trial["order"], 1):
            path = "Ask" if target == station else "Find"
            expected += [("checkevent", f"{base}_TRIAL_{step}"),
                         ("iffalse", f"{name}Trial{step}{path}")]
        expected.append(("sjump", name + "TrialReward"))
        require(instructions(room, label) == expected, f"{label}: station order or repeat")

    for i, lesson in enumerate(course["lessons"], 1):
        label = f"{name}Trial{i}"
        menu = menus[label + "Ask"]
        ask = instructions(room, label + "Ask")
        require(menu["options"] == lesson["choices"] + ["HINT", "LEAVE"]
                and ask[menu["verticalmenu_command_index"]] == ("verticalmenu",)
                and ask[1:4] == [("writetext", label + "IntroText"), ("waitbutton",),
                                 ("writetext", label + "QuestionText")]
                and len(native_pages(room["scripts"][label + "QuestionText"])) == 1,
                f"{label}: menu must open on the single-page question")
        branches = [("ifequal", str(row), label + ("Light" if row == lesson["answer"] else "Hint"))
                    for row in range(1, 5)]
        require(ask[-5:] == branches + [("sjump", name + "TrialExit")], f"{label}: answer or B")
        light = instructions(room, label + "Light")
        require(light[:2] == [("setevent", f"{base}_TRIAL_{i}"), ("scall", name + "RefreshGates")]
                and light[-1] == (("sjump", name + "TrialReward") if i == 3 else ("end",)),
                f"{label}: lamp or reward")
        for path in ("Hint", "Find"):
            actions, texts, flags = read_branch(room, label + path)
            require(texts == [label + path + "Text"] and not flags
                    and not any(op in ("startbattle", "giveitem") for op, *_ in actions),
                    f"{label}: hint has side effects")

    eligible = {base + suffix for suffix in ("_DEFEATED", "_TM_RECEIVED", "_TRIAL_3",
                                           "_REMATCH_WON", "_REMATCH_GIFT")}
    eligible.add("EVENT_MN_LEAGUE_CHAMPION")
    eligible.update(t["event_flag"] for t in room["trainer_scripts"].values())
    master = f"MN_GYM_{number}_MASTER"
    offer = name + "MasterOfferText"
    for missing in eligible - {base + "_DEFEATED"}:
        _, texts, _ = read_branch(room, name + "Leader", eligible - {missing}, True)
        require(offer not in texts, f"{name}: skipped {missing}")
    actions, texts, _ = read_branch(room, name + "Leader", eligible, False)
    require(texts[:2] == [offer, name + "RematchOfferText"] and ("startbattle",) not in actions,
            f"{name}: cannot decline or reach regular rematch")
    actions, texts, flags = read_branch(room, name + "Leader", eligible, True)
    require(offer in texts and [op[-1] for op in actions if op[0] == "loadtrainer"] == [master]
            and actions.count(("startbattle",)) == 1 and flags == eligible | {base + "_MASTER_WON"},
            f"{name}: wrong Master opponent or victory")

    for label, receipt, item, full in (
        ("TrialReward", base + "_TRIAL_GIFT", course["item"], "TrialFull"),
        ("MasterPrize", "EVENT_MN_GYM_MASTER_PRIZE", "MASTER_BALL", "MasterFull"),
    ):
        rows = instructions(room, name + label)
        guard = [("checkevent", receipt),
                 ("iftrue", name + ("TrialReturn" if label == "TrialReward" else "MasterAfter"))]
        if label == "MasterPrize":
            for n in range(1, 9):
                guard.extend([("checkevent", f"EVENT_MN_GYM_{n}_MASTER_WON"),
                              ("iffalse", name + "MasterAfter")])
            require(rows == guard + [("sjump", name + "MasterBall")], f"{name}: incomplete wins")
            fallback = instructions(room, name + "TrialFull")
            require(fallback[4:] == [(op, name + "TrialEnd" if op.startswith("if") else arg)
                                     for op, arg in rows], f"{name}: full ITEMS blocked BALLS")
            rows = instructions(room, name + "MasterBall")
            guard = []
        guard.extend([("giveitem", item, "1"), ("iffalse", name + full), ("setevent", receipt)])
        require(rows[:len(guard)] == guard, f"{name}: invalid {item} eligibility or retry")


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


def check_leader(data, room, number, previous, badge, prize, refresh, puzzles):
    """Check actual denials and successful binding, then the full-pocket retry."""
    name = room["id"]
    team = f"MN_GYM_{number}"
    win, court, gift = [f"EVENT_{team}_{suffix}" for suffix in ("DEFEATED", "COURT_OPEN", "TM_RECEIVED")]
    label = name + "Leader"
    qualified = {previous, court}
    for state in (set(), {court}, {previous}, {win}, {win, gift}):
        actions, texts, _ = read_branch(room, label, state)
        require(("startbattle",) not in actions and texts, f"{name}: invalid denial/revisit {state}")
        require((("giveitem", prize, "1") in actions) == (state == {win}), f"{name}: retry {state}")
    body = instructions(room, label)
    if number == 6:
        # A save made on the old open sandbar may have the court flag and no
        # wins. The leader must refresh it before any eligibility decision.
        require(body[0] == ("scall", name + "CheckShore")
                and instructions(room, name + "CheckShore") == [
                    ("faceplayer",), ("scall", refresh), ("end",)
                ], "Brainerd: stale court after Continue")
        shores = {f"EVENT_{team}_TRAINER_{i}_DEFEATED" for i in (1, 2)}
        qualified.update(shores)
        for receipts in (set(), {win}, *({s} for s in shores), shores):
            stale = {previous, court} | receipts
            run(room, refresh, stale, room["blocks"].copy())
            actions, texts, _ = read_branch(room, label, stale)
            require((court in stale) == (win in receipts if puzzles else bool(receipts))
                    and (("startbattle",) in actions) == (not puzzles and bool(shores & receipts))
                    and (receipts or texts == [name + "CourtRequirementsText"]),
                    "Brainerd: missing shore challenge or lost legacy victory")
            for accept in (False, True):
                guide, _, _ = read_branch(room, name + "Guide", stale, accept)
                require((("special", "HealParty") in guide) == (accept and receipts == shores),
                        "Brainerd: heal requires both shore wins and consent")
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


def check_gates(city, ground, flags, tokens, win, court, puzzles):
    """A working long way around must not mask a broken shortcut."""
    def gate(x, y, opened, closed="WALL", active="FLOOR"):
        expected = active if opened else closed
        require(ground[x, y] == expected, f"{city}: expected {expected} at {(x, y)} for {flags}")

    if city == "Rochester":
        gate(12, 12, (win in flags or tokens[0] in flags and "EVENT_MN_GYM_1_CLOCK" in flags)
             if puzzles else tokens[0] in flags)
        if puzzles:
            gate(8, 7, court in flags)
            gate(8, 8, court in flags)
    elif city == "Mankato":
        gate(2, 14, tokens[0] in flags)
        gate(12, 6, court in flags)
    elif city == "Minneapolis":
        for x, side in ((4, "WEST"), (8, "EAST")):
            gate(x, 10, win in flags or f"EVENT_MN_GYM_3_V2_{side}_FEED_ON" in flags)
        gate(4, 4, court in flags)
    elif city == "StPaul":
        gate(14, 6, court in flags)
        gate(14, 10, court in flags or puzzles and bool(set(tokens) & flags))
    elif city == "StCloud":
        for x in range(4, 12):
            gate(x, 6, win in flags or tokens[1] in flags)
        for x in range(8, 12):
            for y in (2, 3, 10, 11):
                east = "EVENT_MN_GYM_5_V2_RELAY_EAST" in flags
                reversed_fan = puzzles and y < 4 and "EVENT_MN_GYM_5_CROSSED" in flags
                gate(x, y, east != reversed_fan, "WALK_LEFT", "WALK_RIGHT")
    elif city == "Brainerd" and puzzles:
        for x in range(5, 10):
            gate(x, 6, court in flags, "WATER")
    elif city == "Bemidji":
        gate(6, 12, win in flags or puzzles and "EVENT_MN_GYM_7_BLOOM" in flags)
        gate(5, 8, tokens[2] in flags and "EVENT_MN_GYM_7_CUT_SOUTH_HEDGE_PRUNED" in flags,
             "HEADBUTT_TREE")
    elif city == "Duluth":
        gate(10, 10, (win in flags or "EVENT_MN_GYM_8_BEACON" in flags)
             if puzzles else tokens[0] in flags)
        if puzzles:
            gate(7, 8, court in flags, "ICE")
            gate(3, 11, True)
        gate(6, 4, court in flags)
        gate(2, 8, win in flags)
        for x, y in ((2, 10), (3, 16), (4, 16), (5, 16)):
            gate(x, y, win in flags, "FLOOR", "ICE")


def trial_layout(data, room, trial, installed):
    """Resolve trial walls separately from the original course controls."""
    name = room["id"]
    stations = list(map(tuple, trial["stations"]))
    order = trial["order"]
    blocks = {(x // 2, y // 2) for x, y in stations}
    require(len(stations) == len(blocks) == 3 and sorted(order) == [1, 2, 3],
            f"{name}: need three independent stations and a permutation")
    bg = room["events"]["bg_events"]
    controls = {coords(e): e["script"] for e in bg}
    require(len(controls) == len(bg) and all(e["event_type"] == "BGEVENT_READ" for e in bg),
            f"{name}: duplicate or invalid course control")
    for i, p in enumerate(stations, 1):
        require(quadrant(data, name, *p) == "WALL", f"{name}: missing wall at {p}")
        if installed:
            label = f"{name}Trial{i}"
            require(controls.pop(p, None) == label and label in room["scripts"],
                    f"{name}: missing station {i} at {p}")
    occupied = set(controls) | {coords(e) for k in ("warps", "coord_events") for e in room["events"][k]}
    if not installed:
        occupied.update(coords(e) for e in room["script_block_changes"])
    require(blocks.isdisjoint((x // 2, y // 2) for x, y in occupied),
            f"{name}: station overlaps a course mechanism")
    return controls, [stations[i - 1] for i in order]


def check_trial_lights(room, number, stations, states, win, refresh_map, collision, art):
    """Prove that trial progress leaves the movement graph unchanged."""
    name = room["id"]
    attrs = room["attributes"]
    paintings = art.blocks(attrs["tileset_name"])
    layouts = {flags: blocks for flags, blocks in states.items() if win in flags}
    for step, (x, y) in enumerate(stations, 1):
        index = y // 2 * attrs["width"] + x // 2
        off = room["blocks"][index]
        variants = {e["block_id"] for e in room["script_block_changes"]
                    if (e["x"] // 2, e["y"] // 2) == (x // 2, y // 2)}
        require(len(variants) == 2 and off in variants, f"{name}: missing trial variants at {(x, y)}")
        on, = variants - {off}
        left, top = x % 2 * 16, y % 2 * 16
        box = left, top, left + 16, top + 16
        require(collision[f"{off:02x}"] == collision[f"{on:02x}"]
                and paintings[off].crop(box).tobytes() != paintings[on].crop(box).tobytes(),
                f"{name}: invisible or obstructing trial light at {(x, y)}")
        advanced = {}
        for flags, blocks in layouts.items():
            progress = flags | {f"EVENT_MN_GYM_{number}_TRIAL_{step}"}
            expected = blocks[:index] + (on,) + blocks[index + 1:]
            require(blocks[index] == off and refresh_map(progress) == (progress, expected),
                    f"{name}: incorrect trial light or side effect at step {step} for {flags}")
            advanced[progress] = expected
        layouts = advanced


def audit_room(data, number, previous, art, designs, trial, installed, puzzles=False, sight_only=False,
               inherited=()):
    city, engine, move, routes = COURSES[number - 1]
    name, badge = f"Mn{city}Gym", f"ENGINE_{engine}BADGE"
    room = data["maps"][name]
    check_scripts(data, room)
    start, exits, lifts = entrances(data, room)
    refresh, = [c["args"][1] for c in room["map_script_section_commands"]
                if c["command"] == "callback" and c["args"][0] == "MAPCALLBACK_TILES"]
    win, court = check_leader(data, room, number, previous, badge, "TM_" + move, refresh, puzzles)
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
    controls, stations = trial_layout(data, room, trial, installed)
    switches, lamps = {}, {}
    if puzzles:
        for index, (point, key) in enumerate(zip(trial["stations"], PUZZLE_LAMPS[city], strict=True), 1):
            lamps[tuple(point)] = f"EVENT_MN_GYM_{number}_{key}" if key else None
            if key:
                switches[tuple(point)] = f"{name}Trial{index}"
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
            if puzzles:
                requirements = [("CLOCK", "LAP"), ("LOADED", "BALANCED"), ("ISOLATED", "LINKED"),
                                ("DIE", "BLANK", "MINTED"), ("CROSSED", "V2_RELAY_EAST"),
                                ("LOW_TIDE",), ("SUN", "MOON", "STAR", "BLOOM"), ("BEACON",)]
                expected &= all(f"EVENT_MN_GYM_{number}_{key}" in flags for key in requirements[number - 1])
            elif city == "StCloud":
                expected &= tokens[1] in flags or "EVENT_MN_GYM_5_V2_RELAY_WEST" in flags
            require((court in flags) == expected, f"{name}: incorrect court eligibility {flags}")
        else:
            require(court in flags, f"{name}: court closed after victory")
        surface = {(x, y): collision[f"{blocks[y//2*attrs['width'] + x//2]:02x}"][2*(y%2) + x%2]
                   for x in range(2 * attrs["width"]) for y in range(2 * attrs["height"])}
        require(set(surface.values()) <= LAND | SOLID and surface[start] == "FLOOR"
                and exits == {p for p, t in surface.items() if t == "WARP_CARPET_DOWN"}
                and lifts.keys() == {p for p, t in surface.items() if t == "WARP_PANEL"},
                f"{name}: unsupported terrain or stale warp")
        check_gates(city, surface, flags, tokens, win, court, puzzles)
        require(all(surface[p] == "WALL" for p in stations), f"{name}: station wall changed for {flags}")
        if win not in flags:
            for (x, y), lamp in lamps.items():
                index = y // 2 * attrs["width"] + x // 2
                require((blocks[index] != room["blocks"][index]) == (lamp in flags),
                        f"{name}: incorrect puzzle lamp at {(x, y)} for {flags}")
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
    # An older mid-course save keeps its flags but resumes at the new door.
    # Rerun the actual callback, including any old bridge or fan setting.
    for saved in inherited:
        arrivals.add((start, refresh_map(saved)[0], initial[2], None))
    if city == "Brainerd":
        arrivals.add((start, refresh_map(frozenset({win}))[0], initial[2], None))
    seen, queue = set(arrivals), deque(arrivals)
    reverse, returns = defaultdict(list), defaultdict(set)
    caught, used, earned, audience = set(), set(), set(), set()
    reached_switches, approached = set(), set()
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
        if win not in flags:
            for p in neighbors & switches.keys():
                for choice in (1, 2, 3):
                    changed = apply(flags, switches[p], choice)
                    if changed != flags:
                        reached_switches.add(p)
                        edge(at, changed)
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
    if puzzles:
        require(reached_switches == switches.keys(), f"{name}: inert or unreachable {switches.keys() - reached_switches}")
        require(approached == set(ids), f"{name}: no full-range pre-badge challenge from {set(ids) - approached}")
    require(caught == set(ids) and used == set(controls.values()), f"{name}: lost sight or switch")
    require(routes == earned, f"{name}: unexpected qualifying wins {earned}, expected {routes}")
    missing = arrivals - ancestors(reverse, audience)
    require(not missing and any(win in state[1] for state in arrivals),
            f"{name}: cannot revisit leader from {next(iter(missing), None)}")
    # A Champion pursuing the journal's last trainer marks must be able to
    # find every skipped student, even after the badge changes the gates.
    cleared = {node for node in audience if win in node[1] and set(tokens) <= node[1]}
    missing = {node for node in arrivals if win in node[1]} - ancestors(reverse, cleared)
    require(not missing, f"{name}: unreachable optional fight after badge from {next(iter(missing), None)}")
    # Cover every post-badge arrival and every reading position, including
    # alternate trainer landings. No solution may rely on resetting the room.
    postbadge = {node for node in seen if win in node[1]}
    for step, p in enumerate(stations, 1):
        missing = postbadge - ancestors(reverse, approaches[p])
        require(not missing, f"{name}: trial step {step} at {p} inaccessible from {next(iter(missing), None)}")
    for exit_tile in exits:
        missing = seen - ancestors(reverse, returns[exit_tile])
        require(not missing, f"{name}: stranded before {exit_tile} from {next(iter(missing), None)}")
    states = {flags: refresh_map(flags)[1] for flags in {node[1] for node in seen}}
    if installed:
        check_trial_lights(room, number, stations, states, win, refresh_map, collision, art)
    check_indicators(art, room, collision, states, win, designs[name]["placements"])
    mode = "sight only" if sight_only else "sight or talk"
    if inherited:
        mode += f", including {len(inherited)} Masters settings"
    print(f"{city} ({mode}): {len(seen)} states, {len(caught)} sightlines, qualifying wins {sorted(earned)}, "
          f"three stations from {len(postbadge)} post-badge states, both returns.")
    return badge, set(states)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pack", type=Path)
    parser.add_argument("--masters-parent", type=Path, help="check upgrades from every Masters switch setting")
    args = parser.parse_args()
    pack = load_pack(args.pack)
    art = SourceArt(pack)
    designs = json.loads(Path(__file__).with_name("spotlight.json").read_text(encoding="utf-8"))["rooms"]
    trials = json.loads(Path(__file__).with_name("trials.json").read_text(encoding="utf-8"))
    require(trials.keys() == {f"Mn{city}Gym" for city, *_ in COURSES}, "Missing or extra trial course")
    installed = "+northstar-masters-v1" in pack["identity"]["runtime_modpack_id"]
    puzzles = "+northstar-puzzle-gyms-v1" in pack["identity"]["runtime_modpack_id"]
    parent = load_pack(args.masters_parent) if args.masters_parent else None
    if parent:
        require(puzzles and parent["identity"]["runtime_modpack_id"] ==
                pack["identity"]["runtime_modpack_id"].replace("+northstar-puzzle-gyms-v1", ""),
                "Expected the corresponding Masters edition as parent")
        old_art = SourceArt(parent)
    story = json.loads((REGION / "story.json").read_text(encoding="utf-8"))
    lessons = json.loads(Path(__file__).with_name("lessons.json").read_text(encoding="utf-8"))
    previous = "EVENT_MN_DELIVERED_ROCHESTER_PARCEL"
    for number, (city, *_) in enumerate(COURSES, 1):
        name = f"Mn{city}Gym"
        room = pack["data"]["maps"][name]
        dialogue = story["gym_spotlight_dialogue"][name].copy()
        if installed:
            extra = story["gym_masters_dialogue"][name].copy()
            invite = extra.pop(name + "TrialInviteText")
            gift = name + "LeaderGiftText"
            dialogue[gift] = dialogue[gift] + invite
            dialogue.update(extra)
            check_masters(room, number, trials[name], lessons[name], puzzles)
        if puzzles:
            dialogue.update(story["gym_puzzle_dialogue"][name])
            if number in (1, 4, 7):
                dialogue.pop(name + "TrialLockedText")
        check_dialogue(room, dialogue)
        if puzzles:
            audit_room(pack["data"], number, previous, art, designs, trials[name], installed, puzzles, True)
        inherited = ()
        if parent:
            _, inherited = audit_room(parent["data"], number, previous, old_art, designs, trials[name], True)
        previous, _ = audit_room(pack["data"], number, previous, art, designs, trials[name], installed, puzzles,
                                 inherited=inherited)
