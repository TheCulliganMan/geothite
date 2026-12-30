"""Minnesota Valley's lower span and Prairie Farm's split-rail enclosures.

One source pixel per unit. The decks are centered on their walking plane.
The components are exported at their game anchor before arranging the
editable Blender file. This script only models geometry.
"""
from math import atan2, cos, pi, sin, tau
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, begin, export, ramp
from northstar_districts import District
from northstar_farmstead import star
from northstar_housewares import HousePaint, Joinery, X, Y, Z

scene, parts, studio = begin("Valley and prairie • roadworks")
c = HousePaint()
m = District(c)
blue = ramp("River iron", "121e2b 122d39 214653 316171 457f87 7baea5", .442, .36)
cedar = ramp("Red cedar", "3c201b 682f20 854128 a15b35 bd7944 d69357 e2b375 e9ca99", .79)
deck = ramp("Greyed tamarack", "543327 734631 915f46 aa7653 b7835e c89468 d4a275 e0b889", .86)
brass = c.gold
rng = Random(32417)


def beam(b, a, end, width, depth, ink, edge=.09):
    """Square section along a member in the XZ truss plane."""
    a, end = Vector(a), Vector(end)
    axis = end - a
    theta = -atan2(axis.z, axis.x)
    b.eased((a+end)*.5, (axis.length+.11, depth, width), edge, ink,
            n=1, turn=Matrix.Rotation(theta, 3, "Y"))


def lamp(b, ice, light, x, y, z):
    # Cast hexagonal pedestal, rain hood, amber glass and guards.
    root = Vector((x, y, z))
    b.lathe(root, [(0., 2.57, blue[1]), (.63, 2.51, blue[3]), (1.22, 1.82, blue[2]),
                   (2.08, 1.73, brass[3]), (3.1, 1.28, blue[3]), (6.36, 1.13, blue[3]),
                   (6.73, 2.38, brass[4]), (7.5, 2.59, blue[1])], 8, smooth=False)
    light.box(x, y, z+9.66, 3.32, 3.32, 4.55, m.warm)
    for a in (-1, 1):
        for d in (-1, 1):
            b.box(x+a*1.67, y+d*1.67, z+9.66, .42, .42, 4.74, blue[2])
        b.box(x, y+a*1.711, z+10.85, 3.36, .25, .27, brass[4])
    b.lathe(root, [(11.8, 2.96, blue[1]), (12.22, 3.11, brass[4]),
                   (12.74, 2.891, blue[2]), (13.68, 1.78, blue[3]),
                   (14.53, .66, blue[4]), (15.62, .48, brass[5])], 8, smooth=False)
    ice.lathe(root, [(12.76, 2.89, m.snow[3]), (13.37, 2.74, m.snow[5]),
                     (14.89, .633, m.snow[6])], 8, smooth=False)


def paving():
    b = Joinery("TimberDeck", c)
    snow = Joinery("TimberRime", c)
    # The two flanking trusses occupy the two blocked outside courses.
    # Long ties run across the tread. The uneven seams are real recesses.
    b.box(0, 0, -2.78, 128, 96, 3.32, deck[0])
    for i in range(32):
        x = i*4 - 62
        joint = (-13, 13, -4, 19, -22, 2, 24)[i % 7]
        for lo, hi in ((-37.1, joint-.058), (joint+.058, 37.1)):
            ink = deck[rng.choice([3, 4, 4, 4, 5])]
            b.eased((x, (lo+hi)/2, -.75), (3.929, hi-lo, 1.5), .109, ink, n=1)
            for j in range(2):
                offset = rng.uniform(-1.37, 1.37)
                length = rng.uniform(.18, .36)*(hi-lo)
                y = rng.uniform(lo+length*.57, hi-length*.57)
                b.box(x+offset, y, -.026, rng.uniform(.062, .143), length,
                      .074, deck[rng.choice((2, 3, 5, 6))], rng.uniform(-.027, .027))
        for y in (-33.7, 33.7):
            b.bore((x, y, -.092), (x, y, .128), .283, blue[1], 6)
        if i%3 == 1:
            for k in (-1, 1):
                b.bore((x-.467*k, joint+k, -.041), (x-.467*k, joint+k, .048), .18, deck[1], 5)
        for d in (-1, 1):
            extent = rng.uniform(4, 11)
            snow.eased((x, d*(36.97-extent*.5), .145), (4.039, extent, .405),
                       .199, m.snow[5 if i%3 else 4], n=1)
    for side in (-1, 1):
        for i in range(8):
            b.eased((-56+i*16, side*42.55, -.76), (15.966, 10.86, 1.55), .161,
                    m.lime[3 if i % 3 else 4], n=1)
        # Sill between timber and stone, with narrow golden safety lines.
        b.box(0, side*37.5, -.196, 128, 1.032, .489, blue[1])
        b.box(0, side*36.42, .029, 127.99, .584, .087, brass[3])
        b.box(0, side*47.3, -3.2, 128, 1.465, 5.942, blue[2])
        b.box(0, side*47.4, -5.985, 128, 1.989, .454, blue[1])
        b.box(0, side*47.63, -1.44, 128, 1.05, .715, brass[3])
        for x in range(-60, 61, 8):
            b.bore((x, side*47, -3.81), (x, side*48.35, -3.81), .426, blue[4], 6)
    b.finish()
    snow.finish()


