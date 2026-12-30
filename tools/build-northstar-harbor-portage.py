"""Shared gear on the Grand Marais dock and along Ely's carry trail."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_bluff_stores import paddle
from northstar_canoe import canoe
from northstar_districts import awning, lamp, nameboard, outline, shingled_pitch
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_gothic import shingles
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate
from northstar_shipyard import life_ring


def bell(m):
    b, cap = m.b, m.cap
    x, y = 69., 32.842
    rect = (x-9.431, y-8.314, x+9.431, y+8.314)
    b.box(x, y, 44.726, 17.236, 14.919, 11.284, m.sage[1])
    outline(b, cap, rect, 48.688, 2.173, m.milk[5], over=.716)
    for dx in (-7.899, 7.899):
        for dy in (-6.792, 6.792):
            b.eased((x+dx, y+dy, 56.569), (1.489, 1.489, 12.716), .191, m.red[3], n=1)
            for z in (51.61, 61.33):
                b.eased((x+dx, y+dy, z), (2.319, 2.319, 1.412), .213, m.milk[5], n=2)
    b.bore((59.925, y, 60.778), (78.075, y, 60.778), .937, m.jet[2], 8)
    b.lathe((x, y, 52.337), [(0., 4.814, m.gold[2]), (.612, 4.923, m.gold[5]),
            (1.248, 4.46, m.gold[3]), (1.833, 3.853, m.gold[3]), (5.37, 3.207, m.gold[4]),
            (6.991, 2.258, m.gold[5]), (7.446, .878, m.gold[2]), (8.851, .887, m.gold[3])], n=20)
    b.bore((x, y, 51.231), (x, y, 52.989), .815, m.jet[2], 9)
    m.hip((57.676, 22.643, 80.324, 43.041), 62.773, 7.478, m.red, trim=m.milk, seams=4.65)
    b.bore((69., y, 69.081), (69., y, 73.988), .524, m.jet[1], 8)
    b.bore((69., y, 72.839), (69., y, 74.366), 1.194, m.gold[4], 10, .476)


def floats(m):
    b = m.b
    for i, w in enumerate((8.888, 7.268)):
        x = 49.237+i*8.657
        h = 5.465+i*.762
        b.eased((x, 6.845, 1.136+h*.5), (w, 7.615, h), .524, m.sand[3], n=2)
        for j in range(3):
            b.box(x, 2.742, 1.914+h/3.*j, w+.228, .526, 1.333, m.sand[4+j%2])
        for s in (-1, 1):
            b.eased((x+s*(w/2.-.672), 2.472, 1.274+h*.5), (1.082, .732, h+.319),
                    .147, m.sand[2], n=1)
        for j in (-1, 1):
            color = m.red if j < 0 else m.sage
            p = Vector((x+w*.208*j, 6.518+j*.411, h+.462))
            b.lathe(p, [(0., 1.451, color[3]), (2.713, 1.728, color[5]),
                        (4.239, 1.664, m.milk[6]), (6.755, .715, color[5]),
                        (7.208, .497, color[2])], n=10)
            b.hoop(p+Z*7.858, .581, .164, m.jet[3], axis=Y, n=10, sides=5)
    b.bore((72.874, 5.734, 1.218), (72.874, 5.734, 9.869), 1.193, m.jet[3], 10)
    for j in range(5):
        b.hoop((72.874, 5.734, 1.857+.944*j), 3.766, .547, m.sand[5], n=18, sides=6)
    b.bore((72.874, 5.734, 9.386), (72.874, 5.734, 10.284), 2.716, m.jet[4], 10)


def cooperative():
    m = Lot("cooperation", "Harbor Co-op", 96, 64, door=24, town="Grand Marais")
    b, cap = m.b, m.cap
    rect = (3.547, 14.057, 92.453, 59.223)
    m.shell(rect, 31.119, siding=m.milk, trim=m.sage, row=2.58)
    m.returns(rect, [7.341], m.sage, spacing=16., w=10.73, h=14.4, arch=True)
    for j in range(9):
        b.eased((48., 1.427+1.473*j, .597), (91.615, 1.421, 1.183), .132,
                m.sand[2+(j*5)%3], n=1)
    for x in (5.124, 90.876):
        b.lathe((x, 4.47, .012), [(0., 1.536, m.jet[3]), (7.14, 1.472, m.sand[2]),
            (8.845, 1.673, m.jet[4]), (9.591, 1.514, m.red[3]), (10.611, .677, m.red[4])], n=10)
    for x in (44.358, 59.294, 74.236):
        panes(b, x, 13.47, 7.488, 12.734, 14.469, m.sage, x < 60., False)
        for s in (-1, 1):
            b.box(x+s*3.274, 12.12, 14.74, .367, .375, 14.81, m.milk[5])
        b.eased((x, 12.222, 6.95), (14.98, 4.333, 1.038), .287, m.sage[2], n=2)
    m.door_at(13.68, paint=m.sage, trim=m.blue, double=True)
    lamp(b, m, 11.186, 12.815, 18.766, m.jet)
    life_ring(b, m, (86.446, 11.192, 15.639), 5.428)
    awning(b, cap, m, 59.43, 13.234, 26.214, 47.386, 10.851, 3.315, 9, m.sage, m.milk)
    nameboard(b, m, "HARBOR CO-OP", 26.381, 8.426, 28.263, .786, m.jet[1])
    for x in (11.339, 41.414):
        b.box(x, 10.68, 28.311, 1.271, 6.318, 4.715, m.jet[2])
    for x in (4.114, 89.387):
        b.prism([(x, 14., 30.851), (x, 59.341, 30.851), (x, 34.4, 48.581)], X*2.413, m.sage[3])
        rotate(b, -pi/2. if x < 40. else pi/2., (4.069 if x < 40. else 91.914, 34.4, 0.))
        m.port((0., 0., 37.72), 4.72, m.milk, lit=True)
        rotate(b)
    m.slate = m.blue
    for y in (6.573, 62.574):
        shingles(b, cap, m, (1.528, y, 32.117), (1.528, 34.4, 49.021), (92.944, 0., 0.),
                 int(y), 7, 15, thaw=-.238)
        b.bore((1.577, y, 31.716), (94.433, y, 31.716), 1.087, m.sage[2], 8)
    b.bore((1.383, 34.4, 49.124), (94.617, 34.4, 49.124), 1.426, m.blue[4], 9)
    cap.bore((1.467, 34.4, 50.335), (94.533, 34.4, 50.335), 1.362, m.snow[6], 10)
    floats(m)
    bell(m)
    m.finish()


def carry_rack(m):
    b = m.b
    for x in (48.161, 78.469):
        b.eased((x, 8.343, 8.413), (2.731, 1.876, 16.797), .312, m.sand[2], n=1)
        b.eased((x, 8.412, 1.361), (4.568, 14.891, 2.658), .392, m.sand[3], n=1)
        b.eased((x, 8.318, 5.134), (2.658, 14.892, 2.152), .346, m.sand[2], n=1)
        b.bore((x, 8.417, 14.781), (x, 5.415, 4.251), .826, m.red[4], 8)
    # The open canoe faces the player. Hull ribs and the center yoke are
    # visible at street height. No flat boat is painted onto the windows.
    first = len(b.points)
    canoe(b, m.red)
    turn = Matrix.Rotation(1.095, 3, 'X')
    for p in b.points[first:]:
        p.xyz = Vector((63.334, 13.718, 11.619))+turn@p*1.706
    for x in (48.161, 78.469):
        b.bore((x, 9.743, 19.819), (x, 14.631, 21.764), .446, m.sand[4], 8)


def workshop():
    m = Lot("carrytrail", "Portage Workshop", 96, 64, door=24, town="Ely")
    b, cap = m.b, m.cap
    # Lower east shed fits the adjoining Mart. Shared boards stop at
    # the stone sill and leave the canoe in the shelter of the gallery.
    cabin = (3.137, 10.823, 46.924, 60.036)
    shed = (44.689, 17.744, 92.684, 59.941)
    m.shell(cabin, 33.88, siding=m.sand, trim=m.jet, row=2.786)
    m.shell(shed, 32.47, siding=m.sand, trim=m.sage, row=2.786)
    for angle, origin, span in ((pi/2, (92.684, 17.744, 0.), 42.197),
                                (pi, (92.684, 59.941, 0.), 89.547),
                                (-pi/2, (3.137, 60.036, 0.), 49.213)):
        rotate(b, angle, origin)
        n = round(span/15)
        for j in range(n):
            panes(b, span*(j+.5)/n, -.36, 8.384, 10.298, 14.812, m.jet, j%2 == 1, False)
        rotate(b)
    for x in (52.42, 67.45, 82.489):
        panes(b, x, 17.126, 8.476, 12.898, 16.95, m.jet, True, False)
        b.eased((x, 16.821, 7.427), (15.469, 3.456, 1.472), .317, m.lime[5], n=1)
    m.door_at(10.368, paint=m.red, trim=m.jet)
    nameboard(b, m, "PORTAGE", 24.391, 7.166, 28.726, .982, m.sage[1])
    lamp(b, m, 10.841, 9.924, 20.572, m.jet)
    lamp(b, m, 37.977, 9.924, 20.572, m.jet)
    for j, ink in enumerate((m.sage, m.red)):
        paddle(b, m, 24., 4.827-j*1.097, 39.369, (j*2.-1.)*.956, ink, .747)
    star(b, (24., 2.591, 39.46), 4.643, m.gold)
    m.hip((41.778, 4.734, 94.333, 61.742), 33.726, 10.734, m.sage,
          ridge=(.37, .152), trim=m.jet)
    shingled_pitch(b, cap, m, (1.584, 3.337, 48.541, 61.947),
                   34.47, 17.393, m.sand, m.red, m.jet, seed=131)
    m.stack(37.744, 46.366, 38.34, 53.337, m.plum, 2.943)
    for x in (44.482, 91.852):
        b.eased((x, 6.462, 16.599), (2.347, 2.339, 32.912), .246, m.jet[2], n=1)
        b.box(x, 6.462, 1.673, 3.311, 3.311, 3.345, m.ledge[4])
    for i in (0, 1):
        paddle(b, m, 49.776+2.78*i, 12.531, 26.679, pi/2, (m.sage, m.red)[i], .842)
    carry_rack(m)
    m.finish()


cooperative()
workshop()
