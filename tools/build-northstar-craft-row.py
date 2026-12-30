"""Minneapolis craft row. The work on display faces the public sidewalk."""
from math import pi, sin
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead, ray
from northstar_districts import awning, lamp, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z, cup, jars
from northstar_navigation import panes


def shop(m, brick, trim, paint, *, arches):
    b, cap = m.b, m.cap
    right = m.door == 40
    rect = (3.464, 14.561, 60.536, 60.238)
    m.shell(rect, 42.082, brick, trim=trim, step=8.737, row=3.033)
    m.returns(rect, (8.313, 27.746), trim=m.lime, spacing=14.221, w=9.29, h=9.825)
    m.door_at(14.033, paint=paint, trim=trim)
    x = 16.161 if right else 47.839
    panes(b, x, 14.008, 7.712, 17.149, 12.623, trim, True, False)
    for q in (-1, 1):
        b.box(x+4.278*q, 12.739, 14.062, .384, .437, 12.823, trim[4])
    for q in (4.913, 28.245 if right else 35.755, 59.087):
        b.eased((q, 13.113, 20.731), (3.298, 3.688, 41.428), .391, trim[3], n=2)
        for z in (3.911, 23.686, 40.371):
            b.eased((q, 12.761, z), (4.273, 4.161, 1.645), .289, m.lime[4], n=2)
    lamp(b, m, 52.561 if right else 11.439, 13.688, 17.771, trim)
    for i in range(4):
        panes(b, 11.71+i*13.53, 14.055, 27.279, 8.581, 8.914 if arches else 10.941,
              m.lime, (i == 1) == right and i < 3, arches)
    for z, h, color, w in ((23.512, 1.162, trim[2], 1.996), (24.441, .978, trim[5], 1.319),
                           (41.713, 1.212, trim[2], 1.946), (42.866, .894, trim[5], 2.061)):
        outline(b, cap, rect, z, h, color, over=w)
    return rect


def bench(m, x, w, ink):
    b = m.b
    for s in (-1, 1):
        a = x+(w*.5-2.012)*s
        b.eased((a, 7.939, 3.073), (2.14, 6.979, 6.096), .413, ink[2], n=1)
        b.eased((a, 7.939, .531), (3.131, 8.837, .961), .224, ink[3], n=2)
    b.eased((x, 7.871, 6.234), (w, 9.323, 1.179), .373, ink[4], n=2)
    b.box(x, 4.961, 5.239, w-.754, 1.458, 1.616, ink[3])


def margaret(m, p, size):
    b = m.b
    leaf = m.c.leaf
    def stalk(q, h, r):
        b.lathe(q, [(-r*.39, r*.712, leaf[1]), (.11*h, r*.937, leaf[2]),
                    (.69*h, r, leaf[3]), (.88*h, r*.776, leaf[4]),
                    (.975*h, r*.418, leaf[5]), (h, r*.171, leaf[5])], n=10)
        for i in range(5):
            v = ray((2*i+.162)*pi/5)
            b.bend([q+v*r*.76, q+v*r*.99+Z*h*.51, q+v*r*.81+Z*h*.87,
                    q+v*r*.381+Z*h*.969], r*.078, leaf[5], 4)
    b.lathe(p, [(z*size, r*size, ink) for z,r,ink in ((0., 2.066, m.red[2]),
             (.761, 2.371, m.brick[4]), (3.325, 2.966, m.brick[5]), (3.416, 3.291, m.sand[3]),
             (4.237, 3.372, m.sand[4]), (4.562, 2.897, m.c.ash[1]))], n=15)
    q = p+Z*4.441*size
    stalk(q, 12.743*size, 1.732*size)
    for side, height in ((1, 6.156), (-1, 3.253)):
        u = q+Z*height*size
        t = u+(X*(side*3.683)+Z*1.531)*size
        b.bend([u, u+X*(side*2.161*size), t-Z*.879*size-X*(side*.419*size), t],
               1.138*size, leaf[3], 8)
        stalk(t, 3.912*size, 1.193*size)
    a = q+Z*12.342*size
    for j in range(6):
        bead(b, a, (ray(j*pi/3)*1.641+Z*1.66)*size, .817*size, m.red[3:5])
    bead(b, a, Z*2.11*size, .762*size, m.gold[3:5])


