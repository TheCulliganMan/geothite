"""Agate bands, wool, striped owls, fishing tackle and pike."""

VIEWS = {
    "Agatot": (23, 7, -151, 8),
    "Bandrake": (43, 8, -139, 19),
    "Fortigard": (9, 8, -168, 10),
    "Mitwist": (18, 8, -152, 8),
    "Mispair": (7, 8, -162, 9),
    "Shawlter": (7, 6, -166, 8),
    "Crookit": (41, 14, -139, 12),
    "Crookveil": (53, 8, -126, 9),
    "Owletch": (10, 8, -102, 11),
    "Hollowl": (10, 9, -103, 11),
    "Gloamowl": (13, 15, -101, 17),
    "Leechimp": (35, 8, -118, 11),
    "Leechurge": (42, 9, -121, 12),
    "Jiglet": (57, 15, -128, 14),
    "Trollure": (50, 15, -132, 17),
    "Crappeller": (46, 14, -130, 17),
    "Pikeling": (71, 9, -108, 11),
    "Pikeman": (73, 7, -104, 10),
}


def carve(m):
    name = m.name
    if name == "Agatot":
        # The little stone feet and mitten hands are smaller than the cap.
        m.join("Tumbled stone", (.96, .90, .95), "floor", where=lambda c: c[1] < .2)
        m.join("Tumbled stone", (.89, .91, .94), "floor", where=lambda c: c[1] > .75)
        m.tint("Agate", "ff8230", .92, "df562c", .44)
    elif name == "Bandrake":
        m.pair("Pad|Toe", (1.11, 1.13, 1.11), "floor")
        m.shape("Tumbled stone", (1.06, 1.08, 1.05), "floor")
        m.tint("Agate|Snout", "e13959", .86, "b33247", .45)
        m.tint("Tumbled stone", "155578", .72, "31566f")
    elif name == "Fortigard":
        # A blue geode occupies the center of the reverse plate. Keep its
        # satellite crystals distinct from the stones in the shoulder guard.
        m.join("Tumbled stone", (1.09, 1.05, 1.12), where=lambda c: c[2] < -.11)
        m.join("Tumbled stone", (1.20, 1.15, 1.07),
               where=lambda c: c[2] > .15 and abs(c[0]) < .12)
        m.shape("Vambrace", (1.06, 1.10, 1.08))
        m.tint("Carapace|Vambrace", "ff552c", .88, "ba342a")
        m.tint("Tumbled stone", "133866", .81, "275584")
    elif name in {"Mitwist", "Mispair", "Shawlter"}:
        m.shape("Stitch", (1.25, 1.24, 1.25))
        m.shape("Turnback", (1.07, 1.08, 1.06), "floor")
        if name == "Mitwist":
            m.shape("Thumb", (1.09, .86, 1.1))
            m.tint("Hand|Thumb|Turnback", "ffe794", .76, "f4e09b")
        elif name == "Mispair":
            m.shape("Thumb", (1.15, .92, 1.09))
            m.tint("Hand|Thumb|Turnback", "4699d7", .77, "5ea3ca")
        else:
            m.shape("Pom pom", 1.23, "top")
            m.shape("Thumb", (1.14, 1.08, 1.10))
            m.sweep("Knit|Hem stitch|Selvedge", 1, .49, .14, (0., .041, .025))
            m.tint("Knit|Hem stitch|Hand|Turnback", "ffcf41", .71, "ffcb59")
    elif name in {"Crookit", "Crookveil"}:
        m.shape("Peak", (1.11, 1.21, 1.1), "floor")
        m.shape("Pastern", (1.12, 1.11, 1.11), "floor")
        m.shape("False shoot", (.94, .87, .94), "floor")
        if name == "Crookit":
            m.pair("Ear|Arch", (.87, .9, .9), "floor")
            m.tint("Marten|Crooked spine|Stem", "b66c37", .73, "d68a3f")
        else:
            m.sweep("False limb", 2, .18, .78, (0., -.082, .046))
            m.tint("Peak|Crooked spine|False limb|Marten", "301e4b", .69, "755788", .47)
    elif name in {"Owletch", "Hollowl", "Gloamowl"}:
        owl(m)
    elif name in {"Leechimp", "Leechurge"}:
        m.join("Cup", (1.17, 1.14, 1.05), where=lambda c: c[1] > .62)
        m.shape("Arm", (1.14, 1.09, 1.09))
        if name == "Leechimp":
            m.shape("Pump", (1.11, 1.03, 1.12), "floor")
            m.tint("Brow|Pump|Cup", "69bcaa", .89, "84c6b5")
        else:
            m.shape("Curl", (1.08, 1.11, 1.08), "floor")
            m.tint("Pump|Cup|Arm", "594596", .77, "796abc")
    elif name in {"Jiglet", "Trollure", "Crappeller"}:
        tackle(m)
    else:
        m.shape("Lateral fleck", (1.17, 1.25, 1.18))
        m.shape("Caudal fork", (1.07, 1.12, 1.04))
        m.shape("Pectoral", (1.08, 1.15, 1.11), "top")
        if name == "Pikeling":
            m.shape("Dorsal", (1., .88, 1.08), "floor")
            m.tint("Rostrum and trunk|Lateral fleck", "55e318", .88, "83f137")
            m.tint("Caudal fork|Dorsal|Pectoral", "005835", .77, "0b744d")
        else:
            m.shape("Gill gasket|Gill plate|Operculum|Gill vent", (1.06, 1.12, 1.09))
            m.sweep("Rostrum and trunk|Naris|Jawline", 2, .48, .82, (0., -.019, .07))
            m.tint("Rostrum and trunk|Caudal fork|Dorsal", "ffcb11", .83, "ffbd17")


