"""Folded paper, hydro power, pulse tails and the bakery."""

VIEWS = {
    "Jotlet": (31, 9, -127, 14),
    "Memofold": (32, 15, -135, 18),
    "Recallisk": (29, 21, -139, 21),
    "Riffbit": (48, 22, -116, 13),
    "Dynarill": (47, 12, -116, 10),
    "Cascavolt": (45, 13, -118, 12),
    "Pipulse": (36, 7, -131, 9),
    "Cadenset": (36, 7, -139, 9),
    "Valorythm": (24, 6, -136, 10),
    "Flapip": (32, 14, -146, 14),
    "Stackajack": (20, 21, -144, 24),
    "Berryboo": (16, 12, -139, 18),
    "Muffiend": (15, 4, -137, 17),
    "Totlit": (34, 8, -133, 14),
    "Casserogre": (38, 12, -129, 15),
    "Curdlet": (24, 7, -137, 12),
}


def carve(m):
    name = m.name
    if name in {"Jotlet", "Memofold", "Recallisk"}:
        paper(m)
    elif name in {"Riffbit", "Dynarill", "Cascavolt"}:
        m.pair("Pad|Toe|Claw", (1.19, 1.14, 1.12), "floor")
        m.shape("Bolt|Foil", (1.03, .88, 1.01), "floor")
        if name == "Riffbit":
            m.shape("Paddle", (.88, 1.08, .89), "floor")
            m.sweep("Spillway|Keel", 1, .42, .79, (0., -.066, .048))
            m.tint("Core|Crown|Spillway", "0649b3", .80, "215aad")
            m.tint("Bolt|Paddle", "ffda4d", .76, "efc64a")
        elif name == "Dynarill":
            m.shape("Bucket", (1.10, 1.16, 1.07))
            m.shape("Vane", (1.12, 1.17, 1.1))
            m.tint("Core|Crown|Forelimb|Spillway", "125eb2", .80, "2973bd")
            m.tint("Vane|Bucket|Bolt", "ffcc27", .84, "e7b539")
        else:
            m.shape("Bucket|Chevron", (1.13, 1.15, 1.12))
            m.shape("Paddle", (1.12, 1.19, 1.07), "top")
            m.tint("Core|Spillway|Neck", "153e88", .79, "184aa5")
            m.tint("Paddle|Chevron|Bolt|Bucket", "ebd55d", .82, "d6c663")
    elif name in {"Pipulse", "Cadenset", "Valorythm"}:
        m.pair("Pad|Toe|Claw", (1.13, 1.1, 1.1), "floor")
        if name == "Pipulse":
            m.shape("Pulse", (.86, .89, .90))
            m.shape("Tip", (.94, 1.08, 1.01), "floor")
            m.tint("Coat|Pulse|Tip", "ffbb3e", .85, "edba60")
        else:
            m.shape("Band|Gold", (1.11, 1.08, 1.11))
            m.shape("Palm", (1.16, 1.14, 1.14))
            m.shape("Pulse", (1.12, 1.09, 1.1))
            m.tint("Band|Wire|Coat", "0b2857", .72, "173f79")
            if name == "Cadenset":
                m.shape("Sail", (1.09, .85, 1.03), "floor")
                m.sweep("Wire|Pulse", 2, -.05, -.26, (.046, .036, -.023))
            else:
                m.sweep("Sail", 2, .22, -.41, (.17, -.022, .013))
                m.join("Arm|Palm", (1.06, 1.09, 1.05))
                m.tint("Sail|Band|Gold", "ffa23a", .81, "efad4a")
    elif name == "Flapip":
        m.shape("Flip", (.93, 1.14, 1.07), "top")
        m.shape("Roll", (1.08, 1.15, 1.1), "floor")
        m.shape("Butter", (1.08, 1.15, 1.13))
        m.tint("Flapjack|Roll", "eba839", .75, "f7c65a")
        m.tint("Cheek|Bubbles", "ffdd73", .69)
    elif name == "Stackajack":
        m.shape("Fist", (1.14, 1.18, 1.11), "top")
        m.sweep("Maple|Drop|Maple glint|Syrup sheen", 1, .57, .23, (0., -.058, .032))
        m.shape("Foot", (1.10, 1.09, 1.14), "floor")
        m.tint("Cake|Fist", "ffae38", .88, "ffb542")
        m.tint("Maple|Drop", "6b2a0d", .69, "843921")
    elif name == "Berryboo":
        m.shape("Sepal", (1.13, 1.19, 1.12), "floor")
        m.shape("Hand", (.82, .87, .90))
        m.shape("Leaf", (1.11, 1.17, 1.11), "floor")
        m.tint("Berry|Hand", "133483", .86, "29427b")
    elif name == "Muffiend":
        # Let the dark filling show between the fluted paper and the cap.
        m.sweep("Crown|Blueberry|Curl|Fissure|Freckle", 1, .92, .58, (0., .028, -.012))
        m.pair("Eye|Upper lid", (1.12, 1.07, 1.05), move=(0., .004, .009))
        m.shape("Fissure", (1.29, 1.16, 1.03))
        m.shape("Berry|Knuckle", (1.12, 1.1, 1.12))
        m.tint("Crown|Fluted crust", "f6ab49", .78, "f4b867")
        m.tint("Berry|Blueberry", "2e2076", .78, "39318c")
    elif name == "Totlit":
        m.shape("Nub", (1.09, 1.06, 1.16))
        m.shape("Crisp", (1.13, 1.09, 1.14))
        m.pair("Seed eye|Lustre|Point light", (1.1, 1.12, 1.04))
        m.tint("Tot|Crisp", "ffb24a", .77, "f6ae42")
    elif name == "Casserogre":
        m.shape("Forearm", (1.12, 1.07, 1.12), "floor")
        m.shape("Roast|Melt|Cheese", (1.17, 1.22, 1.15))
        m.shape("Molten rim", (1.07, 1.09, 1.07))
        m.tint("Crisp|Shell|Forearm", "bc4921", .84, "a5492b")
    else:
        m.shape("Brow", (1.06, .86, 1.01), "top")
        m.shape("Foot|Toe", (1.06, 1.13, 1.15), "floor")
        m.shape("Salt", 1.20)
        m.sweep("Tail", 2, -.14, -.51, (0., .034, -.037))
        m.tint("Curd|Brow", "ffe471", .74, "ffde6b")


def paper(m):
    # The base folds are the feet. Preserve straight edges with an affine
    # edit rather than bending the corners away from their paper hinges.
    if m.name == "Jotlet":
        m.shape("Pleat", (1.1, 1.21, .96), "floor")
        m.shape("Binding", (1., 1.28, 1.13))
        m.tint("Note|Pleat", "ffef8b", .74, "f7e784")
    elif m.name == "Memofold":
        m.join("Hand|Wing|Valley", (.96, .92, 1.04), "floor")
        m.shape("Binding", (1.02, 1.24, 1.12))
        m.tint("Wing|Hand|Note", "e89ad8", .74, "e7add6")
        m.tint("Valley|Wing", "762e69", .88, "633973")
    else:
        m.pair("Wrap|Tuck|Clasp|Loop", (.96, .91, 1.08), "floor")
        m.shape("Peel", (1.10, 1.19, 1.1))
        m.shape("Plinth", (.93, 1.07, .93), "floor")
        m.tint("*", "fff1d3", .77, "efdeb5")
        m.tint("Bridge|Tuck|Loop|Clasp", "0c5e4b", .81, "42947b")
