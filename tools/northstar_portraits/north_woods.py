"""Muskie, freighters, burbot, loons, axes, alpine flowers and trail dogs."""

VIEWS = {
    "Musketunge": (69, 10, -106, 11),
    "Tugget": (23, 7, -122, 10),
    "Lakernaut": (28, 7, -138, 16),
    "Keypout": (66, 9, -122, 16),
    "Latchusk": (75, 9, -111, 11),
    "Loobit": (44, 6, -116, 13),
    "Yodeloon": (51, 10, -119, 13),
    "Reverloon": (32, 5, -127, 12),
    "Hatchit": (30, 9, -152, 12),
    "Doublehex": (20, 11, -147, 13),
    "Pasquib": (23, 7, -162, 8),
    "Thawbonnet": (27, 8, -153, 9),
    "Vernacape": (15, 13, -161, 10),
    "Bitterry": (14, 15, -158, 10),
    "Trailpup": (44, 14, -115, 11),
    "Pathfang": (48, 15, -119, 12),
    "Waywolf": (54, 18, -121, 14),
}


def carve(m):
    name = m.name
    if name == "Musketunge":
        cover = "Gill gasket|Pressure chamber|Operculum|Inner coil|Intake|Tide line"
        m.pair(cover, (1.03, 1.04, 1.08))
        m.shape("Muskie bar", (1.18, 1.24, 1.1))
        m.shape("Pectoral", (1.12, 1.26, 1.10), "top")
        m.sweep("*", 2, -.07, -.65, (0., -.052, .066))
        m.tint(cover, "b3c4cb", .15, "a4bdcd")
    elif name == "Tugget":
        m.pair("Pad|Toe", (.86, 1.04, .96), "floor")
        m.pair("Mitten|Knuckle", (.98, 1.10, 1.17))
        m.sweep("Sleeve|Mitten|Knuckle", 1, .27, .49, (0., -.057, .030))
        m.join("Smokestack|Steam", (.94, .84, .94), (0., .70, -.02))
        m.shape("Hull", (1.08, 1.05, 1.04))
        m.tint("Pad|Toe|Furnace|Prow|Knuckle|Mitten", "ff7609", .9, "ef8c31")
    elif name == "Lakernaut":
        m.pair("Bucket|Ore|Ore core", (1.11, 1.17, 1.12), "floor")
        m.join("Visor|Smokestack|Steam", (1.01, .89, 1.02), "floor")
        m.sweep("Steam", 2, .08, -.22, (.067, -.038, -.117))
        m.sweep("Stern", 2, -.13, -.43, (0., .065, -.096))
        m.tint("Hull|Visor|Shoulder|Bucket|Stern", "1c4979", .86, "31527b")
        m.tint("*", "ff8206", .83, "ff9c39")
    elif name in {"Keypout", "Latchusk"}:
        # Keep the key visible below the chin even when the tail curls up.
        m.join("Bow|Tooth", (1.12, 1.16, 1.21), "top")
        m.shape("Pectoral fin", (1.06, 1.21, 1.14), "top")
        if name == "Keypout":
            m.join("*", (.93, .83, 1.04))
            m.shape("Ray", (1.12, .84, 1.05))
            m.shape("Tail", (1.11, 1.23, .79))
            m.tint("Burbot|Ray|Tail", "343c66", .83, "42527b")
        else:
            m.sweep("Burbot|Ray", 2, -.29, -.75, (0., .094, .037))
            m.shape("Ray", (1.14, 1.09, 1.06))
            m.tint("Burbot|Ray|Pectoral fin", "267568", .84, "31635a")
    elif name in {"Loobit", "Yodeloon", "Reverloon"}:
        loon(m)
    elif name == "Hatchit":
        m.shape("Helve", (1.13, 1.03, 1.18), "floor")
        m.join("Crescent|Eye|Upper lid|Brow", (.95, .93, 1.31), (.02, .72, -.05))
        m.pair("Hand|Digit", (1.14, .85, 1.17), "top")
        m.tint("Helve|Root|Branch", "815f40", .78, "5a4a39")
    elif name == "Doublehex":
        m.join("Crescent|Eye|Upper lid|Brow", (1.06, .93, 1.18), (0., .76, -.04))
        m.shape("Helve", (1.12, 1., 1.11))
        m.shape("Curl", (1.28, 1.21, 1.15), "floor")
        m.sweep("Smoke|Hand|Digit", 1, .4, .17, (0., .028, .042))
        m.tint("Smoke|Digit|Hand|Curl", "a4dfff", .78, "8cbdce")
        m.tint("Helve|Root|Toe", "5840a7", .87, "201635")
    elif name == "Pasquib":
        m.join("Bloom", (.9, .86, .96), "floor")
        m.pair("Calyx", (.89, 1.09, 1.), move=(-.041, .011, .018))
        # Wrap the lower petals around the bud so their edges meet in back.
        for side in (-1, 1):
            m.sweep("Calyx", 2, .06, -.18, (-.141 * side, .014, -.165),
                    where=lambda c: c[0] * side > 0.)
        m.join("Sprout", (1.12, 1.25, 1.07), "top")
        m.shape("Spirit", (1.16, .93, 1.08))
    elif name == "Thawbonnet":
        m.sweep("Hood", 1, .71, 1., (-.061, -.05, .014))
        m.join("Night|Spirit", (1.13, 1.03, 1.07), "top")
        m.pair("Mitten|Curl", (.82, 1.13, .89), "top")
        m.shape("Stem", (.86, 1.08, .88), "top")
        m.tint("Hood|Stem", "bc88fb", .86, "bd94e7")
    elif name == "Vernacape":
        m.join("Bloom|Calyx|Night|Spirit", (1.11, .99, 1.07), (.11, .58, .10))
        m.shape("Crystal", (1.26, 1.18, 1.09))
        m.sweep("Folded train|Cape", 1, .47, .03, (0., -.067, .053))
        m.tint("Bloom|Cape|Folded train|Calyx", "815eeb", .83, "a584ef")
    elif name == "Bitterry":
        m.join("Fruit|Calyx|Point", (.97, 1.11, 1.), "floor")
        m.shape("Point", (1.32, 1.38, 1.23), "floor")
        m.pair("Leaf|Brow", (.91, 1.14, 1.), "top")
        m.shape("Foot", (1.15, 1.21, 1.14), "floor")
        m.tint("Fruit", "ff32ac", .84, "ff4abd")
        m.tint("Leaf|Brow|Cowl", "00882e", .78, "288344")
    else:
        trail_dog(m)