def owl(m):
    m.pair("Ball|Knuckle|Talon", (1.17, 1.15, 1.12), "floor")
    head = "Crown|Ruff|Disc|Eye|Upper lid|Brow*|Beak"
    if m.name == "Owletch":
        m.turn(head, (0., .70, .06), yaw=-22)
        m.pair("Coverts|Remex", (.91, .93, .97), "top")
        m.tint("Crown|Fledgling|Coverts", "b35cff", .72, "ce73ff")
    elif m.name == "Hollowl":
        m.turn(head, (0., .75, .09), yaw=-23)
        m.pair("Coverts|Remex", (.92, 1.08, 1.06), "top")
        m.shape("Brow", (1.08, 1.05, 1.02))
        m.tint("Crown|Coverts|Remex", "9c43ec", .82, "b55af7")
    else:
        m.turn(head, (0., .41, .22), yaw=-22, pitch=-8)
        # Dip the wing tips around the striped crown in the battle drawing.
        wing = "Mantle|Broken flight|Branch"
        for side in (-1, 1):
            m.sweep(wing, 0, side * .23, side * 1.03, (0., -.146, .05))
        m.shape("Branch", (1.12, 1.19, 1.1), "top")
        m.tint("Mantle|Crown|Branch", "7827ce", .80, "9c4aef")


def tackle(m):
    m.shape("Line eye", (1.22, 1.19, 1.23), "floor")
    m.pair("Pin|Pivot", (1.15, 1.13, 1.14))
    if m.name == "Jiglet":
        m.shape("Spinner", (1.04, 1.17, 1.08), "top")
        m.tint("Lure|Spinner", "ffba34", .83, "efad42")
    elif m.name == "Trollure":
        m.shape("Spinner", (1.13, 1.11, 1.12))
        m.tint("Lure|Spinner", "ed6b1d", .82, "e78c42")
    else:
        m.shape("Spinner", (1.18, 1.09, 1.11))
        m.sweep("Arm|Line eye", 1, .70, .91, (-.052, .048, .052))
        m.join("Spinner", 1., move=(-.052, .048, .052), where=lambda c: c[1] > .60)
        m.sweep("Hook", 1, .38, .61, (0., -.038, -.098))
        m.tint("Lure|Spinner", "ffcc4c", .86, "f7bd52")
    m.tint("Hook|Barrel", "123b59", .86, "465e75")
