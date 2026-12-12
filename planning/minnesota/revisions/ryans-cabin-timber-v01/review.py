"""Review the cabin and four rooms that share its tiles in an external Mothlight pack."""

import argparse
import io
import json
from pathlib import Path
import sys

from PIL import Image

HERE = Path(__file__).resolve().parent
MN = HERE.parents[1]
sys.path.insert(0, str(MN / "tools"))
from render_archive import save_render
from render_reference import SourceArt, load_pack
from review_north_shore import oriented_sprite

HOUSE = "MnRyansHouse"
SHORE = "MnR11C00R00"
BANK = "mn_home_traditional_house_ryanshouse"
OUT = HERE / "review"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def previews(label, image):
    save_render(image, OUT / f"{label}.png")
    large = image.resize((image.width * 4, image.height * 4), Image.Resampling.NEAREST)
    save_render(large, OUT / f"{label}-4x.png")


def draw_block_bank(tiles, colors, cells, addresses, width=5, height=4):
    """Pack only the addressed drawings in memory. Let SourceArt resolve both native banks."""
    assert len(colors) == 8 and all(len(p) == 12 and all(0 <= c < 32 for c in p) for p in colors)
    glyphs = {}
    palette = bytearray(256)
    sheet = Image.new("L", (128, 128), 255)
    layout = bytearray(16 * (max(cells) + 1))
    for block, names in sorted(cells.items()):
        assert len(names) == 4
        for q, name in enumerate(names):
            tile = tiles[name]
            inks, rows = tile["inks"], tile["rows"]
            assert len(inks) == 4 and set(inks) <= set("01234567")
            assert len(rows) == 16 and all(len(r) == 16 and set(r) <= set("0123") for r in rows)
            for part, ink in enumerate(inks):
                x, y = part % 2, part // 2
                pixels = "".join(r[8*x:8*x+8] for r in rows[8*y:8*y+8])
                index = glyphs.setdefault((ink, pixels), len(glyphs))
                assert index < 256, "drawing exceeds the native tile sheet"
                palette[index] = int(ink) | (8 if index >= 128 else 0)
                glyph = Image.frombytes("L", (8, 8), bytes(255 - int(c) * 85 for c in pixels))
                sheet.paste(glyph, (8 * (index % 16), 8 * (index // 16)))
                offset = 8 * (q // 2) + 2 * (q % 2) + 4 * y + x
                layout[16 * block + offset] = index
    png = io.BytesIO()
    sheet.save(png, format="PNG")
    files = {
        f"gfx/tilesets/{BANK}.pal": "".join(
            "RGB " + ", ".join(map(str, color)) + "\n" for color in colors
        ).encode(),
        f"gfx/tilesets/{BANK}.png": png.getvalue(),
        f"data/tilesets/{BANK}_metatiles.bin": layout,
    }
    art = SourceArt({"runtime_files": files, "data": {"tilesets": {BANK: {"palette_map": palette}}}})
    print(f"{len(glyphs)}/256 native glyphs")
    return art.render(BANK, width, height, addresses, group="indoor")


def home(art, pack, room):
    plan = art["rooms"][HOUSE]
    cells = {int(key, 16): names for key, names in plan["blocks"].items()}
    split = len(pack["data"]["tilesets"][plan["source"]]["collision"])
    original = read(MN / "playable/ryans-house.json")["room"]["rows"]
    addresses = [int(k, 16) for row in original for k in row.split()]
    source, shapes = json.loads(bytes(pack["runtime_files"][f"data/tilesets/{BANK}_repaint.json"]))
    assert source == plan["source"]
    assert [shapes[str(i)] for i in room["blocks"]] == addresses
    for i, (x, y, key, names) in enumerate(plan["details"], split):
        assert addresses[5 * y + x] == int(key, 16) and i not in cells
        addresses[5 * y + x] = i
        cells[i] = names
    assert addresses == room["blocks"] and room["attributes"]["border_block"] in cells
    return draw_block_bank(art["tiles"], art["palettes"][plan["palette"]], cells, addresses)


def check_layout(data, room, shore):
    meta = data["runtime_map_metadata"]["MN_RYANS_HOUSE"]
    assert (meta["groupId"], meta["mapId"], meta["width"], meta["height"]) == (41, 10, 5, 4)
    assert [k for k, m in data["maps"].items() if m["attributes"]["tileset_name"] == BANK] == [HOUSE]

    def collision(m, x, y):
        attrs = m["attributes"]
        block = m["blocks"][y // 2 * attrs["width"] + x // 2]
        cells = data["tilesets"][attrs["tileset_name"]]["collision"][f"{block:02x}"]
        return cells[2 * (y % 2) + x % 2]

    def warps(m, target):
        result = []
        for w in m["events"]["warps"]:
            assert w["target_map_constant"] == target
            x, y = w["x"], w["y"]
            result.append((w["index"], x, y, w["target_warp_id"], collision(m, x, y)))
        return result

    assert warps(shore, "MN_RYANS_HOUSE") == [(1, 23, 21, 3, "DOOR"), (2, 23, 22, 3, "FLOOR")]
    assert warps(room, "MN_R11_C00R00") == [
        (1, 5, 7, 2, "WARP_CARPET_DOWN"), (2, 6, 7, 2, "WARP_CARPET_DOWN"), (3, 5, 6, 2, "FLOOR")
    ]
    actors = {(a["x"], a["y"]): a["script"] for a in room["objects"]}
    assert actors == {(6, 3): "MN_RYAN", (3, 5): "MN_SMALL_INTERIOR_RYAN_CABIN_GUEST"}
    assert all(room["scripts"][s] for s in actors.values())
    assert room["script_text_bodies"]["MN_RYANText"]["commands"]
    sign = "MN_R11_RYANS_HOUSE_SIGN"
    assert any(e["x"] == 26 and e["y"] == 22 and e["script"] == sign for e in shore["events"]["bg_events"])
    assert shore["scripts"][sign]
    porch = {(23, 24), (23, 22)} | {(x, 23) for x in range(23, 27)}
    assert all(collision(shore, *p) == "FLOOR" for p in porch)
    assert not porch.intersection((a["x"], a["y"]) for a in shore["objects"])
    assert [shore["blocks"][32*y+x] for y in (9, 10) for x in (11, 12)] == [44, 45, 46, 47]
    assert [shore["blocks"][32*y+9] for y in (10, 11, 12)] == [128] * 3

    free = {(x, y) for x in range(10) for y in range(8) if collision(room, x, y) == "FLOOR"} - actors.keys()
    reached = {(5, 6)}
    while True:
        adjacent = {(x+dx, y+dy) for x, y in reached for dx, dy in [(1,0), (-1,0), (0,1), (0,-1)]}
        added = (adjacent & free) - reached
        if not added:
            break
        reached.update(added)
    assert reached == free and {(5, 3), (4, 5), (5, 6), (6, 6)} <= reached
    print(f"Checked porch, sign, both exits, both residents and {len(reached)} reachable floor cells.")


def residents(pack, room):
    """Resolve the two original event bindings and validate every native pose."""
    drawings = read(HERE / "residents.json")
    roles = {
        "MN_RYAN": ("ryan", "SPRITE_FISHER", 6, 3, 2),
        "MN_SMALL_INTERIOR_RYAN_CABIN_GUEST": ("adena", "SPRITE_POKEFAN_M", 3, 5, 0),
    }
    assert pack["data"]["npcs"][HOUSE] == room["objects"]
    result = {}
    for script, (name, old, x, y, idle) in roles.items():
        drawing = drawings[name]
        events = [r["args"] for r in room["map_event_section_commands"]
                  if r["command"] == "object_event" and r["args"][11] == script]
        assert len(events) == 1 and events[0][:3] == [str(x), str(y), old]
        assert any(a["script"] == script and a["sprite"] == old and a["sprite_has_facings"]
                   for a in room["objects"])
        assert f"SPRITE_MN_CABIN_{name.upper()}" not in pack["data"]["sprite_palette_defaults"]
        assert not any(f"gfx/sprites/mn_cabin_{name}." in p for p in pack["runtime_files"])
        colors = [tuple(((n >> s & 31) << 3) | ((n >> s & 31) >> 2) for s in (0, 5, 10))
                  for n in drawing["palette_rgb555"]]
        assert len(set(colors)) == 4
        frames = drawing["frames"]
        assert [pose["pose"] for pose in frames] == [
            "down_idle", "up_idle", "left_idle", "down_step", "up_step", "left_step"
        ]
        assert len({tuple(f["rows"]) for f in frames}) == 6
        for frame in frames:
            assert len(frame["rows"]) == 16 and all(
                len(row) == 16 and set(row) <= set(".123") for row in frame["rows"])
        image = Image.new("RGBA", (16, 16))
        image.putdata([(0, 0, 0, 0) if c == "." else (*colors[int(c)], 255)
                       for row in frames[idle]["rows"] for c in row])
        result[script] = image
    return result


def nearby(pack, art, original, proposed):
    """Check four different placements from the shared timber interior source."""
    wood = read(HERE.parent / "rooms-v01/woodwork.json")
    tiles = {**original["tiles"], **proposed["tiles"], **wood["tiles"]}
    palettes = {**original["palettes"], **proposed["palettes"], **wood["palettes"]}
    assert HOUSE not in wood["rooms"] and HOUSE not in wood["finishes"]
    direct = {name for name, placements in wood["rooms"].items()
              if any(tile in proposed["tiles"] for _, _, _, tile in placements)}
    print(f"{len(direct)} other rooms reference the cabin tile names.")
    for name in ("MnDuluthLookoutLodge1F", "MnR12RangerHut",
                 "MnGrandMaraisArtistHouse", "MnNorthShoreSmokehouse"):
        plan = original["rooms"][name]
        room = pack["data"]["maps"][name]
        attrs = room["attributes"]
        bank = attrs["tileset_name"]
        width, height = attrs["width"], attrs["height"]
        source, shapes = json.loads(bytes(pack["runtime_files"][f"data/tilesets/{bank}_repaint.json"]))
        assert source == plan["source"]
        base = {int(k, 16): list(v) for k, v in plan["blocks"].items()}
        split = len(pack["data"]["tilesets"][source]["collision"])
        addresses = list(room["blocks"])
        sources = [shapes[str(block)] for block in addresses]
        details = {}
        for i, (x, y, key, names) in enumerate(plan.get("details", []), split):
            assert addresses[y * width + x] == i and shapes[str(i)] == int(key, 16)
            base[i] = list(names)
            details[x, y] = i
        print(name)
        before = art.render(bank, width, height, addresses, group="indoor")
        baseline = draw_block_bank(tiles, palettes[plan["palette"]], base, addresses, width, height)
        assert baseline.tobytes() == before.tobytes(), f"stale room {name}"
        occupied = {(e["x"], e["y"]) for e in room["events"]["bg_events"] + room["events"]["warps"]}
        collision = pack["data"]["tilesets"][bank]["collision"]
        placed = set()
        # Like Room::furnish, split repeated blocks by position, never by glyph.
        for x, y, key, tile in wood["rooms"][name]:
            assert 0 <= x < 2 * width and 0 <= y < 2 * height
            assert (x, y) not in occupied | placed
            placed.add((x, y))
            pos = (x // 2, y // 2)
            i = pos[1] * width + pos[0]
            q = y % 2 * 2 + x % 2
            assert sources[i] == int(key, 16)
            kind = collision[f"{room['blocks'][i]:02x}"][q]
            assert kind in {"WALL", "FLOOR", "BOOKSHELF", "WINDOW"}, (name, kind)
            if kind == "WINDOW":
                assert tile.startswith(("morningLight", "windowSeat"))
            if pos not in details:
                index = split + len(details)
                assert index < 256 and index not in base
                base[index] = list(base[addresses[i]])
                details[pos] = index
                addresses[i] = index
            base[details[pos]][q] = tile
        colors = palettes[wood.get("finishes", {}).get(name, plan["palette"])]
        after = draw_block_bank(tiles, colors, base, addresses, width, height)
        assert before.tobytes() != after.tobytes()
        previews(name + "-before", before)
        previews(name, after)


def facade_study(view, shore, data):
    """Frame a design study over the existing facade, without touching the shared route bank."""
    drawing = read(HERE / "facade-study.json")
    table = data["tilesets"][shore["attributes"]["tileset_name"]]["collision"]
    assert table["2e"][3] == "DOOR"
    cells = {}
    for key, quadrants in drawing["blocks"].items():
        for q, tile in enumerate(quadrants):
            assert (tile is None) == (table[key][q] == "HEADBUTT_TREE")
        cells[int(key, 16)] = [tile or "unused" for tile in quadrants]
    tiles = dict(drawing["tiles"], unused={"inks": "0000", "rows": ["0" * 16] * 16})
    study = draw_block_bank(tiles, drawing["palette"], cells, [44, 45, 46, 47], 2, 2)
    # The first 16 pixels belong to the four existing trees above the house.
    frame = view.crop((304, 264, 464, 408))
    frame.paste(study.crop((0, 16, 64, 64)), (48, 40))
    previews("facade-study", frame)


def review(path):
    pack = load_pack(path)
    data = pack["data"]
    room, shore = data["maps"][HOUSE], data["maps"][SHORE]
    check_layout(data, room, shore)
    original = read(HERE.parent / "rooms-v01/homes.json")
    proposed = read(HERE / "cabin.json")
    assert list(proposed["rooms"]) == [HOUSE]
    assert not proposed["palettes"].keys() & original["palettes"].keys()
    assert not proposed["tiles"].keys() & original["tiles"].keys()
    old, new = (s["rooms"][HOUSE] for s in (original, proposed))
    assert old["source"] == new["source"] == "traditional_house"
    assert old["blocks"].keys() == new["blocks"].keys()
    assert [d[:3] for d in old["details"]] == [d[:3] for d in new["details"]]
    art = SourceArt(pack)
    before = art.render(BANK, 5, 4, room["blocks"], group="indoor")
    assert before.tobytes() == home(original, pack, room).tobytes(), "baseline differs from native art"
    after = home(proposed, pack, room)
    assert before.tobytes() != after.tobytes()
    people = residents(pack, room)
    for label, terrain in [("before", before), ("after", after)]:
        for actor in room["objects"]:
            facing = {"STANDING_LEFT": "west", "STANDING_DOWN": "south"}[
                actor["spritemovedata"].removeprefix("SPRITEMOVEDATA_")
            ]
            frame = (oriented_sprite(pack, actor["sprite"], facing) if label == "before"
                     else people[actor["script"]])
            terrain.paste(frame, (actor["x"] * 16, actor["y"] * 16), frame)
        previews(label, terrain)
        player = oriented_sprite(pack, "SPRITE_CHRIS", "south")
        terrain.paste(player, (5 * 16, 6 * 16), player)
        previews(label + "-arrival", terrain)

    # Same authored approach camera as review_ryans_house.py, from the actual packed blocks.
    view = art.render(shore["attributes"]["tileset_name"], 32, 24, shore["blocks"])
    x, y = read(MN / "playable/ryans-house.json")["porch_view_core"]
    previews("porch", view.crop((x*16-80, y*16-72, x*16+80, y*16+72)))
    previews("facade", view.crop((x*16-80, y*16-120, x*16+80, y*16+24)))
    facade_study(view, shore, data)
    nearby(pack, art, original, proposed)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pack", type=Path)
    review(parser.parse_args().pack)
