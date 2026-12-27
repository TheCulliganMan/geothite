"""Compare actual native raw catches with the exact earlier effective Dex.
Usage: python tools/audit_northstar_caught_moves.py PACK PRIOR_EFFECTIVE_POKEDEX
The native create_pokemon constructor retains the last four eligible distinct
moves. This checks those four; it does not estimate dynamic encounter scaling.
"""
import argparse
import collections
import json
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGETS = ["TESSLARV", "CRISPIP", "POTHOLLOW", "PIKELING", "LOOBIT", "CLINKLAW",
           "KNOTLET", "HUSHBAT", "DEEPULSE"]


def last_four(rows, level):
    result = []
    for learn_level, move in rows:
        if learn_level <= level:
            if move in result:
                result.remove(move)
            result.append(move)
            result = result[-4:]
    return result


def slots(value, path=()):
    if isinstance(value, dict):
        if "species" in value and "level" in value:
            yield value["species"], value["level"], "/".join(path)
        for key, child in value.items():
            yield from slots(child, (*path, key))
    elif isinstance(value, list):
        for index, child in enumerate(value):
            yield from slots(child, (*path, str(index)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pack", type=Path)
    parser.add_argument("prior_effective_pokedex", type=Path)
    args = parser.parse_args()
    load = runpy.run_path(str(ROOT / "tools/check-park-scenery-source.py"))["load"]
    native = load(args.pack)["data"]
    plan = json.loads((ROOT / "planning/minnesota/pokemon/dex-balance-20261227.json").read_text(encoding="utf8"))
    previous = json.loads(args.prior_effective_pokedex.read_text(encoding="utf8"))
    rows = {s["identity"]["name"].upper(): s for s in previous["species"]}
    planned = {r["species"]: r for r in plan["records"]}
    assert len(rows) == len(planned) == 225
    assert len({s["identity"]["regional_number"] for s in rows.values()}) == 225
    order = json.loads((ROOT / "planning/minnesota/pokemon/regional-order-20261227-receipt.json").read_text(encoding="utf8"))["species"]
    assert {s["new"] for s in order} == set(range(1, 226))
    assert {s["id"] for s in order} == {s["identity"]["id"] for s in rows.values()}
    assert all(rows[k]["profile"]["base_stats"] == planned[k]["after"] for k in rows)
    for name in TARGETS:
        assert planned[name]["learn_before"] == rows[name]["profile"]["level_moves"]
    actual = collections.defaultdict(list)
    for name, level, place in slots(native["wild_encounters"]):
        if name in TARGETS:
            actual[name].append((level, place))
    moves = native["moves"]
    before_total = after_total = 0
    for name in TARGETS:
        r = planned[name]
        types = {"PSYCHIC_TYPE" if x == "PSYCHIC" else x for x in r["types"]}
        def stab_set(learnset, level):
            return {moves[m]["type"] for m in last_four(learnset, level)
                    if moves[m]["power"] > 0 and moves[m]["type"] in types}
        before = sum(not stab_set(r["learn_before"], level) for level, _ in actual[name])
        after = sum(not stab_set(r["learn_after"], level) for level, _ in actual[name])
        print(f"{name:10} raw slots {len(actual[name]):3}, no damaging same-type move {before:3} -> {after}")
        assert after == 0
        before_total += before
        after_total += after
        if name == "DEEPULSE":
            assert all(stab_set(r["learn_after"], level) == types for level, _ in actual[name])
            print("  native Lv39 default:", last_four(r["learn_after"], 39))
    assert before_total == 183 and after_total == 0
    removed = {name: {m for _, m in planned[name]["learn_before"]} -
               {m for _, m in planned[name]["learn_after"]} for name in TARGETS}
    assert {n: x for n, x in removed.items() if x} == {"DEEPULSE": {"RAZOR_WIND"}}
    for trainer in native["trainers"]["trainers"].values():
        for member in trainer["party"]:
            assert not (removed.get(member["species"], set()) & {m["name"] for m in member["moves"]})
    print("No removed lesson occurs in any authored trainer's moves; all 225 stable IDs and display numbers remain exact.")
    print(f"TOTAL selected authored slots without damaging same-type move: {before_total} -> {after_total}")


if __name__ == "__main__":
    main()
