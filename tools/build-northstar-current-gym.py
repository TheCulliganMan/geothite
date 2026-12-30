"""Avrin's Current Gym at Minneapolis (64, 33)."""
from math import cos, pi, sin
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_arena import cup
from northstar_districts import faces, lamp, nameboard, outline
from northstar_docks import barrel_roof
from northstar_duluth import Lot
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate


def bolt(m, p, size):
    b = m.b
    x, y, z = p
    shape = [(1.6, 8.), (-4.7, -.6), (-.8, -.6), (-2.27, -7.84),
             (4.8, 1.28), (.556, 1.28), (3.842, 8.)]
    for k, ink in enumerate((m.gold[2], m.gold[5])):
        s = size*(1.076-.098*k)
        b.relief([(x+a*s, z+h*s) for a, h in shape], y+.766-.774*k, .839, ink)


def switchyard(m):
    b, cap = m.b, m.cap
    # Two banks of ceramic insulators flank a truss under the feeder wires.
    # The two catenaries have different sag because their spans differ.
    for s in (-1, 1):
        x = 48.+s*27.32
        for d in (-1, 1):
            y = 50.+d*5.21
            for a in (-1, 1):
                start = Vector((x+4.534*a, y, 64.971))
                end = Vector((x+3.014*a, y, 85.417))
                b.bore(start, end, 1.096, m.jet[2], 6, .763)
                b.bore(start+Z*1.523, end-X*(6.171*a), .416, m.sand[3], 7)
                b.bore(start+Z*1.523, end-Y*(10.421*d), .447, m.jet[4], 6)
            for z in (71.234, 79.464):
                b.box(x, y, z, 9.236, 1.18, 1.494, m.jet[3])
    for y in (44.817, 55.183):
        for h in (82.585, 88.181):
            b.eased((48., y, h), (72.953, 1.572, 1.711), .232, m.jet[3], n=1)
            cap.eased((48., y, h+1.016), (72.816, 1.564, .734), .317, m.snow[6], n=1)
        for i in range(12):
            b.bore((12.+6.*i, y, 82.585+5.596*(i%2)),
                   (18.+6.*i, y, 88.181-5.596*(i%2)), .557, m.jet[4], 7)
        for s in (-1, 1):
            for j in (17., 29.):
                x = 48.+s*j
                b.bore((x, y, 88.482), (x, y, 98.486), .476, m.jet[1], 8)
                for k in range(3):
                    b.lathe((x, y, 90.451+k*2.251),
                            [(-.75, 1.128, m.jet[2]), (0., 3.207, m.sage[3]),
                             (.483, 3.173, m.glaze[5]), (1.073, 1.139, m.glaze[4])], n=12)
                b.bore((x, y, 96.573), (x, y, 98.636), .931, m.gold[4], 9)
    for span in (17., 29.):
        for side in (-1., 1.):
            b.bend([(48.+side*span, 44.817+10.366*i/8., 98.116-1.841*sin(i*pi/8.))
                    for i in range(9)], .268, m.jet[0], 5)
        y = 50. if span == 17. else 53.664
        b.bend([(48.-span+span*i/9., y, 98.03-(span*.303)*sin(i*pi/18.))
                for i in range(19)], .337, m.jet[1], 6)
    # A glazed badge on both approaches. The player sees the north face
    # first when leaving the clinic.
    for angle, y in ((0., 43.62), (pi, 56.38)):
        rotate(b, angle, (48., y, 81.712))
        b.front((0., 0., 0.), (16.726, 1.453, 17.78), 2.123, m.gold[3], 3)
        b.front((0., -.718, 0.), (15.397, .963, 16.563), 1.719, m.jet[1], 3)
        bolt(m, (0., -1.41, 0.), .841)
        rotate(b)


