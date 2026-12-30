"""Route 19. A paired signal gantry under the Detroit Lakes passenger line."""

from math import cos, pi, sin
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import paint
from northstar_districts import nameboard, shopdoor
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import Joinery, X, Y, Z


def number(b, m, x, y, z):
    # Enamel shield, twelve folded tabs and numerals bent from square brass.
    shield = [(-7.74, 6.98), (7.74, 6.98), (7.74, -.44), (6.52, -4.2),
              (3.58, -6.18), (0., -7.67), (-3.58, -6.18), (-6.52, -4.2), (-7.74, -.44)]
    for scale, setback, ink in [(1.13, 1.13, m.jet[1]), (1.05, .34, m.gold[4]), (.946, 0, m.red[2])]:
        b.relief([(x + a * scale, z + h * scale) for a, h in shield], y + setback, 1.009, ink)
    for side in (-1, 1):
        b.bore((x + side * 6.121, y - .99, z + 5.38),
               (x + side * 6.121, y - 1.44, z + 5.38), .42, m.gold[6], 8)
    for path in [((-4.942, 2.603), (-2.89, 4.015), (-2.89, -3.44)),
                 ((-4.904, -3.44), (-1.162, -3.44)),
                 ((4.948, .266), (3.77, -.377), (1.856, -.377), (.68, .834), (.68, 3.032),
                  (1.745, 4.063), (3.776, 4.063), (4.948, 2.918), (4.948, -.651),
                  (2.329, -3.744), (.964, -3.744))]:
        b.bend([(x + a, y - 1.27, z + h) for a, h in path], .741, m.milk[7], 7)


def lanterns(m):
    b, cap, c = m.b, m.cap, m.c
    jade = paint("Green line clear", "6debc8", .15, .04, 1.47)
    for x in (5.8, 58.2):
        b.eased((x, 6.51, 38.946), (6.2, 6.83, 4.83), .954, m.jet[3])
        b.bore((x, 6.51, 40.), (x, 6.51, 56.1), 1.67, m.jet[2], 10)
        b.front((x, 5.41, 50.2), (7.93, 4.18, 14.53), 3.61, m.gold[2], 5)
        b.front((x, 4.86, 50.2), (7.08, 4.31, 13.731), 3.238, m.jet[1], 5)
        for z, lens in ((46.974, jade), (53.43, c.red[1])):
            b.bore((x, 3.01, z), (x, 2.07, z), 2.615, m.jet[4], 12)
            b.hoop((x, 2.153, z), 2.05, .365, m.gold[4], axis=Y, n=12, sides=5)
            b.bore((x, 2.47, z), (x, 1.97, z), 1.911, lens, 12, end_radius=1.373)
            b.front((x, 2.086, z+2.319), (4.21, 3.43, .38), .153, m.jet[0], 2)
        cap.eased((x, 5.62, 57.334), (5.58, 3.91, .911), .432, m.snow[6])
    # The opposite side of the trail vestibule, under the rail deck.
    # Keep both handrails on the approach side of the glazed doors.
    b.box(24.,17.033,16.043,23.124,2.258,32.113,m.glaze[1])
    shopdoor(b,m,24.,15.637,m.glaze,m.lime,z=1.275,double=True,glass=c.cream)
    b.bore((24.,15.917,25.971),(24.,14.875,25.971),2.364,m.gold[3],16)
    star(b,(24.,14.181,25.971),1.723,c.gold)
    for x in (13.16, 34.84):
        for y in (3.63, 10.315):
            b.bore((x, y, .2), (x, y, 6.63), .541, m.jet[2], 6)
            b.bore((x, y, 5.51), (x, y, 7.37), .71, c.lit, 7)
            b.bore((x, y, 7.37), (x, y, 7.94), .736, m.gold[3], 7)
        b.bore((x, 3.63, 4.82), (x, 10.315, 4.82), .48, m.gold[4], 7)


