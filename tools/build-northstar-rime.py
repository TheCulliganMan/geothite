"""Ice shelf courses for the Voyageurs rooms, in 16-pixel walking squares.

Blender +Y points north. The upper edge, sides and individual passage
share the center of the dry square as their local origin.
"""
from math import cos, sin, tau
from pathlib import Path
import random
import sys

import bpy

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, SOURCE, Work, begin, export, ramp
from northstar_karst import crag

scene, source, studio = begin("Voyageurs steps and Superior moraines")
ice = ramp("Green vein", "182947 214769 286781 438CA0 74B7BE B7DFDE E3F7ED", .33)
rock = ramp("Iron blue", "18223D 203658 284C68 405F89 6F91BA 98BCD2 CBDCEA")
wood = ramp("Ash", "482E3B 7B4740 A35F44 C6824E D99A5C F7C977", .65)
brass = ramp("Brazed", "563433 A76737 D49C4C FAD682", .36, .54)
iron = ramp("Blackened", "142236 263147 364863 557081", .46, .63)
rng = random.Random(612273)
parts = []


def finish(b, bevel=0.):
    parts.append(b.finish(bevel))


def ice_step(b, x, radius, y, base, height, palette, turn):
    # Broken face with a thin, pale overhanging cap. Facing south, the
    # flutes on the front of the ledge reach all the way down into snow.
    front = y - radius * rng.uniform(.8, 1.18)
    back = y + radius * rng.uniform(.85, 1.07)
    footprint = [(-.98, y), (-.82, front + .8), (-.29, front - .45),
                 (.62, front), (.95, front + 1.), (1., y + .8),
                 (.59, back), (-.68, back)]
    slope = rng.uniform(-.082, .082)
    for j, (t, w, group) in enumerate([
            (0., .94, 0), (.4, 1., 1), (.79, .89, 2),
            (.84, .97, 3), (.94, .96, 4), (1., .82, 5)]):
        def point(u, v):
            a = u * radius * w
            c = (v - y) * w
            z = base + height * t + (slope * a + .132 * c) * t
            return (x + a + c * turn, y + c - a * turn, z)
        ring = b.verts(point(u, v) for u, v in footprint)
        if j:
            side = [palette[group + rng.randrange(2)] for v in ring]
            if j == 2:
                side[2] = palette[4]
            b.connect(low, ring, side)
        else:
            b.face(ring[::-1], palette[0])
        low = ring
    b.face(low, palette[5])


def drift(number, high):
    b = Work(("Shelf" if high else "Skirt") + str(number))
    # Rise from the cold, dark core through lighter strata to broken
    # cornices. Narrow skirts hug the back of the walkable north edge.
    bank = 0. if high else 5.6
    if high:
        crag(b, rng, (0., 1.1, -.82), (8.46, 5.8, 5.6), rock, sides=10)
        for j in range(3):
            x = (j - 1) * 5.6 + rng.uniform(-.54, .54)
            ice_step(b, x, rng.uniform(3.19, 3.76), rng.uniform(-1.7, .9),
                     -.46, rng.uniform(6.87, 9.18), ice if j != number else rock,
                     rng.uniform(-.29, .32))
    else:
        for x in (-5.95, -1.1, 4.55):
            crag(b, rng, (x, bank, -.36), (3.77, 2.15, rng.uniform(1.71, 3.48)),
                 ice if x < 0 else rock, sides=7, tilt=(.04, .22))
    for j in range(7):
        x = rng.uniform(-7.23, 7.23)
        size = rng.uniform(.47, 1.43)
        y = bank - (rng.uniform(3.62, 6.64) if high else rng.uniform(1., 3.39))
        crag(b, rng, (x, y, -.16), (size, size * .75, size * rng.uniform(.6, 1.39)),
             rock if j % 3 == 0 else ice, rng.uniform(-1.3, 1.3), sides=5)
    finish(b)


