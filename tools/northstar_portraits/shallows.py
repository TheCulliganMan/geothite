"""Quills, wild rice, river fish and stone teeth."""

VIEWS = {
    "Bristub": (38, 17, -132, 14),
    "Latchquill": (42, 15, -122, 14),
    "Pothollow": (51, 23, -126, 28),
    "Riceling": (22, 7, -143, 10),
    "Reedraft": (14, 13, -163, 12),
    "Zizalith": (14, 7, -157, 11),
    "Rillbow": (64, 8, -108, 11),
    "Torrout": (69, 8, -108, 9),
    "Pinglet": (68, 5, -103, 15),
    "Paddarray": (60, 8, -107, 15),
    "Scutlet": (59, 10, -107, 15),
    "Barbelisk": (62, 10, -106, 14),
    "Rondive": (34, 17, -146, 23),
    "Castorock": (46, 16, -132, 17),
    "Castoroar": (40, 14, -135, 18),
}


def carve(m):
    name = m.name
    if name in {"Bristub", "Latchquill"}:
        m.pair("Toe|Claw|Pad", (1.13, 1.14, 1.12), "floor")
        if name == "Bristub":
            m.shape("Pin", (.94, 1.16, .97), "floor")
            m.sweep("Pin", 1, .68, 1., (0., .02, -.047))
            m.tint("Pin", "ffffff", .77, "fffdf4")
        else:
            m.pair("Barb|Burr|Hook", (1.06, 1.12, 1.07), "floor")
            m.tint("Barb|Hook", "d9f2f9", .83, "a5bdc6")
            m.tint("Coat|Tail|Leg", "4c422f", .78, "68543b")
    elif name == "Pothollow":
        # The two eye rims sit forward of the large rim around the pool.
        m.sweep("Stalk|Brow|Rim|White|Seed eye|Lustre|Point light", 1, .46, .86,
                (0., -.132, .018), where=lambda center: center[2] > .40)
        m.join("Clear water|Rim|Reflection", (1.08, 1., 1.03),
               where=lambda center: center[2] < .40)
        m.shape("Foot|Pad", (1.09, 1.12, 1.05), "floor")
        m.tint("Pool|Rim", "59348b", .69, "63428c")
    elif name in {"Riceling", "Reedraft", "Zizalith"}:
        rice(m)
    elif name in {"Rillbow", "Torrout"}:
        # The lower bow and the upper sail surround the belly in profile.
        # Carry the whole caudal fork up around it, leaving the jaw fixed.
        m.join("Sail|Ray", (1.08, 1.29, .91), "floor")
        m.pair("Bow", (1.09, 1.15, 1.13), "top")
        m.sweep("*", 2, -.13, -.77, (0., .123, .023))
        if name == "Rillbow":
            m.shape("Lobe", (1.07, 1.21, 1.05))
            m.tint("Arc|Bow|Sail|Lobe", "0c4055", .83, "316b7b")
            m.tint("Head|Operculum|Jaw", "d6f3ee", .77, "bdd6ce")
        else:
            m.shape("Adipose", (1.12, 1.22, 1.11), "floor")
            m.tint("Arc|Head|Bow|Sail|Lobe", "295b34", .72, "39634a")
            m.tint("Bow|Lobe|Jaw", "fff3bf", .72, "dece8c")
    elif name in {"Pinglet", "Paddarray"}:
        m.shape("Dorsal", (1.24, 1.2, 1.19), "floor")
        m.shape("Fin", (1.21, 1.14, 1.12), "top")
        if name == "Pinglet":
            m.join("Rostrum|Receptor", (1.15, .84, 1.02))
            m.sweep("Tail|Body", 2, -.27, -1., (0., .08, .023))
            m.tint("Body|Tail|Fin", "0d6482", .81, "29738c")
            m.tint("Paddlefish|Rostrum|Receptor", "ffca45", .79, "efbd4a")
        else:
            m.join("Stream", (1.16, 1.23, 1.13), "top")
            m.shape("Receptor", (1.09, .92, 1.09))
            m.tint("Body|Paddlefish|Rostrum|Receptor", "53c8ff", .78, "63cee7")
            m.tint("Stream|Fin|Body", "4432b5", .81, "5a42ad")
    elif name in {"Scutlet", "Barbelisk"}:
        m.sweep("*", 2, -.24, -.93, (0., .061, .038))
        if name == "Scutlet":
            m.shape("Dorsal scute|Side scute", (.97, .81, .95), "floor")
            m.shape("Sensing whisker", (.93, .92, 1.03), "top")
            m.tint("Pectoral|Reed green flank|Sensing whisker", "93c69a", .73, "b7d4b4")
            m.tint("Side scute|Dorsal scute", "1d4c54", .76, "356475")
        else:
            m.shape("Sensory barbel", (1.18, 1.12, 1.07), "top")
            m.shape("Keel|Lateral scute", (1.10, .91, 1.07), "floor")
            m.tint("Keel|Armored trunk|Lateral scute", "68c6f1", .73, "e5fbf7", .46)
            m.tint("Sensory barbel", "508dbb", .73)
    elif name == "Rondive":
        m.pair("Curl|Tip", (1.11, 1.18, 1.10), "floor")
        m.shape("Arm|Foot|Blade", (1.14, 1.17, 1.1))
        m.join("Head|White|Seed eye|Lustre|Point light", (1.1, 1.11, 1.08))
        m.tint("Elytron|Hull|Head", "082441", .81, "2e5074")
    else:
        m.pair("Toe|Pad|Claw", (1.1, 1.13, 1.11), "floor")
        m.shape("Slate", (1.16, 1.17, 1.09))
        m.join("Core|Rib|Lock|Fort", (1.05, 1.11, 1.05), "floor")
        if name == "Castorock":
            m.shape("Ivory", (.92, .86, 1.), "top")
            # Preserve the authored broad fossil cleavage planes and dark
            # intersecting stone faults rather than glazing them into pelt.
            m.tint("Rib|Crown|Plate", "ae8753", .14, "ba996d")
        else:
            m.shape("Ivory", (1.04, 1.12, 1.1), "top")
            m.tint("Core|Lock|Boulder", "304363", .71, "52637b")
            m.tint("Rib|Plate|Fort|Ivory", "e7f5ff", .76, "b9cade")


def rice(m):
    m.shape("Stem", (1.1, 1., 1.08))
    if m.name == "Riceling":
        m.shape("Husk", (1.15, 1.05, 1.13), "top")
        m.shape("Arm", (1.15, 1.13, 1.08), "top")
        m.join("Sheath|Back sheath", (.97, .91, 1.02), "floor")
        m.tint("Grain|Husk", "c9e853", .74, "bdde4a")
    elif m.name == "Reedraft":
        m.pair("Stem|Husk base|Grain shaft|Husk", (1.10, .94, 1.1), "floor")
        m.shape("Root", (1.14, 1.10, 1.10), "floor")
        m.shape("Leaf", (1.16, 1.08, 1.04))
        m.tint("Grain|Husk|Raft", "ffdf75", .76, "e7c66b")
    else:
        m.pair("Stem|Husk base|Grain shaft|Husk", (1.14, 1.07, 1.05), "floor")
        m.join("Wild rice hull|Reed binding", (1.05, 1.07, 1.02), "floor")
        m.shape("Leaf", (1.06, 1.10, 1.11))
        m.pair("Ball|Knuckle|Talon", (1.19, 1.14, 1.11), "floor")
        m.tint("Leaf|Wild rice hull", "124e57", .78, "198187")
        m.tint("Brow|Leaf|Husk", "ff9b23", .72, "ef9c39")
