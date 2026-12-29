"""Ducks, mayflies, turtles and river valley wildlife."""

VIEWS = {
    "Tapduck": (38, 6, -139, 9),
    "Dartduck": (48, 5, -131, 8),
    "Greytag": (59, 7, -119, 9),
    "Mayquip": (58, 17, -134, 21),
    "Hatchrush": (42, 16, -139, 17),
    "Mudnip": (38, 16, -126, 23),
    "Bankmaw": (42, 17, -126, 22),
    "Hissip": (57, 7, -113, 8),
    "Crosspout": (55, 6, -115, 8),
    "Contrakett": (42, 18, -126, 13),
    "Velvawn": (32, 6, -132, 8),
    "Shedstag": (17, 4, -156, 8),
    "Burrbud": (41, 7, -124, 12),
    "Burroot": (31, 10, -145, 12),
    "Burrowbill": (38, 12, -99, 8),
    "Bankwing": (39, 30, -99, 23),
}


def carve(m):
    name = m.name
    if name in {"Tapduck", "Dartduck", "Greytag"}:
        m.join("Mandible|Mouth|Upper bill|Nares", (1.14, 1.18, 1.07))
        m.pair("Foot|Digit|Toe pad|Webbing", (1.09, 1.1, 1.09), "floor")
        if name == "Tapduck":
            m.shape("Finger", (.87, .84, .95), "floor")
            m.shape("Palm|Reach", (1.08, 1.13, 1.07))
            m.tint("Reach|Palm|Wing|Breast", "ffd62e", .69, "ffce31")
        elif name == "Dartduck":
            m.shape("Finger", (1.05, 1.09, 1.13), "floor")
            m.shape("Drumstick", (1.11, 1.06, 1.13), "floor")
            m.tint("Cheeks|Breast|Neck", "63e698", .74, "6bde94")
            m.tint("Drumstick|Webbing|Upper bill", "005138", .78, "18634a")
        else:
            m.pair("Wing|Primary", (1.12, 1.17, 1.09), "floor")
            m.sweep("Finger", 1, .62, .97, (0., -.02, -.063))
            m.tint("Wing|Primary|Finger|Cheeks", "708bb8", .62, "a5b5c6")
            m.tint("Primary|Finger|Webbing", "ffffff", .68, "dfecff")
    elif name in {"Mayquip", "Hatchrush"}:
        m.shape("Tarsus|Joint", (1.19, 1.12, 1.16), "floor")
        if name == "Mayquip":
            m.pair("Wing", (1.04, .83, 1.04), "floor")
            m.shape("Segment", (1.10, 1.11, 1.04))
            m.tint("Wing|Segment", "42614a", .76, "add69c")
            m.tint("Leg|Joint|Tarsus", "28515e", .8, "add69c")
        else:
            m.join("Wing", (1.12, 1.06, 1.12), (0., .33, .22))
            m.tint("Wing|Segment", "9fcaee", .89, "b5ded6", .43)
            m.tint("Wing", "5979c8", .85, "425a94", .35)
            m.sweep("Streamer|Body|Glass", 2, -.04, -.62, (0., .061, .048))
    elif name in {"Mudnip", "Bankmaw"}:
        m.pair("Web|Pad|Hook", (1.08, 1.15, 1.10), "floor")
        m.shape("Brow", (1.06, 1.06, 1.07), "floor")
        m.shape("Fang", (1.18, 1.16, 1.09), "top")
        m.join("Mantle|Keel|Fluted shield", (1.08, 1.1, 1.04), "floor")
        if name == "Mudnip":
            m.tint("Hook", "f3d866", .71)
            m.tint("Scoop|Beak|Temple", "dbb338", .72, "e8bc6c")
        else:
            m.tint("Scoop|Hook", "86ce9a", .94)
            m.tint("Tail|Keel|Fluted shield", "23a978", .7, "63bd8c")
            m.sweep("Tail|Scute", 1, .54, .80, (0., -.052, .032))
    elif name in {"Hissip", "Crosspout", "Contrakett"}:
        snorkel(m)
    elif name in {"Velvawn", "Shedstag"}:
        m.pair("Toe|Wall", (1.16, 1.11, 1.13), "floor")
        m.shape("Ear", (1.07, 1.12, 1.1), "floor")
        if name == "Velvawn":
            m.shape("Tail", (1.13, 1.1, 1.1), "floor")
            m.shape("Button", (1.23, 1.17, 1.15))
            m.tint("Head|Body", "dda85d", .66, "c79550")
        else:
            m.pair("Antler", (1.07, 1.1, 1.08), "floor")
            m.tint("Antler", "ffffff", .70, "fffaf8")
            m.tint("Body|Neck|Head", "594688", .87, "52427b")
    elif name in {"Burrbud", "Burroot"}:
        m.join("Lobes|Vein|Side vein", (1.12, .95, 1.06), "floor")
        m.shape("Burr", (1.10, 1.12, 1.1))
        if name == "Burrbud":
            m.shape("Sprig", (1.13, 1.09, 1.12))
            m.pair("Leg|Toe|Pad", (1.07, 1.1, 1.11), "floor")
            m.tint("Bowl|Burr", "336d1c", .57)
        else:
            m.shape("Taproot", (1.06, 1.14, 1.16))
            m.shape("Toe", (1.13, 1.17, 1.08), "floor")
            m.tint("Knot|Acorn|Shoulder", "c29947", .77, "b59452")
    else:
        m.shape("Fork", (1.18, 1., 1.12), "floor")
        head = "Face|Eye|Upper lid|Beak|Chin"
        if name == "Burrowbill":
            m.turn(head, (0., .72, .28), yaw=-14, pitch=-9)
            m.shape("Beak", (1.10, 1.07, 1.1))
            m.pair("Feather|Cover", (1.13, 1.11, 1.08))
            m.tint("Chest|Face|Feather", "ff692d", .73, "f97040")
        else:
            m.turn(head, (0., .61, .39), yaw=-16, pitch=-8)
            m.pair("Arch|Primary", (1.09, 1.12, 1.08))
            m.sweep("Arch|Primary", 2, .21, -.42, (0., -.096, -.04))
            m.shape("Beak", (1.14, 1.13, 1.07))
            m.tint("Chest|Primary|Face", "0c3bbb", .87, "184abd")
            m.tint("Primary|Chin|Fork", "ffac16", .76, "ff9c21")


