"""Music Room and Community Kitchen on their original Minneapolis lots."""
from math import cos, pi, sin
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_districts import awning, lamp, nameboard, outline
from northstar_docks import barrel_roof
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes


def river_block(m, music):
    b, cap = m.b, m.cap
    trim = m.jet if music else m.sage
    brick = m.plum if music else m.brick
    rect = (4.162, 16.284, 123.838, 91.479)
    m.shell(rect, 54.172, brick, trim=trim, step=9.646, row=3.744)
    m.returns(rect, [8.64, 30.32], trim=m.milk, w=10.012, h=12.08, spacing=16.845, arch=True)
    for h, thickness, frame, reach in ((5.472, .747, m.lime[4], .958),
                                       (24.139, 1.811, trim[2], 1.628),
                                       (25.882, .871, m.gold[4], 1.936),
                                       (49.697, .942, trim[3], 1.18),
                                       (52.863, 2.284, trim[2], 1.857),
                                       (55.074, .968, m.gold[4], 2.044)):
        outline(b, cap, rect, h, thickness, frame, over=reach)
    m.cornice(rect, 52.862, trim=m.lime, step=5.517)
    for x in (6.174, 43.964, 69.816, 106.184, 121.714):
        w = 3.424 if x == 43.964 else 4.521
        b.eased((x, 14.279, 26.465), (w, 5.554, 52.714), .486, trim[2], n=2)
        b.eased((x, 12.149, 27.736), (w*.486, 1.744, 40.188), .414,
                m.gold[4] if music else m.lime[5], n=2)
        for h in (3.279, 24.57, 49.577):
            b.eased((x, 13.715, h), (w+.869, 6.162, 2.794), .403, m.lime[4], n=2)
    for i, x in enumerate((16.55, 33.735, 56.908, 114.156)):
        w = (11.438, 11.438, 15.835, 7.945)[i]
        panes(b, x, 15.798, 8.611, w, 13.37, trim, i in (1, 2), False)
        panes(b, x, 15.798, 30.727, w, 11.06, m.lime, music != (i%2 == 0), True)
    m.door_at(15.782, paint=m.blue if music else m.red, trim=trim, double=True)
    for x in (74.71, 101.29):
        b.eased((x, 10.549, 12.413), (2.08, 2.514, 24.711), .338, trim[2], n=2)
        b.eased((x, 10.549, 2.516), (3.726, 3.916, 5.018), .381, m.lime[4], n=2)
        lamp(b, m, x, 9.114, 18.41, trim)
    for i in range(3):
        panes(b, 77.9+i*10.1, 15.498, 30.44, 7.435, 14.317, m.milk, i == 1, False)
    return rect


def river_sign(m):
    # Copper sun above a set of glass waves, as in the painted concert poster.
    b = m.b
    p = Vector((30.231, 11.343, 41.497))
    b.bore(p+4.971*Y, p, 13.382, m.jet[2], 32)
    b.hoop(p, 12.942, .715, m.gold[3], axis=Y, n=36)
    for q in range(9):
        a = pi*q/8.
        v = Vector((cos(a), 0., sin(a)))
        b.bore(p+v*7.203, p+v*11.365, .557, m.gold[4], 7)
    b.lathe(p, [(-1., 5.785, m.sand[3]), (.081, 5.817, m.gold[3]), (1.122, 5.164, m.sand[4]),
                (1.866, 4.012, m.gold[5]), (2.151, 2.23, m.cream)], n=24, axis=-Y)
    for row in range(3):
        b.bend([p+Vector((u*1.01*(1.-.127*row), -2.28, -2.623-3.12*row+.881*sin(u*.665+row)))
                for u in range(-10, 11)], .817, [m.sea, m.glaze[5], m.blue[5]][row], 7)
    b.eased((30.231, 13.199, 27.714), (29.984, 6.137, 1.131), .291, m.gold[4], n=2)


