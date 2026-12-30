"""Skinks, the runestone, peat fires, moose and the Iron Range."""

import numpy as np

from .form import pigment


VIEWS = {
    "Rekink": (53, 22, -103, 5),
    "Revertail": (61, 20, -107, 6),
    "Kensigard": (16, 7, -155, 10),
    "Emberm": (41, 16, -147, 21),
    "Smoulden": (27, 18, -153, 26),
    "Cinderfen": (28, 15, -152, 14),
    "Wadebud": (54, 12, -132, 14),
    "Rakehorn": (50, 11, -132, 16),
    "Marshrack": (39, 12, -138, 15),
    "Cindore": (22, 8, -172, 12),
    "Pelletor": (18, 8, -166, 12),
    "Mesablast": (17, 10, -164, 12),
    "Cartick": (48, 16, -142, 14),
    "Haulgeist": (26, 17, -154, 14),
    "Canalarm": (34, 9, -141, 10),
}


def carve(m):
    name = m.name
    if name == "Rekink":
        m.sweep("Brush", 1, .34, .95, (.21, .063, .038))
        m.shape("Brush", (1.01, .97, .97), "floor")
        m.shape("Pad|Toe", (.94, 1.16, .97), "floor")
        m.tint("Brush", "007c54", .93, "92da54")
        m.tint("Skink|Pad|Toe", "ffde31", .85, "ffc621")
    elif name == "Revertail":
        decoy = "Decoy|Eyespot|Gleam"
        m.join(decoy, (1.08, .83, 1.09), (-.13, .62, -.57))
        m.sweep("Tail|" + decoy, 1, .41, .76, (-.063, -.062, -.026))
        m.shape("Crest", (1.15, .93, 1.09), "floor")
        m.tint("Skink|Limb|Tail|Decoy|Crest", "00a98a", .71, "04747f")
        m.tint("Skink|Limb|Tail|Decoy|Crest", "8bff43", .94, "94f742")
    elif name == "Kensigard":
        # The shields hang outside the tablet. Keep their facets and chips
        # attached when bringing the axe-like edges out from the torso.
        shield = "Escutcheon|Pale|Chip|Shield ridge|Shield cut"
        m.pair(shield, (.92, 1.06, .83), move=(.043, -.05, -.021))
        m.shape("Brace", (1.14, 1.09, .98))
        m.shape("Foot", (.93, 1.14, .94), "floor")
        m.shape("Glyph|Shale", (1.09, 1.19, 1.04))
        m.tint("Granite|Foot|Brow|Pale", "d4b684", .78, "c6ad84")
    elif name in {"Emberm", "Smoulden", "Cinderfen"}:
        peat_fire(m)
    elif name in {"Wadebud", "Rakehorn", "Marshrack"}:
        moose(m)
    elif name == "Cindore":
        cindore(m)
    elif name == "Pelletor":
        m.shape("Vent|Fumes", (1.13, 1.49, 1.10))
        m.join("Door|Soot|Glow", (1.13, 1.07, 1.14))
        m.shape("Band", (1.18, 1.12, 1.22))
        m.join("Ore", (.96, 1.12, 1.14), "floor", where=lambda c: c[1] < .15)
        m.sweep("*", 1, .11, .36, (0., .073, 0.))
        m.tint("Ore|Upper arm", "462820", .76, "70473d")
    elif name == "Mesablast":
        m.join("Ore", (1.13, 1.07, 1.14), "floor", where=lambda c: c[1] > .74)
        m.join("Ore", (1.08, 1.15, 1.16), "top", where=lambda c: abs(c[0]) > .40 and c[1] < .5)
        m.shape("Grille|Slit", (1.11, 1.12, 1.15))
        m.shape("Bar", (1.14, .89, 1.16))
        m.tint("Fire", "fd2911", .77)
        m.tint("Ore|Arch|Bar|Toe|Pad", "0a427c", .9, "285688")
    elif name == "Cartick":
        m.join("Stack|Breath", (.94, .91, 1.04), "floor")
        m.shape("Slag", (1.03, 1.12, 1.05), "floor")
        m.shape("Wheel|Hub|Pin", (1.09, 1.08, 1.11))
        m.shape("Bolt|Lug", 1.23)
        m.tint("Breath|Drip|Stack|Car", "94db5f", .81, "9cc673")
    elif name == "Haulgeist":
        m.join("Breath", (1.13, .84, 1.13), "floor")
        m.pair("Hook|Cuff", (1.13, 1.14, 1.08), "top")
        m.shape("Wisp", (1.04, 1.13, 1.09), "top")
        m.shape("Drip|Bolt", (1.2, 1.15, 1.17), "top")
        m.tint("Car|Box|Hook|Breath|Arm|Wisp", "18384d", .82, "395265")
    else:
        m.pair("Sac|Glint", (.87, .94, .93))
        m.join("Housing|Rim|Dial|Division|Needle|Pivot", (1.13, 1.14, 1.02))
        m.shape("Needle", (1.29, 1.14, 1.23))
        m.shape("Crest", (.79, .95, .89), "floor")
        m.sweep("Bolt", 2, -.19, -.63, (.076, -.039, -.146))
        m.sweep("Pinion|Mantle", 1, .45, .18, (0., -.054, -.024))
        m.tint("Body|Mantle|Pinion|Head|Sac|Bolt", "ffdf35", .82, "f9d53b")


