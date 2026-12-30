"""Trail finds. Every piece uses the centre of a 32-pixel patch as its origin."""
from math import cos, pi, sin, tau
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, SOURCE, bead, begin, export, ramp, ray, stalk
from northstar_housewares import HousePaint, Joinery
from northstar_karst import Z, crag

scene, parts, studio = begin("Winter trails • field clues")
c = HousePaint()
rng = Random(130702)
granite = ramp("Gneiss", "332934 534653 625662 806970 957870 b79b83 d5b598")
iron = ramp("Hematite", "19182a 2d2534 44313e 60404a 734e4e 915953 a36c5d")
chalk = ramp("Pink quartz", "514352 826363 9f8179 b39c88 dcbda2 f8e3bf fff7dc")
snow = ramp("Powder", "7a8cac 8da6c6 a9bfda bed4e7 dbedff f1fbff ffffff")
pine = ramp("Winter balsam", "0b2831 123933 165049 21664e 308362 489d77 67b579")
leaves = ramp("Lake alder", "17362b 245332 3c7435 639734 83b243 b6cd4c d6e46f")
V = Vector


def pile(name, tiers, toe, foot):
    b, drift = Joinery(name, c), Joinery(name + "Snow", c)
    x, y = foot
    level = -1.05
    for i, (rx, ry, height, dx, dy, ink) in enumerate(tiers):
        x += dx
        y += dy
        at = (x, y, level)
        a = rng.uniform(-.33, .33)
        tip = crag(b, rng, at, (rx, ry, height), ink, angle=a, sides=9, cut=.29)
        if i == len(tiers) - 1:
            crag(drift, rng, tip - Z * .38, (rx * .83, ry * .8, 1.53),
                 snow, angle=a, sides=10, cut=.42)
        elif i == 0:
            crag(drift, rng, tip + V((-.5*rx, -.4*ry, -.65)), (rx*.42, ry*.33, 1.39),
                 snow, angle=a, sides=9, cut=.46)
        x, y, level = tip - Z * .52
    for x, y, r in toe:
        crag(b, rng, (x, y, -.74), (r, r*.8, 1.07*r + .38), granite,
             angle=rng.uniform(-pi, pi), cut=.37)
    b.finish()
    drift.finish()


pile("Balance", [(7.49, 6.53, 7.73, 0, 0, granite), (5.26, 4.93, 8.2, -.66, 0, chalk)],
     [(-2.8, 3., 1.9), (-13., 4.3, 1.71), (-11.3, 2.16, 1.07)], (-8, 8))
pile("Cairn", [(11.96, 10.63, 6.19, 0, 0, iron), (9.87, 7.84, 5.31, .8, .3, granite),
               (7.1, 6.52, 4.84, -1.74, 0, chalk), (5.9, 4.23, 4.69, -.27, -.1, iron),
               (3.4, 2.96, 5.4, 1.14, .33, chalk)],
     [(-10., 6., 4.1), (8.6, -7., 5.5), (13.8, -5.4, 1.72), (-3., -11., 3.47)], (0, 0))

# Two separate faces of a cracked ironstone slab. A tapering band of
# pale ore cuts from the south face over the crown to the approach.
b, drift = Joinery("Seam", c), Joinery("SeamSnow", c)
for i, (x, w, lift) in enumerate([(-7.5, 7.71, 22.), (8., 7.9, 19.)]):
    ring = [(-.93, .82), (-1., .13), (-.88, -.84), (-.12, -1.), (.96, -.84),
            (.985, -.31), (.9, .85), (.23, 1.)]
    for j, (rate, z, pigment) in enumerate([
            (1., -2., 0), (1.04, 3., 1), (.95, lift*.46, 3), (.96, lift*.52, 2),
            (.879, lift*.87, 4), (.69, lift, 5)]):
        pts = b.verts((x + u*w*rate + j*.23, v*14.71*rate + rng.uniform(-.27, .27),
                       z + u*.69 + v*.81) for u, v in ring)
        if j == 0:
            b.face(pts[::-1], iron[0])
        else:
            b.connect(prev, pts, [iron[pigment + rng.randrange(2)] for _ in ring])
        prev = pts
    b.face(prev, iron[5])
    crag(drift, rng, (x - 1, 1, lift-.39), (5.3, 9.95, 1.71),
         snow, sides=10, tilt=(.081, .055), cut=.43)
