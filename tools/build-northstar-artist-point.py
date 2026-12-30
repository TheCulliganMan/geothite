"""Artist Point. Grand Marais field station, studio and boathouse."""
from math import atan2, cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_bluff_stores import paddle
from northstar_canalstone import lantern
from northstar_districts import awning, lamp, nameboard, outline, seamed_roof, shingled_pitch
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes
from northstar_shipyard import life_ring


def paintbox(m):
    b = m.b
    # A maple palette with a dark thumb hole and seven wet daubs.
    c = Vector((28.376, 5.148, 39.767))
    path = []
    for i in range(36):
        a = tau*i/36.
        x = c.x+10.081*cos(a)
        z = c.z+6.592*sin(a)+.221*(x-c.x)+1.255*cos(3*a)
        path.append((x, z))
    b.relief(path, 7.148, 1.821, m.sand[1])
    b.relief(path, 5.419, .797, m.sand[5])
    b.bore(c+X*5.-Y*.327, c+X*5.-Y*.837, 1.329, m.sand[1], 12, 1.028)
    for i, ink in enumerate([m.plum, m.red, m.sand, m.gold, m.sage, m.blue, m.jet]):
        a = .735+.607*i
        x = 7.556*cos(a)
        p = c+X*x+Z*(4.536*sin(a)+x*.221+.499*cos(3*a))
        b.lathe(p, [(.359, 1.257, ink[4]), (.68, 1.394, ink[5]),
                    (1.156, 1.177, ink[5]), (1.439, .392, ink[6])], 9, axis=-Y)
    v = (X*1.794+Z).normalized()
    b.lathe(c-Y*1.978-Z*2.246, [(-13.434, .22, m.red[1]), (-8.028, .532, m.red[4]),
            (4.24, .872, m.red[5]), (4.39, .956, m.gold[5]), (7.08, 1.156, m.gold[2]),
            (7.61, 1.157, m.gold[4]), (8.87, 1.398, m.jet[2]), (10.746, 1.042, m.pane[5]),
            (13.63, .175, m.pane[4])], 9, axis=v)


def easel(m):
    b = m.b
    q = Vector((48.32, 5.358, 10.928))
    for i in (-1, 1):
        b.bore(q+X*(i*6.727)-Z*10.707, q+Z*10.741+X*(i*.511), .557, m.sand[2], 7)
    b.bore(q+Y*5.082-Z*10.707, q+Z*10.741, .681, m.sand[2], 7)
    b.eased(q-Y*.841, (14.286, 1.19, 11.683), .317, m.sand[4], n=2)
    b.eased(q-Y*1.404, (13.058, .463, 10.818), .246, m.lime[7], n=1)
    b.box(48.32, 4.126, 4.511, 15.636, 3.894, 1.187, m.sand[2])
    # A half-painted agate. Uneven bands radiate from an off-center core.
    for j, color in enumerate((m.plum[2], m.sand[4], m.milk[6], m.red[4], m.sand[5], m.plum[5])):
        radius = 4.496-.718*j
        band = []
        for k in range(23):
            a = tau*k/23
            w = radius*(1+.086*sin(3*a)+.075*cos(2*a))
            band.append((q.x+w*1.083*cos(a)+.124*j, q.z+w*sin(a)-.11*j))
        b.relief(band, 3.857-.116*j, .129, color)
    b.box(48.32, 3.968, 16.837, 4.92, 1.83, 1.187, m.sand[3])
    b.bore((48.32, 4.16, 16.89), (48.32, 2.564, 16.89), .736, m.gold[4], 8)
    b.lathe((57.597, 6.428, .071), [(0., 1.831, m.jet[3]), (4.521, 2.039, m.jet[4]),
            (4.697, 2.289, m.gold[4]), (5.083, 1.852, m.gold[3])], n=10)
    for k, ink in enumerate((m.red, m.sage, m.blue)):
        direction = Vector(((k-1)*.167, .067*cos(k), 1.)).normalized()
        b.lathe((57.597+(k-1)*.945, 6.428, 4.147), [(0., .324, m.sand[5]),
                (5.375+k, .396, m.gold[3]), (6.674+k, .432, m.gold[5]),
                (7.35+k, .669, ink[4]), (9.03+k, .141, ink[5])], 7, axis=direction)


