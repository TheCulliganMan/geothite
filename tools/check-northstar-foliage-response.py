#!/usr/bin/env python3
"""Audit the premium foliage shader's continuous pigment weights against actual
exported Blender needle/branch role receipts. Pass the generated mesh JSONs;
this does not alter any asset or require game runtime/build access.
"""
import argparse
import json
from pathlib import Path


def smooth(a, b, x):
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3.0 - 2.0 * t)


def weights(pigment, normal):
    r, g, b = pigment[:3]
    verdant = smooth(0.008, 0.055, g - r) * smooth(0.035, 0.10, g)
    autumn = smooth(0.26, 0.48, r) * smooth(0.07, 0.19, g) * (1.0 - smooth(0.12, 0.27, b))
    snow = smooth(0.24, 0.58, r) * smooth(0.32, 0.67, b) * smooth(-0.04, 0.10, b - r) * smooth(0.18, 0.65, normal[1])
    return max(verdant, autumn) * (1.0 - snow), snow


def audit(path):
    model = json.loads(path.read_text())
    needle, wood, snowy = [], [], []
    for color, normal, is_needle in zip(model["colors"], model["normals"], model["needles"], strict=True):
        leaf, snow = weights(color, normal)
        assert 0.0 <= leaf <= 1.0 and 0.0 <= snow <= 1.0 and leaf + snow <= 1.000001
        assert snow == 0.0, (path, "snow on warm-state model")
        (needle if is_needle else wood).append(leaf)
        if is_needle and normal[1] >= 0.7:
            # A strongly laden exposed needle: exact current pale-cap material
            # used by authored_conifers.rs with 90% cover on an upward facet.
            cap = [a * 0.1 + b * 0.9 for a, b in zip(color[:3], [0.83, 0.92, 1.0])]
            snow_leaf, snow_weight = weights(cap, normal)
            assert snow_weight > 0.6 and snow_leaf < leaf
            assert weights(cap, [0.0, -1.0, 0.0])[1] == 0.0
            snowy.append(snow_weight)
    assert needle and wood and snowy
    assert min(needle) > 0.50 and max(wood) < 0.05
    print(f"{path.name}: {len(needle)} needle vertices min leaf={min(needle):.3f}, "
          f"{len(wood)} woody vertices max leaf={max(wood):.3f}, "
          f"{len(snowy)} simulated laden upper facets min snow={min(snowy):.3f}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("models", type=Path, nargs="+")
    args = parser.parse_args()
    for model in args.models:
        audit(model)
