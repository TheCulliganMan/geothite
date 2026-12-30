"""Trail signs have a clear front for reading and a narrow strip behind it.

Model the equipment in that strip at native pixel scale. Export parts in
local coordinates, then lay them out for editing in Blender. The game owns
seasonal cover, light, shade and motion.
"""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

import bpy
from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, bead, begin, blade, export, ray
from northstar_bluff_stores import paddle
from northstar_districts import District
from northstar_farmstead import star
from northstar_flower_mail import petals
from northstar_marine import wheel
from northstar_housewares import HousePaint, Joinery, X, Y, Z


scene, parts, studio = begin("Minnesota • waysides")
c = HousePaint()
m = District(c)
pine, brass, steel, ash = c.juniper, c.gold, c.iron, c.ash
white, rust, sky, snow = c.ivory, c.red, c.teal, m.snow
positions = {}
lots = []


class Site:
    def __init__(self, name):
        self.name = name
        self.parts = []
        lots.append(name)
        self.body = self.part("")
        self.frost = self.part("Snow")

    def part(self, suffix):
        piece = Joinery(self.name+suffix, c)
        self.parts.append(piece)
        return piece

    def finish(self):
        for piece in self.parts:
            obj = piece.finish()
            positions[obj.name] = len(lots)-1


def pole(b, height, ink, *, x=0., y=0., radius=1.):
    b.lathe((x, y, 0.), [(0., 2.223*radius, ink[1]), (.957, 2.17*radius, ink[2]),
            (1.51, 1.573*radius, ink[3]), (4., 1.419*radius, ink[2]),
            (4.43, 1.531*radius, brass[3]), (5.19, .977*radius, ink[2]),
            (height-2.798, .846*radius, ink[3]), (height-2.388, 1.272*radius, brass[3]),
            (height-1.912, 1.229*radius, brass[5]), (height-.632, .969*radius, ink[3]),
            (height, 1.341*radius, ink[4])], 9, smooth=False)


def brace(b, a, end, width, depth, pigment):
    a, end = Vector(a), Vector(end)
    axis = end - a
    b.eased((a+end)*.5, (width, depth, axis.length+.078), .107, pigment,
            n=1, turn=Z.rotation_difference(axis.normalized()).to_matrix())


def feet(b, top, pigment, pitch=5.643):
    for s in (-1, 1):
        x = pitch*s
        b.eased((x, 0., top*.5), (1.927, 2.555, top), .138, pigment[3], n=1)
        b.eased((x, 0., 2.154), (2.16, 2.882, 4.328), .123, steel[3], n=1)
        for h in (3.418, top-2.218):
            b.bore((x, -1.144, h), (x, -1.613, h), .392, brass[4], 7)
        b.box(x, 0., top-3.271, 2.041, 2.614, .536, pigment[1])
    b.eased((0., .0, 13.722), (2*pitch+.267, 1.756, 1.681), .118, pigment[2], n=1)


def gable(b, frost, height, ink):
    for s in (-1, 1):
        turn = Matrix.Rotation(s*.438, 3, "Y")
        center = X*(s*3.911)+Z*height
        b.eased(center, (8.916, 8.917, .918), .199, ink[2], n=1, turn=turn)
        for j in range(5):
            b.eased(center+Y*(j-2)*1.719+Z*.459, (8.723, 1.667, .562),
                    .119, ink[4+j%2], n=1, turn=turn)
        b.eased(center-Y*4.446, (8.719, .389, .784), .071, c.oak[5], n=1, turn=turn)
        frost.eased(center+Z*.824, (8.427, 8.848, .73), .32, snow[5], n=2, turn=turn)
    b.bore((0., -4.568, height+2.361), (0., 4.612, height+2.361), .491, ink[2], 8)


def dinner_bell():
    a = Site("DinnerBell")
    b = a.body
    feet(b, 27.11, ash)
    b.eased((0., 0., 26.463), (14.35, 3.46, 1.49), .247, c.oak[4], n=2)
    b.bore((-6.982, 0., 24.351), (6.982, 0., 24.351), .529, steel[2], 9)
    for side in (-1, 1):
        b.box(side*5.631, 0., 23.808, 2.137, 2.761, 2.917, steel[3])
    # Flared cast bell, dark mouth, separate clapper and a knotted pull.
    b.lathe((0., 0., 17.525), [(0., 4.317, brass[0]), (.394, 4.34, brass[3]),
            (.795, 4.135, brass[5]), (1.014, 3.592, brass[3]), (1.941, 2.856, brass[4]),
            (4.741, 2.361, brass[3]), (5.61, 2.024, brass[4]), (5.879, 1.519, brass[5]),
            (6.226, .634, brass[3]), (7.241, .613, steel[2])], 18)
    b.hoop((0., 0., 19.573), 2.875, .151, brass[5], n=16, sides=5)
    bead(b, Z*15.361, Z*2.775, 1.083, (steel[2], steel[4]), 9)
    b.bend([(6.77, 0., 24.321), (7.091, -1.221, 24.344),
            (7.141, -2.168, 20.889), (6.953, -2.395, 14.81)], .181, c.wool[4], 6)
    b.hoop((6.945, -2.39, 13.887), .863, .217, rust[4], Y, n=11, sides=5)
    gable(b, a.frost, 28.764, rust)
    star(b, (0., -4.372, 27.623), 1.612, brass)
    a.finish()


