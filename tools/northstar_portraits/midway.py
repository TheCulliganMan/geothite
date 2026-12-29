"""Fairground food, carved butter and lake hockey."""

VIEWS = {
    "Squeakurd": (22, 9, -146, 16),
    "Doughlin": (20, 8, -137, 11),
    "Crumcone": (24, 19, -148, 23),
    "Pailbaron": (13, 18, -153, 21),
    "Pipcorn": (30, 6, -117, 8),
    "Pufflare": (26, 7, -137, 10),
    "Popummel": (16, 6, -148, 11),
    "Chislet": (32, 8, -115, 13),
    "Buttermuse": (21, 9, -143, 13),
    "Cinderfin": (61, 13, -111, 10),
    "Brinebraze": (61, 14, -110, 10),
    "Pucklet": (30, 15, -143, 20),
    "Skatuff": (26, 13, -143, 17),
    "Goalossus": (19, 10, -150, 15),
    "Lutebrisk": (62, 14, -116, 14),
}


def carve(m):
    name = m.name
    if name == "Squeakurd":
        m.pair("Glove|Thumb|Cuff", (1.09, 1.14, 1.09), move=(0., -.033, .017))
        m.shape("Foot", (1.1, 1.27, 1.15), "floor")
        m.shape("Brow", (1.06, .9, 1.02), "top")
        m.tint("Glove|Thumb", "8f3915", .72, "b25518")
    elif name == "Doughlin":
        m.join("Crescent|Chip", (.92, .91, .94), "floor", where=lambda c: c[1] > .60)
        m.shape("Foot", (1.06, 1.13, 1.09), "floor")
        m.shape("Wink", (1.19, 1.34, 1.13))
        m.tint("Cheeks|Belly|Dough", "ffd28b", .83, "f7c67b")
    elif name in {"Crumcone", "Pailbaron"}:
        # Raise just the cookies visible over the rim, leaving the chocolate
        # chips on both hands glued to their respective crescents.
        m.sweep("Dough|Chip|Crescent", 1, .50, .75, (0., .041, .029))
        m.pair("Pad|Toe", (1.19, 1.13, 1.13), "floor")
        m.tint("Paper|Roll", "ffffff", .89, "fffdf4")
        if name == "Crumcone":
            m.shape("Arm", (1.17, 1.14, 1.18))
            m.shape("Roll", (1.04, 1.16, 1.05))
            m.tint("Dough|Crescent", "d68d39", .73, "efad5a")
        else:
            m.shape("Handle", (1.05, .94, 1.15), "floor")
            m.join("Crescent|Chip|Link", (1.05, 1.06, 1.07),
                   where=lambda c: c[1] < .50)
            m.tint("Dough|Crescent", "db9442", .73, "f7bd63")
    elif name == "Pipcorn":
        m.sweep("Kernel", 1, .63, 1., (-.045, -.058, .028))
        m.shape("Boot", (1.22, .9, 1.14), "floor")
        m.tint("Kernel", "ffdc63", .83, "ffce52")
        m.tint("Kernel|Boot", "9c3c1b", .71, "ad4231")
    elif name in {"Pufflare", "Popummel"}:
        m.shape("Bloom|Flake", (1.1, 1.12, 1.09))
        m.tint("Bloom|Flake", "fff1bc", .45, "fffdf0")
        m.shape("Boot", (1.13, 1.09, 1.11), "floor")
        if name == "Pufflare":
            m.shape("Hull|Shell", (1.05, 1.09, 1.06))
            m.tint("Shell|Hull|Arm|Boot", "93271d", .81, "ad4231")
        else:
            m.shape("Shell|Arm", (1.1, 1.15, 1.12))
            m.tint("Arm|Shell|Boot", "8f2616", .82, "ad4231")
            m.tint("Face", "fff4bb", .86, "ffe794")
    elif name == "Chislet":
        m.sweep("Carving arm", 0, -.13, -.82, (.10, -.047, .012))
        m.shape("Fist", (1.07, 1.19, 1.07))
        m.shape("Curl", (1.16, 1.17, 1.12), "floor")
        m.shape("Foot", (.94, 1.06, 1.06), "floor")
        m.tint("Chip|Carving arm|Curl", "fff39d", .77, "ffe78c")
    elif name == "Buttermuse":
        m.join("Crown|Band|Bezel|Ice", (1.13, 1.1, 1.1), "floor")
        m.shape("Ruffles", (1.13, 1.19, 1.08), "floor")
        m.shape("Curl", (1.11, 1.17, 1.07))
        m.tint("Sash|Arm|Foot|Ruffles", "315599", .74, "4273b5")
        m.tint("Crown|Ruffles|Carving", "ffea85", .75, "f7de7b")
    elif name in {"Cinderfin", "Brinebraze"}:
        m.shape("Paddle", (1.23, 1.16, 1.12), "floor")
        m.shape("Salt brow", (1.09, 1.17, 1.06))
        m.shape("Fin", (1.06, 1.17, 1.1), "top")
        if name == "Cinderfin":
            m.sweep("*", 2, -.25, -.94, (0., .061, .049))
            m.tint("Body|Fin|Snout|Paddle", "ff6b31", .86, "ff945a")
            m.tint("Lobe", "462032", .74, "5a3942")
        else:
            m.sweep("*", 2, -.25, -.91, (0., .053, .076))
            m.shape("Smoke", (1.03, 1.09, 1.07), "floor")
            m.tint("Body|Fin|Snout|Paddle", "a75424", .92, "de9452")
    elif name == "Lutebrisk":
        m.pair("Butter|Fin", (1.09, 1.1, 1.14))
        m.shape("Whisker", (1.22, 1.23, 1.29))
        m.join("Tail|Ray", (1.03, .94, 1.09))
        m.tint("Butter|Tail|Fin", "fff599", .8, "efde63")
        m.tint("Cod|Face|Tail", "62a9df", .72, "72b6de")
    else:
        hockey(m)


def hockey(m):
    m.shape("Ice slit", (1.05, 1.09, 1.05))
    if m.name == "Pucklet":
        m.shape("Wing", (.89, .84, .95))
        m.sweep("Shoe", 1, .36, .02, (0., 0., .15))
        m.join("Rubber|Wing|Bevel|Cold edge|Ice slit", 1., move=(0., .058, 0.))
        m.tint("Rubber|Wing|Shoe", "72c4ff", .71, "84c6ef")
        return
    m.pair("Boot|Steel|Heel|Toe", (1.09, 1.09, 1.14), "floor")
    m.shape("Spine", (1.09, 1.12, 1.08))
    if m.name == "Skatuff":
        m.shape("Crest", (.97, .81, .94), "floor")
        m.pair("Gauntlet|Cut", (.92, .91, .93))
        m.tint("Mask|Crest|Spine", "e4faff", .71, "bcecff")
    else:
        m.join("Catcher|Pocket|Lace|Finger|Thumb", (1.13, 1.14, 1.13))
        m.join("Blocker|Echo|Reflector", (1.10, 1.04, 1.08), "floor")
        m.tint("Mask|Cap|Blocker|Catcher", "84ceff", .79, "6bbdf7")
        m.tint("Rubber|Spine|Leg", "123875", .83, "314a8c")
