"""Milkweed seeds, resin lanterns, stained glass, insects and cave ledges."""

import numpy as np

from .form import pigment


VIEWS = {
    "Podlet": (30, 8, -150, 8),
    "Flossail": (18, 5, -166, 7),
    "Parafloss": (10, 5, -166, 9),
    "Pinit": (40, 7, -143, 9),
    "Pitchwick": (19, 5, -161, 7),
    "Pyropine": (25, 6, -151, 10),
    "Tesslarv": (49, 15, -138, 18),
    "Mothosaic": (26, 14, -150, 27),
    "Rustlebee": (48, 8, -147, 8),
    "Patchebee": (43, 8, -146, 8),
    "Rivetqueen": (37, 9, -146, 10),
    "Dewdant": (58, 6, -127, 11),
    "Barricant": (61, 6, -122, 12),
    "Midgebit": (58, 8, -159, 19),
    "Skeeterex": (50, 9, -149, 15),
    "Driptip": (45, 9, -113, 8),
    "Sinknook": (60, 4, -107, 1),
    "Karstalker": (55, 6, -108, 3),
}


def carve(m):
    name = m.name
    if name == "Podlet":
        m.shape("Rootlet", (1.12, 1.10, 1.13), "floor")
        m.pair("White|Seed|Seed silk", (1.12, 1.08, 1.05))
        m.tint("Split hull", "adca56", .54, "74963f")
    elif name in {"Flossail", "Parafloss"}:
        m.join("Silk sail", (1.06, .93, 1.09), "floor")
        m.shape("Spring stem", (1.16, 1., 1.16))
        if name == "Flossail":
            m.shape("Spreading leaf", (1.13, 1.10, 1.05))
            m.tint("Fuchsia ovule", "a38cdc", .68, "b7a0ef")
        else:
            m.shape("Silk sail", (1.04, 1.12, 1.03), "floor")
            m.pair("Latex arm|Milk droplet", (1.06, 1.10, 1.03), "top")
            m.tint("Fuchsia ovule", "ab66c9", .76, "da93e7")
    elif name == "Pinit":
        m.shape("Cone bract", (1.06, 1.04, 1.05))
        m.shape("Small branch", (1.16, 1.07, 1.14))
        m.join("New leaf|Dew", (.90, .72, .9), "top")
        m.shape("Sprout", (1.17, 1.02, 1.12), "floor")
        m.tint("Cone|Cone bract", "754423", .87, "a06232", .43)
        m.tint("Needle brow|Seed leaf|Small branch", "459433", .77)
    elif name in {"Pitchwick", "Pyropine"}:
        m.shape("Pine tuft", (1.10, 1.05, 1.12), "top")
        m.shape("Walking root", (1.12, 1., 1.1), "floor")
        m.tint("Lantern flame", "ff9c1b", .87, "ff850d")
        if name == "Pitchwick":
            m.shape("Molten seam", (1.14, 1.10, 1.04))
            # Uncover the far seam between the lower tufts.
            m.sweep("Molten seam", 2, -.08, -.15, (0., .025, -.017))
            m.sweep("Pine tuft", 1, .31, .10, (0., -.012, .019))
            m.pair("Lantern flame|Spark", (1.12, .97, 1.10), "floor")
            m.tint("Resin trunk|Needle collar", "00683c", .56, "134826", .44)
        else:
            m.shape("Lantern flame", (1.12, 1., 1.1), "floor")
            m.shape("Cone bract|Needle collar", (1.08, 1.06, 1.1))
            m.tint("Pine tuft|Resin trunk|Cone bract", "003635", .72, "075036")
    elif name == "Tesslarv":
        m.join("Case|Grout|River stone", (.98, 1.09, 1.04), "floor")
        m.pair("Antenna|Silk tip", (1.15, 1.14, 1.19), "floor")
        m.shape("Leg/tarsus", (1.19, 1.1, 1.18), "floor")
        m.tint("River stone", "23536c", .54, "396777")
    elif name == "Mothosaic":
        # All of the lead lines and both panes on a wing share one hinge.
        panes = "Sunlit tip|Shoulder|Hind pane|Fan|Hem|Inlay|Topaz keystone"
        m.join(panes, (1.10, .92, 1.12), (0., .39, -.10))
        m.sweep(panes, 2, -.13, -.55, (0., -.055, -.025))
        m.tint(panes, "364baa", .73, "423984")
        m.tint(panes, "161334", .60, "494695", .19)
    elif name in {"Rustlebee", "Patchebee", "Rivetqueen"}:
        bees(m)
    elif name in {"Dewdant", "Barricant"}:
        m.pair("Feeler|Nectar|Bead reflection", (1.07, 1.14, 1.04), "floor")
        m.shape("Fang", (1.11, 1.18, 1.14))
        m.shape("Tarsus|Dipped toe", (1.13, 1.10, 1.15), "floor")
        if name == "Dewdant":
            m.join("Amber|Sugar point|Dewdrop", (1.08, 1.15, 1.11), "floor")
            m.tint("Cheeks|Carapace", "652967", .53, "773d83")
        else:
            m.join("Amber|Sugar point|Dewdrop", (1.06, 1., 1.08), "floor")
            m.tint("Amber", "ffca70", .65, "ffbd61")
            m.shape("Amber spoon", (1.12, 1.15, 1.16), "floor")
    elif name == "Midgebit":
        m.sweep("Lance", 2, .3, .69, (0., -.056, .064))
        m.pair("Veined membrane|Cross vein", (1.27, 1.14, 1.08), "floor")
        m.shape("Bristle", (1.1, 1.08, 1.11), "floor")
        m.tint("Head|Lantern|Lance", "b78083", .56, "d29883")
    elif name == "Skeeterex":
        m.sweep("Lance", 2, .3, .68, (0., -.057, .087))
        m.sweep("Wing mantle|Center fold", 2, -.05, -.56, (0., -.063, -.037))
        m.pair("High collar|Pointed lapel", (.97, .91, 1.01), "floor")
        m.shape("Garnet", (1.19, 1.16, 1.06))
        m.tint("Wing mantle|High collar", "561b50", .45, "271839")
    elif name == "Driptip":
        m.shape("Planted pebble", (1.11, 1.16, 1.14), "floor")
        m.sweep("Overhang", 2, .22, .58, (0., -.035, -.029))
        m.pair("Gaze|Limestone", (1.12, 1.09, 1.10))
        m.tint("Overhang", "faf1cb", .57, "dece9c")
    else:
        # Open the slot under the roof, keeping the inlaid eyes together.
        m.pair("Gaze|Limestone/eye rim", (1.15, 1.14, 1.11))
        if name == "Sinknook":
            m.join("Roof|Ridge|Shelf|Palate", (1.04, .96, 1.03), "top")
            m.pair("Gaze|Limestone/eye rim", 1., move=(.013, -.012, .009))
            m.shape("Stalagmite", (1.21, 1.24, 1.17), "floor")
            m.sweep("Chin|Gum|Stalagmite", 2, .15, .79, (0., -.04, .026))
            m.tint("Ledge|Shelf|Roof", "e6d39f", .76, "cebd84")
        else:
            m.shape("Stalactite|Inner tooth", (1.10, 1.26, 1.14), "top")
            m.shape("Stalagmite|Molar", (1.15, 1.21, 1.14), "floor")
            m.join("Chin|Gum|Stalagmite|Molar", (1.07, 1., 1.08), "floor")
            m.shape("Hook", (1.08, 1.13, 1.13), "floor")