def windpump():
    a = Site("Windpump")
    b, frost = a.body, a.frost
    rotor = a.part("Sails")
    for i in (-1, 1):
        for j in (-1, 1):
            foot = X*(5.861*i)+Y*(3.427*j)
            b.eased(foot+Z*1.077, (2.851, 2.463, 2.281), .207, m.lime[3], n=1)
            brace(b, foot+Z*1.18, foot*.278+Z*29.081, 1.151, .985, steel[3])
        for k in range(3):
            z = k*9.+2.
            p = (1.-k*.24)
            for j in (-1, 1):
                brace(b, (j*5.554*p, 3.291*p*i, z),
                      (-j*5.554*(p-.24), 3.291*(p-.24)*i, z+9.), .446, .46, steel[4])
            b.box(0., 3.267*i*p, z, p*11.611, .78, .792, rust[3])
    # Narrow inspection ladder with a dogleg up to the bearing.
    for i in range(9):
        b.box(-.038, -2.124, 5.88+i*2.66, 2.837, .47, .341, brass[3])
    for x in (-1.336, 1.336):
        b.box(x, -2.124, 16.812, .298, .417, 24.861, steel[2])
    b.eased((0., 0., 29.395), (8.519, 5.245, 1.026), .228, rust[3], n=1)
    frost.eased((0., 0., 30.034), (8.492, 5.182, .338), .168, snow[5], n=1)
    b.lathe((0., 0., 29.352), [(0., 1.74, steel[2]), (5., 1.182, steel[4]),
                                 (7.852, 1.026, rust[2])], 9)
    b.bore((0., -3.074, 37.), (0., 2.688, 37.), 1.077, steel[2], 10)
    b.relief([(1.,36.33), (8.1,37.389), (13.51,40.041), (13.2,34.428),
              (8.11,35.328)], 3.443, .557, rust[3])
    b.box(10.496, 2.841, 36.946, 4.113, .117, .64, white[6])
    p = Vector((0., -2.886, 37.))
    for r in (5.702, 9.311):
        rotor.hoop(p, r, .212, steel[3], Y, 24, 5)
    for j in range(12):
        d = Matrix.Rotation(j*tau/12., 3, "Y")
        def rel(x, y, h):
            return p+d@Vector((x, y, h))
        rotor.bore(rel(.0, 0., .62), rel(.0, 0., 9.76), .233, steel[2], 5)
        # Rolled galvanized vanes with a turned trailing edge and a red tip.
        for z, hi, dye in ((4.04, 9.1, white[4+j%2]), (9.1, 10.676, rust[4])):
            def point(s, t):
                return rel(s*t*.18, s*t*.043-.294, t)
            rotor.prism([point(-1,z), point(1,z), point(1,hi), point(-1,hi)], Y*.231, dye)
    rotor.lathe(p, [(-1., 1.678, steel[3]), (.554, 1.832, rust[3]),
                     (1.024, 1.573, brass[4]), (1.48, .788, brass[5])], 14, axis=-Y)
    a.finish()


def river_level():
    a = Site("Level")
    b = a.body
    feet(b, 30.832, pine, 4.936)
    b.eased((0., .039, 22.149), (8.497, 1.889, 14.493), .421, pine[2], n=1)
    b.box(-.138, -.967, 22.096, 6.978, .376, 13.621, white[6])
    for i in range(13):
        height = 16.11+i
        length = 2.9 if not i%3 else 1.659
        b.box(-3.381+length*.5, -1.193, height, length, .185, .318, steel[2])
    for i, color in enumerate((sky[4], pine[5], c.sun[5], rust[4])):
        b.box(1.694, -1.274, 17.575+3.116*i, 1.842, .377, 3.069, color)
    b.relief([(5., 18.26), (5., 21.926), (.29, 20.075)], -1.78, .626, rust[4])
    b.bore((4.261, -1.64, 20.072), (4.261, -2.636, 20.072), .523, brass[4], 8)
    b.eased((0., 0., 30.127), (13.76, 5.062, 1.67), .337, c.oak[3], n=1)
    a.frost.eased((0., 0., 31.148), (13.221, 5.086, .621), .286, snow[5], n=2)
    a.finish()


