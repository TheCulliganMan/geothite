"""Duluth Lakewalk overlook. The two gaps beside the short lake rail
are the two fishing squares. The iron bars and posts stop at each opening.
"""
from math import cos, pi, sin, tau
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, begin, export, ramp
from northstar_districts import District
from northstar_housewares import HousePaint, Joinery

scene, parts, studio = begin("Duluth • Lakewalk")
c = HousePaint()
p = District(c)
blue = ramp("Lake Superior iron", "0e1724 17273b 233e54 28596c 3a7c87 5aa7a5 96c8c3", .49, .35)
stone = ramp("Blue-grey granite", "373b52 4b536a 636c80 7e8997 959eaa a5aeb8 bdc5ca", .86)
bronze = ramp("Weathered brass", "42272a 744036 a96038 d68747 e3ad60 f5ce84 fbe5b3", .42, .55)
rope = ramp("Hemp", "58372e 885a3b bb824f d5a469 eac488 f1d098 ffe5c1", .88)
walk = Joinery("Lakewalk", c)
snow = Joinery("LakewalkSnow", c)
lamps = Joinery("Beacon", c)


def quay():
    # 128 by 96 pixels. The face continues down below the waterline so
    # fitting a shore to the neighboring boulders cannot leave a hole.
    rng = Random(9953)
    walk.box(0, 0, -5.826, 127.48, 95.55, 11.36, stone[1])
    for n in range(8):
        y = -38.5 + 11*n
        x = -64.
        for i in range(7):
            east = min(x + (11. if n % 2 and i == 0 else 22.), 60.)
            w = east - x
            if w < 1:
                break
            ink = rng.choice((4, 4, 5, 5, 5, 6))
            walk.eased(((x+east)/2, y, -.453), (w-.065, 10.91, .99), .26, stone[ink], n=1)
            for j in range(5):
                walk.box(rng.uniform(x+.77, east-.77), y+rng.uniform(-4.6, 4.6), .044,
                         rng.uniform(.18, .66), rng.uniform(.12, .23), .024,
                         stone[ink-1 if j % 2 else min(ink+1, 6)], rng.uniform(-.9, .9))
            x = east
    # Dressed edge stones and recessed face joints.
    for side in (-1, 1):
        for i in range(8):
            x = -56 + i*16
            walk.eased((x, side*45.985, -1.48), (15.96, 4., 3.11), .337, p.lime[4+i%2], n=1)
            walk.eased((x, side*46.064, -6.957), (15.922, 3.785, 7.79),
                       .4, stone[2+i%2], n=1)
        for line, w, z, ink in ((30.3, 1.14, .075, blue[2]), (29.3, .55, .075, bronze[5])):
            walk.box(-2, side*line, z, 124, w, .055, ink)
        for x in range(-58, 58, 10):
            walk.box(x, side*26.989, .076, 2.18, 2.18, .04, blue[3], pi/4)
            walk.box(x, side*26.989, .111, 1.02, 1.02, .04, bronze[5], pi/4)
    for i in range(8):
        y = -38.5+i*11
        walk.eased((61.962, y, -1.058), (3.976, 10.949, 2.265), .257, p.lime[4+i%2], n=1)
        walk.eased((62., y, -6.75), (3.917, 10.934, 9.1), .348, stone[2+i%2], n=1)
    for x in (40., 48.):
        for y in (-46., 46.):
            # Visible mooring hooks below the coping.
            walk.bore((x, y, -5.1), (x, y*1.04, -5.1), .951, blue[1], 7)


def compass(x, y):
    # Alternating light and dark halves on a sixteen-point wind rose.
    for z, r, hue in ((.087, 16., blue[2]), (.118, 15.324, bronze[4]),
                      (.149, 14.952, blue[3]), (.18, 13.086, bronze[4]),
                      (.211, 12.71, stone[5])):
        walk.bore((x, y, -.157), (x, y, z), r, hue, 48)
    for i in range(32):
        a = tau*i/32
        walk.box(x+14*cos(a), y+14*sin(a), .194, 1.493 if i % 4 == 0 else .818,
                 .57 if i % 4 == 0 else .295, .070, bronze[5], a)
    for i in range(16):
        angle = tau*i/16
        lng = 12.26 if i%4 == 0 else (8.79 if i%2 == 0 else 6.314)
        def at(r, offset):
            return x+r*cos(angle+offset), y+r*sin(angle+offset), .241
        core = at(0, 0)
        tip = at(lng, 0)
        walk.panel([core, at(4.94, -pi/16), tip], blue[1] if i % 2 == 0 else blue[3])
        walk.panel([core, tip, at(4.94, pi/16)], bronze[5] if i % 2 == 0 else bronze[4])
    walk.bore((x, y, .10), (x, y, .27), 1.739, blue[2], 12)
    walk.bore((x, y, .258), (x, y, .30), 1.24, bronze[5], 12)