def loon(m):
    web = "Foot|Digit|Toe pad|Webbing"
    m.tint("Bill", "101833", .68)
    if m.name == "Loobit":
        m.join("Call|Breath", (1.02, 1.04, 1.03), "top")
        m.shape("Bill", (.87, .73, .73), (0., .78, .37))
        m.sweep("Loon|Mantle|Flight|Tail", 2, -.16, -.71, (0., -.086, .186))
        m.join(web + "|Breeches|Ankle", (.85, 1., .8), (0., 0., .15))
        m.pair(web, (1.03, .87, 1.02), "floor")
        m.tint("Hood|Loon|Mantle|Flight", "265475", .86, "315273")
    elif m.name == "Yodeloon":
        m.shape("Bill", (1., .82, 1.12), (0., .87, .32))
        m.pair("Mantle|Flight", (1.08, 1.21, 1.03), "top")
        m.sweep("Wisp", 1, .38, .74, (0., -.142, -.052))
        m.shape("Call", (.97, 1.15, 1.07), "top")
        m.tint("Call", "f5fcff", .78, "6bb5d6")
        m.tint("Mantle|Flight", "3f49a5", .88, "1d2a58")
    else:
        # Lift the outer primaries separately from the spiral on the throat.
        for side in (-1, 1):
            m.sweep("Remex|Lift|Resonance", 0, .25 * side, .66 * side, (0., .101, .015))
        m.pair(web, (1.18, 1.08, 1.17), "floor")
        m.shape("Bill", (1., .87, 1.24), (-.01, .88, .54))
        m.turn("Hood|Eye ring|Seed eye|Lustre|Point light|Iris|Bill",
               (-.01, .87, .43), yaw=-17)
        m.shape("Call", (1.02, 1.16, 1.09), "top")
        m.tint("Remex|Resonance|Lift|Wave", "4553b8", .80, "423184")
        m.tint("Call", "fcfdff", .61, "669cee")
        m.tint("Call", "74bbff", .91, "423184")


def trail_dog(m):
    m.pair("Pad|Toe", (.93, .93, .95), "floor")
    if m.name == "Trailpup":
        m.pair("Ear|Ear fluff", (.86, .78, .9), "floor")
        m.shape("Brush", (1.11, 1.12, 1.09), "floor")
        m.shape("Whisker", (.84, .76, .84))
        m.tint("Head|Saddle|Ear|Shank|Hock", "5333d7", .81, "6b29b5")
    elif m.name == "Pathfang":
        m.pair("Ear|Ear fluff", (1.17, 1.06, 1.04), "floor")
        m.shape("Hackle|Frost guard", (1.06, 1.19, 1.17), "floor")
        m.sweep("Brush|Tuft", 2, -.48, -.9, (.021, -.053, -.076))
        m.tint("Saddle|Shank|Hackle|Frost guard", "27e1fb", .9, "4ad6f7")
    else:
        m.shape("Frost guard|Hackle", (1.11, 1.23, 1.14), "floor")
        m.sweep("Brush|Tuft", 2, -.59, -1.1, (0., -.098, .041))
        m.sweep("*", 2, .49, 1.04, (0., -.078, -.025))
        m.tint("Head|Winter brow|Hackle|Ruff", "48c8fd", .77, "5a21c6")
