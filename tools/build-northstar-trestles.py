"""Walking bridges on Pine Country Road, Leech Lake, the Iron Range,
the Mississippi headwaters, Voyageurs and Minnesota Valley.
One bay is one complete map column.

The four walking courses of a narrow bay double to eight on a broad bay.
Only the two outer courses on either side carry uprights or bracing.
"""
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, begin, export, ramp
from northstar_districts import District
from northstar_farmstead import brace, star
from northstar_housewares import HousePaint, Joinery

scene, parts, studio = begin("Trestles • handrails and plank beds")
c = HousePaint()
p = District(c)
lake = ramp("Iron blue", "101a28 152b3c 274559 32647b 459299 79bba9 b5d5c5", .43, .38)
spruce = ramp("Pine stain", "101e1f 17302b 224439 386554 507b59 6b9a6e 88b787", .64)
wood = ramp("Heartwood", "381f22 592e24 783c2e 914e35 af6940 c8804e e4a365 f2c784", .81)
ash = ramp("Silver ash", "402c27 593e33 835945 a07557 b78c65 cd9e73 e3b887 eacda3", .86)
iron = ramp("Ore red", "361b20 512229 822b2c a8342b c7482e e86b3e f78f55", .53, .26)
rope = ramp("Tarred cord", "382722 4d3529 70513b 9c734c c69965 e3b981 f3d091", .94)
decking = {
    "Valley":  (48, lake, ash),
    "Pine":    (48, spruce, wood),
    "Channel": (48, wood, ash),
    "Landing": (32, wood, ash),
    "Mine":    (32, iron, wood),
    "Border":  (32, lake, ash),
    "Itasca":  (32, spruce, ash),
    "Portage": (32, ash, wood),
}


def caught_snow(ice, x, y, z, w, d, h=.71):
    ice.eased((x, y, z+.32*h), (w, d, h), min(.24, .45*h), p.snow[5], n=1)


def floor(b, ice, deep, hue, grain, label, seed):
    rng = Random(seed)
    edge = deep - 12
    # Let the worn tongue show in the grooves. A deep black slot between
    # pale planks breaks into a dotted line when the view is pulled back.
    b.box(0, 0, -2.189, 32., 2*deep-.38, 4.182, grain[2])
    for i in range(8):
        x = -14 + i*4
        join = rng.choice((-11., -7., 5., 9.))
        for start, end in ((-edge, join-.05), (join+.05, edge)):
            color = rng.choice((3, 4, 4, 4, 5))
            y = (start+end)/2
            b.eased((x, y, -.612), (3.863, end-start, 1.33), .103, grain[color], n=1)
            # The wood fibres stop at the butt joints. Shorter light cuts
            # catch a little of the sky while the ends remain dark.
            for j in range(2):
                length = (end-start)*rng.uniform(.21, .52)
                b.box(x+rng.uniform(-1.57, 1.57), rng.uniform(start+length*.52, end-length*.52),
                      .048, rng.uniform(.065, .163), length, .041,
                      grain[color-1 if j == 0 else color+1], rng.uniform(-.029, .029))
        for side in (-1, 1):
            b.bore((x, side*(edge-3), -.05), (x, side*(edge-3), .126), .264, lake[1], 6)
            drift = rng.uniform(2.7, 6.42) + max(0., 3.5-side*x*.47)
            caught_snow(ice, x, side*(edge-.5*drift), .108, 4.05, drift, .46)
    for d in (-1, 1):
        # Fascia, curb, bolts along the wet face and a line of paint
        # between structural stringers and the clear walking surface.
        y = d*(deep-6.)
        b.box(0, y, -1.014, 32, 11.884, 2.173, hue[1])
        for x in (-8, 8):
            curb = p.lime[4] if label in ("Valley", "Border") else grain[3]
            b.eased((x, y, .43), (15.928, 11.532, 1.03), .137, curb, n=1)
        b.box(0, d*(deep-.281), -2.607, 32, 1.01, 5.64, hue[2])
        b.box(0, d*(deep-.12), -5.377, 32, 1.481, .764, hue[1])
        b.box(0, d*(deep-.13), -1.181, 32, 1.365, .664, hue[4])
        for x in (-12, -4, 4, 12):
            b.bore((x, d*(deep-.36), -3.172), (x, d*(deep+.45), -3.172), .406, hue[5], 6)
        b.box(0, d*(edge+.105), .39, 32, .82, 1., hue[2])
        if label in ("Mine", "Valley", "Border"):
            b.box(0, d*(edge-.941), .095, 32, .596, .072, p.wheat[5])
        caught_snow(ice, 0, y, .98, 32, 10.93, .59)