def studio():
    m = Lot("paintbox", "Agate Studio", 64, 64, door=24, town="Grand Marais")
    b, cap = m.b, m.cap
    rect = (4.52, 11.632, 59.536, 59.694)
    m.shell(rect, 30.694, siding=m.red, trim=m.milk, row=2.773)
    m.returns(rect, [7.2], m.sage, spacing=15.981, w=11.37, h=14.8, arch=True)
    m.door_at(11.083, paint=m.blue, trim=m.milk, glass=m.warm)
    for x in (39.678, 51.476):
        panes(b, x, 11.257, 7.743, 9.158, 14.716, m.milk, x < 45., False)
    awning(b, cap, m, 45.431, 10.937, 26.486, 25.278, 6.42, 1.766, 7, m.sage, m.milk)
    b.eased((11.655, 10.842, 15.272), (3.731, 3.529, 28.839), .336, m.sage[2], n=2)
    lamp(b, m, 11.64, 8.716, 18.208, m.jet)
    m.shed((13.775, 3.118, 33.986, 11.19), 26.865, 2.411, m.blue)
    shingled_pitch(b, cap, m, (1.67, 4.593, 62.33, 62.367), 30.708, 22.462,
                   m.red, m.jet, m.milk, seed=22)
    # Dark mullions frame a pair of bright painter's skylights.
    turn = Matrix.Rotation(atan2(22.462, 30.33), 3, 'Y')
    p = Vector((46.6, 28.713, 42.434))+turn@Z*1.562
    b.eased(p, (19.315, 21.881, 2.5), .517, m.sage[2], n=3, turn=turn)
    for i in range(3):
        for j in (-1, 1):
            c = p+turn@Vector((j*4.438, (i-1)*6.659, 1.298))
            b.eased(c, (8.137, 6.023, .443), .186, m.pane[3+(i+j)%3], n=1, turn=turn)
    m.stack(14.286, 48.736, 32.03, 49.713, m.plum)
    paintbox(m)
    easel(m)
    m.finish()


def channel_marker(m, p, r, color):
    b = m.b
    b.lathe(p, [(a*r, d*r, ink) for a, d, ink in (
        (0., .794, m.jet[1]), (.37, .948, m.jet[3]), (.747, 1., color[4]),
        (1.274, .965, color[5]), (1.826, .828, m.milk[6]), (2.86, .464, color[4]),
        (3.024, .536, m.jet[2]), (3.325, .283, m.jet[2]))], n=12)
    b.hoop(Vector(p)+Z*r*3.658, r*.353, r*.102, m.jet[3], axis=Y, n=12, sides=5)


def boathouse():
    m = Lot("leeshore", "Fisher House", 64, 64, door=24, town="Grand Marais")
    b, cap = m.b, m.cap
    rect = (4.074, 12.422, 59.926, 59.732)
    m.shell(rect, 31.781, siding=m.blue, trim=m.lime, row=2.381)
    m.returns(rect, [7.481], m.milk, w=10.317, h=13.816)
    m.door_at(11.984, paint=m.red, trim=m.milk)
    m.shed((11.957, 3.247, 35.224, 11.911), 27.751, 3.698, m.sage, trim=m.milk)
    lamp(b, m, 10.537, 10.721, 18.238, m.jet)
    for i in range(4):
        b.eased((46.217, 7.227+i*1.441, .591), (26.447, 1.376, 1.093), .133,
                m.sand[2+i%2], n=1)
    panes(b, 45.529, 11.934, 9.483, 16.135, 12.48, m.milk, True, True)
    for j in range(3):
        b.box(40.+5.473*j, 9.926, 6.436, 2.184, 2.861, 10.387, m.sand[3])
    b.eased((45.212, 8.433, 9.627), (21.821, 1.843, 2.182), .281, m.sand[3], n=2)
    b.eased((45.212, 8.412, 3.817), (21.781, 1.851, 1.826), .241, m.sand[2], n=1)
    for i, paint in enumerate([m.red, m.sage, m.red]):
        paddle(b, m, 37.229+i*4.386, 6.592-i*.437, 11.747, -.126+i*.194, paint, .779)
    for x, y, r, ink in [(56.011, 6.75, 3.432, m.red), (51.115, 3.821, 2.414, m.sage)]:
        channel_marker(m, (x, y, .064), r, ink)
    for i in range(4):
        b.hoop((8.216, 5.095, .497+i*.819), 3.652, .476, m.sand[5], n=18, sides=6)
    seamed_roof(b, cap, m, (1.493, 5.676, 62.507, 62.073), 31.753, 18.653,
                m.sage, m.milk, bays=10)
    b.front((32., 7.613, 37.294), (26., 2.941, 8.84), .659, m.blue[3], 2)
    life_ring(b, m, (32., 4.828, 38.793), 6.617)
    for s in (-1, 1):
        b.bore((32.+6.177*s, 4.89, 37.239), (32.+14.324*s, 6.559, 37.239),
               .447, m.milk[4], 8)
        m.port((32.+12.264*s, 6.396, 37.351), 2.572, m.gold, lit=True, bars=False)
    m.stack(14.893, 45.371, 37.402, 46.872, m.brick, 2.316)
    m.finish()