def trellis():
    a = Site("Trellis")
    b = a.body
    feet(b, 21.88, pine, 6.582)
    for side in (-1, 1):
        x = side*6.582
        b.box(x, 0., 20.074, 2.476, 2.931, .991, brass[4])
        b.bend([(x, -.46, 12.), (x-1.885*side, -1.218, 16.622),
                (x+1.46*side, -1.891, 20.318), (x, -1.38, 24.943),
                (x*.37, -1.42, 29.261)], .477, c.leaf[1], 6)
        for k in range(3):
            b.hoop((x*.696, .0, 15.651+k*2.627), 1.403, .213, pine[4], Y, 12, 5)
    for h, w, mat in ((8.118, .587, pine[2]), (6.474, .446, brass[4])):
        b.arch(0., .781, 21.353, h, w, 1.427, mat, count=20)
    for i in range(11):
        t = pi*i/10.
        d = X*cos(t)+Z*sin(t)
        q = Z*21.343+d*7.33
        b.bore(q-.99*d, q+.884*d, .238, pine[3], 5)
        q -= Y*1.12
        for k in (-1, 1):
            leaf = (d*.586 + (X*sin(t)-Z*cos(t))*k)*2.382
            blade(b, q, leaf, Y.cross(leaf)*.349, Y*-.293, c.leaf[1:4], True)
        if i in (1, 3, 5, 7, 9):
            petals(b, m, q-Y*.57, 1.853 if i != 5 else 2.277,
                   c.plum if i != 5 else rust, t, count=5)
    for k in (-1, 1):
        for j in range(3):
            p = Vector(((6.6 + .58*(j%2))*k, -2.07, 14.148+3.304*j))
            blade(b, p, X*(2.287*k)+Z*1.231, -Z*.911, -Y*.48, c.leaf[2:5], True)
            petals(b, m, p, 1.4, white if j == 1 else rust, j, count=5)
    a.frost.arch(0., 1.191, 21.353, 8.759, .886, 2.548, snow[5], .337, pi-.337, 15)
    a.finish()


def lookout():
    a = Site("Outlook")
    b = a.body
    pole(b, 20.339, sky, radius=1.511)
    b.lathe(Z*19.952, [(0.,3.042,steel[1]),(.441,3.374,brass[4]),(1.11,3.028,sky[2]),
                        (1.616,2.42,sky[4])], 15)
    pivot = Z*25.289
    axis = Vector((.899, -.383, .204)).normalized()
    normal = Z.cross(axis).normalized()
    for j in (-1,1):
        brace(b, Z*20.758+normal*(1.323*j), pivot+normal*(2.468*j), 1.263, 1.221, sky[3])
    b.bore(pivot-normal*3.069, pivot+normal*3.069, .777, brass[4], 10)
    b.lathe(pivot, [(-7.818,1.258,steel[1]),(-6.641,1.258,steel[2]),
            (-6.153,1.163,brass[4]),(-5.036,1.021,brass[3]),(-4.711,1.554,steel[2]),
            (-4.287,1.773,sky[4]),(-.286,1.964,sky[3]),(.257,2.051,brass[4]),
            (5.835,2.416,sky[4]),(6.489,2.597,brass[4]),(7.261,2.624,brass[3]),
            (7.263,2.184,steel[1]),(7.536,1.673,m.pane[3]),(7.659,.87,m.pane[5])],
            14, axis=axis)
    for i in range(3):
        b.hoop(pivot+axis*(-3.791+i*.427), 1.801, .115, steel[3], axis, 12, 4)
    b.bore(pivot+axis*7.624+Z*.698, pivot+axis*7.789+Z*.698, .451, white[6], 8)
    a.frost.eased(pivot+Z*2.199+axis*1.21,(10.074,2.087,.538),.339,snow[5],
                  n=2,turn=X.rotation_difference(axis).to_matrix())
    a.finish()


def pine_watch():
    a = Site("Cabin")
    b, glass = a.body, a.part("Glass")
    # Scale fire-watch tower with a wraparound gallery and hipped cap.
    for s in (-1,1):
        for d in (-1,1):
            bottom = Vector((s*5.233, d*2.928, 0.))
            brace(b, bottom, bottom*.636+Z*22.382, 1.523, 1.292, c.oak[3])
            brace(b, bottom*.798+Z*11.771, Vector((-s*3.712, d*1.989, 21.572)),
                  .763, .638, ash[2])
    b.eased((0., 0., 22.023), (15.555, 9.628, 1.125), .179, c.oak[4], n=1)
    b.eased((0., 0., 24.291), (10.924, 6.484, 3.731), .192, pine[3], n=1)
    for s in (-1,1):
        b.box(0., s*4.585, 24.736, 15.368, .311, .357, c.oak[5])
        for x in (-7.372, -3.788, 0., 3.788, 7.372):
            b.box(x, s*4.572, 23.554, .325, .33, 2.54, ash[2])
        for x in (-4.05, -1.35, 1.35, 4.05):
            glass.box(x, s*3.266, 27.754, 2.441, .233, 3.317, m.warm)
    b.box(0., 0., 27.783, 10.912, 6.466, 3.629, pine[1])
    b.box(0., 0., 29.528, 15.416, 9.289, .686, rust[2])
    for target, dz, inks in ((b, 0., rust), (a.frost, .413, snow)):
        for j in range(5):
            target.eased((0., 0., 30.157+dz+j*.651),
                         (15.536-j*2.54, 9.68-j*1.674, .857), .141, inks[4+j%2], n=1)
    b.bore((0., 0., 32.), (0., 0., 37.838), .341, steel[2], 7)
    b.relief([(0.,37.352), (6.673,36.423), (.0,34.894)], .0,.207, c.sun[4])
    a.finish()


def portage():
    a = Site("Oars")
    b = a.body
    pole(b, 22.338, pine)
    for s in (-1, 1):
        paddle(b, m, 0., s*.977, 20.981, pi+s*.423, sky if s == 1 else rust, .895)
    b.bore((0., 1.763, 21.), (0., -1.956, 21.), 1.693, brass[3], 11)
    star(b, (0., -1.99, 21.), 1.362, brass)
    for k in (-1, 1):
        a.frost.eased((k*4.72, -k*.977, 31.811), (3.198, 1.586, .665),
                      .21, snow[5], n=2, turn=Matrix.Rotation(-k*.423, 3, "Y"))
    a.finish()


