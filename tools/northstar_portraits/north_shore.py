"""Taconite armor, bluffs, winter birds, lighthouses and the wreck."""

import numpy as np

from .form import pigment


VIEWS = {
    "Taconib": (53, 12, -119, 11),
    "Pelletank": (53, 14, -119, 16),
    "Taconarch": (49, 15, -130, 20),
    "Cubluff": (48, 14, -145, 19),
    "Talursa": (44, 16, -137, 19),
    "Loomlet": (39, 7, -142, 9),
    "Inverveil": (11, 8, -162, 10),
    "Snowpip": (54, 9, -122, 11),
    "Squallfin": (30, 8, -149, 12),
    "Whitewhirl": (34, 15, -139, 15),
    "Wickit": (35, 6, -142, 12),
    "Splitbeam": (22, 5, -156, 13),
    "Wreckquiem": (29, 9, -146, 14),
    "Crowscare": (41, 11, -139, 14),
    "Driftpeg": (56, 9, -140, 16),
}


def carve(m):
    name = m.name
    if name in {"Taconib", "Pelletank", "Taconarch"}:
        drake(m)
    elif name in {"Cubluff", "Talursa"}:
        bluff(m)
    elif name == "Loomlet":
        m.shape("Haze", (.83, 1., .88))
        m.pair("Hook", (.93, 1.16, 1.13), "floor")
        m.join("Mask|Curl|Shade|Diamond|Drift", (.84, .94, .91), "floor")
        m.shape("Signal", (1.08, 1.18, 1.13))
        m.tint("Mask|Drift|Curl", "aaa8f1", .84, "adadde")
    elif name == "Inverveil":
        m.join("Wreath|Flare|Mask|Summit|Void|Reflection", (.96, .93, 1.07), "floor")
        m.pair("Wing|Hook", (.91, 1.08, 1.07), "floor")
        m.shape("Haze", (.86, 1., .93))
        m.shape("Summit", (.88, 1.17, 1.08), "floor")
        m.tint("Mask|Flare|Summit|Wreath", "a199f3", .9, "adc6ff")
        m.tint("Wing|Crest|Wisp", "665bbb", .85, "29175b")
    elif name in {"Snowpip", "Squallfin", "Whitewhirl"}:
        winter_bird(m)
    elif name == "Wickit":
        m.join("Wick|Flame|Flare", (.66, .93, .76), (-.02, .44, .01))
        m.sweep("Flame", 1, .60, .76, (.044, .008, -.03))
        m.sweep("Flame", 1, .77, .93, (-.09, .021, .017))
        m.join("Candle|Seed eye|Lustre|Point light|Glow", (.94, 1.05, .95), "top")
        m.shape("Wax", (.87, 1.17, .95), "floor")
        m.tint("Candle|Wax", "fff6b6", .82, "ffb531", .39)
        m.tint("Candle|Wax", "ff7913", .78, "f48216")
    elif name == "Splitbeam":
        m.pair("Shield", (1.13, 1.08, 1.06))
        m.join("Split prism|Cut edge|Equator", (1.08, .90, 1.08), "floor")
        m.pair("Sabaton|Toe", (.87, 1.09, .91), "floor")
        m.shape("Slit|Glint", 1.2)
        m.shape("Back plate", (1.11, 1.12, 1.17))
        m.tint("Split prism|Shield|Vane|Sabaton|Toe", "ffdb0d", .91, "ffe752")
    elif name == "Wreckquiem":
        anchor = "Shank|Crown|Shackle|Fluke"
        for side in (-1, 1):
            m.sweep("Link|" + anchor, 1, .62, .32, (.07 * side, -.061, .035),
                    where=lambda c: side * c[0] > 0.)
        m.shape("Link", (1.09, 1.17, 1.16))
        m.shape("Fluke", (.92, 1.14, .95), "floor")
        m.shape("Wisp", (1.15, 1.11, 1.17), "top")
        m.join("Bell mouth|Clapper|Stem|Throat|Reflection", (1.06, 1.09, 1.1), "top")
        m.tint("Shank|Fluke|Link|Bulwark|Keel", "57302d", .86, "77473b")
    elif name == "Crowscare":
        m.join("Crown|Bill|Pale eye", (1.12, 1.09, 1.1), "floor")
        m.pair("Shoulder|Feather", (.93, .91, 1.09), "floor")
        m.shape("Coat|Shred", (1.08, 1.09, 1.12), "top")
        m.join("Husk|Visor|Scowl|Needle|Tear|Seam", (1.06, 1.07, 1.13))
        m.tint("Straw|Husk|Knot", "d48938", .9, "ad642b")
        m.tint("Feather|Body|Crown", "20103a", .81, "1c122d")
    else:
        m.shape("Stake", (.95, 1.05, .94), "floor")
        m.shape("Snow cap", (.99, 1.04, 1.03))
        m.join("Paw|Toe", (.96, .93, .94), "floor")
        m.sweep("Snow brow", 2, .14, .52, (0., -.051, .042))
        m.tint("Body|Stake|Strut|Paw", "8dd1ff", .89, "a5d6f7")


