"""The eight Food Hall concessions and the horticulture demonstrations.

The two serving trays flank the middle four feet of each counter. No prop
stands on the vendor row. Coordinates are measured in native scene pixels.
"""
from math import cos, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import bead, blade, ray
from northstar_duluth import Lot
from northstar_housewares import Joinery, X, Y, Z


m = Lot("fairkitchen", "Food Hall & Horticulture", 64, 16, town="State Fairgrounds")
c = m.c
left, right = Vector((10.2, 8.4, 6.88)), Vector((53.8, 8.4, 6.88))


class CounterEnds(Joinery):
    """Fit each tray to its 16 px end, keeping the central 32 px for service."""

    def finish(self):
        for p in self.points:
            p.x = p.x*.818 if p.x < 32 else 64. - (64.-p.x)*.818
            p.y = 8.4 + (p.y-8.4)*.913
            p.z = 5.92 + (p.z-5.848)*.874
        return super().finish()


def concession(name, color):
    b = CounterEnds(name, c)
    for p in (left, right):
        # Rubbed maple breadboard. The inset checked paper catches the sun.
        b.eased(p-Z*.487, (17.3, 11.3, 1.091), 1.051, c.walnut[3], n=2)
        b.eased(p-Z*.103, (16.938, 10.937, .263), .85, c.oak[5], n=2)
        b.box(*(p+Z*.051), 14.792, 9.64, .093, c.paper[5])
        for s in (-1, 1):
            b.bore(p+X*7.864*s-Y*3.606, p+X*7.864*s+Y*3.606, .219, c.gold[4], 7)
            b.box(*(p+X*s*6.472+Z*.093), .393, 9.64, .067, color[4])
        for j in range(7):
            b.box(*(p+X*(j-3)*1.746-Y*4.156+Z*.102), .873, .692, .063, color[4])
    return b


def cup(b, p, color):
    b.lathe(p, [(0., 2.236, color[2]), (.323, 2.292, c.ivory[4]),
                (3.53, 2.801, color[4]), (3.833, 2.897, c.ivory[6]),
                (3.993, 2.621, c.ivory[5]), (3.356, 2.412, c.walnut[2])], n=12)
    b.bore(p-Y*2.487+Z*2.1, p-Y*2.792+Z*2.1, .871, c.paper[5], 8)
    b.bore(p-Y*2.767+Z*2.1, p-Y*2.855+Z*2.1, .518, c.sun[4], 5)


def heap(b, p, shade):
    for j in range(10):
        q = p + ray(j*2.399)*(.606*(j**.5))
        bead(b, q+Z*(1.513-.134*j), Z*(1.56+.302*cos(j)), .942, shade, 5)


def biscuit(b, p, axis, seed):
    b.lathe(p, [(-.31, 1.689, c.walnut[4]), (-.023, 1.901, c.oak[2]),
                (.253, 1.743, c.oak[3]), (.409, 1.292, c.oak[4])], n=10, axis=axis)
    turn = Z.rotation_difference(axis.normalized())
    for j in range(4):
        a = ray(j*2.4+seed)*(.418+.268*j)
        b.bore(p+turn@(a+Z*.226), p+turn@(a+Z*.525), .236, c.walnut[1], 5, .161)


def cookies():
    b = concession("Cookie", c.red)
    for p in (left-X*3.448, left+X*3.248+Y*.816, right+X*3.481):
        cup(b, p, c.red)
        for j in (-1, 0, 1):
            biscuit(b, p+X*j*1.146+Y*(.496-j*j*.845)+Z*4.139, -Y+Z*.366+X*j*.169, j*2.)
    for j in range(4):
        biscuit(b, right-X*2.332+ray(j*1.382)*.631+Z*(.372+j*.654), Z, j)
    b.finish()