def inlet_vane():
    a = Site("Vane")
    b = a.body
    pole(b, 22.478, pine)
    b.bore(Z*21., Z*32.466, .281, brass[3], 9)
    b.bore((-7.721, 0., 18.975), (7.419, 0., 18.975), .244, brass[3], 6)
    b.relief([(8.03,18.975),(4.9,20.453),(4.9,17.49)], .0, .381, brass[4])
    for j in range(3):
        x = -7.282+j*.966
        for side in (-1, 1):
            brace(b, (x,0.,18.975+side*1.361), (x+.951,.0,18.975), .348, .4, brass[4])
    b.relief([(-7.572,24.477),(7.353,24.477),(4.437,21.883),(-4.38,21.883)],
             .966, 1.91, sky[3])
    b.box(0., 0., 24.451, 15.336, 2.147, .462, white[6])
    b.relief([(-.556,32.805),(-.556,25.411),(-6.619,25.411)], .224, .463, white[6])
    b.relief([( .523,31.652),( .523,25.411),(5.841,25.411)], .141, .439, rust[4])
    b.relief([( .523,29.051),( .523,28.144),(3.311,28.144),(2.55,29.051)], -.367, .11, c.sun[4])
    b.bore(Z*31.5, Z*33.612, .278, brass[4], 7)
    for j in (-1,1):
        b.bore((j*3., 1.271, 22.943), (j*3., -1.271, 22.943), .466, brass[5], 9)
    a.frost.eased((0., 0., 24.899), (14.094, 2.114, .513), .247, snow[5], n=2)
    a.finish()


def headframe():
    a = Site("Winding")
    b = a.body
    drive = a.part("Drive")
    for i in (-1, 1):
        for j in (-1, 1):
            foot = Vector((i*5.68, j*3.333, 0.))
            brace(b, foot, foot*.69+Z*32.263, 1.431, 1.116, rust[2])
            b.box(foot.x, foot.y, 1.336, 2.294, 2.097, 2.67, steel[3])
            brace(b, foot*.791+Z*20.54, Vector((-i*4.689, j*3.04, 12.2)),
                  .94, .84, rust[3])
        b.box(0., i*2.676, 21.123, 10.388, 1.279, 1.426, steel[2])
        b.bore((i*5.38, 0., 13.39), (i*5.38, 0., 26.834), .228, steel[1], 6)
    wheel(drive, Z*26.-Y*2.719, 5.635, 16, spokes=7, ink=brass)
    b.bore((0., -3.14, 26.), (0., 3.138, 26.), .731, steel[1], 9)
    b.box(0., 0., 32.282, 14.272, 8.474, .984, rust[2])
    b.box(0., 0., 33.136, 14.641, 8.791, .788, steel[3])
    a.frost.eased((0., 0., 33.895), (14.332, 8.291, .822), .348, snow[6], n=2)
    lamp = a.part("Glass")
    b.bore(Z*33.381, Z*34.648, 1.027, steel[2], 8)
    lamp.lathe(Z*34.539, [(0., 1.067, c.berry), (.976, 1.038, c.berry),
                          (1.472, .424, c.berry)], 10)
    a.finish()


def pit_lantern():
    a = Site("Lamp")
    b, glass = a.body, a.part("Glass")
    pole(b, 18.24, steel, radius=1.378)
    for s in (-1, 1):
        # Tool shafts pierce the center of their forged heads.
        v = Vector((s*.372, .0, .928))
        b.bore(Z*4.836+X*(-s*4.614)+Y*2., Z*17.098+v*12.+Y*2., .572, c.oak[4], 8)
        p = Z*17.098+v*12.+Y*2.
        b.bend([p+Vector((-3.922,-.1,-1.178)),p-X*1.521,p+.46*Z,
                p+X*2.115,p+X*3.181-Z*1.178], .638, steel[4], 7)
        b.bore(p, p+Z*1.175, .728, c.oak[5], 7)
    b.lathe((0.,-.661,16.771), [(0.,3.403,steel[1]),(.637,4.226,brass[4]),
            (1.728,4.058,brass[3]),(2.682,3.261,brass[4]), (3.287,2.726,steel[2])], 14)
    glass.lathe((0.,-.661,20.056), [(0.,2.081,c.lit), (1.138,2.458,c.lit),
               (3.862,2.294,c.lit), (5.153,1.892,c.cream)], 14)
    for j in range(6):
        p = ray(tau*j/6)*2.653-Y*.661
        b.bore(p+Z*19.467, p+Z*25.647, .165, steel[2], 5)
    b.lathe((0.,-.661,25.119),[(0.,2.852,steel[2]),(.886,3.144,brass[3]),
            (1.693,1.667,steel[3]), (3.097,1.356,steel[2])], 11)
    b.hoop((0., -.661, 27.502), 3.311, .278, brass[3], Y, n=18, sides=5)
    a.frost.lathe((0.,-.661,26.061),[(0.,2.997,snow[4]),(.66,2.189,snow[6]),
                                      (1.888,1.431,snow[6])], 11)
    a.finish()


