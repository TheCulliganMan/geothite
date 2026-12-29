"""First partners and the granary family."""

from .form import pigment


# Camera bearings about +Y and elevations in degrees. Front and rear plates
# are composed independently, especially when a prop extends past the body.
VIEWS = {
    "Pouchid": (27, 4, -143, 8),
    "Slipperina": (38, 6, -152, 10),
    "Cyprielle": (12, 7, -163, 7),
    "Kindlit": (50, 8, -146, 13),
    "Rimepelt": (50, 8, -143, 12),
    "Borealynx": (51, 5, -143, 13),
    "Birchit": (35, 5, -166, 8),
    "Portabeau": (41, 6, -144, 7),
    "Voyagear": (19, 5, -154, 6),
    "Nibbin": (55, 6, -134, 10),
    "Cacheek": (53, 5, -129, 11),
    "Furrowbank": (55, 5, -129, 11),
}


def carve(m):
    name = m.name
    if name == "Pouchid":
        # The front is a yellow window between two curled leaves. The back
        # shows a much broader fan with a strip of gold beside the calyx.
        m.join("Arched orchid hood|Sepal base", (1.11, .94, 1.03), "top")
        m.pair("Shield leaf|Leaf glimmer", (1.04, .97, 1.04), move=(.014, 0., -.012))
        m.shape("Leaf glimmer", (1.36, 1.17, 1.12))
        m.pair("Overlapping calyx|Fold below hood", (1.03, .98, .94), "floor")
        m.pair("Seed eye|Catchlight", (1.13, 1.14, 1.05))
        m.tint("Leaf glimmer", "fffffa", .83)
        m.tint("Shield leaf|Overlapping calyx", "197433", .46, "32873c")
        m.tint("Shield leaf|Overlapping calyx", "3f9946", .91, "96c646", .40)
        # A diagonal sliver of dew continues on the far side of each leaf.
        ids = m.indices("Shield leaf")
        x, y, z = m.p[ids].T
        glimmer = (abs(x) > .34) & (abs(y - .42 + .75 * z) < .029) & (abs(z) < .14)
        m.c[ids[glimmer]] = pigment("f5fff2")
    elif name == "Slipperina":
        m.shape("Pouch", (1.12, 1.19, 1.05), "floor")
        m.shape("Dancing stem|Lifted root", (1.09, 1., 1.12))
        m.shape("Dancing wing", (.98, 1.08, 1.07), "top")
        m.shape("Canopy", (.97, 1.14, 1.08), "top")
        m.sweep("Canopy", 2, .03, .15, (.005, .031, .002))
        m.tint("Canopy|Slipper column", "c48aee", .47, "9855cc", .51)
        m.tint("Dancing stem|Leaf collar|Lifted root", "00585e", .57)
    elif name == "Cyprielle":
        m.pair("Pouch|Heel sepal", (1.44, 1.41, 1.13), "floor")
        m.shape("Fiddlehead", (1.08, 1.1, 1.14))
        m.join("Bud|Eye|Upper lid", (1.04, 1.09, 1.06))
        m.shape("Lip petal", (1.12, 1.19, 1.08))
        m.shape("Dorsal banner", (1.07, 1.1, 1.05), "top")
        m.tint("Pouch|Ballet petal|Lip petal", "ff6bbd", .88, "f470bc", .55)
        m.tint("Fiddlehead|Dancing root|Bud", "0d5534", .82, "31754c")
    elif name in {"Kindlit", "Rimepelt", "Borealynx"}:
        lynx(m)
    elif name in {"Birchit", "Portabeau", "Voyagear"}:
        voyageur(m)
    elif name == "Nibbin":
        m.shape("Granary cheek", (.90, .95, .94))
        m.pair("Rim|Ginger rim|Inner ear", (.79, 1.12, .94), "top")
        m.sweep("Countercurl", 1, .19, .76, (.034, -.025, -.055))
        m.tint("Collector|Countercurl|Head", "915022", .66, "67361c")
    else:
        m.shape("Granary cheek", (1.08, 1.13, 1.07))
        m.shape("Ivory spade", (1.07, .95, 1.17), "floor")
        m.pair("Rim|Ginger rim|Inner ear", (.90, 1.13, 1.), "top")
        if name == "Cacheek":
            m.shape("Coffer", (1.04, 1.09, .98), "floor")
            m.tint("Coffer", "262333", .53, "393842")
        else:
            m.shape("Coffer", (1.08, 1.06, 1.02), "floor")
            m.shape("Hooked tail", (1.21, .96, 1.08), "floor")
            m.tint("Coffer", "513023", .12, "67422c")
            m.tint("Hooked tail", "513023", .50, "67422c")


