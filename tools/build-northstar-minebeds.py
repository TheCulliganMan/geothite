"""Northstar pump grates and the drill crew's service floor.

One model unit spans one visual tile. The grating is a single walking tile.
The floor of the drill pit fits its six blocked metatiles, centered under the
existing spindle. X runs east, Y north and Z up.
"""
from pathlib import Path
import sys

import bpy

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, SOURCE, begin, export
from northstar_karst import Y, Z
from northstar_machinery import Machine, WorksPaint

_, parts, _ = begin("Ore crew service floor")
c = WorksPaint()
s = c.steel


def grate():
    bed = Machine("DrainGrille", c)
    bed.box(0., 0., .016, 2., 2., .032, s[0])
    for x in (-.93, .93):
        bed.box(x, 0., .043, .124, 1.99, .047, c.green[2])
    for y in (-.927, .927):
        bed.box(0., y, .053, 1.993, .136, .068, s[4])
        for x in (-.918, .918):
            bed.bolt((x, y, .083), .042, Z)
    for y in (-.572, 0., .572):
        bed.box(0., y, .04, 1.85, .084, .024, c.green[3])
    for x in range(-4, 5):
        bed.box(.198*x, 0., .059, .084, 1.752, .047, s[3 + abs(x) % 2])
    for x in (-.787, .787):
        bed.box(x, 0., .071, .093, .424, .037, c.copper[4])
    bed.finish()


def compressor(b, x):
    # Accumulators, drain cocks, band clamps and a common return line.
    y = 4.341
    b.box(x, y, .443, 1.894, 2.548, .278, s[2])
    b.bore((x, y, .531), (x, y, 3.074), .819, c.green[3], 16)
    b.bore((x, y, 3.072), (x, y, 3.382), .821, c.green[4], 16, .428)
    b.bore((x, y, 3.374), (x, y, 3.48), .403, s[3], 12)
    for z in (.732, 2.094, 2.984):
        b.bore((x, y, z), (x, y, z+.124), .85, s[4], 16)
        b.box(x, y-.841, z+.062, .338, .116, .145, c.blue[3])
        b.bolt((x, y-.91, z+.067), .065)
    b.tube([(x, y, 3.466), (x, y, 3.812), (.84*x, y, 4.121),
            (.56*x, y, 4.121), (.42*x, y, 3.793), (.42*x, y, .61)], .113, c.copper[4])
    b.seam((x, y-.827, 1.377), (x, 2.407, 1.377), .132, c.copper[3])
    b.seam((x, 2.415, 1.377), (x, 2.415, .295), .128, s[4])
    b.wheel((x, 2.323, 1.361), -Y, .373, c.red[4])


def service_floor():
    b = Machine("ServiceFloor", c)
    # The middle bay is occupied by the stock, the cable and the moving bit.
    b.box(0., 0., .061, 7.99, 11.966, .122, s[0])
    for sign in (-1, 1):
        b.box(0., sign*3.96, .212, 7.958, 4.072, .197, c.blue[2])
        b.box(0., sign*5.90, .262, 7.961, .165, .212, s[4])
        for x in range(-3, 4):
            b.box(x*1.106, sign*3.969, .322, 1.069, 3.639, .047, s[2+(x%2)])
            for y in (2.307, 5.625):
                b.bolt((x*1.106-.392, sign*y, .357), .046, Z)
    for x in (-2.35, 2.35):
        compressor(b, x)
    b.seam((-3.571, 5.516, 1.796), (3.571, 5.516, 1.796), .244, c.copper[3])
    b.box(0., 4.592, 1.391, 1.387, 1.207, 2.198, c.blue[3])
    for i in range(9):
        b.box(0., 3.971, .731+.164*i, 1.011, .124, .075, s[4])
    # Short front safety rail and gate are entirely inside the blocked bed.
    # The striped side faces the approaching trainer to the south.
    for x in (-3.667, -1.26, 1.26, 3.667):
        b.box(x, -5.603, .522, .436, .434, .334, s[1])
        b.seam((x, -5.603, .509), (x, -5.603, 1.821), .077, c.amber[3])
        b.bore((x, -5.603, 1.829), (x, -5.603, 1.963), .137, s[1], 8)
        b.bore((x, -5.603, 1.965), (x, -5.603, 2.049), .121, c.amber[5], 8, .069)
    for sign in (-1, 1):
        for z in (.996, 1.736):
            b.bore((sign*1.26, -5.603, z), (sign*3.667, -5.603, z), .083,
                   c.amber[3], 8)
        x = sign*3.653
        b.seam((x, -5.602, 1.736), (x, -2.304, 1.736), .078, c.amber[3])
        b.seam((x, -2.304, .435), (x, -2.304, 1.773), .078, c.amber[3])
        for i in range(7):
            b.box(sign*2.334, -2.652-i*.332, .367, 1.747, .122, .054, s[1])
        b.cable((sign*1.26, -5.603, 1.672), (0., -5.603, 1.44), .067, .047, s[4])
    b.box(0., -5.602, .922, 2.428, .194, .962, c.blue[2])
    b.stripe((0., -5.711, 1.131), 2.323, .284, 7)
    for x in (-.852, 0., .852):
        b.bolt((x, -5.71, .673), .095)
    b.stripe((0., -5.992, .179), 7.913, .214, 23)
    b.finish()


grate()
service_floor()
export(MODELS / "northstar_geology" / "minebeds.glb")
parts.objects["DrainGrille"].hide_set(True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "minebeds.blend"), compress=True)