def beacon():
    a = Site("Beacon")
    b, glass = a.body, a.part("Glass")
    b.lathe((0.,0.,0.), [(0.,5.077,m.lime[1]), (3.46,4.995,m.lime[2]),
            (4.31,4.881,m.lime[4]), (13.83,4.116,m.lime[5]),
            (14.173,4.263,m.lime[3]), (14.577,4.291,m.lime[4]),
            (22.296,3.543,m.lime[6]),(23.347,5.199,steel[2]),
            (24.129,5.233,steel[3]),(24.947,4.876,rust[4]),
            (25.812,3.378,steel[2])],12,smooth=False)
    for k in range(3):
        b.front((0., -4.13+.216*k, 15.912+k*2.565), (1.137,.371,1.727),.156,sky[2],n=1)
    for i in range(10):
        p = ray(tau*i/10)
        for start, end, radius, w in ((24.13,27.118,4.664,.151),(25.213,31.616,3.297,.235)):
            b.bore(p*radius+Z*start, p*radius+Z*end, w, steel[2], 6)
    b.hoop(Z*27.102,4.659,.207,steel[2],n=16,sides=5)
    for j in range(5):
        glass.lathe(Z*(25.717+j*1.094),[(0.,2.823,m.warm),(.319,3.081,c.cream),
                                       (1.068,2.917,m.warm)],12)
    b.lathe(Z*31.173,[(0.,4.391,steel[2]),(.676,4.687,brass[3]),(1.341,4.387,rust[2]),
                      (3.943,1.443,rust[4]),(4.432,.721,rust[3]),(6.827,.199,brass[4])],12,smooth=False)
    a.frost.lathe(Z*32.619,[(0.,4.338,snow[4]),(.393,4.237,snow[5]),(3.291,.939,snow[6])],12)
    a.finish()


def canoe():
    a = Site("Canoe")
    b = a.body
    # A cedar-strip canoe stood on end, open thwart and reed-woven seat.
    ends = [(0.,.899,.85),(4.,3.338,1.958),(9.,4.326,2.959),(17.,4.888,3.263),
            (25.,4.44,3.036),(31.,3.346,2.186),(35.,1.603,1.373),(38.,.146,.335)]
    old = None
    for z, width, depth in ends:
        rim = [Vector((width*cos(theta), depth*sin(theta)+.254, z)) for theta in
               [pi*j/8 for j in range(9)]]
        inner = [Vector((p.x*.898, p.y*.868-.107, z)) for p in rim]
        row = b.verts(rim + inner[::-1])
        if old is not None:
            b.connect(old, row, [rust[4],white[5],rust[3],rust[4],rust[4],rust[3],
                                 white[5],rust[4],ash[4],c.oak[3],c.oak[4],c.oak[5],
                                 c.oak[4],c.oak[3],c.oak[4],c.oak[5],c.oak[3],ash[4]])
        old = row
        if z in (9., 17., 25., 31.):
            b.bend(inner, .178, ash[3], 5)
    for s in (-1,1):
        b.bend([(s*w, .134, z) for z,w,h in ends], .401, c.oak[6], 7)
        b.eased((s*3.526, 1.472, 4.741), (1.453, 3.811, 9.474),
                .217, ash[2], n=1)
    for z in (15.918, 20.079, 27.971):
        width = 8.516 if z < 25 else 7.417
        b.eased((0., .163, z), (width, 1.531, .725), .208, ash[3], n=1)
    for i in range(-4, 5):
        b.box(i*.657, .134, 18., .529, .561, 3.889, c.wool[5 if i%2 else 4])
    paddle(b, m, -4.696, -1.485, 17.7, pi+.18, pine, .947)
    a.frost.eased((0., .09, 28.549), (7.296, 1.463, .421), .189, snow[6], n=2)
    a.finish()


def berry_creel():
    a = Site("Creel")
    b = a.body
    feet(b, 15.207, c.oak, pitch=4.365)
    b.eased((0., .08, 15.182), (12.736, 6.841, 1.334), .23, c.oak[4], n=1)
    # Woven split ash with a raised rim and a bent willow bail.
    b.lathe(Z*15.84, [(0., 3.133, ash[1]), (.61, 3.4, ash[4]),
            (3.95, 4.439, c.oak[2]), (4.888, 4.573, ash[4]),
            (4.888, 4.056, c.oak[3]), (4.123, 3.891, ash[1])], 12, smooth=False)
    for h in range(6):
        b.hoop(Z*(16.317+h*.774), 3.362+h*.257, .29, ash[4+h%2], Z, 12, 5)
    for i in range(10):
        r = ray(tau*i/10)
        b.bore(r*3.46+Z*16.113, r*4.665+Z*20.58, .234, c.oak[2], 5)
    b.bend([(4.74*cos(pi*i/12), 0., 19.317+8.23*sin(pi*i/12))
            for i in range(13)], .436, ash[3], 6)
    # The camp notice actually promises three berries.
    for x, y, z in [(-2.375,-1.33,19.94), (2.264,-1.179,19.85), (.21,.95,21.19)]:
        root = Vector((x, y, z))
        bead(b, root, Z*4.539, 2.36, (rust[2], rust[4]), 10)
        b.bore(root+Z*4.01, root+Z*5.12-X*.379, .243, pine[1], 6)
        blade(b, root+Z*4.553, X*2.453+Z*1.25, Y*1.62, Z*.477, (pine[2], pine[4], pine[5]), broad=True)
        bead(b, root-Y*1.659+Z*2.196, Z*.959, .364, (white[4], white[5]), 6)
    for s in (-1, 1):
        a.frost.eased((5.487*s, 0., 16.16), (1.874, 5.86, .813), .318, snow[5], n=1)
    a.finish()