def corn():
    b = concession("Corn", c.juniper)
    for i, (p, a) in enumerate(((left-X*3.31, -.17), (left+X*2.372+Y*1.013, .124),
                                (right-X*3.271, -.134), (right+X*2.859+Y*1.056, .16))):
        axis = (X*a + Z).normalized()
        b.bore(p, p+axis*3.926, .269, c.ash[3])
        for j in range(5):
            r = 1.479 - .224*max(j-2, 0)
            q = p+axis*(j*.991+1.485)
            b.lathe(q, [(-.523, r*.849, c.sun[2]), (0, r, c.sun[4]),
                        (.512, r*.794, c.sun[5])], n=8, axis=axis, smooth=False)
        for s in (-1, 1):
            blade(b, p+Z*.214, X*s*2.779+Z*(3.372+.478*sin(i)), Y*.79, Z*.651,
                  c.leaf[2:5], True)
        blade(b, p+Z*.158, -Y*2.031+Z*2.889, X*.963, -Y*.81, c.leaf[1:4], True)
    b.finish()


def pretzels():
    b = concession("Pretz", c.sun)
    for p in (left, right):
        b.bore(p, p+Z*7.028, .32, c.iron[3])
        b.bore(p-X*5.355+Z*6.464, p+X*5.355+Z*6.464, .317, c.gold[3])
        for side in (-1, 1):
            q = p + X*3.154*side - Y*.221 + Z*4.824
            pts = [(-1.46, -1.264), (.376, .679), (1.075, 1.249), (1.952, 1.204),
                   (2.409, .586), (2.331, -.554), (1.46, -1.432), (0., -1.833),
                   (-1.392, -1.53), (-2.315, -.694), (-2.401, .727), (-1.879, 1.326),
                   (-1.025, 1.179), (1.374, -1.319)]
            b.bend([q+X*x+Z*z-Y*(.655 if k in (0, 1) else 0.) for k,(x,z) in enumerate(pts)],
                   .477, c.oak[3], 7)
            for j in (3, 5, 7, 10, 12):
                x, z = pts[j]
                b.box(*(q+X*x+Z*z-Y*.464), .294, .202, .293, c.ivory[6], j)
    b.finish()


def curds():
    b = concession("Curds", c.teal)
    for p in (left, right):
        for j in (-1, 1):
            q = p+X*3.128*j
            cup(b, q, c.teal)
            heap(b, q+Z*3.317, c.sun[3:6])
            b.bore(q+Y*1.009+Z*3.206, q+Y*2.363+Z*7.235+X*1.43*j, .168, c.red[4], 6)
    b.finish()


def root():
    b = concession("Root", c.iris)
    b.lathe(left, [(0., 3.522, c.walnut[2]), (.672, 3.70, c.walnut[3]),
                   (3.834, 4.107, c.walnut[4]), (7.72, 3.644, c.walnut[3]),
                   (8.17, 3.379, c.walnut[2]), (8.39, 2.912, c.ash[3])], n=12, smooth=False)
    for z,r in ((1.053, 3.821), (3.267, 4.141), (6.775, 3.883)):
        b.lathe(left+Z*z, [(-.29, r, c.gold[3]), (.319, r, c.gold[4])], n=12)
    p = left - Y*3.697 + Z*4.601
    b.bore(p, p-Y*1.419, .461, c.gold[4])
    b.bore(p-Y*1.282-Z*.891, p-Y*1.282+Z*.946, .286, c.gold[4])
    b.bore(p-Y*1.282+Z*.824-X, p-Y*1.282+Z*.824+X, .247, c.red[4])
    for j in (-1, 0, 1):
        p = right + X*4.172*j + Y*(1.18 if j == 0 else -1.421)
        b.lathe(p, [(0., 1.816, c.walnut[2]), (.498, 1.847, c.ivory[4]),
                    (3.444, 1.93, c.walnut[3]), (4.004, 1.971, c.wool[5]),
                    (4.211, 1.665, c.ivory[6])], n=10)
        b.hoop(p+Y*1.78+Z*2.308, 1.265, .286, c.ivory[5], X, 10, 5)
        for k in range(4):
            bead(b, p+ray(k*1.57)*1.083+Z*3.788, Z*(1.011+.281*cos(k)), .882, c.wool[5:8])
    b.finish()


