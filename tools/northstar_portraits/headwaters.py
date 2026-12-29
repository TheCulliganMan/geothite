"""The last ski, marsh insects and the great figures of the watershed."""

import numpy as np

from .form import pigment

VIEWS = {
    "Sludgeski": (43, 9, -142, 17),
    "Wrigglet": (51, 14, -139, 16),
    "Pupump": (62, 13, -163, 19),
    "Mosquitan": (53, 6, -116, 18),
    "Babehemoth": (33, 14, -164, 13),
    "Kettlurk": (29, 11, -132, 11),
    "Verdigrim": (55, 12, -133, 15),
    "Bunjant": (23, 10, -147, 13),
    "Vergloom": (32, 13, -137, 16),
}


def carve(m):
    name = m.name
    if name == "Sludgeski":
        m.shape("Ski", (1.08, .89, 1.16), "floor")
        m.shape("Limb", (1.11, 1.16, 1.07), "top")
        m.pair("Claw", (1.11, 1.18, 1.07), "top", (.016, -.041, 0.))
        m.shape("Drip", (1.19, 1.06, 1.17), "top")
        m.sweep("Slush|Cowl|Socket|Glare|Slit|Glint|Brow|Spike|Jaw|Tooth",
                2, .03, .30, (0., -.062, .039))
        m.tint("Slush|Limb|Boot|Shin|Cowl", "bbf0ff", .76, "a5cede")
        m.tint("Drip|Limb|Cowl|Ski", "372951", .80, "5a4a7b")
    elif name == "Wrigglet":
        m.join("Head|Visor|White|Pupil|Light|Barbel", (.90, .92, .91), (0., .32, .18))
        m.shape("Barbel", (.83, .77, .84), "top")
        m.join("Tube|Lip|Air intake", (.72, .79, .74), "floor")
        m.shape("Bladder", (1.08, .96, .97))
        m.tint("Bladder|Lip|Tube", "a6e12b", .87, "a5d642")
        # Two small highlights on the round back of the head.
        head = m.indices("Head")
        x, y, z = m.n[head].T
        shine = np.clip(1. - ((np.abs(x) - .52) / .145) ** 2 - ((y - .62) / .26) ** 2,
                        0., 1.) * (z < 0.)
        m.c[head] += shine[:, None] * (pigment("efffcc") - m.c[head])
    elif name == "Pupump":
        m.pair("Tube|Lip|Air intake", (1.12, .88, 1.05), "floor")
        m.pair("Wing case", (1.05, 1.09, 1.08), "top", (-.009, 0., -.016))
        m.sweep("Curl", 2, -.15, .26, (0., -.033, -.075))
        m.join("Bladder", (1.06, 1.12, 1.21), "top", (0., 0., .032))
        m.tint("Wing case|Shell|Brow|Curl", "452273", .84, "4a2973")
        m.tint("Bladder", "5ef4af", .89, "73dead")
    elif name == "Mosquitan":
        m.shape("Antenna", 1.22)
        m.sweep("Proboscis", 2, .26, .77, (.023, -.036, .104))
        m.sweep("Wing", 2, -.11, -.69, (-.077, -.035, -.119),
                where=lambda c: c[0] < 0.)
        m.sweep("Wing", 2, -.11, -.69, (.146, -.05, -.101),
                where=lambda c: c[0] > 0.)
        m.shape("Reservoir", (1.03, 1.06, 1.08), "top")
        m.shape("Knuckle|Barb", (1.11, 1.15, 1.12))
        m.tint("Reservoir|Rib|Gorget", "e9f22d", .82, "cede42")
        m.tint("Thorax|Brow|Segment|Reservoir", "801550", .84, "6b2152")
    elif name == "Babehemoth":
        # Ivory carries the two upturned horns. Horn is the cloven hoof.
        m.pair("Ivory", (1.08, 1.14, 1.06), "floor")
        m.shape("Horn", (.96, .91, .98), "floor")
        m.shape("Cloud", (1.14, 1.18, 1.13), "floor")
        m.shape("Lock", (1.16, 1.18, 1.13), "top")
        m.shape("Crown", (1.07, 1.14, 1.08), "floor")
        m.shape("Brush", (1.13, 1.10, 1.08))
        m.tint("Topline|Withers|Haunch|Muzzle|Crest", "4087ff", .85, "52a5ff")
        m.tint("Cloud|Lock|Ivory", "f4ffff", .82, "a7d8ff")
    elif name == "Kettlurk":
        # Preserve the collar, breaker, arm and spur vertices that emit spray.
        m.pair("Stream horn", (1.15, 1.09, 1.08), "floor")
        m.shape("Central crest", (1.16, 1.05, 1.14), "floor")
        m.shape("Cheek wake", (1.19, 1.11, 1.18))
        m.shape("Hooked torrent", (1.09, 1.16, 1.09), "top")
        m.shape("Braced surge", (1.08, 1.05, 1.13), "floor")
        m.tint("West fork|East fork|Sweeping arm|Cresting collar", "3caeff", .74, "6cd6ff")
        m.tint("Stream horn|Central crest|Breaking wave", "dcffff", .78, "6bd5ff")
        current = m.indices("West fork|East fork|Sweeping arm|Cresting collar|Hooked torrent")
        slope = m.n[current, 1:2]
        trough = np.clip((-slope - .14) * 2.25, 0., 1.)
        m.c[current] *= 1. - trough * [.82, .73, .25]
        m.c[current[slope[:, 0] > .84]] = pigment("bdfeff")
    elif name == "Verdigrim":
        m.pair("Ear|Inner ear", (.85, .85, .88), "floor")
        m.shape("Shoulder|Shield", (1.11, 1.12, 1.06))
        m.shape("Cheek", (1.17, 1.14, 1.18), "top")
        m.shape("Three mineral toes|Metacarpus|Claw", (1.08, 1.13, 1.11), "floor")
        m.sweep("Counterweight|Tail", 2, -.33, -.78, (.014, -.019, -.077))
        m.tint("*", "db6a2c", .93, "d87538")
        m.tint("*", "12643a", .82, "226945")
    elif name == "Bunjant":
        m.pair("Knuckle|Knot|Growth rings|Digit|Thumb", (1.08, 1.14, 1.12), "top")
        m.shape("Pauldron", (1.07, 1.09, 1.08))
        m.join("Splinter|Central snag", (1.06, .88, 1.08), "floor")
        m.join("Spray|Needles|Whisker", (.89, .98, 1.13), "top")
        m.shape("Root", (1.07, 1.10, 1.15), "floor")
        m.tint("Bole|Bough|Trunk|Knuckle|Root|Pauldron", "423818", .88, "5a4c24")
        m.tint("Spray|Needles|Trunk|Knuckle|Pauldron", "a3d34d", .85, "8cc65a")
    else:
        m.join("Firefly|Firefly rim", (1.22, 1.31, 1.1), move=(0., -.011, .009))
        m.pair("Fringe", (.96, 1.09, 1.05), "top", (.014, 0., 0.))
        m.shape("Tangle", (1.15, 1.12, 1.18), "floor")
        m.shape("Wrist veil", (1.16, 1.2, 1.13), "top")
        m.shape("Root", (1.04, 1.12, 1.08), "floor")
        m.tint("Shag|Fringe|Tangle|Wrist veil", "75cc42", .78, "7bb552")
        m.tint("Palm|Curtain|Barrel|Bark", "043331", .81, "255e48")
        # Break up the canopy along the individual hanging clumps.
        for i, strand in enumerate(m.select("Shag|Fringe|Wrist veil|Tangle")):
            y = m.p[strand, 1]
            crown = (y - y.min()) / np.ptp(y)
            frost = np.clip((crown - .70 - .045 * (i % 3)) * 4.2, 0., 1.)
            m.c[strand] += frost[:, None] * (pigment("dcffba") - m.c[strand])
