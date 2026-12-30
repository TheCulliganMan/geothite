"""St. Paul Council Chambers. The copper entrance is on the east end."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_districts import lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes
from northstar_art import ray


def rotunda(m):
    b, cap = m.b, m.cap
    center = Vector((34.21, 35.17, 36.67))
    drum = [(0., 21.896, m.jet[2]), (2.102, 22.83, m.jet[4]), (2.581, 22.841, m.gold[4]),
            (3.341, 21.93, m.lime[4]), (3.372, 19.61, m.jet[2]), (11.448, 19.61, m.pane[2]),
            (11.46, 21.28, m.jet[2]), (12.391, 22.116, m.lime[5]),
            (12.913, 22.25, m.gold[4]), (13.837, 21.908, m.jet[4])]
    b.lathe(center, drum, n=32, smooth=False)
    for j in range(16):
        d = ray(j*tau/16)
        b.lathe(center+d*19.801, [(3.341, 1.351, m.lime[4]), (4.504, 1.192, m.lime[5]),
                (4.593, .906, m.lime[4]), (10.547, .829, m.milk[6]),
                (11.266, 1.417, m.lime[4]), (11.634, 1.51, m.milk[6])], 8)
        q = center+ray((j+.5)*tau/16)*19.582
        b.bore(q+Z*3.61, q+Z*11.453, .319, m.gold[4], 7)
    # Sixteen raised steel ribs cover a stepped light grey dome. The snow
    # stops on the upper slopes and leaves the lower ribs and drum exposed.
    def cross(t):
        a = t*1.357
        return 13.576+19.21*sin(a), 21.481*cos(a)
    body = [(*cross(i/10.), m.jet[5+(i>3)]) for i in range(11)]
    b.lathe(center, body, n=32)
    for j in range(16):
        d = ray(j*tau/16.)
        seams = [center + d*(r+.134)+Z*z for z, r, _ in body]
        b.bend(seams, .492, m.milk[5] if j%2 else m.gold[4], 8)
        cap.bend([p+Z*.841 for p in seams[5:]], .572, m.snow[7], 7)
    cap.lathe(center, [(z+.81, r+.21, m.snow[5]) for z, r, _ in body[5:]], n=32)
    # Lantern with a gold finial on the actual axis of the cupola.
    b.lathe(center, [(31.628, 5.573, m.jet[2]), (32.876, 5.839, m.gold[3]),
            (33.622, 4.182, m.milk[5]), (37.174, 3.946, m.warm),
            (37.736, 5.157, m.gold[3]), (39.556, 3.814, m.sage[4]),
            (41.109, .923, m.sage[3]), (43.428, .548, m.gold[5])], 12)
    for j in range(8):
        p = center+ray(j*tau/8.)*4.066
        b.bore(p+Z*33.281, p+Z*37.764, .374, m.jet[3], 7)
    star(b, center+Z*43.58-Y*.59, 2.663, m.gold)


def colonnade(m):
    b, cap = m.b, m.cap
    for x in (5.622, 21.837, 38.052, 54.267, 60.173, 83.827, 90.378):
        y = 6.219 if 59.<x<85. else 11.247
        b.eased((x, y, 2.361), (5.576, 5.679, 4.722), .283, m.jet[3], n=2)
        for z in (4.636, 26.857):
            b.eased((x, y, z), (5.944, 6.098, 1.574), .229, m.lime[4], n=1)
        b.lathe((x,y,5.), [(0., 2.478, m.lime[4]), (1.277, 2.408, m.lime[6]),
                 (1.677, 1.823, m.lime[5]), (2.055, 1.98, m.gold[4]),
                 (20.139, 1.684, m.milk[6]), (20.716, 2.072, m.gold[3]),
                 (21.31, 2.476, m.lime[4])], n=12, smooth=False)
        if x in (54.267, 90.378):
            lamp(b, m, x, 9.586, 16.791)
    # Council windows contain the three lacquer panels directly behind the crest.
    for i in range(3):
        x = 13.729+i*16.215
        panes(b, x, 14.336, 6.194, 10.651, 17.998, m.sage, i!=1, True)
    for x in (21.837, 38.052):
        b.bore((x-4.317, 7.156, 25.748), (x+4.317, 7.156, 25.748), .467, m.gold[4], 9)
        for w, top, ink in ((3.344, 7.671, m.gold[3]), (2.913, 8.553, m.blue[2])):
            b.relief([(x-w,top+3.631),(x,top),(x+w,top+3.631),
                      (x+w,25.721),(x-w,25.721)], 7.168-(w<3.)*.41, .426, ink)
        star(b, (x, 6.214, 18.641), 2.266, m.gold)
    for z, h, ink in ((27.467, 2.64, m.sage[1]), (30.082, 1.082, m.gold[4]),
                      (31.145, 3.948, m.lime[5]), (35.088, 1.337, m.jet[3])):
        outline(b, cap, (3.217, 9.973, 92.783, 60.735), z, h, ink, over=1.458)
    for i in range(15):
        b.box(5.237+i*6.114, 8.237, 33.091, 1.827, 1.833, 3.672, m.milk[6])
    for z, h, ink in ((27.468, 1.276, m.lime[5]), (28.72, 1.043, m.gold[4]),
                      (29.742, 4.351, m.jet[2]), (34.076, 1.244, m.milk[6])):
        b.eased((72., 9.252, z+h*.5), (34.215, 13.838, h), .292, ink, n=2)
    b.relief([(54.961,35.246),(89.039,35.246),(72.,46.862)], 15.627, 12.438, m.sage[2])
    for s in (-1, 1):
        p, q = Vector((72., 2.641, 46.583)), Vector((72.+18.068*s, 2.641, 34.933))
        b.bore(p, q, 1.04, m.gold[4], 9)
        cap.bore(p+Z*1.033, q+Z*1.033, .926, m.snow[6], 8)
    star(b, (72., 2.92, 39.962), 4.672, m.gold)
    nameboard(b, m, "GYM", 72., 2.19, 29.337, 1.064, m.jet[2], m.cream)
    # Two green voting buttons in polished steel mounts beside the door.
    for x in (60.173, 83.827):
        p = Vector((x, 3.124, 14.782))
        b.bore(p+Y*2.157, p, 3.795, m.jet[3], 16)
        b.bore(p, p-Y*.633, 3.024, m.glaze[4], 16)
        b.bend([p-Y*.886+Vector((u,0.,v)) for u,v in ((-1.851,.172),(-.474,-1.225),
                 (1.772,1.286))], .507, m.cream, 7)


def council():
    m = Lot("quorum", "Council Chambers", 96, 64, door=72, town="St Paul")
    walls = (3.873, 15.876, 92.127, 60.411)
    m.shell(walls, 34.727, m.lime, trim=m.sage, row=3.514, step=11.27)
    m.returns(walls, (7.143,), m.jet, spacing=14.81, h=16.824, arch=True)
    m.door_at(14.774, paint=m.sage, trim=m.jet, double=True)
    colonnade(m)
    m.hip((2.61,9.294,93.39,62.552), 36.346, 8.974, m.sage, trim=m.lime)
    rotunda(m)
    m.finish()


council()