def peat_fire(m):
    if m.name == "Emberm":
        m.join("*", (1.04, .79, 1.08), "floor")
        m.shape("Pipe", (.79, .81, .86), "floor")
        m.shape("Digit|Toe pad", (.92, 1.23, .93), "floor")
        m.tint("Peat|Pipe|Soul", "ff7b1e", .94, "f79442")
        m.tint("Peat|Pipe", "762e34", .93, "633139")
    elif m.name == "Smoulden":
        m.join("Pipe", (.97, 1.24, 1.04), "floor")
        m.shape("Foot|Digit|Toe pad", (1.14, 1.27, 1.18), "floor")
        m.tint("Peat|Pipe|Soul|Foot", "ea6f35", .81, "e78452")
        m.tint("Peat|Pipe", "3f175c", .76, "522963")
    else:
        m.join("Fire", (1.18, .92, 1.13), "floor")
        m.shape("Coal", (1.23, 1.17, 1.15))
        m.shape("Point", (1.17, 1.15, 1.14), "top")
        m.shape("Wisp", (1.14, 1.04, 1.11), "top")
        m.tint("Peat|Wisp|Charred arm|Coal", "512372", .79, "5a397b")


def moose(m):
    m.join("Snout|Nostril", (.92, .93, 1.13), "top")
    m.shape("Leaf", (1.04, 1.13, 1.07), "top")
    if m.name == "Wadebud":
        m.pair("Shoot|Bud", (.82, .87, .88), "floor")
        m.shape("Flag", (1.05, 1.09, 1.07))
        m.tint("Head|Limb|Back|Withers|Snout", "e0c889", .87, "d6bd84")
        return

    # Hoof and rack both have tines. Only the upper set fans out.
    growth = (1.06, .79, .98) if m.name == "Rakehorn" else (1.07, .84, 1.04)
    m.join("Palm|Tine", growth, "floor", where=lambda c: c[1] > .6)
    m.join("Pad|Tine", (.96, 1.12, .98), "floor", where=lambda c: c[1] < .15)
    m.shape("Rake root", (1.11, 1.03, 1.12))
    if m.name == "Rakehorn":
        m.tint("Palm|Tine|Leaf|Withers|Back", "79de43", .87, "94ce63")
        m.tint("Back|Head|Limb|Snout", "146278", .8, "297384")
    else:
        m.shape("Bell", (1.24, 1.17, 1.13), "top")
        m.tint("Head|Back|Limb|Withers", "a2db4c", .87, "adce6b")
        m.tint("Palm|Tine|Snout|Limb", "09577d", .84, "245f84")


def cindore(m):
    m.shape("Flare", (1.18, .87, 1.13), "floor")
    m.join("Ore", (.93, 1.39, 1.06), "floor", move=(0., 0., .038),
           where=lambda c: c[1] < .15)
    m.join("Ore", (1.07, .86, .94), "top", move=(0., .02, .038),
           where=lambda c: abs(c[0]) > .44)
    m.join("*", (1., 1., 1.), move=(0., .125, 0.), where=lambda c: c[1] > .15)
    # The editable source now carries mineral cleavage on the actual plates.
    # Keep its gray charcoal planes and preserve the existing hot markings.
    m.tint("Ore", "403940", .22, "493f47")
    # The seam of lava on the rear sprite crosses several separate rocks.
    # Paint in body space so the edges agree at their boundaries.
    ids = m.indices("Ore")
    x, y, z = m.p[ids].T
    y = y - .125
    seam = np.interp(y, [.09, .18, .27, .35, .46, .55, .69, .83],
                     [-.035, .050, -.043, .020, -.044, .040, -.025, .008])
    across = np.abs(x - seam)
    back = (z < -.095) & (y > .08)
    # Narrow, stepped fault: blackened walls, orange molten core and a
    # selective hotter central filament (not a painted broad red stripe).
    m.c[ids[back & (across < .080)]] = pigment("6a281b")
    m.c[ids[back & (across < .052)]] = pigment("ff6814")
    m.c[ids[back & (across < .023) & (y > .47)]] = pigment("ffac38")
