"""Prairie silhouettes from the weather vanes to the badgers."""

VIEWS = {
    "Vanechick": (55, 7, -120, 9),
    "Silohawk": (29, 8, -124, 10),
    "Sodcalf": (40, 10, -141, 11),
    "Rumblehide": (36, 9, -143, 10),
    "Thundraze": (29, 11, -146, 11),
    "Zapsap": (17, 5, -154, 7),
    "Tapacitor": (15, 5, -153, 9),
    "Beetynamo": (13, 1, -150, 11),
    "Oatlet": (25, 7, -152, 10),
    "Millimp": (40, 8, -146, 9),
    "Flourgeist": (25, 7, -152, 9),
    "Knotlet": (47, 12, -127, 14),
    "Lasserp": (42, 10, -136, 11),
    "Knotitan": (46, 11, -137, 11),
    "Pendulop": (57, 12, -122, 9),
    "Settkit": (32, 16, -104, 10),
    "Braclaw": (35, 17, -102, 11),
    "Riftmaul": (34, 19, -101, 11),
}


def carve(m):
    name = m.name
    if name in {"Vanechick", "Silohawk"}:
        vane = "Tail pin|Pointer|Hub|Finial"
        m.pair("Ball|Knuckle|Talon", (1.12, 1.1, 1.08), "floor")
        m.shape("Bill", (1.14, 1.08, 1.11))
        m.join(vane, (.91, .93, .93), "floor")
        if name == "Vanechick":
            m.shape("Crest", (1.03, .87, 1.08), "floor")
            m.join("Wing cover|Covert|Spar", (1.06, 1.09, 1.07), "top")
            m.tint("Crest|Mask|Wing cover", "332c46", .87, "504656")
        else:
            m.join("Feather|Covert", (1.11, 1.23, 1.07), "top")
            m.shape("Rung", (1.2, 1.07, 1.13))
            m.tint("Feather|Covert|Crest", "302046", .77, "423857")
    elif name in {"Sodcalf", "Rumblehide", "Thundraze"}:
        bison(m)
    elif name in {"Zapsap", "Tapacitor", "Beetynamo"}:
        roots(m)
    elif name == "Oatlet":
        m.shape("Husk", (1.06, 1.14, 1.06), "floor")
        m.pair("Arm|Chaff", (1.07, 1.1, 1.1), "floor")
        m.shape("Seed", (.94, 1., 1.))
        m.tint("Husk|Seed", "f5cb64", .59, "d9ae55")
    elif name == "Millimp":
        m.pair("Stone|Grit|Axle|Spoke|Crank|Hubcap", (1.08, 1.08, 1.08))
        m.shape("Flick", (1.09, 1.15, 1.1), "floor")
        m.tint("Stone", "a17840", .53, "c69c61")
        m.tint("Spoke|Axle|Hubcap", "77462b", .56)
    elif name == "Flourgeist":
        m.pair("Eddy", (1.24, 1.18, 1.16), "top")
        m.shape("Whirlwind", (.93, 1., .95))
        m.shape("Flick|Plume", (1.11, 1.12, 1.09), "floor")
        m.tint("Stone", "4a3586", .81, "66528d")
        m.tint("Whirlwind|Eddy", "fff7e4", .47, "fffdf3")
    elif name in {"Knotlet", "Lasserp", "Knotitan"}:
        knots(m)
    elif name == "Pendulop":
        m.shape("Haunch", (1.1, 1.06, 1.08), "floor")
        m.shape("Pendulum", (1.13, 1.04, 1.14), "top")
        m.sweep("Tail|Pendulum", 1, .62, .99, (0., -.078, .041))
        m.tint("Haunch|Mouse|Spring", "1837d0", .79, "374fca")
    else:
        m.pair("Chisel|Knuckle|Ball", (1.08, 1.17, 1.12), "floor")
        m.shape("Ruff", (1.07, 1.1, 1.05))
        if name == "Settkit":
            m.shape("Shoulder", (.93, 1.1, 1.06), "floor")
            m.tint("Coat|Shoulder", "ffcf21", .76, "ffdb36")
        else:
            m.shape("Ridge", (1.14, 1.13, 1.07), "floor")
            m.shape("Shoulder", (.96, 1.09, 1.03), "floor")
            m.tint("Ridge|Shoulder|Coat", "4719bc", .59, "4a29b5")
            if name == "Riftmaul":
                m.tint("Ridge|Shoulder|Coat", "ff3f42", .88, "ff5a42")
                m.shape("Chisel", (1.08, 1.10, 1.18), "floor")