def bees(m):
    m.pair("Feeler|Wax bead", (1.08, 1.13, 1.06), "floor")
    m.shape("Ruff", (1.09, 1.07, 1.08))
    if m.name == "Rustlebee":
        m.shape("Honey abdomen", (1.10, 1.09, 1.05))
        m.shape("Porcelain membrane", (1.04, .88, 1.03), "floor")
        m.tint("Honey abdomen|Worker leg", "f9ba1b", .79, "ffca32")
        return
    m.pair("Outer claw|Claw pivot|Wax cap|Cutting edge", (1.14, 1.1, 1.13), "floor")
    if m.name == "Patchebee":
        m.shape("Porcelain membrane", (1., .81, 1.06), "floor")
        m.tint("Outer claw|Helmet|Worker leg|Armature", "092e45", .83, "2b5063")
        m.shape("Stud", (1.18, 1.16, 1.12))
    else:
        m.join("Porcelain membrane", (1.20, 1.04, 1.10), (0., .46, -.12))
        # Keep the four original pale porcelain membranes untouched. Only the
        # artist's existing blue vein and root markings need a little more
        # contrast to read against the membrane in the native battle camera.
        # Select exact painted pigment, not position or nearby body armour.
        wings = m.select("Porcelain membrane")
        if len(wings) != 4:
            raise ValueError("Rivetqueen requires four original membranes")
        for span in wings:
            colors = m.c[span]
            marked = np.all(np.rint(colors * 65535) == [14629, 30282, 38706], axis=1)
            if (len(colors), int(marked.sum())) not in {(769, 162), (671, 132)}:
                raise ValueError("Rivetqueen original vein pigment changed")
            colors[marked] = pigment("426d80")
        m.shape("Scute|Enamel", (1.05, 1.12, 1.08))
        m.shape("Rivet", (1.21, 1.16, 1.17))
        m.tint("Scute|Enamel|Breastplate", "ff3e1c", .8, "eb4628")