def gunflint_fork():
    a = Site("Gunflint")
    b = a.body
    pole(b, 29.224, c.oak, radius=1.19)
    # Enamel blades for Ely and Grand Marais. A brass north arrow marks
    # the turn past the trail hut toward Basecamp.
    for sign, z, dye in [(-1, 17.938, rust), (1, 23.539, sky)]:
        points = [(-5.37,-2.245),(4.452,-2.245),(7.859,0.),(4.452,2.245),(-5.37,2.245)]
        b.relief([(x*sign, z+h) for x,h in points], -.421, 1.578, c.oak[1])
        b.relief([(x*sign*.914, z+h*.745) for x,h in points], -1.997, .359, dye[4])
        for side in (-1, 1):
            brace(b, (3.492*sign, -2.26, z+side*1.287), (5.602*sign, -2.26, z),
                  .733, .51, white[5])
        for x in (-3.558, -1.652):
            b.bore((x*sign,-2.047,z), (x*sign,-2.569,z), .42, brass[5], 7)
        a.frost.eased((-.44*sign,-1.253,z+2.479), (9.639,2.164,.871),.338,snow[5],n=1)
    b.relief([(-3.971,28.379),(0.,33.953),(3.971,28.379),(0.,29.513)],
             -.328, .932, brass[4])
    b.relief([(-2.456,29.478),(0.,32.668),(2.456,29.478),(0.,30.179)],
             -1.187, .364, pine[2])
    a.finish()


def shelter():
    a = Site("Shelter")
    b = a.body
    feet(b, 24.855, ash)
    for k in range(5):
        b.eased((0.,1.,15.226+1.748*k), (11.367, 1.292, 1.723),
                .182, ash[4+k%2], n=1)
    b.box(0., .063, 19.103, 9., .591, 7.438, white[5])
    b.relief([(-4.109,16.076),(-4.109,19.528),(-.713,22.43), (2.23,18.85),
              (4.119,17.427),(4.119,16.076)], -.214,.104, sky[4])
    b.relief([(-4.109,16.076),(-3.,17.508),(-1.42,17.717),(2.466,21.676),
              (4.119,20.57),(4.119,16.076)],-.336,.152,pine[3])
    b.bend([(-2.877,-.571,15.982),(-.337,-.571,17.743),(1.466,-.571,18.257),
            (.923,-.571,21.147)],.211,c.sun[5],5)
    for x,z in ((-2.877,15.982),(.923,21.147)):
        b.bore((x,-.532,z),(x,-.916,z),.54,rust[3],8)
    gable(b, a.frost, 25.708, pine)
    b.box(0., -2.734, 24.568, 8.791, .944, .617, steel[2])
    a.part("Glass").box(0., -2.774, 24.113, 6.811, .931, .496, m.warm)
    a.finish()


def transit():
    a = Site("Transit")
    b = a.body
    for i in range(3):
        d = ray(tau*i/3 + .421)
        for side in (-1,1):
            q = d.cross(Z)*side
            brace(b, d*5.44+q*.207+Z*.375, d*2.347+Z*19.657+q*.521, .735, .782, c.oak[4])
        b.bore(d*5.614, d*5.032+Z*2.484, .721, steel[2], 6)
    b.lathe(Z*18.886,[(0.,3.746,brass[1]),(1.,3.987,brass[4]),(1.934,3.147,steel[2]),
                    (2.625,3.485,brass[3]),(2.921,3.501,brass[5]),(3.512,2.942,steel[2])],14)
    b.hoop(Z*25.474, 3.628, .589, brass[4], Y, 18, 7)
    b.hoop(Z*25.474, 2.776, .179, steel[3], Y, 16, 5)
    for s in (-1,1):
        b.box(s*3.115, .847, 23.574, 1.286, 1.107, 5.541, brass[2])
    b.lathe(Z*25.474,[(-4.717, .773, steel[2]),(-3.617,.914,steel[3]),(-3.491,1.137,brass[5]),
            (.377,1.235,brass[3]),(2.581,1.664,brass[4]),(3.772,1.638,steel[2]),
            (4.114,1.139,sky[2]),(4.362,.632,m.pane[4])],13,axis=-Y)
    b.bore((0., -4.221, 25.919), (0., -4.431, 25.919), .29, white[6], 8)
    for i in range(10):
        b.box(5.418, 1.442, 1.7+i*3.039, 1.204, 1.152, 3.05, rust[4] if i%2 else white[6])
    a.frost.eased((5.432, 1.442, 30.729), (1.223, 1.239, .532), .215, snow[6], n=2)
    a.finish()


