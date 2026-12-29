"""Fossils, silk, prairie birds, grass blades and hoppers."""

VIEWS = {
    "Trilume": (35, 23, -143, 27),
    "Panoplite": (37, 22, -144, 27),
    "Siphlet": (31, 5, -147, 9),
    "Obelurk": (30, 4, -147, 8),
    "Tussnip": (53, 7, -141, 13),
    "Silksod": (35, 12, -134, 17),
    "Dakotaskip": (37, 13, -158, 21),
    "Crispip": (19, 6, -144, 9),
    "Cidermaw": (14, 8, -141, 9),
    "Pipboom": (59, 6, -119, 10),
    "Boomruff": (57, 6, -118, 11),
    "Prairondo": (58, 7, -117, 10),
    "Bluestip": (39, 7, -133, 8),
    "Stembolt": (48, 8, -131, 9),
    "Prairion": (50, 8, -126, 11),
    "Clickit": (61, 6, -119, 11),
    "Windhopper": (56, 8, -120, 14),
}


def carve(m):
    name = m.name
    if name in {"Trilume", "Panoplite"}:
        m.shape("Podomere", (1.15, 1.15, 1.17), "floor")
        m.pair("Arm|Shovel", (1.08, 1.14, 1.15), "floor")
        m.shape("Keel", (1.12, 1.09, 1.04), "floor")
        if name == "Trilume":
            m.pair("Ink rim|Compound lens|Lens|Compound eye|Lid", (1.09, 1.14, 1.08))
            m.tint("Shield|Keel|Shovel", "f6cb64", .78, "e4bc61")
            m.tint("Cheek|Flank|Shield", "165466", .79, "34616d")
        else:
            m.shape("Guard|Brow", (1.07, 1.13, 1.06))
            m.tint("Guard|Shield|Cheek", "152f58", .66, "305074")
    elif name in {"Siphlet", "Obelurk"}:
        # Pitch the tip of the spiral away from the eyes. The lowest
        # chamber retains its original seat on the head.
        m.sweep("Chamber", 1, .45, 1., (0., -.018, -.114))
        m.shape("Tentacle", (1.04, 1.09, 1.08), "floor")
        if name == "Siphlet":
            m.shape("Fin", (.84, 1.05, .93))
            m.sweep("Fin", 2, .06, .34, (0., -.06, .03))
            m.tint("Fin|Chamber", "c9a478", .70, "d8b994")
        else:
            m.sweep("Fin", 2, .07, .29, (0., -.057, .091))
            m.shape("Fin", (1.09, 1.00, 1.04))
            m.tint("Chamber|Fin", "d7e3ef", .20, "c2d3e8")
            m.tint("Tentacle", "d7e3ef", .50, "c2d3e8")
    elif name == "Tussnip":
        m.shape("Proleg|Heel", (1.09, 1.12, 1.06), "floor")
        m.shape("Blade", (1.08, 1.16, 1.08), "floor")
        m.shape("Leaf collar", (1.08, .94, 1.06))
        m.tint("Leaf collar|Blade", "348637", .49, "244f2b")
    elif name == "Silksod":
        m.shape("Silk", (1.33, 1.25, 1.15))
        m.pair("Foot|Leg", (1.28, 1.14, 1.21), "floor")
        m.shape("Sod", (1.03, .96, 1.03), "floor")
        m.pair("Seed eye|White|Lustre|Point light", 1.05, move=(0., .008, .009))
        m.tint("Cap|Cocoon|Sod", "5a641b", .61, "81843b")
    elif name == "Dakotaskip":
        m.join("Wing", (1.11, 1.12, 1.06), (0., .46, 0.))
        m.pair("Antenna|Club", (1.22, 1.02, 1.12), "floor")
        m.shape("Ruff|Lock", (1.1, 1.11, 1.12), "top")
        m.tint("Wing", "512716", .80, "694028")
        m.tint("Wing|Body", "ffb62f", .66, "ffbe3d")
    elif name in {"Crispip", "Cidermaw"}:
        m.pair("Foot|Digit|Toe pad", (1.16, 1.06, 1.14), "floor")
        if name == "Crispip":
            m.shape("Stalk", (1.23, 1.11, 1.22), "floor")
            m.shape("Leaf", (1.10, 1.14, 1.06), "top")
            m.shape("Tart mouth", (1.25, 1.19, 1.06))
            m.tint("Apple", "f8844d", .86, "f88c5f")
        else:
            m.join("Bite|Teeth", (1.17, 1.22, 1.03))
            m.pair("Bubble|Bead", (1.21, 1.20, 1.12))
            m.sweep("Bubble|Bead", 1, .50, .84, (0., .054, 0.))
            m.shape("Curl", (1.08, 1.20, 1.06), "top")
            m.tint("Apple|Fleck", "e95587", .90, "dc627a")
    elif name in {"Pipboom", "Boomruff", "Prairondo"}:
        grouse(m)
    elif name in {"Bluestip", "Stembolt", "Prairion"}:
        m.shape("Sabre", (1.08, 1.12, 1.20))
        m.pair("Foot|Toe pad|Digit", (1.17, 1.06, 1.12), "floor")
        if name == "Bluestip":
            m.join("Blade", (1.05, .83, 1.09), "floor")
            m.shape("Breast", (1.10, 1.07, 1.13))
        elif name == "Stembolt":
            m.shape("Blade", (.90, 1.09, 1.07), "floor")
            m.sweep("Arm|Sabre", 0, -.13, -.55, (0., -.046, .055))
            m.tint("Neck|Arm|Sabre", "175b58", .83, "3d8971")
        else:
            m.sweep("Ribbon", 2, .14, -.22, (0., -.062, -.06))
            m.shape("Greave|Vane", (1.11, 1.14, 1.09))
            m.tint("Ribbon|Sabre", "e2ea74", .71, "d2db5e")
    else:
        # Give the knees space above the lower struts. The fan folds away
        # from the moving heel on Windhopper.
        m.pair("Feeler|Bud", (1.12, .87, 1.08), "floor")
        m.shape("Thigh", (1.06, 1.22, 1.15), "floor")
        m.shape("Strut|Ankle", (1.07, 1.13, 1.09), "floor")
        if name == "Clickit":
            m.shape("Leaf", (1.12, 1.08, 1.13))
            m.tint("Leaf|Yoke|Thigh", "77b41a", .75, "99cb38")
        else:
            m.join("Pleat|Boom|Rim", (1.08, .92, 1.15), "floor")
            m.shape("Wheel", (1.14, 1.12, 1.09))
            m.tint("Pleat|Thigh|Face", "ffdf44", .73, "ffcf35")


def grouse(m):
    m.pair("Foot|Digit|Toe pad", (1.15, 1.08, 1.12), "floor")
    m.join("Lower bill|Gape|Upper bill", (1.10, 1.1, 1.11))
    if m.name == "Pipboom":
        m.join("Feather|Rump", (1.01, .86, 1.08), move=(0., -.024, 0.))
        m.shape("Quill", (1.15, 1.17, 1.15), "floor")
        m.shape("Drum", (1.15, 1.10, 1.11))
    elif m.name == "Boomruff":
        m.join("Feather|Rump", (1.03, .87, 1.02))
        m.shape("Quill", (1.14, 1.07, 1.11), "floor")
        m.shape("Drum|Hackle", (1.11, 1.12, 1.09))
        m.tint("Drum|Hackle", "ff9b34", .77, "f48923")
    else:
        m.join("Feather|Rump", (1.10, 1.05, 1.04), "floor")
        m.shape("Horn", (1.15, 1.08, 1.12), "floor")
        m.tint("Feather|Horn|Head|Drum", "bd5e24", .89, "f48923", .46)
        m.tint("Feather|Head|Neck", "4b2215", .68, "612e1b")