def pier(b, ice, hue, y, label):
    """One newel in the middle of a bay. The handrail meets its neighbor
    at the boundary without a second post or two superposed end plates."""
    if label in ("Channel", "Landing"):
        b.lathe((0, y, -.25), [(0., 2.672, wood[2]), (2.1, 2.625, wood[3]),
            (2.8, 2.31, wood[4]), (10.3, 2.15, wood[3]), (11.4, 2.16, lake[1]),
            (12.44, 2.28, wood[4]), (13.16, 1.997, wood[5])], 9, smooth=False)
        for z in (4.91, 9.18):
            for dz in (-.366, .224):
                b.lathe((0, y, z+dz), [(0., 2.35, rope[3]), (.27, 2.533, rope[4]),
                        (.585, 2.36, rope[4])], 10, smooth=False)
        ice.lathe((0, y, 12.66), [(0., 2.113, p.snow[4]), (.664, 2.04, p.snow[5]),
                  (1., 1.533, p.snow[6])], 9, smooth=False)
        return
    base = p.lime if label == "Valley" else hue
    b.eased((0, y, 1.499), (5.578, 5.348, 2.149), .267, base[3], n=1)
    b.eased((0, y, 6.974), (3.592, 3.63, 10.22), .206, hue[3], n=1)
    b.eased((0, y, 11.064), (4.116, 4.08, .746), .146, c.gold[4], n=1)
    b.eased((0, y, 12.264), (4.622, 4.651, 1.323), .274, hue[2], n=1)
    caught_snow(ice, 0, y, 12.92, 4.49, 4.38, .825)
    for sign in (-1, 1):
        for z in (3.11, 9.553):
            b.bore((0, y+sign*1.66, z), (0, y+sign*2.12, z), .412, c.gold[3], 6)
        if label == "Mine":
            b.box(0, y+sign*1.891, 6.323, 3.07, .274, 3.38, p.tin[1])
            b.box(0, y+sign*2.042, 6.333, 1.837, .151, 2.64, p.wheat[5])
        elif label == "Valley":
            star(b, (0, y+sign*1.98, 6.492), 1.359, c.gold)
        elif label == "Portage":
            b.box(0, y+sign*1.86, 6.25, 2.64, .27, 3.88, spruce[2])
            b.box(0, y+sign*2.03, 6.25, 1.8, .14, 1.54, p.wheat[5])


def rigging(b, ice, y):
    # Hemp guard lines sag between the wrapped pins on neighboring bays.
    for start in (-16, 0):
        for top in (4.95, 9.19):
            def end(x):
                q = abs(x) / 16.
                return (x, y, top - 2.16*q*(2-q))
            for x in range(start, start+16, 4):
                a, f = end(x), end(x+4)
                b.bore(a, f, .59, rope[4 if x%8 else 3], 7)
                if top > 6.:
                    ice.bore(Vector(a)+Vector((0, 0, .51)),
                             Vector(f)+Vector((0, 0, .51)), .31, p.snow[5], 6)
        x = start+8
        b.bore((x, y, 3.31), (x, y, 7.62), .267, rope[3], 6)


def spar(b, ice, y, hue, label):
    rail = ash[4] if label == "Pine" else hue[3]
    b.eased((0, y, 3.18), (32, 1.79, 1.341), .117, hue[2], n=1)
    b.eased((0, y, 9.416), (32, 2.235, 1.733), .141, rail, n=1)
    b.box(0, y, 10.33, 32, 2.414, .387, hue[5] if label != "Pine" else ash[5])
    caught_snow(ice, 0, y, 10.57, 32., 2.411, .625)
    if label == "Itasca":
        # Two framed brass lozenges suggest the survey pins at the headwaters.
        for x in (-8, 8):
            for side in (-1, 1):
                brace(b, (x+side*5.67, y, 6.13), (x, y, 3.49), .82, .84, ash[5])
                brace(b, (x+side*5.67, y, 6.13), (x, y, 8.96), .82, .84, ash[5])
            b.bore((x, y-.69, 6.17), (x, y+.69, 6.17), 1.39, c.gold[4], 8)
            b.bore((x, y-.76, 6.17), (x, y+.76, 6.17), .78, lake[3], 8)
    elif label == "Portage":
        # Paired timbers are joined by green enameled steel fishplates.
        for side in (-1, 1):
            brace(b, (side*1.76, y, 3.43), (side*13.97, y, 9.12), 1.47, 1.13, ash[5])
            b.eased((side*12.45, y, 9.43), (3.23, 2.63, 2.11), .15, spruce[2], n=1)
            b.bore((side*12.45, y-1.419, 9.42), (side*12.45, y+1.419, 9.42),
                   .515, c.gold[3], 8)
    elif label == "Valley":
        for x in (-13, -9, -5, 5, 9, 13):
            b.eased((x, y, 6.23), (.806, .884, 5.21), .113, lake[2], n=1)
            b.bore((x, y-.592, 6.63), (x, y+.592, 6.63), .862, c.gold[4], 4)
    elif label == "Pine":
        for x in (-9, 9):
            b.box(x, y, 6.25, 2.045, 1.302, 4.947, spruce[2])
            b.box(x, y, 6.25, 1.245, 1.392, 4.947, spruce[4])
        b.box(0, y, 6.014, 32., 1.145, 1.206, spruce[3])
    else:
        for side in (-1, 1):
            for x, z, u, v in ((1., 3.39, 9., 9.19), (9., 9.19, 16., 3.39)):
                brace(b, (x*side, y, z), (u*side, y, v), 1.24, 1.15, hue[4])
            b.box(9*side, y, 9.01, 2.695, 2.434, 2.017, hue[2])
            b.bore((9*side, y-1.425, 8.997), (9*side, y+1.425, 8.997),
                   .457, p.zinc[5] if label == "Mine" else c.gold[4], 7)