def keyboard(m):
    """One folding piano fallboard above the entrance. No playback or notation."""
    b, cap = m.b, m.cap
    b.eased((88., 9.318, 24.445), (33.031, 13.409, 2.301), .537, m.jet[1], n=2)
    turn = Matrix.Rotation(.455, 3, "X")
    p = Vector((88., 8.81, 26.129))
    for i in range(14):
        q = p+X*((i-6.5)*2.206)
        b.eased(q, (2.118, 13.894, 1.437), .251, m.milk[6], n=1, turn=turn)
        if i%7 not in (2, 6):
            b.eased(q+X*1.094+turn@(Y*2.629+Z*1.028), (1.316, 8.193, 1.486), .256,
                    m.jet[1], n=2, turn=turn)
    for sign in (-1, 1):
        q = p+X*(16.236*sign)
        b.eased(q, (1.771, 14.433, 2.34), .343, m.gold[4], n=2, turn=turn)
        cap.eased(q+turn@(Z*1.639), (2.274, 14.172, 1.311), .536,
                  m.snow[6], n=2, turn=turn)
    for y in (5.016, 13.375):
        b.bore((71.97, y, 24.049), (104.03, y, 24.049), .658, m.gold[3], 8)
    nameboard(b, m, "MUSIC", 88., 9.637, 36.311, 1.436, m.jet[1], m.cream)
    for x in (75.93, 100.07):
        b.bore((x, 10.357, 33.511), (x, 16.79, 37.731), .516, m.jet[3], 8)


def concert():
    m = Lot("downbeat", "Music Room", 128, 96, door=88, town="Minneapolis")
    b, cap = m.b, m.cap
    river_block(m, True)
    keyboard(m)
    river_sign(m)
    # An organ-pipe screen on the casting hall continues into a glass roof.
    barrel_roof(m, (3.33, 13.728, 124.67, 93.281), 56.231, 23.871, m.blue, ribs=10, glass=True)
    for i in range(-10, 11):
        x, h = 64.+i*4.715, 20.713-abs(i)*1.274
        b.lathe((x, 11.173, 55.32), [(0., 1.52, m.gold[2]), (1.824, 1.738, m.gold[4]),
                 (h-1.163, 1.738, m.gold[4+i%2]), (h-.596, 1.947, m.gold[5]),
                 (h, 1.945, m.jet[2])], n=10)
        b.front((x, 9.584, 58.938), (1.631, .584, 2.372), .332, m.jet[2], 2)
        cap.bore((x, 11.173, 55.142+h), (x, 11.173, 56.071+h), 2.05, m.snow[6], 10)
    star(b, (64., 8.251, 65.132), 7.382, m.milk)
    b.eased((64., 11.131, 55.748), (108.45, 6.286, 2.31), .46, m.jet[3], n=2)
    m.shed((8.17, 4.913, 66.427, 15.446), 25.116, 3.761, m.blue, trim=m.gold, count=12)
    for x in (16.28, 33.496, 56.782):
        b.eased((x, 6.219, 3.631), (14.314, 5.118, 1.16), .512, m.sand[3], n=2)
        for s in (-1, 1):
            b.bore((x+s*5.72, 6.217, .038), (x+s*5.72, 6.217, 3.61), .773, m.jet[2], 8)
        cap.eased((x, 6.18, 4.713), (14.391, 4.981, 1.521), .575, m.snow[6], n=2)
    m.finish()


def cookware(m):
    """A copper stockpot around the flue, with riveted handles and a wooden spoon."""
    b, cap = m.b, m.cap
    p = Vector((33.738, 34.736, 56.793))
    b.lathe(p, [(-.535, 13.687, m.jet[1]), (2.19, 14.632, m.jet[2]),
                (3.011, 14.444, m.gold[2]), (5.142, 16.482, m.sand[3]),
                (15.714, 16.482, m.sand[4]), (16.214, 17.14, m.gold[5]),
                (17.014, 17.438, m.gold[3]), (17.421, 16.612, m.lime[5]),
                (18.673, 16.483, m.jet[2]), (20.831, 12.027, m.jet[4]),
                (21.624, 6.123, m.jet[5]), (21.971, 2.658, m.jet[3]),
                (23.307, 2.412, m.jet[2]), (24.183, 3.817, m.gold[3]),
                (25.524, 3.711, m.gold[4]), (25.741, 2.635, m.jet[1])], n=36)
    for s in (-1, 1):
        b.bend([p+Vector((s*u, v, 13.379+.283*v)) for u, v in
                ((14.713, -5.014), (20.743, -5.64), (22.237, -4.334), (22.237, 4.334),
                 (20.743, 5.64), (14.713, 5.014))], 1.292, m.jet[2], 10)
        for y in (-5.014, 5.014):
            b.bore(p+Vector((s*14.82, y, 13.379+.283*y)),
                   p+Vector((s*17.558, y, 13.379+.283*y)), 1.981, m.gold[4], 10)
    cap.lathe(p, [(18.739, 16.117, m.snow[4]), (19.557, 16.328, m.snow[5]),
                  (22.12, 12.438, m.snow[6]), (23.122, 5.08, m.snow[6])], n=28)
    u = p+Vector((-9.375, 8.21, 18.21))
    v = p+Vector((-15.864, 10.911, 41.017))
    b.bore(u, v, 1.019, m.sand[4], 9)
    b.relief([(v.x+3.555*cos(i*pi/12)-1.424*sin(i*pi/12), v.z+5.835*sin(i*pi/12))
              for i in range(24)], v.y+.614, 1.453, m.sand[4])
    b.relief([(v.x+2.835*cos(i*pi/12)-1.241*sin(i*pi/12), v.z+4.881*sin(i*pi/12))
              for i in range(24)], v.y-.792, .119, m.sand[3])


