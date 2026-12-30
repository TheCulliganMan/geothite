"""Red River Co-op's Apricorn Press, at the service sign in Moorhead."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead, blade
from northstar_districts import nameboard
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import Joinery, X, Y, Z


m = Lot("redriverpress", "Red River Co-op", 64, 32, door=8, town="Moorhead")
b, cap = m.b, m.cap
wood, iron, bronze = m.c.ash, m.jet, m.gold
green = m.sage


def shell(piece, p, r, shade):
    """Apricorn casing, stem and leaf on the short side of the fruit."""
    piece.lathe(p, [(z*r, w*r, ink) for z, w, ink in (
        (0., .191, shade[1]), (.246, .537, shade[2]), (.634, .907, shade[3]),
        (1.126, 1., shade[4]), (1.544, .879, shade[4]), (1.816, .438, shade[5]),
        (1.631, .247, shade[2]))], n=12)
    piece.bore(p+Z*r*1.62, p+Z*r*2.121+X*r*.236, .127*r, wood[4], 7)
    bead(piece, p+Z*r*1.343-Y*r*.961-X*r*.378, (Z*.249+Y*.148)*r,
         .115*r, shade[5:7], sides=7)
    blade(piece, p+Z*r*1.938, (X*.782+Z*.269-Y*.152)*r,
          Y*r*.292, Z*r*.24, m.c.leaf[2:5], True)


def axle(name, x, radius, teeth, phase, paint):
    """Pitch diameter is proportional to the tooth count. The driver turns CW."""
    mover = Joinery(name, m.c)
    p = Vector((x, 6.14, 23.322))
    for j in range(teeth):
        a = (j+phase)*tau/teeth
        u = Vector((cos(a), 0., sin(a)))
        mover.eased(p+u*radius, (1.067, 1.26, .938), .136, bronze[4],
                    n=1, turn=Matrix.Rotation(-a, 3, "Y"))
    mover.hoop(p, radius-.973, .603, paint[3], axis=Y, n=teeth*2, sides=8)
    mover.hoop(p-Y*.556, radius-.87, .192, bronze[5], axis=Y, n=teeth*2)
    for j in range(5):
        a = j*tau/5
        u = Vector((cos(a), 0., sin(a)))
        mover.bore(p, p+u*(radius-.961), .496, paint[4], 8)
        mover.bore(p+u*(radius-1.096)-Y*.375, p+u*(radius-1.096)-Y*.724, .324, bronze[5], 7)
    mover.lathe(p, [(-1.376, 1.216, paint[2]), (-.793, 1.668, paint[4]),
               (.859, 1.641, paint[3]), (1.131, 1.36, bronze[4]),
               (1.611, 1.146, bronze[5]), (1.851, .724, iron[3])], n=12, axis=-Y)
    if teeth == 20:
        # The offset crank pin runs in a horizontal slot on the crosshead.
        mover.bore(p, p+Z*2.019, .914, paint[3], 9)
        mover.bore(p+Z*2.019+Y*.337, p+Z*2.019+Y*5.727, .631, bronze[4], 10)
        mover.bore(p+Z*2.019-Y*.944, p+Z*2.019+Y*.362, .739, bronze[4], 10)
        mover.bore(p+X*4.828-Y*.223, p+X*4.828-Y*3.62, .634, wood[3], 10)
        mover.bore(p+X*4.828-Y*3.497, p+X*4.828-Y*4.15, .81, bronze[4], 10)
    mover.finish()


def head():
    piston = Joinery("Die", m.c)
    p = Vector((31.938, 10.702, 25.341))
    for s in (-1, 1):
        piston.eased(p+Z*(s*1.163), (8.164, 1.711, .976), .217, bronze[3], n=2)
        piston.eased(p+X*(s*3.676), (.804, 1.716, 2.435), .171, bronze[3], n=2)
    piston.lathe((31.938, 14.229, 15.131), [(0., 4.742, iron[1]), (.425, 5.039, bronze[4]),
                  (1.637, 4.787, bronze[3]), (2.163, 3.873, iron[3]),
                  (3.737, 1.762, green[3]), (8.221, 1.397, iron[5]),
                  (9.711, 1.419, bronze[3])], n=20)
    piston.eased((31.938, 12.416, 24.094), (3.321, 5.059, 1.661), .518, iron[4], n=2)
    piston.finish()


# Trestle, iron shoes and cast press bed.
for x in (22.731, 41.144):
    for y in (9.213, 21.836):
        b.eased((x, y, 3.495), (3.931, 4.247, 6.869), .577, green[2], n=2)
        b.eased((x, y, .822), (5.01, 5.489, 1.574), .472, iron[2], n=2)
    b.eased((x, 15.614, 4.12), (2.44, 15.47, 2.146), .263, green[3], n=2)
    b.eased((x, 20.153, 17.362), (4.341, 5.25, 19.751), .514, green[3], n=2)
    b.bore((x, 14.18, 8.233), (x, 14.18, 26.214), 1.326, green[3], 12)
    for h in (8.956, 23.491):
        b.bore((x, 14.18, h), (x, 14.18, h+1.622), 1.948, bronze[4], 12)
b.eased((32., 15.44, 7.256), (28.81, 19.273, 2.843), .912, iron[3], n=3)
b.eased((32., 15.44, 8.441), (29.243, 19.831, .981), .329, bronze[4], n=2)
b.eased((33., 17.527, 25.132), (27.518, 9.738, 5.972), 1.141, green[2], n=3)
b.lathe((31.938, 14.229, 8.813), [(0., 5.198, iron[2]), (1.251, 5.916, iron[3]),
        (1.472, 5.98, bronze[3]), (2.186, 5.587, bronze[5]), (2.252, 4.112, iron[1])], n=22)
for x in (31.938, 43.138):
    b.bore((x, 12.762, 23.322), (x, 17.483, 23.322), 1.174, iron[3], 12)
b.bore((43.138, 7.512, 23.322), (43.138, 14.75, 23.322), .76, bronze[3], 10)
axle("Flywheel", 31.938, 7., 20, 0., m.red)
axle("Pinion", 43.138, 4.2, 12, .5, green)
head()

# Back panel and shallow rolling hood. Leave the gears visible from above.
for x in (21.476, 44.533):
    b.eased((x, 23.821, 17.842), (2.792, 2.653, 35.617), .421, green[2], n=2)
    b.bore((x, 18.793, 34.619), (x, 23.833, 27.326), .518, bronze[4], 8)
for j in range(5):
    b.box(32.971, 24.623, 10.282+j*4.971, 22.763, 1.233, 4.693, wood[3+j%2])
m.shed((16.498, 16.081, 49.392, 28.749), 37.173, 2.471, green, trim=bronze, count=6)
nameboard(b, m, "PRESS", 32.445, 15.998, 33.525, 1.036, m.red[2], m.milk[6])
for s in (-1, 1):
    star(b, (32.445+s*15.181, 15.807, 34.476), 1.821, bronze)

# A rack faces the east approach. The samples match the seven choices in
# the Moorhead menu, top to bottom, with the last slot holding the scoop.
for x in (48.821, 61.281):
    for y in (7.628, 23.366):
        b.eased((x, y, 4.209), (2.283, 2.114, 8.354), .327, wood[3], n=1)
for j, (y, count) in enumerate(((24.852, 2), (18.478, 2), (12.104, 2), (5.73, 1))):
    z = 3.496+(3-j)*2.216
    b.eased((55.092, y, z), (15.312, 6.392, 1.242), .398, wood[2], n=2)
    b.box(55.092, y+2.89, z+1.486, 14.951, .685, 3.313, wood[4])
    b.box(55.092, y-2.994, z+.682, 14.956, .612, 1.919, m.sand[4])
    for s in (-1, 1):
        b.eased((55.092+s*7.114, y, z+1.172), (.731, 6.267, 2.379), .177, wood[4], n=1)
    for i in range(count):
        color = [m.c.leaf, m.blue, m.red, m.c.iron, m.milk, m.c.plum, m.c.sun][j*2+i]
        shell(b, Vector((51.711+i*6.49, y, z+.577)), 2.371, color)
    cap.eased((55.092, y+2.752, z+3.118), (14.251, 1.497, 1.062), .497, m.snow[6], n=2)
b.bore((56.82, 5.315, 5.916), (61.243, 7.724, 6.067), .429, bronze[4], 8)
b.lathe((56.749, 5.31, 4.291), [(0., 1.023, bronze[2]), (1.447, 1.873, bronze[4]),
        (1.58, 1.973, bronze[5]), (1.51, 1.764, bronze[2]), (.311, .712, bronze[2])], n=12)

# Sign and red fruit relief centered on the actual interaction square.
p = Vector((8., 23.418, 0.))
b.lathe(p, [(.071, 2.487, iron[3]), (1.743, 2.335, green[3]), (3.374, 1.313, bronze[3]),
            (18.22, 1.162, green[3]), (19.47, 1.547, green[4])], n=10)
b.lathe(p+Z*18.762, [(-1.353, 6.414, green[2]), (.536, 7.234, green[3]),
        (1.149, 6.731, bronze[4]), (1.328, 6.19, m.milk[6])], n=28, axis=-Y)
b.hoop(p+Z*18.762-Y*1.344, 5.986, .321, bronze[4], axis=Y, n=24)
shell(b, p+Z*15.381-Y*1.373, 3.46, m.red)
nameboard(b, m, "CO-OP", 8., 20.237, 12.414, .575, green[1])
cap.eased((8., 23.712, 25.731), (8.841, 3.151, 1.771), .881, m.snow[6], n=2)

# Enamel receiving chute at the west end of the bed.
b.eased((16.072, 12.638, 6.458), (11.273, 10.866, 1.186), .672, green[3], n=2)
for s in (-1, 1):
    b.eased((16.038, 12.651+s*4.891, 7.391), (11.092, 1.064, 2.809), .391, green[4], n=2)
    b.bore((11.439, 12.598+s*4.847, .041), (11.439, 12.598+s*4.847, 6.611),
           .713, iron[3], 8)
b.box(11.131, 12.738, 7.275, 1.172, 9.818, 2.637, green[3])
m.finish()