def cream():
    b = concession("Cream", c.plum)
    for p in (left, right):
        b.eased(p+Z*.532, (13.143, 4.343, 1.173), .544, c.plum[3], n=1)
        for j, shade in zip((-1, 0, 1), (c.wool[5:8], c.plum[4:7], c.walnut[3:6])):
            q = p+X*4.209*j
            b.bore(q+Z*.718, q+Z*4.248, .36, c.oak[4], 9, 1.721)
            b.hoop(q+Z*3.939, 1.628, .187, c.oak[3], Z, 9, 5)
            bead(b, q+Z*3.787, Z*3.575, 1.932, shade, 9)
            if j == 0:
                bead(b, q+Z*6.934, Z*1.537, .717, c.red[2:5])
                b.bore(q+Z*8.021, q+Z*9.214+X*.577, .107, c.leaf[2], 5)
    b.finish()


def pickles():
    b = concession("Pickle", c.juniper)
    for p in (left, right):
        b.lathe(p, [(0., 3.638, c.juniper[1]), (.48, 3.848, c.juniper[3]),
                    (2.993, 4.631, c.juniper[4]), (3.377, 4.743, c.gold[4]),
                    (3.48, 4.163, c.ivory[6]), (2.889, 3.918, c.leaf[1])], n=12)
        for j in range(5):
            direction = ray(j*tau/5+.144)
            q = p + direction*2.541 + Z*2.383
            end = q+direction*1.734+Z*(4.409+.85*sin(j*2.77))
            b.bend([q, q+direction*1.327+Z*1.917, end], .937, c.leaf[3+j%2], 7)
            b.bore(end, end+direction*.468+Z*2.033, .161, c.oak[4], 5)
            for h in (.3, .6, .817):
                v = q.lerp(end, h)+direction*1.281
                bead(b, v, direction*.413, .235, c.leaf[4:7], 5)
    b.finish()


def kettle():
    b = concession("Kettle", c.teal)
    b.lathe(left, [(0., 2.506, c.iron[1]), (.824, 3.79, c.iron[2]),
                   (3.625, 4.713, c.walnut[4]), (4.016, 4.817, c.gold[3]),
                   (4.36, 4.282, c.gold[4]), (3.651, 3.98, c.iron[3])], n=14)
    for s in (-1, 1):
        b.hoop(left+X*4.721*s+Z*3.338, 1.217, .294, c.iron[3], Z, 9, 5)
        heap(b, left+X*1.747*s+Z*3.629, c.wool[5:8])
    for j in (-1, 1):
        p = right+X*3.324*j
        cup(b, p, c.teal)
        heap(b, p+Z*3.696, c.wool[5:8])
    b.finish()


def herbs():
    b = concession("Herbs", c.juniper)
    for p in (left, right):
        for j in (-1, 0, 1):
            q = p + X*4.784*j + Y*(1.8 if j else -1.28)
            b.lathe(q, [(0., 1.349, c.red[2]), (2.58, 1.873, c.red[3]),
                        (2.618, 2.09, c.oak[2]), (3.287, 2.118, c.oak[3]),
                        (3.371, 1.773, c.walnut[2])], n=10)
            q += Z*3.241
            for k in range(8):
                u = ray(k*2.399+j)
                blade(b, q, u*(2.679-.233*k)+Z*(1.99+.58*k), Z.cross(u)*.997,
                      Z*.859, c.leaf[2+k%2:5+k%2], True)
                if j == 0 and k > 4:
                    bead(b, q+u*1.27+Z*4.866, u*.351+Z*2.784, .464, c.iris[4:7])
    b.finish()


def craft():
    b = concession("Craft", c.iris)
    for p in (left, right):
        for j, shade in zip((-1, 0, 1), (c.plum, c.teal, c.sun)):
            q = p+X*4.291*j
            b.lathe(q, [(0., 1.96, c.ash[3]), (.527, 1.96, c.ash[4]),
                        (.681, 1.42, c.walnut[3]), (4.069, 1.426, shade[4]),
                        (4.157, 1.96, c.ash[3]), (4.568, 1.96, c.ash[4]),
                        (4.777, 1.62, c.ash[5]), (4.791, .88, c.walnut[2])], n=10)
            for k in range(6):
                b.bore(q+Z*(.606+k*.562), q+Z*(1.133+k*.562),
                       1.795-.062*cos(k*2.33), shade[4+k%2], 9)
            b.bore(q+Z*4.316, q+Z*(7.66+.873*sin(j))+X*j*.923, .174, c.gold[4], 6)
    b.finish()


cookies()
corn()
pretzels()
curds()
root()
cream()
pickles()
kettle()
herbs()
craft()
m.finish()
