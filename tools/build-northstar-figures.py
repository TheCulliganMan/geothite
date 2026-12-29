"""Model the active Minnesota roster for the real-time renderer.

blender --background --factory-startup --disable-autoexec --python-exit-code 1 \
  --python tools/build-northstar-figures.py -- Kindlit Loobit

Omit names to work on the entire active roster. The individual source files
are reopened without scripts and are never saved over.
"""

import argparse
import json
from pathlib import Path
import sys

import bpy

sys.dont_write_bytecode = True
TOOLS = Path(__file__).resolve().parent
ROOT = TOOLS.parent
sys.path.insert(0, str(TOOLS))

from northstar_figure_art import objects, surfaces
from northstar_performance import fit, performance
from northstar_skin import Document

STUDIO = ROOT / "art/minnesota-studio"
MODELS = ROOT / "crates/crystal-voxel-view/models/northstar_figures"


def roster():
    directory = ROOT / "planning/minnesota/pokemon"
    source = json.loads((directory / "roster.json").read_text(encoding="utf8"))
    selection = json.loads((directory / "roster-curation.json").read_text(encoding="utf8"))
    retired = {r["id"] for r in selection["retired_families"]}
    removed = {r["id"] for r in selection["removed_evolutions"]}
    return {m["name"].lower(): m["name"] for family in source["families"]
            if family["id"] not in retired for m in family["members"] if m["id"] not in removed}


def model(path, name):
    bpy.ops.wm.open_mainfile(filepath=str(path), load_ui=False, use_scripts=False)
    scene = bpy.context.scene
    items = objects(scene, name)
    controls = performance(scene, items)
    skin = fit(name, surfaces(scene, items), controls)
    data = Document(name, skin).encode()
    output = MODELS / (name.lower() + ".glb")
    if not output.exists() or output.read_bytes() != data:
        output.write_bytes(data)
    print(f"{name} • {len(skin.points)} points • {len(skin.joints)} joints • "
          f"{len(data)//1024} KiB", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("names", nargs="*", type=str.lower)
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
    files = {p.stem.lower(): p for p in STUDIO.rglob("*.blend")}
    active = roster()
    MODELS.mkdir(exist_ok=True)
    failures = []
    for key in args.names or active:
        try:
            model(files[key], active[key])
        except (KeyError, RuntimeError, ValueError, AttributeError) as error:
            failures.append(f"{key} ({error})")
    if failures:
        raise RuntimeError("Could not model " + ", ".join(failures))


if __name__ == "__main__":
    main()
