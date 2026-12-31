"""Check the exact native queen's four original wing pigments, without rendering.

Optionally pass the pre-refinement GLB to verify every non-ink byte is unchanged.
"""
import argparse
from collections import Counter
import json
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parent.parent
MODEL = ROOT / "crates/crystal-voxel-view/models/northstar_figures/rivetqueen.glb"
PALE = (65535, 64372, 58190, 65535)
OLD = (14629, 30282, 38706, 65535)
VEIN = (3570, 10022, 14146, 65535)
WINGS = {29: (607, 162), 30: (539, 132), 32: (607, 162), 33: (539, 132)}


def read(path):
    data = path.read_bytes()
    magic, version, length, size, kind = struct.unpack_from("<4sIII4s", data)
    assert (magic, version, length, kind) == (b"glTF", 2, len(data), b"JSON")
    document = json.loads(data[20:20 + size])
    attributes = document["meshes"][0]["primitives"][0]["attributes"]
    binary = 28 + size

    def attribute(name, code):
        a = document["accessors"][attributes[name]]
        view = document["bufferViews"][a["bufferView"]]
        offset = binary + view["byteOffset"] + a.get("byteOffset", 0)
        stride = struct.calcsize(code)
        assert view.get("byteStride", stride) == stride
        end = offset + a["count"] * stride
        return list(struct.iter_unpack(code, data[offset:end])), offset, end

    colors, begin, end = attribute("COLOR_0", "<4H")
    joints, _, _ = attribute("JOINTS_0", "<4B")
    weights, _, _ = attribute("WEIGHTS_0", "<4H")
    return data, document, colors, joints, weights, begin, end


def verify(model, original=None):
    data, doc, colors, joints, weights, begin, end = read(model)
    assert len(colors) == 16588 and len(doc["skins"][0]["joints"]) == 40
    assert [a["name"] for a in doc["animations"]] == ["idle", "travel", "attack", "hit"]
    # Every wing is the original Glass membrane on a single flutter carrier.
    # Count all vertices, including split vertices on the authored painted edge.
    wing_vertices = set()
    for owner, (pale, marked) in WINGS.items():
        ids = {i for i, (j, w) in enumerate(zip(joints, weights)) if j[0] == owner and w[0] == 65535}
        assert len(ids) == pale + marked
        assert Counter(colors[i] for i in ids) == {PALE: pale, VEIN: marked}
        wing_vertices |= ids
    assert len(wing_vertices) == 2880
    if original is not None:
        before, before_doc, old, old_joints, old_weights, start, stop = read(original)
        assert doc == before_doc and (begin, end) == (start, stop)
        assert joints == old_joints and weights == old_weights
        assert before[:begin] == data[:begin] and before[end:] == data[end:]
        changed = {i for i, (a, b) in enumerate(zip(old, colors)) if a != b}
        assert changed == {i for i in wing_vertices if old[i] == OLD}
        assert len(changed) == 588
        assert all(colors[i] == VEIN and old[i][3] == colors[i][3] for i in changed)
    return len(wing_vertices)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path)
    args = parser.parse_args()
    print(f"Verified {verify(MODEL, args.original)} original wing vertices, 588 cool vein/root markings")