def arch(m):
    b, cap = m.b, m.cap
    def joint(a, r):
        return (24. + r * cos(a), 20.4 + r * sin(a))
    for i in range(13):
        a = i*pi/13 + .009
        f = (i+1)*pi/13 - .009
        outer = 15.74 if i == 6 else 14.823
        inner = 10.641 if i == 6 else 11.14
        b.relief([joint(a, inner), joint(a, outer), joint(f, outer), joint(f, inner)],
                 2.25, 2.155 if i == 6 else 1.41, m.gold[4] if i == 6 else m.lime[4+i%2])
        for y in (6.33, 12.49):
            b.relief([joint(a, 10.574), joint(a, 11.15), joint(f, 11.15), joint(f, 10.574)],
                     y, 1.184, m.jet[2 + (i % 2)])
    for x in (10.978, 37.022):
        for k in range(5):
            b.front((x, 1.933, k * 4.04 + 2.05), (3.706, 2.118, 3.971), .221, m.lime[4+k%2], 2)
        b.eased((x, 2.435, 20.), (4.92, 4.52, 1.767), .333, m.gold[3])
    for x in (3.78, 59.62):
        for y in (2.27, 30.16):
            b.box(x, y, 19.05, 2.16, 2.12, 36.45, m.jet[3])
        for z in (5., 15., 25., 35.):
            b.box(x, 1.39, z, 2.86, 1.18, 1.94, m.jet[5])
            b.bore((x, 1., z), (x, .3, z), .631, m.gold[4], 6)
    # The flat maintenance deck can be seen from the normal high camera.
    for n in range(10):
        x = 5.046 + n * 5.99
        b.eased((x, 18., 42.512), (5.865, 30.85, .428), .182, m.jet[3+n%2], n=2)
        cap.eased((x, 22.7, 42.94), (5.872, 21.28, .701), .264, m.snow[5], n=2)
    for x in (10.21, 54.39):
        b.box(x, 17.91, 43.21, .826, 30.46, .837, m.gold[2])
    # Fascia and route medallion. Readable above the pilot's sight line.
    for z in (36.77, 41.44):
        b.box(32., 2.01, z, 63.38, 3.884, 1.211, m.jet[2])
        b.box(32., .394, z, 63.34, .47, .465, m.gold[4])
    # Hold the lettering above the deck rim, suspended from the signal
    # standards. The high camera must see the point of the route shield.
    for x in (12.971, 33.275, 44.153, 49.587):
        b.box(x, 4.66, 45.118, 1.369, 1.419, 9.375, m.jet[2])
        b.eased((x, 4.66, 43.511), (2.236, 2.673, 1.734), .26, m.gold[3])
    nameboard(b, m, "NORTH", 23.26, 3.329, 48.441, 1.098, m.glaze[1])
    number(b, m, 46.592, 2.986, 51.701)
    cap.eased((23.26, 3.326, 53.527), (28.4, 1.701, .782), .33, m.snow[6])


def girder(m):
    # This part remains on the rail bearings during the entry cutaway.
    b = Joinery("Girder", m.c)
    for z in (43.8, 63.19, 68.084):
        b.eased((32., 33.19, z), (62.81, 4.25, 1.923), .231, m.jet[1], n=2)
        b.box(32., 30.985, z, 62.61, .463, .701, m.gold[3])
    for i in range(6):
        x = 2.93 + i * 9.66
        b.box(x + 4.83, 33.56, 53.53, 9.56, .92, 17.37, m.blue[3+i%2])
        b.box(x, 32.28, 54.06, 1.37, 2.431, 19.1, m.jet[2])
        p, q = ((44.67, 62.57) if i%2 else (62.57, 44.67))
        b.bore((x, 31.653, p), (x + 9.66, 31.653, q), 1.148, m.glaze[4], 6)
        for z in (45.72, 61.2):
            b.bore((x, 31.91, z), (x, 30.66, z), .65, m.gold[5], 6)
    b.box(60.89, 32.28, 54.06, 1.37, 2.431, 19.1, m.jet[2])
    for x in (7.34, 56.66):
        star(b, Vector((x, 29.912, 53.2)), 3.49, m.gold)
    nameboard(b, m, "GLACIER", 32., 29.64, 53.39, 1.246, m.jet[1])
    b.finish()


m = Lot("northbound", "North gate | Route 19", 64, 64, 24, town="Detroit Lakes")
girder(m)
arch(m)
lanterns(m)
m.finish()