def helm():
    a = Site("Helm")
    b = a.body
    pole(b, 24., sky)
    p = Z*23.466-Y*1.575
    for w, radius, color in ((.551,5.173,ash[2]),(.749,5.715,c.oak[4]),(.318,6.323,brass[4])):
        b.hoop(p, radius, w, color, Y, n=24, sides=6)
    for i in range(8):
        axis = X*cos(tau*i/8.)+Z*sin(tau*i/8.)
        b.lathe(p,[(.917,.478,c.oak[2]),(1.697,.545,c.oak[4]),(3.183,.28,c.oak[3]),
                   (4.741,.423,c.oak[4]),(6.579,.535,brass[3]),(7.783,.539,c.oak[4]),
                   (8.228,.348,ash[3])], 7, axis=axis)
        b.bore(p+axis*5.69-Y*.547, p+axis*5.69-Y*.87, .378, brass[5], 6)
    b.lathe(p,[(-2.819,1.063,steel[2]),(-.822,1.731,brass[2]),(.982,1.836,brass[4]),
               (1.526,1.257,sky[2])],14,axis=-Y)
    star(b,p-Y*1.598,1.213,brass)
    a.frost.arch(.0,-.976,23.466,7.18,.726,1.359,snow[6],.591,pi-.591,14)
    a.finish()


def grain():
    a = Site("Grain")
    b = a.body
    feet(b, 19.682, c.walnut, 4.468)
    b.eased((0., 0., 19.663), (14.781, 6.935, 1.731), .27, rust[3], n=1)
    b.box(0.,0.,21.227,11.787,5.886,2.191,c.oak[2])
    b.box(0.,0.,22.482,13.322,6.041,.668,c.oak[5])
    # The seed company uses an oversized enameled sheaf set in a red trough.
    for j in range(-2,3):
        axis = Vector((j*.203, .084, 1.)).normalized()
        root = Vector((j*1.158, .72*(j%2)-.41, 22.192))
        stalk = 4.782+(2-abs(j))*1.411
        b.bore(root, root+axis*(stalk+6.138), .216, c.sun[3], 5)
        for k in range(7):
            s = 1 if k%2 else -1
            knot = root+axis*(stalk+k*.697)
            bead(b, knot, axis*2.076+X*.849*s, .653, (c.sun[3+(j%2)],c.sun[5]), 6)
        for s in (-1,1):
            start = root+axis*(stalk+3.511)+X*.73*s
            b.bore(start, start+axis*4.933+X*.824*s, .114, c.sun[6], 5, .018)
    for z in (22.357,23.049):
        b.eased((0.,.0,z),(5.821,3.625,.788),.189,rust[3],n=1)
    a.frost.eased((0.,0.,22.956),(13.075,5.961,.64),.272,snow[6],n=2)
    a.finish()


def snowshoes():
    a = Site("Snowshoes")
    b = a.body
    pole(b, 24.826, ash)
    for s in (-1,1):
        pivot = Vector((0.,s*1.285,21.519))
        turn = Matrix.Rotation(s*.448,3,"Y")
        def pos(x, y, z):
            return pivot+turn@Vector((x,y,z))
        path = [(0.,-9.49),(-1.142,-5.048),(-2.18,-.513),(-2.666,3.751),
                (-2.516,7.063),(-2.081,8.713),(-1.119,9.725),(0.,9.991)]
        b.bend([pos(x, 0., z) for x,z in path]+[pos(-x, .0,z) for x,z in path[-2::-1]],
               .438,c.oak[4],7)
        for i in range(8):
            z = i*1.754-4.621
            dx = min(2.417, 1.39+i*.311)
            for k in (-1,1):
                b.bore(pos(-dx*k,0.,z),pos(dx*k,.0,z+1.416),.143,c.wool[4],4)
        b.eased(pos(0.,-.228,3.177),(3.128,1.146,2.752),.42,rust[2],n=2,turn=turn)
        b.bore(pos(-1.612,-.934,3.128),pos(1.612,-.934,3.128),.288,brass[4],6)
        b.bore(pos(0.,0.,-9.383),pos(0.,0.,-12.167),.423,c.oak[3],7)
    b.eased((0.,.0,19.876), (12.033,4.721,.899),.207,pine[2],n=1)
    a.frost.eased((0.,.0,20.509),(11.968,4.652,.511),.251,snow[5],n=1)
    a.finish()


def propeller():
    a = Site("Propeller")
    b, rotor = a.body, a.part("Drive")
    pole(b, 24.347, steel, radius=1.266)
    p = Z*24.321-Y*2.131
    b.bore(p-Y*.887, p+Y*4.336, .979, steel[2], 11)
    for i in range(3):
        turn = Matrix.Rotation(tau*i/3, 3, "Y")
        points = [p+turn@Vector((x,.0,z)) for x,z in
                  ((-.733,1.117),(-1.354,3.961),(-.721,5.593),(.889,6.512),
                   (2.81,6.112),(3.827,4.774),(3.452,3.022),(1.597,1.18))]
        rotor.prism(points,-Y*.593,brass[3+i%2])
        rotor.bore(p+turn@Z*1.362-Y*.632,p+turn@Vector((1.91,-.611,5.031)),
                   .367,brass[5],8,.084)
    rotor.lathe(p,[(-1.276,1.746,brass[2]),(.897,1.661,brass[4]),
                   (1.942,.97,brass[3]),(2.056,.734,steel[3])],14,axis=-Y)
    b.hoop(p, 7.714, .497, sky[3], Y, 24, 6)
    b.hoop(p, 8.121, .185, white[5], Y, 24, 5)
    a.frost.arch(0., -1.838,24.321,8.743,.681,.721,snow[6],.449,pi-.449,18)
    a.finish()