def field():
    m = Lot("pointstation", "Field Station", 96, 64, door=40, town="Grand Marais")
    b, cap = m.b, m.cap
    rect = (4.043, 10.54, 91.957, 59.693)
    m.shell(rect, 39.696, siding=m.sage, trim=m.milk, row=2.641)
    m.returns(rect, [8.4, 25.498], m.milk, spacing=14.7, w=9.742, h=10.318)
    m.hip((1.733, 6.146, 94.267, 62.177), 40.756, 13.279, m.red, ridge=(.58, .134))
    for x in (11.646, 24.796, 55.643, 68.422, 81.487):
        for z in (8.73, 26.):
            panes(b, x, 10.117, z, 9.611, 10.934, m.milk, x < 16. or x>70., False)
    for z in (21.714, 38.56):
        outline(b, cap, rect, z, 1.102, m.jet[3], over=1.287)
    m.door_at(9.768, paint=m.red, trim=m.lime, double=True)
    for x in (27.38, 52.62):
        lamp(b, m, x, 8.826, 15.539, m.jet)
    m.shed((24.261, 2.463, 55.733, 10.335), 28.196, 3.716, m.sage, trim=m.lime)
    nameboard(b, m, 'FIELD STATION', 40., 7.324, 31.729, .784, m.jet[1])
    # Signal glass in the cupola and its smaller, wick-lit spare by the stairs.
    b.lathe((41., 32.632, 49.891), [(0., 11.347, m.jet[3]), (5.231, 11.63, m.jet[2]),
            (5.78, 11.93, m.milk[5]), (6.39, 11.91, m.milk[6])], n=16)
    lantern(m, 41., 32.632, 55.314, 8.575, 13.273, m.red, m.milk)
    lantern(m, 16.152, 5.493, .071, 3.931, 11.185, m.sage, m.jet)
    # Brass compass set into a standing chart case and colored pennants.
    b.front((70.348, 7.526, 9.846), (21.794, 3.428, 17.426), .779, m.jet[3], 2)
    b.front((70.348, 5.947, 10.31), (19.791, .943, 15.318), .532, m.lime[6], 2)
    b.hoop((70.348, 5.221, 10.31), 6.123, .471, m.gold[4], axis=Y, n=20, sides=6)
    star(b, (70.348, 5.151, 10.31), 7.34, m.blue)
    for x in (61.621, 79.16):
        b.bore((x, 7.184, 0.), (x, 7.184, 5.326), 1.093, m.jet[3], 8)
    b.bore((87.886, 5.736, 0.), (87.886, 5.736, 41.038), .681, m.jet[3], 8, .441)
    for i, ink in enumerate((m.red, m.sand, m.blue)):
        z = 39.979-i*5.682
        b.relief([(87.769, z-.149), (79.031, z-1.211), (87.769, z-4.891)],
                 5.577, .288, ink[5])
    m.finish()


studio()
boathouse()
field()
