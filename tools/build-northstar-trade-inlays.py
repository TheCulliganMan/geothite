"""Floor work for the soda works, rigging loft, chime room and piano flat.

The origin is the southwest corner of the walking surface. Each movement
square is sixteen units wide. The actual floor in the player is at Z=.12.
"""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

import bpy

from northstar_art import MODELS, SOURCE, begin, export
from northstar_housewares import HousePaint, Joinery


def polar(x, y, a, radius):
    return x + radius * cos(a), y + radius * sin(a)


def face(b, z, ink, *points):
    b.panel([(x, y, z) for x, y in points], ink)


def course(b, x, y, z, r, outer, ink, n=64, begin=0., span=tau, gap=0.):
    """Lay one row of tesserae. Leave the dark bed just visible in each joint."""
    for i in range(n):
        a = begin + span * i / n + gap
        d = begin + span * (i + 1) / n - gap
        tone = ink[i % len(ink)] if isinstance(ink, tuple) else ink
        points = [polar(x, y, a, r), polar(x, y, a, outer), polar(x, y, d, outer)]
        if r > 0:
            points.append(polar(x, y, d, r))
        face(b, z, tone, *points)


def bubbles(c):
    b = Joinery("Bubbles", c)
    for x, y, size, n in ((15.9, 18.1, 11.78, 32), (33.4, 30.4, 8.52, 24), (18.2, 38.7, 4.98, 16)):
        course(b, x, y, .158, 0., size, c.teal[2], n)
        course(b, x, y, .174, .82 * size, .962 * size,
               (c.teal[4], c.sky[5], c.teal[5], c.teal[5]), n, gap=.007)
        course(b, x, y, .178, .57 * size, .806 * size,
               (c.teal[6], c.teal[5], c.teal[6]), n, gap=.008)
        course(b, x, y, .186, 0., size * .556, c.teal[7], n)
        course(b, x, y, .202, size * .665, size * .855, c.ivory[7],
               6, 1.77, .89, .009)
        course(b, x - size * .24, y + size * .21, .207, 0., .122 * size, c.ivory[7], 10)
        course(b, x, y, .219, size * .62, size * .711, c.teal[3], 8, 4.85, 1.08, .007)
    for x, y, r in ((34.5, 13.6, 4.25), (6.3, 35., 2.66), (30.3, 42., 2.61), (26., 6., 1.73)):
        for i in range(4):
            a = pi / 2 * i
            p = polar(x, y, a, r)
            d = polar(x, y, a + pi / 4, r * .34)
            face(b, .178, c.teal[5], (x, y), p, d)
            face(b, .178, c.teal[3], (x, y), d, polar(x, y, a + pi / 2, r))
    b.finish()


def brass_ring(b, bed):
    c = b.c
    course(b, 24., 24., .158, 0., 22.28, c.walnut[1], 80)
    course(b, 24., 24., .169, 19.31, 21.60, (c.gold[5], c.gold[4], c.gold[4]), 48, gap=.004)
    course(b, 24., 24., .179, 0., 19.28, bed, 80)
    course(b, 24., 24., .191, 18.21, 18.56, c.gold[4], 72)


def windrose(c):
    b = Joinery("Windrose", c)
    brass_ring(b, c.juniper[1])
    course(b, 24., 24., .189, 13.78, 14.56, c.ash[5], 48, gap=.002)
    for i in range(32):
        course(b, 24., 24., .199, 16.49, 18.14, c.gold[5], 1, tau * i / 32 - .018, .036)
    for i in range(8):
        a = i * pi / 4
        reach = 18.80 if i % 2 == 0 else 13.13
        centre = (24., 24.)
        point = polar(*centre, a, reach)
        flank = polar(*centre, a + pi / 8, 6.34)
        other = polar(*centre, a - pi / 8, 6.34)
        face(b, .224, c.ash[5], centre, other, point)
        face(b, .224, c.gold[6] if i % 2 == 0 else c.ivory[4], centre, point, flank)
    course(b, 24., 24., .249, 0., 3.23, c.walnut[2], 24)
    course(b, 24., 24., .265, .85, 2.39, c.gold[5], 20)
    b.finish()