def passage():
    b = Work("Treads")
    # The upper and lower floors share a walk plane. The beveled treads
    # crown in the center and settle into the snow at both ends.
    for side in (-1., 1.):
        x = side * 6.14
        b.box(x, 0., .35, 1.44, 15.38, 1.26, wood[1])
        for y in (-6.66, 6.66):
            b.box(x, y, 1., 1.8, 1.84, 2.39, iron[1])
            b.box(x, y, 2.25, 1.93, 1.96, .48, brass[2])
            b.bore((x, y, 2.49), (x, y, 2.74), .45, brass[3], 6, .29)
        for y in (-3., 3.):
            b.box(x, y, 1.06, 1.5, 1.45, .39, iron[2])
    for i, rise in enumerate((.56, .99, 1.42, 1.73, 1.31, .88, .51)):
        y = 6.81 - i * 2.27
        b.box(0., y, rise / 2. - .06, 10.99, 2.21, rise + .08, wood[0])
        b.box(0., y, rise + .048, 11.16, 1.84, .35, wood[3 + i % 2])
        b.box(0., y - .83, rise + .18, 11.2, .38, .29, brass[3] if i in (0, 6) else wood[5])
        for x in (-4.68, 4.68):
            b.bore((x, y + .21, rise + .19), (x, y + .21, rise + .32), .218, iron[1], 6)
    finish(b, .065)


def shard(b, x, y, height, angle, radius):
    # Hexagonal prismatic ice. Most faces share a cleavage plane, a few
    # split away in an oblique termination above the white fracture ring.
    colors = (ice[3], ice[4], ice[2], ice[3], ice[4], ice[1])
    for stage, (h, size) in enumerate([(-.12, .78), (.45, 1.), (.76, .97), (1., .38)]):
        def cut(k):
            a = k * tau / 6. + angle
            dx = radius * cos(a) * size
            dy = radius * sin(a) * size
            base = height * h
            return (x + dx + base * .25 * cos(angle), y + dy + base * .21 * sin(angle),
                    base + (dx * .53 - dy * .32) * h)
        ring = b.verts(cut(k) for k in range(6))
        if stage == 0:
            b.face(ring[::-1], ice[0])
        elif stage == 3:
            b.connect(low, ring, [ice[4 + k % 3] for k in range(6)])
        else:
            b.connect(low, ring, list(colors))
        low = ring
    b.face(low, ice[6])


def ridge(name, index):
    b = Work(name)
    # The tall glints sit along the southern face. The low broken edge
    # uphill leaves the portage behind the rock visible at walking height.
    mirror = -1 if index % 2 else 1
    center = (index % 3 - 1) * 2.2
    crag(b, rng, (0., 0., -1.73), (15.14, 13.93, 8.76),
         rock, sides=11, cut=.22, tilt=(.07 * mirror, -.094))
    crag(b, rng, (-2. * mirror, .41, 1.78), (12.64, 10., 7.08),
         ice if index != 2 else rock, sides=9, tilt=(-.047 * mirror, -.154))
    for j in range(6):
        a = (j + .4) * tau / 6
        r = rng.uniform(3.72, 5.42)
        x, y = 10.44 * cos(a), 9.47 * sin(a)
        ice_step(b, x, r, y, -.88, rng.uniform(5.41, 9.7) - y * .22,
                 rock if (index + j) % 4 else ice, rng.uniform(-.48, .38))
    # Independent fractures on the shoulders stop short of the corner
    # so the two adjoining pieces form one serrated moraine.
    for j in range(15):
        a = (j + .81) * tau / 15.
        x, y = 14.54 * cos(a), 14.13 * sin(a)
        r = rng.uniform(.41, 1.87)
        crag(b, rng, (x, y, -.23), (r, .76 * r, r * 1.23),
             rock if j % 3 else ice, a + 1.34, sides=6)
    x = center + 4.5 * mirror
    for j, (dx, dy, height, r) in enumerate([
            (-4.19, -1., 12.37, 2.53), (0., 0., 16.94, 3.26),
            (2.8, -2.76, 13.18, 2.62), (-2.73, -3.22, 9.91, 2.41),
            (4.24, 1.81, 11., 1.84)]):
        if j + index == 4:
            continue
        shard(b, x + dx * mirror, dy - 2.61 + center * .56,
              height + (4.52 if index == 2 else -1.35 * (index % 2)),
              index * 2.79 + j * 1.36, r)
    finish(b)


for i in range(3):
    drift(i, True)
    drift(i, False)
passage()
for i, name in enumerate(("Rift", "Crown", "Moraine", "Splinter")):
    ridge(name, i)
export(MODELS / "northstar_geology" / "rime.glb")
for i, part in enumerate(parts):
    part.location = ((i % 3) * 42, (i // 3) * -40., 0.)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "rime.blend"), compress=True)
