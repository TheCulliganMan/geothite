"""Model the Minnesota deciduous forest and its seasonal Blender sources.

blender -b --factory-startup --python tools/build-northstar-broadleaf.py
Append -- hardwoods, boulevard or wetland to work on just one collection.
"""
from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_tree_studio import grow, save, save_group

GROUPS = {
    "hardwoods": ("birch", "maple", "oak"),
    "boulevard": ("aspen", "elm", "crabapple"),
    "wetland": ("willow", "tamarack"),
}


if __name__ == "__main__":
    selected = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    for group in selected or GROUPS:
        trees = [grow(name) for name in GROUPS[group]]
        for tree in trees:
            save(tree)
        save_group(trees, "grove-" + group)