def bow():
    # One open tied arch per bank. The center line is clear in every view.
    b = Joinery("Bow", c)
    ice = Joinery("BowSnow", c)
    glass = Joinery("BowGlass", c)
    for x in (-59.48, 59.48):
        for w, z, h, mat in ((8.99, -.89, 3.72, m.lime[2]), (8.55, 1.43, .98, m.lime[5]),
                              (7.88, 5.18, 6.56, m.lime[3]), (8.11, 8.48, .61, brass[3]),
                              (8.92, 9.361, 1.163, m.lime[5]), (8.316, 10.31, .812, blue[2])):
            b.eased((x, 0, z), (w, w, h), .295, mat, n=1)
        for side in (-1, 1):
            b.box(x, 3.991*side, 5.134, 5.36, .31, 5.017, blue[2])
            star(b, (x, 4.246*side, 5.134), 2.09, brass)
        ice.eased((x, 0, 10.84), (8.354, 8.354, .623), .314, m.snow[6], n=2)
        lamp(b, ice, glass, x, 0., 10.68)
    for z, width, depth, ink in ((1.62, 1.74, 2.37, blue[1]),
                                 (2.51, .443, 2.52, blue[4]),
                                 (9.01, 1.01, 1.81, blue[2]),
                                 (9.68, .48, 2.067, brass[4])):
        b.eased((0, 0, z), (113., depth, width), .118, ink, n=1)
    ice.eased((0, 0, 10.079), (113., 1.926, .419), .173, m.snow[5], n=1)
    joints = [(x, 10.5+10.33*(1.-(x/56)**2)) for x in range(-56, 57, 14)]
    for i, ((x, h), (end, high)) in enumerate(zip(joints, joints[1:])):
        # Wrought lower panels and rolled riveted flanges.
        beam(b, (x, 0, h), (end, 0, high), 1.67, 1.943, blue[3])
        beam(b, (x, 0, h+.89), (end, 0, high+.89), .5, 2.514, blue[1])
        beam(b, (x, 0, h-.85), (end, 0, high-.85), .39, 2.397, blue[2])
        beam(ice, (x, 0, h+1.376), (end, 0, high+1.376), .534, 2.31, m.snow[5])
        for a, d in ((x, end), (end, x)):
            beam(b, (a, .281 if d > a else -.281, 2.48),
                 (d, .281 if d > a else -.281, 8.64), .76, .719, blue[3])
        if i in range(1, 7):
            a, d = (x, end) if i < 4 else (end, x)
            beam(b, (a, 0., h-.578 if i < 4 else high-.578), (d, 0., 9.53), .938, 1., blue[3])
        b.bore((x+7, -.97, 5.527), (x+7, .97, 5.527), .794, brass[3], 8)
    for x, h in joints[1:-1]:
        b.eased((x, 0., (h+1)*.5), (1.764, 2.061, h-1), .161, blue[2], n=1)
        for side in (-1, 1):
            for z in (h-.076, 8.806, 2.083):
                b.box(x, side*1.228, z, 2.52, .621, 2.34, blue[3])
                b.bore((x, side*1.031, z), (x, side*1.784, z), .44, brass[4], 6)
    for part in (b, ice, glass):
        part.finish()