def bison(m):
    m.pair("Toe|Wall|Ivory inlay", (1.13, 1.16, 1.1), "floor")
    m.join("Muzzle|Nostril|Chin", (1.12, 1.1, 1.09))
    if m.name == "Sodcalf":
        m.shape("Crown|Tassel", (1.1, 1.12, 1.09), "top")
        m.tint("Crown|Hump|Rump", "bf8c4a", .69, "bb8842")
    elif m.name == "Rumblehide":
        m.shape("Hook", (1.14, .91, 1.12), "floor")
        m.shape("Hump", (1.06, 1.16, 1.08), "floor")
        m.tint("Hump|Crown|Beard", "5b351e", .78, "63452c")
    else:
        # Leave the gap between the two tips clear of the lightning crest.
        m.shape("Thunder", (.93, .96, 1.04), "floor")
        m.join("Hump|Ridge", (1.11, 1.08, 1.05), "floor")
        m.tint("Hump|Muzzle|Thunder", "ffbf19", .60, "ffd53e")
        m.tint("Hump|Beard", "372724", .69, "544032")


def roots(m):
    if m.name == "Zapsap":
        m.join("Wavy leaf", (1.20, 1.06, 1.13), "floor")
        m.pair("Wavy leaf", (1., 1.08, 1.), "floor")
        m.shape("Root", (1.07, 1.09, 1.08), "floor")
        m.tint("Wavy leaf", "569628", .97, "ebe978", .53)
        m.tint("Bulb", "e0eb74", .79, "ebe978")
    elif m.name == "Tapacitor":
        m.join("Wavy leaf", (1.12, .88, 1.14), "floor")
        m.shape("Knuckle|Finger", (1.14, 1.13, 1.13), "floor")
        m.shape("Arm", (1.09, 1.1, 1.04))
        m.tint("Wavy leaf", "619526", .76, "ffd963", .41)
        m.tint("Wavy leaf", "12421c", .76, "27623d")
        m.tint("Bulb|Root|Arm|Finger", "ffe472", .76, "ffd963")
    else:
        # Preserve the central air gap. The two rear roots should not hide
        # the hole through the ring, even with the leaves spread.
        m.shape("Loop", (1.13, 1.07, 1.13), "floor")
        m.join("Knot|Arm|Foot|Digit|Toe pad", (1.10, 1.06, 1.), "floor")
        m.join("Skull|Brow|Eye|Upper lid|Stamen|Pod|Wavy leaf",
               (.94, .96, .92), "top", move=(0., .029, -.021))
        m.join("Wavy leaf|Pod", (1.17, 1.02, 1.11), "floor")
        m.tint("Pod|Wavy leaf|Knot", "412065", .86, "5e3786")
        m.tint("Loop|Skull|Knot", "dbe960", .76, "d4df55")


def knots(m):
    m.pair("Toe|Claw|Pad", (1.21, 1.17, 1.12), "floor")
    m.shape("Prong", (.91, .92, 1.01), "floor")
    if m.name == "Knotlet":
        m.shape("Overhand", (.91, 1.11, 1.03), "floor")
        m.shape("Tuft", (1.17, 1.11, 1.11))
        m.tint("Overhand|Crown", "ad5d2e", .71, "75421e")
    elif m.name == "Lasserp":
        m.shape("Loop", (1.19, 1.17, 1.11))
        m.shape("Trefoil", (1.03, 1.04, 1.06), "floor")
        m.tint("Trefoil|Loop|Arm", "5a3015", .78, "75401e")
    else:
        m.pair("Grappling loop|Binding|Knot", (1.1, 1.11, 1.12))
        m.shape("Winding", (1.05, 1.09, 1.05))
        # Alternating dark and light cords show the route through the knot.
        for span in m.select("Winding")[1::2]:
            m.c[span] *= (.58, .46, .43)
        m.tint("Prong|Crown|Grappling loop|Braided neck", "ffc676", .77, "fdb756")
