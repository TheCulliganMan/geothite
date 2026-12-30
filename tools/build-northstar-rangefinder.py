"""The Grand Rapids Survey Depot, surveyor's level and forest lookout."""
from math import atan2, cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_districts import lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate


def gambrel(m):
    """A standing-seam gambrel with a brass fanlight under each peak."""
    b, cap = m.b, m.cap
    path = [(2.794, 33.162), (13.714, 51.426), (48., 57.691),
            (82.286, 51.426), (93.206, 33.162)]
    b.relief(path, 60.812, 51.416, m.red[2])
    for y in (8.433, 61.271):
        for j in range(6):
            x = 8.741+j*2.612
            h = 6.694+j*1.784
            for s in (-1, 1):
                b.box(48.+s*(48.-x), y, 33.612+h*.5, 1.961, 2.556, h, m.red[3+j%2])
        b.eased((48., y, 34.139), (85.441, 4.269, 1.865), .298, m.lime[6], n=2)
    for (x, z), (u, h) in zip(path, path[1:]):
        pitch = Matrix.Rotation(-atan2(h-z, u-x), 3, "Y")
        middle = Vector(((x+u)/2., 33.729, (z+h)/2.))
        span, up = ((u-x)**2+(h-z)**2)**.5, pitch@Z
        b.eased(middle, (span+1.663, 57.748, 1.816), .323, m.sage[2], n=2, turn=pitch)
        for k in range(9):
            a = middle+Y*((k-4.)*6.345)
            b.eased(a+up*.815, (span+.376, 6.433, .677), .183,
                    m.sage[3+(k*7)%3//2], n=1, turn=pitch)
            b.eased(a+up*1.187-Y*3.144, (span+.666, .416, .577), .161,
                    m.sage[5], n=1, turn=pitch)
        for d in (-28.649, 28.649):
            b.eased(middle+Y*d, (span+1.843, 1.714, 2.861), .244,
                    m.jet[2], n=1, turn=pitch)
            b.eased(middle+Y*(1.026*d), (span+1.467, .946, 1.07), .241,
                    m.gold[3], n=1, turn=pitch)
        cap.eased(middle+up*1.923, (span+.913, 57.969, 1.924), .842,
                  m.snow[6], n=3, turn=pitch)
    for x, z in path[1:-1]:
        b.bore((x, 4.434, z+.827), (x, 62.72, z+.827), 1.125, m.sage[5], 10)
        cap.bore((x, 4.827, z+2.728), (x, 62.647, z+2.728), 1.076, m.snow[6], 10)
    for angle, p in ((0., (48., 9.493, 0.)), (pi, (48., 59.467, 0.))):
        rotate(b, angle, p)
        for side in (-1, 1):
            x = side*19.768
            b.front((x, -.922, 41.713), (17.874, 1.98, 11.331), .915, m.lime[5], 3)
            for j in range(3):
                b.front((x+(j-1)*5.326, -1.82, 41.712), (4.867, .84, 9.218),
                        .283, m.pane[3+j%2], 2)
            b.box(x, -2.37, 43.282, 16.57, .569, .764, m.sage[1])
        m.port((0., -1.583, 43.835), 7.468, m.gold, bars=False)
        star(b, (0., -2.751, 43.835), 6.731, m.milk)
        rotate(b)


def watch(m):
    b, cap = m.b, m.cap
    # A light timber crib picks up the four legs below the roof. The
    # lookout's legs stop just above the large compass on the south gable.
    for a in (-1, 1):
        for d in (-1, 1):
            p = Vector((48.+11.36*a, 34.+9.35*d, 51.732))
            q = Vector((48.+8.514*a, 34.+7.*d, 69.56))
            b.bore(p, q, 1.582, m.jet[2], 6, 1.172)
            b.bore(p.lerp(q, .273), q-X*(a*16.961), .519, m.sand[3], 6)
            b.bore(p.lerp(q, .264), q-Y*(d*14.), .522, m.red[3], 6)
            b.bore(q-Z*2.884, q+Z*.09, 1.427, m.gold[3], 8)
    platform = (32.557, 20.786, 63.443, 47.214)
    outline(b, cap, platform, 68.442, 1.463, m.jet[2], over=.442)
    outline(b, cap, platform, 69.847, .858, m.sand[4], over=.263, snow=m.snow[5])
    for s in (-1, 1):
        y = 34.+s*12.827
        x = 48.+s*15.186
        m.rail((32.816, y, 70.652), (63.183, y, 70.652), 4.172, m.jet, 4.83)
        m.rail((x, 21.374, 70.652), (x, 46.628, 70.652), 4.172, m.jet, 4.83)
    for d in (-1, 1):
        b.box(48., 34.+d*8.719, 72.647, 22.348, 1.349, 4.25, m.red[4])
        b.box(48.+d*10.327, 34., 72.647, 1.37, 17.724, 4.25, m.red[4])
        for j in range(5):
            b.box(48.+(j-2)*4.253, 34.+d*8.708, 77.974,
                  3.984, .961, 6.164, m.warm if j%2 else m.pane[5])
            b.box(48.+d*10.348, 34.+(j-2)*3.457, 77.974, .965, 3.276, 6.164, m.pane[4])
        for j in range(6):
            b.box(48.+(j-2.5)*4.253, 34.+d*8.736, 77.671, .587, 1.659, 6.992, m.jet[2])
            b.box(48.+d*10.369, 34.+(j-2.5)*3.457, 77.671, 1.659, .582, 6.992, m.jet[2])
    m.hip((35.321, 23.557, 60.679, 44.443), 81.651, 5.118, m.sage,
          ridge=(.283, .068), trim=m.jet, seams=5.468)
    b.bore((48., 34., 86.194), (48., 34., 90.527), .431, m.gold[4], 10)
    b.bore((48., 34., 89.443), (48., 34., 90.473), 1.042, m.gold[4], 10, .521)


def engineers_level(m):
    b = m.b
    toe = Vector((75., 6.652, .241))
    shoulder = toe+Z*12.4
    for j in range(3):
        a = tau*j/3+.242
        r = X*cos(a)+Y*sin(a)
        b.bore(toe+r*5.754, shoulder+r*1.366, .448, m.sand[4], 6, .81)
        b.bore(toe+r*5.754, toe+r*5.113+Z*1.754, .461, m.jet[1], 7)
        b.bore(toe+r*3.846+Z*5.362, toe+r*3.482+Z*6.396, .884, m.jet[1], 7)
    b.lathe(shoulder, [(-.209, 2.463, m.jet[1]), (.867, 2.625, m.gold[4]),
                       (1.411, 1.366, m.gold[3]), (2.673, 1.521, m.jet[2])], n=12)
    b.lathe(shoulder+Z*3.58, [(-4.146, .886, m.jet[2]), (-3.531, .875, m.gold[3]),
            (-3.073, .963, m.jet[1]), (-2.736, 1.178, m.sand[4]),
            (2.814, 1.178, m.sand[5]), (3.25, 1.712, m.jet[2]),
            (4.019, 1.633, m.jet[2]), (4.163, 1.412, m.pane[5])],
            n=12, axis=(X*.735-Y*.678).normalized())
    for i in range(12):
        b.box(85.129, 6.311, .984+1.883*i, 1.631, 1.218, 1.901, (m.red[5], m.milk[6])[i%2])
    b.front((85.129, 5.152, 17.991), (5.381, 1.382, 5.293), .661, m.milk[6], 2)
    for s in (-1, 1):
        b.box(85.129+s*1.185, 4.371, 17.991+s*1.173, 2.371, .327, 2.361, m.red[4])


def survey():
    m = Lot("rangefinder", "Survey Depot", 96, 64, door=24, town="Grand Rapids")
    b, cap = m.b, m.cap
    lot = (4.274, 9.573, 91.726, 60.739)
    m.shell(lot, 33.317, siding=m.red, trim=m.jet, row=2.446)
    m.returns(lot, [8.973], m.lime, spacing=15.913, w=10.746, h=14.717, arch=True)
    gambrel(m)
    watch(m)
    for x in (46.71, 62.644, 78.571):
        panes(b, x, 8.927, 7.226, 12.415, 14.561, m.jet, x < 55., False)
        for s in (-1, 1):
            b.box(x+3.064*s, 7.54, 14.521, .416, .457, 14.982, m.lime[4])
        b.eased((x, 7.184, 6.746), (15.786, 3.944, 1.446), .379, m.lime[5], n=2)
    for x in (5.976, 34.758, 89.626):
        b.eased((x, 8.345, 16.233), (3.735, 3.737, 32.395), .277, m.jet[2], n=1)
        for z in (2.185, 28.381, 31.517):
            b.eased((x, 8.173, z), (4.373, 4.357, 2.301), .288, m.lime[5], n=2)
        b.box(x, 6.619, 15.347, 1.874, .537, 24.146, m.sand[3])
    m.door_at(9.229, paint=m.sage, trim=m.lime)
    m.shed((10.784, 1.159, 37.208, 9.585), 27.686, 2.97, m.sage, trim=m.gold)
    for x in (12.092, 35.668):
        lamp(b, m, x, 6.73, 17.62, m.jet)
    nameboard(b, m, "SURVEY DEPOT", 62.517, 5.678, 27.911, .91, m.jet[1])
    # Painted section rods and a locked survey chest on the stoop.
    b.eased((48.113, 5.22, 3.746), (16.318, 8.422, 7.412), .729, m.sage[2], n=2)
    b.eased((48.113, 5.161, 7.353), (16.437, 8.644, 1.241), .452, m.sage[4], n=2)
    for s in (-1, 1):
        b.box(48.113+5.664*s, 1.041, 3.921, 1.115, .817, 7.762, m.jet[3])
    b.front((48.113, .889, 6.141), (2.711, 1.091, 2.779), .266, m.gold[4], 2)
    cap.eased((48.148, 5.186, 8.536), (16.448, 8.399, 1.465), .687, m.snow[6], n=2)
    engineers_level(m)
    m.finish()


survey()