def hour_ring(c):
    b = Joinery("HourRing", c)
    brass_ring(b, c.iris[1])
    course(b, 24., 24., .192, 9.18, 9.94, c.gold[4], 48)
    course(b, 24., 24., .197, 0., 9.02, c.iron[3], 48)
    for i in range(60):
        a = tau * i / 60
        if i % 15 == 0:
            reach, half = 11.23, .085
        elif i % 5 == 0:
            reach, half = 13.42, .054
        else:
            reach, half = 16.45, .012
        course(b, 24., 24., .216, reach, 17.64, c.gold[6 if i % 5 == 0 else 4],
               2, a - half, half * 2)
    for a, length in ((pi / 6, 8.70), (pi / 2 + pi / 2.75, 6.48)):
        p = (24., 24.)
        face(b, .229, c.gold[6], polar(*p, a + pi, 1.65), polar(*p, a - pi / 4, 1.56),
             polar(*p, a, length), polar(*p, a + pi / 4, 1.56))
    course(b, 24., 24., .242, 0., 2.09, c.iris[1], 20)
    course(b, 24., 24., .258, 0., 1.32, c.gold[5], 16)
    b.finish()


def fan_weave(c):
    b = Joinery("FanWeave", c)
    b.eased((32., 24., .205), (58.24, 47.51, .245), 1.079, c.iris[1])
    for west in (True, False):
        x = 2.22 if west else 61.78
        for i in range(31):
            y = 1.94 + i * 1.474
            b.box(x, y, .206, (2.91, 3.41, 3.12)[i % 3], 1.04, .138,
                  c.wool[5 if i % 2 else 4])
    for inset, tone, z in ((.78, c.wool[4], .342), (1.77, c.iris[1], .354),
                           (4.37, c.gold[4], .368), (5.18, c.plum[1], .383)):
        x, y = inset + 3., inset + .35
        face(b, z, tone, (x, y), (64.-x, y), (64.-x, 48.-y), (x, 48.-y))
    for i in range(17):
        x = 6.74 + i * 3.167
        for y in (3.278, 44.722):
            face(b, .379, c.wool[3], (x - .74, y), (x, y - .76), (x + .74, y), (x, y + .76))
    for i in range(12):
        y = 6.82 + i * 3.121
        for x in (6.015, 57.985):
            face(b, .379, c.plum[4], (x - .89, y), (x, y - .81), (x + .89, y), (x, y + .81))
    for x, sx in ((8.23, 1), (55.77, -1)):
        for y, sy in ((5.63, 1), (42.37, -1)):
            pts = [(x, y), (x + sx * 6.03, y), (x, y + sy * 6.03)]
            face(b, .406, c.wool[4], *(pts if sx == sy else pts[::-1]))
    for i in range(11):
        a = pi / 12 + i * (5 * pi / 6) / 11
        span = (5 * pi / 6) / 11
        r = 21.16 + 3.32 * sin(a + span / 2)
        course(b, 32., 12.63, .423, 5.11, r, c.wool[4], 6, a, span)
        course(b, 32., 12.63, .434, 5.54, r - 1.32,
               c.iris[2] if i % 2 == 0 else c.plum[3], 5, a + .022, span - .044)
    course(b, 32., 12.63, .448, 0., 4.51, c.wool[4], 16, 0., pi)
    course(b, 32., 12.63, .459, 0., 3.18, c.plum[3], 16, 0., pi)
    face(b, .471, c.wool[4], (21., 10.17), (43., 10.17), (43., 11.84), (21., 11.84))
    b.finish()


begin("Four workshops | The floor underfoot")
palette = HousePaint()
bubbles(palette)
windrose(palette)
hour_ring(palette)
fan_weave(palette)
export(MODELS / "northstar_furnishings" / "trade_inlays.glb")
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "trade_inlays.blend"), compress=True)
