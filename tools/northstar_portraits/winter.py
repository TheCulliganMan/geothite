"""Snow fencing, the aurora, winter coats, dragonflies and plows."""

VIEWS = {
    "Fencicle": (69, 7, -132, 14),
    "Rimeguard": (72, 9, -125, 19),
    "Sparkveil": (11, 5, -172, 6),
    "Aurorill": (22, 7, -158, 7),
    "Polarisma": (16, 7, -167, 6),
    "Flurrit": (52, 11, -152, 12),
    "Hareskift": (55, 11, -115, 20),
    "Skimnymph": (55, 23, -102, 13),
    "Rimefoil": (31, 27, -113, 18),
    "Scraplow": (43, 11, -132, 19),
    "Plowzer": (34, 16, -127, 20),
}


def carve(m):
    name = m.name
    if name in {"Fencicle", "Rimeguard"}:
        m.shape("Stake", (1.12, 1.17, 1.07), "floor")
        m.shape("Snow cap", (1.14, 1.13, 1.05), "floor", (0., .064, 0.))
        m.tint("Stake|Strut|Windbreak|Crosspiece", "87cbff", .83, "a5d6f7")
        m.tint("Stake|Strut|Windbreak", "143865", .85, "42638c")
        if name == "Fencicle":
            m.sweep("Muzzle|Eye|Upper lid|Snow brow|Nostril", 2, .36, .91, (0., -.118, .06))
            m.shape("Windbreak|Drift", (.98, .89, .98))
            m.shape("Paw|Toe", (.93, 1.07, .95), "floor")
        else:
            m.sweep("Muzzle|Eye|Upper lid|Snow brow|Nostril", 2, .36, .79, (0., -.056, .054))
            m.sweep("Windbreak|Drift|Stake|Snow cap", 1, .45, .95, (0., .049, 0.))
            m.shape("Strut", (1.04, 1., 1.05), "floor")
    elif name in {"Sparkveil", "Aurorill", "Polarisma"}:
        aurora(m)
    elif name in {"Flurrit", "Hareskift"}:
        m.pair("Cheek", (.86, .84, .87))
        m.shape("Toe", (.92, .91, .87), "floor")
        if name == "Flurrit":
            m.shape("Cotton", (.83, .87, .86), "floor")
            m.sweep("Pennant", 1, .51, .88, (.014, .066, -.126))
            m.sweep("Pennant", 1, .5, .8, (-.011, .08, .095), where=lambda c: c[0] < 0.)
            m.sweep("Mask|Eye|Upper lid|Nose|Smile|Cheek|Crown", 2, .27, .48, (0., -.047, .053))
            m.tint("Forelimb|Pad|Toe|Hindquarters", "ff9fce", .61, "ffe6f5")
            m.tint("Pennant|Hock", "442ebd", .87, "4a4ace")
        else:
            m.shape("Cotton", (.92, .92, .96), "floor")
            m.shape("Mantle", (1.12, 1.13, 1.12))
            m.sweep("Pennant", 1, .55, .94, (0., -.06, -.094))
            m.sweep("Mask|Eye|Upper lid|Nose|Smile|Cheek|Crown", 2, .50, .75, (0., -.017, .04))
            m.tint("Mantle|Pennant|Haunch|Pad|Toe", "68ffdf", .82, "84f7e7")
    elif name == "Skimnymph":
        m.pair("Bud", (1.15, 1.18, 1.15))
        m.shape("Blade", (.88, .86, .88), "floor")
        m.shape("Brow", (.96, .83, .91), "floor")
        m.sweep("Tergite|Rudder", 2, -.35, -1.13, (.041, .107, .065))
        m.tint("Blade|Rudder", "24d9ad", .86, "fafcff")
        m.tint("Tergite|Shield|Bud", "2034bb", .85, "294ac6")
    elif name == "Rimefoil":
        # Open a gap between the front and rear panes of each sail.
        m.sweep("Sail", 1, .29, .9, (.16, -.046, .028),
                where=lambda c: c[0] > 0. and c[2] > .20)
        m.sweep("Sail", 1, .29, .9, (-.127, .07, .033),
                where=lambda c: c[0] < 0. and c[2] < .20)
        m.sweep("Sail", 0, .12, .62, (.041, -.042, -.027), where=lambda c: c[2] < .20)
        m.shape("Blade", (.86, .82, .88), "floor")
        m.sweep("Spine|Tergite|Rudder", 2, .01, -.80, (-.108, .231, .045))
        m.tint("Sail|Shield|Tergite|Blade", "16dfff", .88, "68e8ff")
        m.tint("Thorax|Tergite|Brow|Shield", "352ea5", .71, "5239ce")
    elif name == "Scraplow":
        m.join("Bridge|Swept blade|Center ridge|Ice point", (1.19, 1., 1.11), (.05, .58, .29))
        m.sweep("Bridge|Swept blade|Center ridge|Ice point", 2, .36, .99, (0., -.026, .056))
        m.shape("Coiled blue steel", (1.09, 1.05, 1.09))
        m.shape("Boot", (1.18, 1.19, 1.12), "floor")
        m.tint("Hind shell|Cowl|Bridge|Swept blade", "2f5083", .88, "426394")
    else:
        m.join("Split jaw|Rib|Jawbone", (1.12, 1.03, 1.18), (0., .51, .39))
        m.shape("Windpack", (1.07, 1.07, 1.09), "floor")
        m.shape("Snow grip|Side claw", (1.09, 1.15, 1.12), "floor")
        m.shape("Swept brow", (1.08, 1.14, 1.11), "floor")
        m.tint("Split jaw|Body|Ice helm|Sole|Tapered ankle", "094b93", .88, "2963ad")
        m.tint("Windpack|Ice helm|Swept brow", "d7f9ff", .89, "ade7ff")


def aurora(m):
    face = "Polestar|Starlit eye|Indigo|Star|Light"
    m.pair("Starlit eye|Indigo|Star|Light", (.85, .9, .91))
    if m.name == "Sparkveil":
        m.join(face, (.86, .85, .97), "floor", (0., .112, .008))
        m.sweep("Curtain", 1, .43, .06, (0., .03, .041))
        for side in (-1, 1):
            m.sweep("Curtain", 0, .22 * side, .65 * side, (-.065 * side, -.059, 0.))
        m.tint("Polestar|Curtain", "c5ff60", .84, "b5ef73")
        m.tint("Curtain", "0b6896", .91, "3173a5")
        return

    # The central streamer hangs free of the paired folds in the sprite.
    for side in (-1, 1):
        m.sweep("Curtain", 1, .63, .20, (side * .066, .015, .031),
                where=lambda c: c[0] * side > .1)
    if m.name == "Aurorill":
        m.join(face, (.83, .82, .95), (0., .67, .02), (0., .061, .021))
        m.sweep("Curtain", 1, .58, .06, (0., -.081, .035), where=lambda c: abs(c[0]) < .1)
        m.tint("Polestar|Curtain", "4cfdab", .88, "6befbd")
        m.tint("Curtain", "422592", .85, "48216d")
    else:
        m.join(face, (1.16, 1.05, 1.03), "floor")
        m.pair("Corona", (1.16, .89, .98), "floor")
        m.sweep("Curtain", 1, .60, .19, (0., -.085, .026), where=lambda c: abs(c[0]) > .1)
        m.tint("Curtain|Polestar|Corona", "6338de", .92, "9a7afb")
        m.tint("Curtain|Polestar", "7de8ff", .84, "a5d6f7")