def lynx(m):
    # Keep the flame root inside each pinna and the toe pads on the ground.
    if m.name == "Kindlit":
        m.shape("Bobtail", (1.19, 1.15, 1.13), "floor")
        m.pair("Pinna|Ear flame", (.98, 1.03, .98), "floor")
        m.shape("Three-toed snowshoe", (.96, 1.11, 1.01), "floor")
        # Short juvenile back. Keep the muzzle and eyes at full depth.
        m.sweep("*", 2, .18, -.62, (0., 0., .144))
        m.sweep("*", 1, .11, .55, (0., .048, 0.))
        m.tint("Spine|Foreleg|Hock|Cheek and bridge", "efac60", .82, "ffb355")
        m.tint("Pinna/soot rim", "241c28", .61)
        m.tint("Ear flame", "ffb049", .40)
        return
    m.shape("Breast ruff", (1.11, 1.18, 1.12), "top")
    m.sweep("Rising fire|Torch", 2, .14, -.21, (0., -.041, .07))
    m.pair("Pinna|Ear flame", (1., .92, .98), "floor")
    if m.name == "Rimepelt":
        m.shape("Three-toed snowshoe", (1.05, 1.20, 1.07), "floor")
        m.shape("Bobtail", (1.17, 1.18, 1.1), "floor")
        m.pair("Rising fire|Torch|Crest", (1.1, 1.12, 1.11), "floor")
        m.tint("Spine|Hock|Foreleg", "464a72", .83, "494b63")
        m.tint("Breast ruff|Rising fire|Torch", "ff8624", .54, "ec5419")
        m.tint("Pinna/soot rim", "141527", .68)
    else:
        m.shape("Glacial mantle", (1.15, 1.19, 1.07))
        m.shape("Overhanging rime", (1.10, 1.16, 1.14), "top")
        m.shape("Three-toed snowshoe", (1.08, 1.27, 1.06), "floor")
        m.tint("Glacial mantle|Overhanging rime", "6edaf1", .93, "3394ca", .50)
        m.tint("Breast ruff|Blazing shoulder|Throat", "ff7621", .70, "e54d1a")


def voyageur(m):
    if m.name != "Voyagear":
        # Carry the white blaze over the crown, between the ears.
        ids = m.indices("Skull")
        x, y, z = m.p[ids].T
        if m.name == "Birchit":
            blaze = (abs(x) < .082) & (y > .705 + .95 * abs(x))
        else:
            blaze = (abs(x - .015) < .072) & (y > .77 + .94 * abs(x - .015))
        m.c[ids[blaze & (z < .41)]] = pigment("fffdf7")
    if m.name == "Birchit":
        m.join("River birch|Sapwood|Lenticel", (1.15, 1.03, 1.10), "floor")
        m.sweep("River birch|Sapwood|Lenticel", 1, .14, .65, (.056, -.013, -.026))
        m.pair("Ear", (.91, .93, .96), "floor")
        m.pair("Enamel|Incisor", (1.13, 1.13, 1.04), "top")
        m.join("Blaze", (1.16, 1., 1.18))
        m.tint("Blaze", "fffef9", .80)
        return
    m.pair("Webbing|Webbed toe", (1.15, 1.08, 1.12), "floor")
    m.join("Woven field|Indigo selvage|North cross", (1.04, 1.28, 1.04))
    m.shape("North cross", (1.13, 1.19, 1.13))
    if m.name == "Portabeau":
        m.join("Canvas pack|Accordion pocket|Pocket*|Snap|Round top|Rolled seam|Roll piping|"
               "Load strap|Brass buckle|Webbing return|Strap end", (1.09, 1.04, 1.09))
        m.pair("Round arm|Palm|Short digit", (1.10, 1.07, 1.13), "top")
        # The light roll stripe goes between the two buckled straps.
        ids = m.indices("Round top")
        x, y, z = m.p[ids].T
        m.c[ids[(abs(x) < .305) & (abs(y - .607) < .036) & (z < -.14)]] = pigment("fff5e2")
        m.tint("Palm|Short digit", "315888", .96)
        m.tint("Tail|Webbing|Webbed toe", "335780", .72, "153568")
    else:
        # Widen the actual blade beyond the shoulder. Nothing on the shaft
        # through the fist moves, including during the paddle sweep.
        m.sweep("Paddle", 0, .27, .62, (.041, -.027, 0.))
        ids = m.indices("Paddle")
        x, y, _ = m.p[ids].T
        m.c[ids[(x > .28) & (abs(y - .586 - .119 * x) < .022)]] = pigment("fff6dd")
        m.join("Locked palm|Cupped digit|Gripping thumb", (1.10, 1.17, 1.17))
        m.shape("Tail", (1.12, 1.23, 1.12), "floor")
        m.join("Knit crown|Knit|Folded band", (1.04, 1.09, 1.05), "top")
        m.tint("Barrel chest|Spring haunch|Paddle arm|Knit crown", "9d3d1e", .73, "ae5030")
        m.tint("Folded band|Webbing|Webbed toe|Tail", "153674", .62, "234895")
