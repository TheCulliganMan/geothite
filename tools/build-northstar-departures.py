"""Glacier Line ticket hall. Keep the actual track-side platforms and lifts clear."""
from math import atan2, cos, pi, sin
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_districts import nameboard
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate
from northstar_townclock import clock


def pediment(m):
    b, cap = m.b, m.cap
    # Two bays of the standing seam roof are recessed at the edge.
    # Join a copper cap and a smaller roof to that slope.
    b.front((24, 5.44, 33.85), (18.36, 7.43, 19.85), .561, m.sage[0], 3)
    b.front((24, 2.328, 33.99), (17.913, 1.06, 19.583), .45, m.sage[2], 2)
    b.relief([(14.9, 43.), (24., 48.842), (33.1, 43.)], 15.1, 13.392, m.sage[2])
    for z, w, h, ink in (
        (23.625, 21.414, 1.35, m.jet[1]), (24.635, 20.188, .653, m.gold[4]),
        (42.886, 18.639, .62, m.gold[3]), (43.49, 19.739, .789, m.cream)):
        b.eased((24., 4.54, z), (w, 7.751, h), .264, ink, n=2)
    for side in (-1, 1):
        turn = Matrix.Rotation(side*atan2(6., 11.55), 3, 'Y')
        q = Vector((24.+side*5.775, 12.146, 46.132))
        b.eased(q, (13.8, 23.1, 1.754), .374, m.sage[4], n=2, turn=turn)
        b.eased(q-Y*11.382, (13.92, .641, 1.972), .271, m.gold[3], n=2, turn=turn)
        for i in range(4):
            b.eased(q+(turn@Z)*.81+Y*(i*6.761-9.986),
                    (13.614, .494, .803), .182, m.sage[5], n=1, turn=turn)
        cap.eased(q+(turn@Z)*1.54, (13.679, 22.685, 1.566), .736, m.snow[6],
                  n=3, turn=turn)
        x = 24.+side*8.687
        b.bore((x, 1.422, 24.771), (x, 1.422, 42.846), .399, m.gold[4], 8)
        for z in (26., 42.):
            b.bore((x, 1.422, z-.418), (x, 1.422, z+.418), .672, m.gold[5], 8)
    b.bore((24., 1.07, 49.234), (24., 23.748, 49.234), 1.052, m.sage[4], 10)
    star(b, (24., 1.43, 45.381), 2.087, m.gold)
    clock(b, m, (24., 1.146, 33.92), 6.529, "StreetDial")


def express(m):
    """Enamel mail drop, folded envelope and the two latch hinges."""
    b = m.b
    b.front((44.333, 3.474, 17.84), (14.872, 2.744, 19.664), 1.13, m.jet[1], 3)
    b.front((44.333, 2.352, 17.88), (14., 1.564, 18.762), .76, m.gold[3], 2)
    b.front((44.333, 2.054, 17.88), (13.24, 1.522, 17.941), .571, m.red[4], 2)
    b.front((44.333, 1.198, 23.96), (10.851, .872, 1.75), .37, m.red[1], 2)
    b.front((44.333, .818, 23.96), (9.784, .311, 1.076), .187, m.jet[0], 2)
    b.eased((44.333, 1.18, 25.19), (11.43, 1.685, .583), .187, m.gold[5], n=1)
    b.front((44.333, 1.242, 17.986), (10.249, .587, 6.64), .28, m.milk[6], 2)
    for s in (-1, 1):
        for z, x in ((20.84, 0.), (15.119, 1.461)):
            b.bore((44.333+s*4.646, .95, z), (44.333+s*x, .95, 17.355+x*.418),
                   .239, m.red[2], 7)
        b.bore((44.333+s*4.686, 1.33, 10.44), (44.333+s*4.686, .634, 10.44),
               .449, m.gold[4], 8)
    for i in range(7):
        b.box(40.314+i*1.338, 1.253, 12.32, .575, .311, 1.395, m.red[2])