def rooftop():
    m = Lot("seedtray", "Garden Flat", 64, 64, door=40, town="Minneapolis")
    b, cap = m.b, m.cap
    rect = shop(m, m.lime, m.sage, m.red, arches=False)
    outline(b, cap, rect, 43.718, 1.193, m.sage[3], over=1.86, snow=m.snow[5])
    bench(m, 16.189, 23.215, m.c.ash)
    margaret(m, Vector((15.91, 7.823, 6.82)), .872)
    for s in (-1, 1):
        cup(b, 16.17+s*7.922, 6.623, 6.822, m.blue if s<0 else m.red, 1.14, s=s)
    m.shed((27.279, 2.198, 53.712, 14.327), 26.523, 3.52, m.sage, trim=m.sand, count=6)
    # Cedar growers' frames and the rolling glass cover of the roof garden.
    for a, q in [((5., 15.), (59., 15.)), ((5., 15.), (5., 58.)),
                 ((59., 15.), (59., 58.)), ((5., 58.), (59., 58.))]:
        m.rail((*a, 44.84), (*q, 44.84), h=5.113, trim=m.sage, pitch=4.467)
    for i in range(5):
        x = 13.565+i*9.162
        margaret(m, Vector((x, 23.363, 44.832)), .598+.242*sin(i*2.762)**2)
    b.eased((32., 43.306, 47.119), (44.012, 22.634, 4.519), .471, m.sand[3], n=2)
    for i in range(6):
        x = 13.892+i*7.243
        for s in (-1, 1):
            turn = Matrix.Rotation(-s*.576, 3, "X")
            b.eased((x, 43.291+5.724*s, 52.841), (6.971, 13.61, .792), .251,
                    m.glaze[4+i%2], n=1, turn=turn)
            b.eased((x+3.461, 43.291+5.724*s, 53.141), (.55, 13.637, .874),
                    .147, m.sage[2], n=1, turn=turn)
    b.bore((9.751, 43.29, 56.427), (54.49, 43.29, 56.427), .537, m.lime[6], 7)
    cap.eased((32., 43.29, 57.008), (44.115, 3.773, 1.182), .497, m.snow[6], n=2)
    m.finish()


def bindery():
    m = Lot("giltedge", "Bookbinder", 64, 64, door=40, town="Minneapolis")
    b, cap = m.b, m.cap
    shop(m, m.brick, m.jet, m.sage, arches=True)
    seamed_roof(b, cap, m, (1.471, 11.629, 62.529, 62.54), 44.11, 12.387, m.plum, m.lime, bays=6)
    m.port((32., 12.096, 47.941), 3.312, m.gold, lit=True)
    m.stack(50.81, 42.338, 47.278, 59.948, m.brick)
    m.shed((26.713, 2.403, 53.197, 14.318), 24.774, 2.161, m.jet, trim=m.gold, count=6)
    nameboard(b, m, 'BINDERY', 39.327, 8.718, 28.232, .857, m.plum[1])
    for x in (30.34, 48.213):
        b.bore((x, 8.803, 23.166), (x, 8.803, 30.236), .441, m.jet[3], 8)
    # A laying press with a sliding platen over a gilded atlas.
    bench(m, 16.322, 23.519, m.c.ash)
    for x in (6.673, 25.971):
        b.bore((x, 7.474, 6.153), (x, 7.474, 18.836), .779, m.jet[2], 10)
        b.bore((x, 7.474, 17.541), (x, 7.474, 19.021), 1.131, m.gold[3], 8)
    b.eased((16.322, 7.472, 17.18), (21.657, 4.118, 1.924), .391, m.jet[2], n=2)
    b.eased((16.322, 7.472, 11.823), (21.511, 7.446, 1.673), .421, m.sand[3], n=2)
    b.bore((16.322, 7.472, 12.416), (16.322, 7.472, 20.731), .923, m.gold[4], 10)
    for i in range(7):
        b.hoop((16.322, 7.472, 13.41+.922*i), 1.013, .196, m.gold[2], n=9, sides=5)
    b.bore((10.293, 7.472, 20.599), (22.351, 7.472, 20.599), .632, m.c.ash[4], 10)
    for i in range(2):
        p = Vector((16.322, 7.369, 7.811+2.061*i))
        b.eased(p, (14.167, 7.723, 2.019), .359, (m.sage, m.red)[i][3], n=2)
        b.eased(p-Y*.126, (13.681, 7.982, 1.175), .137, m.c.paper[4], n=1)
    # Leather spines on the blade sign read in both directions.
    b.eased((8.967, 9.023, 29.132), (11.407, 9.142, 1.065), .291, m.c.ash[2], n=1)
    for j in range(4):
        b.book((5.15+j*2.536, 8.837, 29.592), (2.39, 7.351, 9.155+(j*2)%3),
               (m.sage, m.plum, m.blue, m.red)[j])
    m.finish()


