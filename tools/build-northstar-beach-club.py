"""Brainerd gym. A cedar boat shed and a lookout over the buoy course."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_districts import lamp, nameboard, seamed_roof
from northstar_duluth import Lot
from northstar_bluff_stores import paddle
from northstar_housewares import X, Y, Z
from northstar_navigation import panes
from northstar_docks import flagstaff


def sail(m):
    # Carved scow on a glass roundel with a billowed two-piece sail.
    b = m.b
    x, z = 31.194, 39.772
    q = Vector((x, 10.071, z))
    b.bore(q+Y*1.216, q-Y*1.012, 10.614, m.sand[2], 32)
    b.bore(q-Y, q-Y*2.327, 9.793, m.pane[3], 32)
    b.hoop(q-Y*2.292, 9.623, .618, m.gold[4], axis=Y, n=36)
    b.relief([(x-8., z-2.321), (x-5.562, z-5.12), (x+3.512, z-5.12),
              (x+7.539, z-2.293)], 7.429, 1.378, m.red[4])
    b.bore((x, 6.728, z-3.218), (x, 6.728, z+7.037), .414, m.gold[5], 8)
    for s in (-1, 1):
        for j in range(6):
            def point(i,t):
                u = i/6.
                return Vector((x+s*(.577+6.287*(1.-t)*u), 6.76-1.592*sin(pi*u)*(1.-t),
                               z-1.499+t*(6.38 if s<0 else 8.923)))
            b.panel([point(j,0.),point(j+1,0.),point(j,1.)][::s],
                    m.milk[6] if s>0 else m.sand[6])
    for i in range(2):
        b.bend([(x-5.358+j*.595,6.283,z-6.217-i*1.421+.443*sin(j*.884)) for j in range(19)],
               .318, m.sea if i==0 else m.milk[6], 7)


def beacon(m):
    b = m.b
    # The rounded float and its crossed paddles are fixed to the east
    # locker. The working flag is anchored to the lookout behind them.
    for side in (-1, 1):
        paddle(b, m, 76.396, 10.434+.892*side, 16.782, side*.779, m.sage, 1.183)
    p = Vector((76.396, 6.724, 14.212))
    b.bore(p+Y*7.122, p+Y*2.883, 2.143, m.jet[2], 10)
    b.lathe(p, [(-7.671, .824, m.jet[1]), (-6.357, 1.303, m.jet[3]),
            (-5.981, 2.573, m.sand[5]), (-4.113, 4.54, m.red[3]),
            (-1.822, 4.987, m.red[4]), (.149, 5.042, m.milk[7]),
            (2.899, 4.558, m.red[5]), (4.225, 3.157, m.red[5]),
            (5.341, 1.017, m.red[4]), (9.146, .919, m.sand[4]),
            (9.832, 1.614, m.jet[3]), (11.582, 1.231, m.c.berry)], n=16)
    b.hoop(p-Z*8.942, 1.552, .488, m.jet[2], axis=Y)
    rect = (64.842, 16.348, 87.727, 40.567)
    m.shell(rect, 45.654, siding=m.milk, trim=m.blue)
    m.returns(rect, (32.322,), m.blue, spacing=28., w=17.134, h=9.748)
    panes(b, 76.284, 15.33, 33.578, 17.26, 9.076, m.blue, True, False)
    b.eased((76.284, 23.667, 30.878), (33.436, 30.827, 1.628), .546, m.sand[3], n=2)
    for x in (60.734, 91.834):
        b.bore((x, 10.352, 30.116), (x, 14.932, 24.372), 1.013, m.sand[2], 8)
        m.rail((x, 9.372, 31.618), (x, 30.276, 31.618), trim=m.milk, h=5.316)
    m.rail((60.734, 9.372, 31.618), (91.834, 9.372, 31.618), trim=m.milk, h=5.316)
    m.hip((62.417, 13.91, 90.152, 42.715), 46.028, 9.571, m.red, ridge=(.184,.077))
    flagstaff(m, 74.892, 27.438, 54.148, 14.192, (m.pane[5], m.red[5], m.milk[6]), .793)


def beach():
    m = Lot("swimclub", "Red float", 96, 64, town="Brainerd")
    rect = (3.364, 15.313, 92.636, 60.147)
    m.shell(rect, 28.526, siding=m.sage, trim=m.sand, row=2.641)
    m.returns(rect, (7.611,), m.milk, w=11.631, h=13.365)
    m.door_at(13.739, paint=m.red, trim=m.milk, double=True)
    b = m.b
    for x in (10.564, 21.151):
        panes(b, x, 13.932, 7.566, 9.278, 14.727, m.milk, x>15., False)
    for x in (4.786, 28.681, 51.319, 59.898, 91.214):
        b.bore((x, 12.736, 0.), (x, 12.736, 29.217), 1.967, m.sand[3], 10)
        for j in range(4):
            b.hoop((x, 12.736, 3.936+.638*j), 1.994, .416, m.lime[5], n=12)
        if 27.<x<53.:
            lamp(b, m, x, 10.765, 15.764)
    # Two tiers of slack line, threaded through painted lane markers.
    for x, end in ((5.148,28.413),(51.556,91.147)):
        def cable(i):
            t = i/14.
            return Vector((x+(end-x)*t,9.471,27.628-10.076*t*(1.-t)))
        b.bend([cable(i) for i in range(15)], .22, m.lime[5], 6)
        for i in range(1,14,2):
            b.bore(cable(i-.54), cable(i+.54), 1.128, m.red[5] if i%4==1 else m.milk[7], 10)
    b.eased((48., 35.122, 29.677), (92.949, 52.666, 2.518), .626, m.milk[5], n=2)
    m.hip((54.713, 11.215, 93.885, 61.776), 30.686, 7.214, m.sage)
    seamed_roof(b, m.cap, m, (2.329, 10.758, 60.059, 61.318), 30.784, 24.819, m.blue, m.milk)
    sail(m)
    beacon(m)
    nameboard(b, m, "GYM", 40., 7.052, 25.368, 1.257, m.blue[2], m.milk[6], m.sand[5])
    m.finish()


beach()