def snorkel(m):
    m.pair("Foot|Digit|Toe pad|Webbing", (1.10, 1.16, 1.13), "floor")
    if m.name == "Contrakett":
        # Give the broad dorsal plate its domed profile without raising the
        # flipper sockets. The furnace slits belong to the plate.
        # The same label is used for the visor above each eye.
        m.join("Mantle|Vent|Glow|Heat|Brow|Tubercle", (1.05, 1.55, 1.05), "floor",
               where=lambda center: center[2] < .48)
        m.shape("Flipper", (1.14, 1.17, 1.1), "floor")
        m.sweep("*", 2, .37, 1.55, (0., .079, -.196))
        m.tint("Mantle|Brow|Flipper|Temple", "ff5126", .79, "ef6339")
        m.tint("Mantle", "c53c35", .5, "423152")
        return
    m.join("Snorkel|Nostril", (.96, .91, 1.13))
    m.shape("Crop", (1.09, 1.06, 1.11), "floor")
    if m.name == "Hissip":
        m.shape("Paw", (1.12, 1.14, 1.08))
        m.tint("Crop|Arm|Snorkel", "ffa557", .74, "ffad4a")
    else:
        m.shape("Vent", (1.23, 1.19, 1.16), move=(0., 0., .031))
        m.shape("Finger", (1.08, 1.09, 1.17))
        m.tint("Crop|Paddle|Snorkel|Finger", "ef6423", .68, "f77b31")