def east_guard():
    # Two 32px lengths returning along the eastern shore.
    b = Joinery("EasternReturn", c)
    ice = Joinery("EasternReturnSnow", c)
    for y in (-12, 0, 12):
        b.eased((0, y, 4.542), (3.62, 3.62, 9.184), .217, blue[3], n=2)
        b.eased((0, y, 1.12), (4.871, 4.871, 2.51), .33, m.lime[3], n=2)
        b.eased((0, y, 9.22), (3.83, 3.83, .814), .236, brass[4], n=1)
        b.lathe((0, y, 9.64), [(0., 1.93, blue[1]), (.72, 1.634, blue[3]),
                                (1.252, .492, blue[3])], 8, smooth=False)
        ice.lathe((0, y, 10.17), [(0., 1.93, m.snow[4]), (.81, 1.341, m.snow[6]),
                                   (1.013, .71, m.snow[6])], 8)
    for z in (3.844, 7.377):
        b.eased((0, 0., z), (1.422, 32., 1.426), .159, blue[2], n=1)
    b.box(0, 0., 8.194, 1.337, 32., .247, brass[4])
    ice.box(0, 0., 8.531, 1.317, 32., .45, m.snow[6])
    for part in (b, ice):
        part.finish()


def rail_fence():
    # A single split cedar newel per blocked movement square. Half rails
    # meet at the next post only when the game actually supplies a neighbor.
    b = Joinery("Cedar", c)
    ice = Joinery("CedarSnow", c)
    b.eased((0, 0, 5.878), (4.106, 4.04, 12.417), .351, cedar[4], n=1)
    b.eased((0, 0, 1.025), (4.272, 4.179, 2.148), .2, cedar[2], n=1)
    b.eased((0, 0, 10.89), (4.364, 4.247, .832), .257, cedar[2], n=1)
    b.eased((0, 0, 12.18), (4.297, 4.225, 1.42), .301, cedar[5], n=1)
    b.eased((0, 0, 12.961), (3.857, 3.774, .333), .169, cedar[6], n=1)
    b.box(.07, -.236, 13.13, 1.738, .29, .036, cedar[4], .39)
    for i in range(4):
        side = Vector((cos(pi*.5*i), sin(pi*.5*i), 0.))
        for z in (3.97, 8.416):
            b.bore(side*1.98+Z*z, side*2.298+Z*z, .391, c.iron[2], 6)
            b.bore(side*2.298+Z*z, side*2.353+Z*z, .183, c.iron[4], 5)
        for u in (-.76, 1.34):
            t = side*(2.061 if i%2 == 0 else 2.028)+side.cross(Z)*u
            b.bore(t+Z*2.1, t+Z*rng.uniform(6.2, 10.82), .089, cedar[3], 4, .018)
    ice.eased((0, 0, 13.283), (4.233, 4.216, .838), .282, m.snow[5], n=2)
    b.finish()
    ice.finish()
    b = Joinery("Rails", c)
    ice = Joinery("RailsSnow", c)
    for z, dye in ((3.97, 3), (8.416, 4)):
        b.eased((4.741, 0, z), (6.532, 1.805, 2.023), .176, cedar[dye], n=1)
        b.box(5.079, 0, z+1.013, 5.853, 1.572, .06, cedar[dye+1])
        b.box(6.043, -.916, z-.353, 3.38, .048, .16, cedar[dye-1])
        ice.eased((5.031, 0, z+1.105), (5.948, 1.613, .261), .125, m.snow[4], n=1)
    b.finish()
    ice.finish()
    b = Joinery("GateMarker", c)
    b.eased((0, 0, 11.82), (4.551, 4.539, 2.049), .212, c.red[3], n=1)
    b.eased((0, 0, 12.991), (4.777, 4.731, .564), .222, c.red[1], n=1)
    star(b, (0, -2.328, 11.783), .855, brass)
    b.finish()


paving()
bow()
east_guard()
rail_fence()
export(MODELS / "northstar_furnishings" / "valley.glb")
for part in parts.objects:
    if part.name.startswith("Bow"):
        part.location.y = 42.
    elif part.name.startswith("EasternReturn"):
        part.location = (68, -32, 0)
    elif part.name.startswith(("Cedar", "GateMarker", "Rails")):
        part.location = (84, 26, 0)
    if part.name.endswith(("Snow", "Rime")):
        part.hide_set(True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "valley.blend"), compress=True)