def soup(m):
    b, cap = m.b, m.cap
    b.eased((37., 10.534, 7.31), (54.144, 9.156, 7.824), .694, m.sage[2], n=2)
    b.eased((37., 9.813, 11.619), (55.183, 10.446, 1.457), .49, m.sand[4], n=2)
    for i in range(5):
        x = 16.538+i*10.296
        b.front((x, 5.873, 7.273), (9.417, .987, 5.343), .511, m.sage[4], 2)
        b.eased((x, 9.373, 1.86), (7.92, 5.533, 3.691), .378, m.c.ash[2], n=2)
        p = Vector((x, 8.414, 12.319))
        b.lathe(p, [(0., 1.616, m.milk[4]), (.574, 1.72, m.red[4]),
                    (1.751, 2.711, m.milk[6]), (2.94, 3.076, m.milk[5]),
                    (3.25, 3.036, m.red[3]), (3.191, 2.713, m.sand[4])], n=16)
        b.bore(p+Z*3.145, p+Z*3.264, 2.613, m.c.sun[3], 16)
        for j in range(4):
            a = (i+j)*2.135
            q = p+Vector((cos(a), sin(a), 0.))*1.44
            b.bore(q+Z*3.16, q+Z*3.527, .426, (m.c.leaf, m.red, m.milk)[j%3][4], 6)
        b.bore(p+Z*3.118+X*1.52, p+Z*6.366+X*3.778, .292, m.lime[6], 7)
    awning(b, cap, m, 37.82, 15.183, 26.144, 59.29, 12.873, 4.877, 13, m.red, m.milk)
    for x in (12.116, 62.647):
        b.bore((x, 3.15, .013), (x, 3.15, 21.371), .497, m.sage[2], 9)
    nameboard(b, m, "KITCHEN", 88., 8.931, 30.638, 1.027, m.red[2], m.milk[6])
    m.shed((70.549, 3.164, 105.451, 15.437), 26.883, 2.574, m.sage, trim=m.milk)
    for x in (74.841, 101.159):
        b.bore((x, 9.444, 26.174), (x, 9.444, 30.423), .628, m.gold[4], 7)


def kitchen():
    m = Lot("stockpot", "Community Kitchen", 128, 96, door=88, town="Minneapolis")
    b, cap = m.b, m.cap
    rect = river_block(m, False)
    outline(b, cap, rect, 55.949, 1.117, m.sage[2], over=1.245, snow=m.snow[6])
    m.rail((57.421, 17.676, 57.059), (120.961, 17.676, 57.059), trim=m.sage)
    m.rail((120.961, 17.676, 57.059), (120.961, 88.912, 57.059), trim=m.sage)
    m.rail((120.961, 88.912, 57.059), (7.058, 88.912, 57.059), trim=m.sage)
    b.eased((85.796, 57.874, 62.293), (52.111, 40.187, 12.328), 1.143, m.sage[2], n=2)
    m.hip((57.913, 36.119, 113.679, 79.629), 69.373, 9.728, m.red, ridge=(.464,.103))
    for i in range(5):
        panes(b, 65.711+i*10.04, 37.437, 59.337, 7.848, 7.304, m.lime, i%3==0, False)
    soup(m)
    cookware(m)
    m.finish()


concert()
kitchen()