for x, y, height in [(-9, -12, 5.), (1, 8, 15.), (1.5, -7, 8.), (10, -11, 6.)]:
    crag(b, rng, (x, y, -1.), (5., 4., height), iron, angle=.35, cut=.35)
for index, path in enumerate([
        [(4., -13., 2.), (7., -14.5, 7.), (6.28, -13.8, 10.), (9.86, -12., 16.4),
         (9.4, -9.66, 18.65), (8.8, -3., 19.13), (10., -.72, 19.34), (11., 8., 20.02)],
        [(6.55, -13.6, 10.), (11.4, -12.31, 11.32), (14.55, -10.48, 12.22),
         (15.58, -4.84, 14.67), (15.27, 6., 17.)],
        [(6.81, -13.81, 10.), (4., -12.9, 10.79), (3., -11.83, 13.62)]]):
    shaft = [V(p) for p in path]
    r = [rng.uniform(.67, 1.21) * (.93 ** j) / (1 + index*.65) for j in range(len(path))]
    stalk(b, shaft, r, chalk[5 if not index else 4], 5)
    for p in shaft[1:-1:2]:
        bead(b, p - Z * .77, Z * 2.4, 1., chalk[4:6], 5)
b.finish()
drift.finish()

b, drift = Joinery("Ring", c), Joinery("RingSnow", c)
# Loose hemp lies across two worn treads. The upright stone and iron
# swivel both sit on the southeastern blocked quadrant.
for j in range(4):
    x = -8 + .31*(j%2)
    b.eased((x, -2.1-4*j, -.76), (15.82, 4., 1.69), .63, granite[4 + j%2], n=1)
b.eased((8, -8, 1.13), (14.1, 13.76, 4.14), 2.4, granite[3])
b.lathe((8, -8, 3.12), [(0., 4.09, c.iron[2]), (.94, 3.77, c.iron[3]),
        (1.54, 2.22, c.gold[2]), (2.53, 2.15, c.iron[2])], 10)
b.hoop((8, -8.21, 7.14), 3.58, .772, c.iron[3], axis=(0, 1, -.28))
b.hoop((8, -8.21, 7.14), 3.71, .42, c.gold[3], axis=(0, 1, -.26))
for z in (3.65, 4.54):
    b.hoop((8, -8, z), 4.45, .54, c.oak[5])
b.bend([(5.93, -8.42, 6.19), (3.52, -10., 4.51), (.07, -10., 1.9),
        (-4., -8., .71), (-6.74, -5., .63), (-10., -4., .61),
        (-13.6, -6., .62), (-14.22, -8., .44)], .48, c.oak[5])
crag(drift, rng, (6., -3., 2.67), (4.25, 2., 1.61), snow, sides=8, cut=.48)
b.finish()
drift.finish()

def chip(b, p, length, width, a, wood):
    axis = ray(a)
    edge = Z.cross(axis)
    v = V(p)
    base = [v + axis*x*length + edge*y*width for x, y in
            [(-.58, -.14), (-.43, -.5), (.27, -.43), (.5, -.22),
             (.39, .48), (-.18, .33), (-.5, .38)]]
    b.prism(base, (0, 0, .23), wood)


def twigs(b, x, y):
    for i in range(31):
        a = rng.random()*tau
        v = ray(a)*rng.uniform(1.7, 8.1) + V((x, y, -.04))
        chip(b, v, rng.uniform(1., 4.), rng.uniform(.19, .49), a+1., c.ash[2 + i%4])


b = Joinery("Cones", c)
twigs(b, 8, 8)
for x, y, a, r in [(4.9, 10.2, .58, 1.), (10.37, 6., -1.08, .85)]:
    start = V((x, y, 1.4*r))
    axis = ray(a)
    edge = Z.cross(axis)
    b.bend([start-axis*3.43*r, start+axis*2.5*r], r*.66, c.walnut[2])
    for i in range(6):
        for j in range(7):
            phi = j*tau/7 + i*.49
            outward = (edge*cos(phi) + Z*sin(phi))*r
            v = start + axis * (i*.82 - 2.53)*r + outward*.42
            bead(b, v, axis*1.64*r + outward*(.85 + .38*sin(i*.65)),
                 (.61 + .26*sin(i*.66))*r, [c.walnut[3+i%2], c.oak[3+(i+j)%3]], 5)