def nature_trail(name):
    # Botanical reliefs cast in colored enamel on the three observation
    # boards. The plants reflect the pine, bog, and tallgrass trail in turn.
    a = Site(name)
    b = a.body
    pole(b, 24.778, pine)
    root = Z*24.271-Y*.891
    b.lathe(root, [(-.661,7.221,pine[1]),(.861,7.466,pine[2]),(1.039,7.012,pine[1])],
            12,axis=-Y,smooth=False)
    b.hoop(root-Y*.879, 7.037, .319, brass[4], Y, 24,5)
    p = root-Y*1.19
    if name == "Sunflower":
        petals(b,m,p,5.832,c.sun,phase=.21,count=11)
        b.bore(p-Y*2.,p-Y*2.779,1.911,c.walnut[3],14)
        for j in range(10):
            d = Vector((cos(j*2.4),0.,sin(j*2.4)))
            q = p+d*(.461*(j+.5)**.5)
            b.bore(q-Y*2.748,q-Y*2.917,.193,c.oak[3],5)
    elif name == "Pitcher":
        for j in (-1, 0, 1):
            d = Vector((j*.399,.0,1.)).normalized()
            start = p+X*(j*1.344)-Z*4.654
            h = (6.181 if j else 8.334)
            b.lathe(start, [(0.,.268,c.leaf[1]),(1.388,.529,c.leaf[3]),
                    (h-1.4,1.073,c.leaf[4]),(h-.428,1.219,c.plum[3]),
                    (h,1.214,c.plum[5])], 8,axis=d)
            q = start+d*h
            b.hoop(q,1.136,.274,c.plum[5],d,11,5)
            blade(b,q+Y*.651,d*1.726-Y*.785,X*.958,Y*.168,c.plum[2:5],True)
            b.bore(q-Y*1.082,q-Y*1.27+Z*.276,.746,c.plum[1],9)
    else:
        for s in (-1,1):
            for j in range(6):
                d = Vector((s*(3.54+.233*j), .0, j*.813-.299))
                blade(b, p-Z*(4.491-.711*j),d,d.cross(Y)*.094,Y*-.141,c.leaf[2:5])
        for i in range(5):
            width = (1,2,3,2,1)[i]
            for j in range(width):
                q = p+X*(j-(width-1)/2)*1.568+Z*(3.387-i*1.427)-Y*(.51+.071*i)
                bead(b,q+Z*.787,-Z*2.497,.945,(c.walnut[3],c.oak[4]),7)
    a.frost.arch(0.,.0,24.271,7.897,.889,2.751,snow[5],.517,pi-.517,18)
    a.finish()


def cairn():
    a = Site("Cairn")
    b = a.body
    # Slate, pink granite and white quartz core samples stacked on a plinth.
    b.eased((0.,0.,6.978),(8.844,6.869,13.997),.716,m.lime[2],n=2)
    b.eased((0.,0.,14.611),(14.718,9.162,1.881),.318,steel[3],n=1)
    for i,(w,x,h,dye) in enumerate(((7.41,-.13,16.71,m.lime),(6.381,.551,19.482,c.ash),
                        (6.736,-.612,22.212,c.iron),(4.745,-.935,24.94,m.lime),
                        (3.77,.254,27.643,c.ash),(2.889,.498,30.357,m.lime))):
        s = Matrix.Diagonal((1.,.61,1.))
        rings = []
        for z,f in ((-1.484,.757),(-.549,1.),(.684,.936),(1.454,.781)):
            points = [Vector((x,0.,h+z))+s@ray(j*tau/8.+i)*w*f*(1.+.086*sin(j*15+i))
                      for j in range(8)]
            rim = b.verts(points)
            if rings:
                b.connect(rings[-1],rim,[dye[2+(j+i)%3] for j in range(8)])
            else:
                b.face(rim[::-1],dye[1])
            rings.append(rim)
        b.face(rim,dye[5])
    b.relief([(-2.885,31.862),(.0,36.696),(2.885,31.862)], .566,1.132,c.sun[4])
    a.frost.eased((.477,.0,31.947),(4.627,3.367,.786),.369,snow[5],n=2)
    a.finish()


dinner_bell()
windpump()
river_level()
trellis()
lookout()
pine_watch()
portage()
inlet_vane()
headframe()
pit_lantern()
beacon()
canoe()
berry_creel()
gunflint_fork()
shelter()
transit()
helm()
grain()
snowshoes()
propeller()
for name in ("Cone", "Pitcher", "Sunflower"):
    nature_trail(name)
cairn()

export(MODELS / "northstar_furnishings" / "waysides.glb")
for obj in parts.objects:
    i = positions[obj.name]
    obj.location = (i%6*31., i//6*37., 0.)
    if obj.name.endswith("Snow"):
        obj.hide_set(True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "waysides.blend"), compress=True)