def ticket_bays(m):
    b = m.b
    # Paired ticket windows, radiating transoms and a continuous cast sill.
    for x in (63.35, 79.91):
        panes(b, x, 4.13, 6.913, 12.258, 11.397, m.sage, x > 70., True)
        for s in (-1, 1):
            b.bore((x+s*2.824, 2.661, 7.08), (x+s*2.824, 2.661, 18.161),
                   .17, m.gold[4], 6)
    b.eased((71.688, 2.648, 6.465), (31.843, 4.427, 1.414), .42, m.lime[6], n=2)
    b.eased((71.688, 3.074, 2.986), (30.893, 3.133, 5.899), .388, m.sage[1], n=2)
    for i in range(15):
        b.box(57.751+i*1.98, 1.468, 3.081, 1.747, .511, 4.779, m.sage[2+i%2])
    nameboard(b, m, 'GLACIER', 71.683, 2.234, 29.231, .957, m.jet[1])
    for s in (-1, 1):
        x = 71.688+s*15.62
        b.box(x, 3.552, 17.95, 1.66, 1.861, 21.45, m.milk[5])
        for z in (8.1, 23.241):
            b.eased((x, 2.753, z), (2.317, 2.285, 1.777), .319, m.gold[3], n=1)
    # A shallow trough is covered by a packed drift during the winter.
    cap = m.cap
    cap.eased((71.633, 2.183, 7.34), (31., 3.872, 1.353), .648, m.snow[6], n=3)
    g = m.garden
    for i in range(14):
        q = Vector((57.893+i*2.048, 1.322+.239*sin(i), 7.124))
        for s in (-1, 1):
            g.bore(q, q+s*X*.881+Z*(1.521+cos(i*1.463)*.585), .554, m.sage[4], 5, .15)
        if i%3 != 2:
            p = q+Z*(1.643+sin(i*4.66)*.466)
            for j in range(5):
                d = X*cos(j*pi*.4)+Z*sin(j*pi*.4)
                g.bore(p, p+d*.768-Y*.156, .225, (m.sand[5], m.red[5])[i%2], 5, .318)
            g.bore(p, p-Y*.458, .315, m.gold[6], 6)


def ends(m):
    # The 37.52-pixel waiting room terminates exactly at the covered platform.
    b = m.b
    for angle, origin in ((-pi/2., (1.92, 41.92, 0)), (pi/2., (94.08, 4.4, 0))):
        rotate(b, angle, origin)
        b.box(18.76, -.158, 2.252, 37.421, 1.214, 4.503, m.jet[2])
        b.eased((18.76, -.375, 4.739), (37.918, 1.669, 1.336), .264, m.lime[5], n=2)
        for x in (10.281, 27.304):
            panes(b, x, .149, 8.125, 12.172, 12.28, m.milk, x < 13., True)
            for s in (-1, 1):
                b.bore((x+s*2.861, -1.194, 8.311), (x+s*2.861, -1.194, 20.145),
                       .188, m.sage[2], 6)
        for x in (1.666, 18.78, 36.125):
            b.eased((x, -.469, 18.976), (1.811, 1.822, 28.927), .158, m.sage[2], n=1)
            for z in (5.134, 30.95):
                b.eased((x, -.578, z), (2.797, 2.095, 1.982), .221, m.milk[5], n=1)
        rotate(b)


def departures():
    m = Lot("departures", "Express and ticket office", 96, 64, door=24, town="Glacier Line")
    b = m.b
    # Stair nosings inside the final four source pixels. The projecting
    # clock is on the same centerline as the open cell at the door.
    m.door_at(8.821, paint=m.red, trim=m.milk)
    for p in b.points:
        p.y = .508*p.y
        p.z *= .962
    pediment(m)
    express(m)
    ticket_bays(m)
    ends(m)
    for s in (-1, 1):
        x = 24.+s*9.564
        b.eased((x, 3.134, 11.695), (2.118, 2.827, 23.017), .309, m.sage[2], n=1)
        b.eased((x, 2.965, 2.053), (2.973, 3.817, 4.085), .494, m.jet[3], n=2)
        b.eased((x, 2.841, 22.137), (2.981, 3.619, 1.691), .282, m.gold[3], n=2)
    # A thin cap drapes each bank of standing seams. Pitch and ridge
    # agree with the original platform roof in depots/station.rs.
    for s in (-1, 1):
        turn = Matrix.Rotation(-s*atan2(18.56, 32.), 3, 'X')
        # Stop the south drift behind the clock. Shorten along the
        # slope so its high edge still meets the cap at the ridge.
        spans = ((.064, 95.936, 0.),) if s > 0 else (
            (.064, 14.88, 0.), (14.88, 33.12, 4.72), (33.12, 95.936, 0.))
        for left, right, setback in spans:
            q = Vector(((left+right)*.5, 32.+15.451*s, 44.158))
            q += turn@(Z*1.081+Y*setback*.5)
            m.cap.eased(q, (right-left, 35.677-setback, 1.923), .881,
                        m.snow[6], n=3, turn=turn)
    m.cap.eased((48., 32., 54.343), (95.983, 3.692, 2.181), 1.044, m.snow[6], n=3)
    m.finish()


departures()