def beacon(x, y, z):
    walk.lathe((x, y, z), [(0, 3.01, blue[2]), (.558, 3.088, blue[3]),
               (1.085, 2.07, blue[3]), (1.44, 2.64, bronze[4])], 8, smooth=False)
    lamps.bore((x, y, z+1.349), (x, y, z+5.655), 2.024, c.sun[5], 8)
    for i in range(4):
        a = i*pi/2 + pi/4
        u, v = x+2.02*cos(a), y+2.02*sin(a)
        walk.bore((u, v, z+1.04), (u, v, z+5.812), .283, blue[1], 6)
    walk.lathe((x, y, z+5.466), [(0, 2.62, bronze[4]), (.48, 2.664, bronze[4]),
               (.721, 3.236, blue[2]), (1.188, 3.232, blue[3]),
               (3.073, .64, blue[3]), (3.713, .43, bronze[4])], 8, smooth=False)
    snow.lathe((x, y, z+6.701), [(0, 3.16, p.snow[4]), (.585, 2.886, p.snow[5]),
               (2.47, .636, p.snow[6])], 8, smooth=False)


def post(x, y, light=False):
    walk.eased((x, y, 1.134), (6.14, 6.14, 2.6), .488, stone[2], n=1)
    walk.lathe((x, y, 2.116), [(0, 2.896, blue[1]), (.891, 2.886, blue[2]),
               (1.615, 1.954, blue[3]), (6.321, 1.733, blue[3]),
               (7.241, 2.416, blue[3]), (7.835, 2.431, bronze[4]),
               (8.524, 2.173, blue[2]), (9.394, 2.876, blue[3]),
               (10.156, 2.70, blue[4])], 8, smooth=False)
    if light:
        beacon(x, y, 12.161)
    else:
        walk.bore((x, y, 12.155), (x, y, 12.754), 2.412, bronze[4], 8, 1.588)
        snow.lathe((x, y, 12.236), [(0, 2.696, p.snow[4]), (.63, 2.506, p.snow[5]),
                   (1.073, 1.625, p.snow[6])], 8, smooth=False)


def guard(start, end):
    vec = Vector(end)-Vector(start)
    def at(t, height):
        u, v = Vector(start)+vec*t
        return u, v, height
    for z, radius, shade in ((3.635, .616, blue[2]), (9.51, .944, blue[3]),
                             (10.26, .55, bronze[4])):
        walk.bore(at(0, z), at(1, z), radius, shade, 7)
    snow.bore(at(.019, 10.944), at(.981, 10.944), .658, p.snow[5], 7)
    for j in range(1, 6):
        t = j/6
        walk.bore(at(t, 3.56), at(t, 9.66), .4, blue[2], 6)
        walk.bore(at(t, 7.583), at(t, 8.545), .615, bronze[4], 6)
    # Wave in the lower half of each panel.
    for j in range(12):
        def point(k):
            return at(k/12, 6.19+1.114*sin(tau*k/12))
        walk.bore(point(j), point(j+1), .306, blue[4], 5)


def buoy(x, y):
    # A red and canvas lifering hangs from the landward side of the north rail.
    for i in range(24):
        def ring(j):
            a = tau*j/24
            return (x+4.595*cos(a), y, 6.966+4.595*sin(a))
        walk.bore(ring(i), ring(i+1), 1.136, c.ivory[5] if i%6 in (2, 3) else c.red[4], 8)
    walk.hoop((x, y+.51, 6.966), 5.949, .22, rope[5], axis=(0, 1, 0), n=24, sides=6)
    for side in (-1, 1):
        walk.bore((x+side*1.924, y, 10.8), (x+side*1.924, y+3.156, 10.55), .36, rope[3], 6)


quay()
compass(-32, 0)
for y in (-40., 40.):
    for x in range(-60, 61, 24):
        post(x, y, light=x == 60)
        if x != 60:
            guard((x, y), (x+24, y))
    # Remnant snow on just the outside edge.
    for i in range(8):
        snow.eased((-56+i*16, y*1.149, .275), (15.995, 3.447, .957),
                   .411, p.snow[5], n=1)

for y in (-12., 12.):
    post(57., y)
guard((57., -12.), (57., 12.))
buoy(24., 37.92)
for b in (walk, snow, lamps):
    b.finish()
export(MODELS / "northstar_furnishings" / "lakewalk.glb")
for part in parts.objects:
    if part.name.endswith("Snow"):
        part.hide_set(True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "lakewalk.blend"), compress=True)