def wet_timber():
    """A repeat below the curb. Local -Y looks out from an exposed stringer."""
    b = Joinery("BracedSill", c)
    # Lap the planks over a tarred backing down past the lowest water level.
    b.box(0, .24, -11.85, 32., 1.12, 14.37, wood[0])
    for i, shade in enumerate((2, 1, 2, 1)):
        b.box(0, -.214, -6.927 - i * 3.42, 32., .622, 3.234, ash[shade])
    # A splayed timber bent, with the two knees bolted beneath the top chord.
    for side in (-1, 1):
        brace(b, (0., -.842, -14.18), (side * 12.82, -.842, -5.87), 1.87, 1.316, ash[3])
    b.eased((0., -1.145, -12.11), (3.773, 1.688, 13.596), .197, wood[2], n=1)
    for z, ink in ((-6.913, lake[1]), (-13.669, lake[0])):
        b.box(0., -1.592, z, 3.973, 1.271, 1.367, ink)
        b.bore((0., -1.654, z), (0., -2.426, z), .49, c.gold[3], 8)
    b.finish()


def shore_castings():
    # A single foot bridges the diagonally adjacent blocked cells where the
    # handrail turns south. Both rails enter the stonework under the coping.
    b = Joinery("Turn", c)
    ice = Joinery("TurnSnow", c)
    for z, w, h, mat in ((-.86, 10.26, 3.68, p.lime[2]), (1.04, 9.88, 1.22, p.lime[5]),
                         (5.61, 9.41, 8.38, p.lime[4]), (9.47, 9.66, 1.73, lake[2]),
                         (10.55, 9.67, .72, c.gold[4]), (11.31, 10.32, 1.15, lake[3]),
                         (12.19, 8.84, .92, lake[2])):
        b.eased((0, 0, z), (w, w+.63, h), min(h*.31, .48), mat, n=1)
    for sign in (-1, 1):
        b.eased((0, sign*5.022, 5.512), (6.156, .416, 6.317), .182, lake[2], n=1)
        star(b, (0, sign*5.326, 5.512), 2.334, c.gold)
    caught_snow(ice, 0, 0, 12.68, 9.05, 9.73, .914)
    b.finish()
    ice.finish()

    # The northwest rail tees into an existing post on the long bank.
    b = Joinery("Socket", c)
    ice = Joinery("SocketSnow", c)
    for z, h, mat in ((3.5, 1.772, lake[2]), (8.41, 3.01, lake[3]),
                      (9.55, .644, c.gold[4]), (10.171, .76, lake[4])):
        b.eased((0, 0, z), (6.321, 2.69, h), .132, mat, n=1)
    caught_snow(ice, 0, 0, 10.61, 6.33, 2.73, .67)
    b.finish()
    ice.finish()


shore_castings()
wet_timber()

# The three bays on the western approach share their last upright with the
# bridge. A flush stone toe carries the same load as the raised deck curb.
walk = Joinery("BankReturn", c)
rime = Joinery("BankReturnSnow", c)
walk.box(0, 0, -.16, 32., 6.46, 1.56, p.lime[3])
walk.box(0, 0, .513, 31.91, 6.51, .265, p.lime[5])
pier(walk, rime, lake, 0., "Border")
spar(walk, rime, 0., lake, "Border")
walk.finish()
rime.finish()

for index, (name, (extent, stain, timber)) in enumerate(decking.items()):
    panel = Joinery(name, c)
    snow = Joinery(name+"Snow", c)
    floor(panel, snow, extent, stain, timber, name, 41584+index)
    for side in (-1, 1):
        anchor = side*(extent-6.16)
        pier(panel, snow, stain, anchor, name)
        if name in ("Channel", "Landing"):
            rigging(panel, snow, anchor)
        else:
            spar(panel, snow, anchor, stain, name)
    panel.finish()
    snow.finish()

    # Supply the terminal posts separately. They sit only at landings,
    # never at the join between neighboring sections of the same run.
    if name != "Channel":
        post = Joinery(name+"End", c)
        frost = Joinery(name+"EndSnow", c)
        pier(post, frost, stain, 0., name)
        post.finish()
        frost.finish()

export(MODELS / "northstar_furnishings" / "trestles.glb")
for part in parts.objects:
    label = part.name.removesuffix("Snow")
    base = label.removesuffix("End")
    if base in decking:
        part.location.x = (list(decking).index(base)-3.5)*47.
        if label.endswith("End"):
            part.location.y = -62.
    elif label == "BracedSill":
        part.location.x = 205.
        part.location.y = -73.
    elif label == "BankReturn":
        part.location.x = 205.
        part.location.y = -47.
    else:
        part.location.x = 205.
        part.location.y = -16. if label == "Turn" else 16.
    if part.name.endswith("Snow"):
        part.hide_set(True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "trestles.blend"), compress=True)