b.finish()

b = Joinery("Bandage", c)
twigs(b, -7, -9)
for j in range(7):
    chip(b, (-9+j*.61, -9+j*.34, .18+.11*j), 12.-rng.random()*3.,
         2.5, .54+rng.random()*.19, c.walnut[3+j%4])
for i in range(5):
    b.box(-5.7-i*.92, -11.1+i*1.23, 1.07+.1*sin(i*1.73), 3.65, 1.76, .41,
          c.wool[5+i%2], .63)
b.box(-7.39, -8.61, 1.36, 2.6, 1.26, .14, c.red[4], .63)
b.box(-7.39, -8.61, 1.394, 1.21, 2.44, .14, c.red[4], .63)
b.finish()

# Separate fans of needles with drooping tips, rather than stacked discs.
b, drift = Joinery("Fir", c), Joinery("FirSnow", c)
root = V((8, 8, 0))
stalk(b, [root + Z*z for z in (-1.3, 10., 27., 38.)],
      [1.51, 1.18, .69, .21], c.walnut[3], 8)
for level in range(8):
    crown = root + Z*(10.85 + level*3.45)
    width = (10.72 - level*1.06)
    count = 9 if level < 4 else 7
    for i in range(count):
        a = i*tau/count + level*2.47
        reach = ray(a)*rng.uniform(.72, 1.08)*width
        lateral = Z.cross(reach)
        heel = crown + Z*1.4
        dip = Z*rng.uniform(2., 5.)
        tip = crown + reach - dip
        for cut in (-1, 0, 1):
            end = tip + lateral*cut*.223 - reach*abs(cut)*.14
            ridge = (heel+end)*.5 + Z*2.55
            step = lateral*.19
            body = b.verts([heel, ridge-step-Z*1.69, end,
                            ridge+step-Z*1.51, ridge, ridge-Z*2.6])
            k = min(4, 1 + level//3 + rng.randrange(2))
            for j in range(4):
                b.face([body[j], body[(j+1)%4], body[4]], pine[k+(j>1)])
                b.face([body[(j+1)%4], body[j], body[5]], pine[k-1])
            if cut == 0 and (i + level) % 3 != 0:
                bead(drift, ridge + Z*.62 - reach*.18, reach*.58 - Z*2.74,
                     width*.137, snow[3:5], 6)
bead(b, root+Z*32., Z*7.8, 2.16, pine[4:6])
bead(drift, root+Z*37., Z*3.3, 1.25, snow[4:6])
b.finish()
drift.finish()

b, drift = Joinery("Sapling", c), Joinery("SaplingSnow", c)
base = V((-8, -8, 0))
spine = [base+V(p) for p in [(0,0,-1), (.91,0,3.6), (-.61,.12,7.3),
                              (-3.,.4,11.5), (-4.,1.7,15.5), (-3.,2.71,23.2)]]
stalk(b, spine, [1.37,1.16,1.05,.83,.65,.17], c.ash[3], 7)
for j in range(8):
    v = ray(j*tau/8)
    stalk(b, [spine[1], base+v*2.46+Z*1., base+v*6.12-Z*.23],
          [.69, .64, .22], c.ash[4+j%2], 6)
    bead(b, base+v*4.24+Z*.76, Z*.93, .56, c.teal[5:7], 5)
for j in range(12):
    start = spine[2+j//4]
    axis = ray(j*2.4+.27)
    end = start + axis*(6.68-.21*j) + Z*rng.uniform(4., 9.)
    stalk(b, [start, start.lerp(end, .6)-Z*1.22, end], [.6, .43, .17], c.ash[3], 5)
    for k in range(6):
        u = ray(k*tau/6 + j*.59)
        low = 1 + j//4 + k%2
        bead(b, end+u*.28-Z*1.4, u*3.38+Z*rng.uniform(.67, 3.21),
             1.53, [leaves[low], leaves[low+2]], 6)
    if j%2:
        bead(drift, end-Z*.55, Z*2.47, 2.48, snow[3:5], 7)
b.finish()
drift.finish()

export(MODELS / "northstar_furnishings" / "trail-clues.glb")
for obj in parts.objects:
    if obj.name != "Balance":
        obj.hide_set(True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "trail-clues.blend"), compress=True)