def scarves():
    m = Lot("silkscreen", "Pattern Studio", 64, 64, door=24, town="Minneapolis")
    b, cap, dye = m.b, m.cap, m.c.iris
    shop(m, m.plum, dye, m.blue, arches=False)
    m.hip((1.712, 12.881, 62.288, 62.047), 44.719, 12.835, dye, trim=m.sand)
    m.stack(10.383, 41.14, 45.277, 57.164, m.plum)
    bench(m, 47.784, 24.313, m.sand)
    for j, ink in enumerate((m.blue, dye, m.glaze, m.red)):
        jars(b, 39.372+5.461*j, 7.536, 6.841, 4.151+j%2, 2.176, ink)
    awning(b, cap, m, 23.523, 14.335, 25.909, 26.811, 11.673, 3.632, 7, dye, m.milk)
    # A striped scarf over a round drying rail. Its two tails split in the
    # breeze. Print each ribbon on both sides with a narrow contrasting selvedge.
    b.bore((37.491, 7.926, 37.957), (59.67, 7.926, 37.957), .731, m.sand[3], 9)
    for x in (38.177, 58.984):
        b.bore((x, 7.926, 37.957), (x, 14.766, 37.957), .527, m.jet[3], 7)
    for j, tones in enumerate(((m.blue, m.glaze, m.milk, dye), (m.red, m.sand, m.milk, dye))):
        def point(t, u):
            x = 43.795+9.476*j+u*4.11+1.034*sin(t*6.59)
            y = 6.967-2.739*t+.86*sin(t*7.441+u*.492)
            return Vector((x, y, 38.374-(23.316-j*3.537)*t))
        for k in range(21):
            a, d = k/21., (k+1)/21.
            shade = tones[(0, 0, 1, 1, 2, 0, 0, 3, 2)[k%9]][5]
            for u, v in ((-1., -.862), (-.862, -.235), (-.235, .427), (.427, .87), (.87, 1.)):
                b.prism([point(a, u), point(d, u), point(d, v), point(a, v)], -Y*.338,
                        shade if max(abs(u), abs(v)) < .99 else tones[2][5])
        for k in range(9):
            p = point(1., k*.238-.951)
            b.bore(p, p-Z*1.583, .182, tones[2][5], 6)
    star(b, (23.987, 11.867, 33.938), 6.581, m.gold)
    m.finish()


def lens(m, origin, v, r):
    b = m.b
    p = Vector(origin)
    axis = Vector(v).normalized()
    b.lathe(p, [(-1.312*r, .652*r, m.gold[2]), (-1.267*r, .697*r, m.gold[4]),
                (-.27*r, .803*r, m.jet[2]), (.111*r, .991*r, m.jet[4]),
                (1.124*r, r, m.sage[2]), (1.191*r, r*1.074, m.gold[4]),
                (1.491*r, r*1.054, m.gold[5]), (1.531*r, .872*r, m.jet[1]),
                (1.493*r, .767*r, m.pane[3]), (1.604*r, .559*r, m.glaze[4])], n=18, axis=axis)
    bead(b, p+axis*(1.612*r)+Z*.321*r, axis*r*.131, .224*r, m.milk[4:6], sides=9)


def survey():
    m = Lot("sandbar", "River Naturalist", 64, 64, door=24, town="Minneapolis")
    b, cap = m.b, m.cap
    rect = shop(m, m.brick, m.sage, m.sand, arches=True)
    outline(b, cap, rect, 43.724, 1.211, m.sage[2], over=1.831, snow=m.snow[5])
    for a, q in [((5., 15.), (59., 15.)), ((5., 15.), (5., 58.)),
                 ((59., 15.), (59., 58.)), ((5., 58.), (59., 58.))]:
        m.rail((*a, 44.883), (*q, 44.883), h=5.201, trim=m.jet)
    # Two brass eyepieces pivot together over the viewing platform.
    b.lathe((32., 36., 44.714), [(0., 6.672, m.jet[1]), (1.323, 6.873, m.sage[2]),
            (2.172, 3.28, m.sage[4]), (10.14, 2.295, m.sage[2]),
            (11.317, 3.321, m.gold[4]), (12.213, 3.342, m.jet[3])], n=14)
    b.bore((19.614, 36., 57.346), (44.386, 36., 57.346), 1.373, m.jet[4], 12)
    for s in (-1, 1):
        x = 32.+5.899*s
        lens(m, (x, 36., 58.711), (0., -1., .151), 4.984)
        b.bore((32.+11.811*s, 36., 57.348), (32.+11.811*s, 46.771, 50.724), .728, m.jet[2], 8)
    m.shed((10.337, 2.41, 36.813, 14.112), 25.653, 3.366, m.sage, trim=m.sand, count=6)
    # Depth staff and a swinging brass field glass sign at the window.
    bench(m, 47.661, 20.354, m.c.ash)
    b.eased((58.242, 6.821, 11.273), (2.146, 2.528, 22.517), .273, m.lime[5], n=2)
    for k in range(11):
        b.box(58.242, 5.549, k*1.889+1.272, 1.832 if k%5 == 0 else .947, .38, .482,
              m.red[4] if k%5 == 0 else m.jet[2])
    for j, ink in enumerate((m.glaze, m.sage, m.blue)):
        jars(b, 40.791+j*6.223, 7.385, 6.819, 6.541-j*1.329, 2.39, ink)
    b.bore((36.538, 9.211, 34.165), (58.419, 9.211, 34.165), .632, m.jet[3], 9)
    for s in (-1, 1):
        x = 47.743+s*5.017
        b.bore((x, 10.941, 34.165), (x, 16.491, 34.165), .732, m.jet[2], 8)
        lens(m, (x, 9.811, 34.165), (0., -1., 0.), 4.426)
    m.finish()


rooftop()
bindery()
scarves()
survey()