def drake(m):
    if m.name == "Taconib":
        m.join("Head|Eye|Upper lid|Nostril|Grin|Horn", (.94, .89, .96), "floor")
        m.pair("Horn", (.92, .86, .86), "floor")
        m.shape("Claw", (.89, .87, .79), "floor")
        m.sweep("Spine", 2, -.28, -.76, (0., -.073, .054))
        m.tint("Drake|Spine|Head|Horn|Pellet", "9f745e", .86, "ab8473")
    elif m.name == "Pelletank":
        m.shape("Pellet|Ore", (1.14, 1.21, 1.12), "floor")
        m.pair("Blade", (.87, .81, .85), "floor")
        m.shape("Shoulder", (.91, .95, .91))
        m.shape("Greave", (.92, 1.09, .93), "floor")
        m.tint("Head|Drake|Ore|Shoulder|Greave|Blade", "6285ae", .88, "8ca5c6")
        m.tint("Pellet|Spine|Collar", "142849", .84, "314a6b")
    else:
        m.shape("Scute", (1.03, 1.12, .93), "floor")
        m.join("Blade", (.95, .77, 1.05), "floor", where=lambda c: c[1] > .8)
        m.sweep("Spine|Blade|Coupler", 2, -.51, -.85, (0., -.119, .041))
        m.shape("Bearing|Socket|Rail", (1.13, 1.11, 1.08))
        m.tint("Greave|Claw|Knee|Heel", "155178", .91, "7bb5ce")
        m.tint("Scute|Head|Blade|Browplate", "579fc5", .79, "7bb5ce")
        # Follow the individually overlapping plates along the back.
        for span in m.select("Scute"):
            z = m.p[span, 2]
            m.c[span][z < z.min() + .165] = pigment("263d68")
            m.c[span][z > z.max() - .124] = pigment("38577f")


def bluff(m):
    m.shape("Claw", (.91, .91, .94), "floor")
    if m.name == "Cubluff":
        m.join("Head|Ear|Cup|Eye|Upper lid|Snout|Nose|Smile", (.86, .9, .91), "floor")
        m.shape("Basalt", (1.04, .89, 1.11), "floor")
        m.pair("Ear|Cup", (1.19, 1.13, 1.12), "floor")
        m.tint("Body|Shoulders|Head|Limb|Forearm", "fb7e0d", .85, "ff8c21")
        m.tint("Claw|Snout|Basalt", "ffba50", .86, "fffcf5")
        m.tint("Body|Limb|Forearm", "1a7523", .86, "113b2d")
    else:
        m.shape("Basalt", (1.09, 1.07, 1.08), "floor")
        m.shape("Ridge|Plate", (1.07, 1.18, 1.11), "floor")
        m.sweep("Head|Ledge|Snout|Eye|Upper lid|Nose|Smile|Ear|Cup",
                2, .32, .78, (0., -.061, .083))
        m.tint("Claw|Snout|Basalt", "ef7516", .86, "fffcf5")
        m.tint("Body|Shoulders|Head|Forearm|Plate|Limb", "fa5706", .86, "ef6b18")
        m.tint("Forearm|Pad|Limb|Shoulders", "063938", .84, "144344")


def winter_bird(m):
    face = "Hood|Eye|Upper lid|Beak"
    if m.name == "Snowpip":
        m.join(face, (.80, .84, .78), (0., .48, .09))
        m.join("Breast|Tail", (.92, .94, .95), "floor")
        m.pair("Shoulder|Plume", (1.08, .92, 1.09), move=(.014, -.087, .037))
        m.pair("Ball|Knuckle|Talon", (1.09, 1.17, 1.07), "floor")
        m.tint("Breast|Tail|Hood", "18cfff", .77, "295ace")
    elif m.name == "Squallfin":
        m.join(face, (.92, .94, 1.02), "floor")
        m.pair("Plume|Shoulder", (.91, 1.08, 1.03), "floor")
        m.sweep("Tail", 2, -.14, -.35, (0., -.047, -.07))
        m.pair("Ball|Knuckle|Talon", (1.17, 1.14, 1.16), "floor")
        m.tint("Breast|Plume|Tail|Hood", "19c9fc", .82, "39e7e7")
    else:
        m.join(face, (.93, .98, 1.06), "floor")
        m.shape("Barb", 1.22)
        m.sweep("Plume|Barb", 1, .70, .92, (.031, .043, .06))
        m.sweep("Plume|Barb", 2, -.25, -.60, (0., -.061, -.052))
        m.tint("Breast|Plume|Wrist|Barb", "159ff7", .69, "42deff")
