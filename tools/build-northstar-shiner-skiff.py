"""Shiner Narrows • an open fishing skiff, split bamboo rod and cork float."""
from pathlib import Path
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, SOURCE, begin, export, stalk
from northstar_housewares import HousePaint, Joinery

scene, parts, studio = begin("Shiner Narrows • fishing pier")
c = HousePaint()
b = Joinery("Skiff", c)

# Narrow stem at the west end. The topsides flare at the waterline and
# narrow again at the transom to meet the outboard bracket.
def station(t, side):
    x = 25.6 * t - 13.65
    beam = .13 + 5.25 * (1 - (1 - t) ** 3) * (1 - .23 * t ** 4)
    high = 3.05 + 1.28 * (1 - t) ** 4 + .27 * t ** 3
    y = beam * side
    return [Vector((x + shift * (1 - t) ** 2, y * r, z)) for shift, r, z in (
        (2.1, .47, -1.35), (1.31, .73, -.61), (.83, .89, .41),
        (.54, .96, 1.47), (.38, .98, 1.54), (.24, .99, high - .78),
        (.08, 1., high - .24), (0., 1., high), (0., .91, high),
        (.31, .85, 1.54), (.93, .61, -.42),
    )]


inks = [c.iron[1], c.red[1], c.red[3], c.red[2], c.red[4], c.ivory[6],
        c.red[2], c.ash[5], c.ash[3], c.ash[2]]
sides = []
for side in (-1, 1):
    curve = [station(i / 20, side) for i in range(21)]
    sides.append(curve)
    rings = [b.verts(row) for row in curve]
    for u, v in zip(rings, rings[1:]):
        for j, paint in enumerate(inks):
            loop = [u[j], v[j], v[j+1], u[j+1]]
            b.face(loop if side < 0 else loop[::-1], paint)
    b.bend([s[7] for s in curve], .19, c.walnut[2])
    for s in curve[3:20:3]:
        b.bend(s[8:], .128, c.oak[4])
        b.bend([s[7], s[8]], .102, c.gold[4])
for i in range(20):
    a, h = sides
    b.panel([a[i][0], h[i][0], h[i+1][0], a[i+1][0]], c.iron[1])
    b.panel([a[i][-1], a[i+1][-1], h[i+1][-1], h[i][-1]], c.walnut[3])
for i in (0, 20):
    a, h = (curve[i] for curve in sides)
    for j in range(7):
        panel = [a[j], h[j], h[j+1], a[j+1]]
        b.panel(panel if i else panel[::-1], c.ash[3] if i else inks[j])
for i in (-2, -1, 0, 1, 2):
    b.box(1.5, i * 1.11, .226, 19.7 - abs(i) * 1.47, 1.02, .38, c.ash[3 + i % 2])
for i in (5, 11, 17):
    x, y, z = sides[1][i][8]
    b.eased((x, 0, z - .64), (2.59, 2 * y, .61), .22, c.oak[5], n=1)
    for sign in (1, -1):
        b.lathe((x, sign * (y-.5), z-.35), [(0., .17, c.gold[3]), (.09, .14, c.gold[5])], 6)
b.eased((12.41, 0, 3.12), (1.4, 2.89, .62), .15, c.iron[3])
b.eased((13.58, 0, 1.04), (1.6, 1.49, 5.28), .29, c.iron[1])
for z, width, depth, h, mat in [(3.27, 3.7, 3.47, 1.2, c.iron[2]),
                                  (4.05, 3.77, 3.52, .45, c.ivory[6]),
                                  (4.74, 3.78, 3.6, 1.05, c.teal[2])]:
    b.eased((13.57, 0, z), (width, depth, h), .58, mat)
b.bend([(13., -1.32, 3.39), (11., -2., 3.77), (8.8, -2., 3.77)], .22, c.iron[2])
# A life cushion, a coiled painter and a spare paddle.
b.eased((4.4, 1., 1.18), (3., 3.6, 1.4), .44, c.red[4])
b.box(4.4, 1., 1.91, .52, 3.53, .07, c.wool[6])
for r in (.78, 1.09, 1.4):
    b.hoop((-6.95, 0, 3.), r, .16, c.wool[4], sides=5)
b.bend([(-11., -1., 3.8), (9., 2., 3.38)], .21, c.walnut[3])
b.box(-8.69, -.66, 3.71, 5.75, 1.45, .37, c.sun[4], .148)
b.finish()

# Tackle clamps to the south fascia. The rod and wire are separate so
# the game can seat the float at the actual lake height after terracing.
b = Joinery("Tackle", c)
b.eased((0, 0, .51), (3.44, 2.48, 1.23), .25, c.iron[2])
b.lathe((0, 0, .91), [(0., .44, c.iron[2]), (3.69, .33, c.gold[2]),
                      (4.38, .65, c.iron[3])], 8)
path = []
for i in range(21):
    t = i / 20
    path.append(Vector((-20.45 * t, -23 * t, 4.92 + 24.89 * t - 9.81 * t * t)))
stalk(b, path, [.38 - .267 * i / 20 for i in range(21)], c.sun[5], 8)
b.bend(path[:4], .48, c.walnut[3])
b.bend([(1.84, 2.07, 2.76), path[0]], .624, c.ash[5])
for i in (4, 8, 12, 16, 19):
    b.bend([path[i], path[i].lerp(path[i+1], .29)], .5 - i * .013, c.iron[1])
b.lathe((-2.1, -1.8, 5.9), [(0, 1.15, c.iron[2]), (.47, 1.23, c.gold[4]),
                            (1.11, 1.09, c.iron[1])], 12, axis=(1, 0, 0))
for r in (1., 1.56, 2.12):
    b.hoop((4.84, 1.55, .35), r, .263, c.wool[4], sides=5)
b.finish()
b = Joinery("Thread", c)
b.lathe((0, 0, 0), [(0., .069, c.wool[6]), (1., .069, c.wool[6])], 5)
b.finish()
b = Joinery("Float", c)
b.lathe((0, 0, -.829), [(0., .49, c.iron[2]), (.954, 1.18, c.ivory[5]),
                       (1.66, 1.06, c.red[5]), (2.07, .36, c.red[4]),
                       (3., .15, c.sun[4])], 10)
b.finish()
export(MODELS / "northstar_furnishings" / "shiner-skiff.glb")
for obj in parts.objects:
    if obj.name != "Skiff":
        obj.hide_set(True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "shiner-skiff.blend"), compress=True)