def grid_windows(m, rect):
    b = m.b
    # Recessed double-height glazing at each end and both side streets.
    for side, (angle, corner, width) in enumerate(faces(rect)):
        rotate(b, angle, corner)
        if side == 0:
            bays = [(10.84, 14.485), (61.175, 14.257), (78.342, 14.239)]
        else:
            bays = [((j+.5)*width/5., width/5.-4.64) for j in range(5)]
        for j, (x, span) in enumerate(bays):
            for i in (0, 1):
                z = 7.648+i*22.186
                panes(b, x, -.583, z, span, 18.675, m.jet, (j+side)%3==i, False)
                for s in (-1, 1):
                    b.box(x+s*.237*span, -1.873, z+9.391, .553, .736, 18.994, m.sage[3])
                b.eased((x, -1.509, z-.628), (span+2.573, 3.416, 1.215),
                        .238, m.lime[5], n=1)
            b.box(x, -1.21, 27.82, span+1.752, 2.114, 1.813, m.red[3])
        rotate(b)


def fanlight(m, y):
    # Arched fanlight and radial glazing just below the clear-span vault.
    b = m.b
    def u(t, r):
        return Vector((48.+41.41*r*cos(pi*t), y, 54.187+16.493*r*sin(pi*t)))
    for i in range(16):
        a, k = i/16., (i+1.)/16.
        b.prism([u(a, 1.), u(k, 1.), u(k, .296), u(a, .296)], -Y*.417,
                m.pane[3+i%2])
        b.bore(u(a, 1.)-Y*.503, u(a, .296)-Y*.503, .431, m.jet[2], 7)
    b.bend([u(k/16., 1.012)-Y*.617 for k in range(17)], .69, m.lime[5], 8)
    b.bend([u(k/16., .312)-Y*.617 for k in range(17)], .563, m.gold[4], 8)
    b.eased((48., y, 54.373), (84.878, 1.741, 1.428), .33, m.jet[2], n=2)


def current():
    m = Lot("feederhall", "Current Gym", 96, 96, door=40, town="Minneapolis")
    b, cap = m.b, m.cap
    rect = (3.681, 12.494, 92.319, 92.262)
    m.shell(rect, 52.672, m.brick, trim=m.jet, step=7.863, row=3.094)
    grid_windows(m, rect)
    for z, h, ink in [(5.17, 1.457, m.lime[5]), (27.011, .671, m.jet[4]),
                      (50.821, 1.344, m.lime[5]), (52.387, 1.867, m.jet[2])]:
        outline(b, cap, rect, z, h, ink, over=1.775)
    barrel_roof(m, (1.768, 6.641, 94.232, 93.697), 53.211, 20.693, m.red, ribs=9)
    fanlight(m, 6.198)
    for x in (5.071, 23.941, 56.059, 90.927):
        b.eased((x, 9.234, 26.328), (3.641, 7.722, 52.653), .359, m.brick[4], n=2)
        b.box(x, 5.16, 26.471, 1.196, 1.061, 45.963, m.gold[3])
        for h, w, depth, z in [(4.316, 4.919, 8.862, 2.172), (1.124, 4.247, 8.911, 5.34),
                               (1.174, 4.717, 8.88, 48.773), (2.17, 5.974, 10.096, 50.422)]:
            b.eased((x, 8.791, z), (w, depth, h), .288, m.lime[5], n=2)
        if x < 21. or x > 80.:
            bolt(m, (x, 4.217, 27.), .426)
    m.door_at(11.842, trim=m.jet, paint=m.sage, double=True, glass=m.pane[5])
    b.eased((40., 9.367, 38.726), (26.644, 6.727, 24.473), .47, m.plum[2], n=2)
    for s in (-1, 1):
        x = 40.+s*12.168
        lamp(b, m, x, 8.621, 17.269, m.jet)
        for k in range(3):
            b.box(x+s*.515*k, 5.348, 40., .615, 1.57, 15.671-k*3.114, m.gold[3+k])
    m.shed((26.36, 2.017, 53.644, 12.626), 26.291, 1.746, m.sage, trim=m.gold, count=7)
    nameboard(b, m, "GYM", 40., 3.162, 28.682, 1.223, m.jet[1])
    cup(m, (40., 5.443, 41.774))
    switchyard(m)
    m.finish()


current()
