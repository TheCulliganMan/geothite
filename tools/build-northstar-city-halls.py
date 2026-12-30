"""Minneapolis community library and the Battle Club. Doors are at x=72."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_arena import cup
from northstar_districts import faces, lamp, nameboard, outline
from northstar_docks import barrel_roof
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate


def tall_floors(m, trim, wall, library):
    b, cap = m.b, m.cap
    body = (4.391, 15.421, 155.609, 123.613)
    m.shell(body, 73.641, wall, trim=trim, row=4.157, step=11.489)
    for z, h, d, ink in ((6., 1.029, 1.38, m.lime[6]), (25.863, 1.411, 1.342, trim[5]),
                          (27.27, 1.546, 1.76, trim[2]), (48.347, .972, 1.248, trim[4]),
                          (71.223, 1.843, 1.408, trim[5]), (74.21, 1.421, 2.061, trim[3])):
        outline(b, cap, body, z, h, ink, over=d)
    for side, (angle, point, width) in enumerate(faces(body)):
        rotate(b, angle, point)
        for i in range(5 if side%2 else 7):
            span = width/(5 if side%2 else 7)
            x = span*(i+.5)
            if side == 0:
                # Keep the entry bay on the actual public threshold. Carry
                # a slightly broader reading room up the east return.
                x = [11.626, 33.217, 67.609, 67.609, 99.302, 119.04, 138.784][i]
                if i in (2, 3):
                    continue
            for j, z in enumerate((8.14, 30.886, 50.563)):
                high = j == 2
                w = 13.084 if high else 14.013
                panes(b, x, -.527, z, w, 11.514 if high else 14.66, trim,
                      (j*7+i*11+side)%7 in (0, 2), high)
                for s in (-1, 1):
                    b.box(x+s*w*.248, -1.825, z+(5.66 if high else 7.3),
                          .398, .423, 11.442 if high else 14.84, trim[3])
            if side:
                continue
            b.eased((x, -1.273, 7.54), (17.463, 3.112, 1.538), .287, m.lime[6], n=1)
            if library:
                b.eased((x, -2.118, 47.421), (18.064, 3.618, 1.203), .334, m.sand[3], n=2)
                for j in range(6):
                    b.book((x-6.854+j*2.746, -2.94, 47.814), (2.496, 3.694, 5.419+j*3%5),
                           (m.red, m.sage, m.jet, m.sand, m.blue)[(i+j)%5])
        rotate(b)
    for j, x in enumerate((5.752, 26.97, 49.237, 93.918, 113.7, 133.409, 154.323)):
        b.eased((x, 13.97, 36.712), (4.866, 5.222, 73.327), .411, trim[2], n=2)
        b.eased((x, 11.972, 38.732), (3.379, 2.327, 59.339), .349,
                m.lime[5] if library else m.brick[5], n=1)
        for z, h, w, ink in ((3.564, 7.078, 6.165, m.ledge[4]), (7.31, 1.326, 6.357, trim[5]),
                             (26.183, 1.619, 6.728, m.lime[5]), (68.812, 2.897, 5.566, trim[4]),
                             (70.943, 1.683, 7.092, m.lime[6])):
            b.eased((x, 12.47, z), (w, 6.237, h), .373, ink, n=2)
        if j in (0, 2, 3, 6):
            lamp(b, m, x, 8.932, 16.409, m.jet)
    m.door_at(14.785, paint=m.sage if library else m.red, trim=trim, double=True)
    for x in (59.851, 84.149):
        b.eased((x, 10.974, 12.824), (3.239, 8.762, 25.419), .421, trim[3], n=2)
        lamp(b, m, x, 6.782, 16.771, m.gold)
    b.eased((72., 6.991, 24.394), (33.031, 11.683, 2.31), .463, trim[2], n=2)
    b.eased((72., 6.828, 25.315), (33.452, 11.963, 1.034), .373, m.gold[4], n=2)
    cap.eased((72., 6.781, 26.313), (33.535, 11.935, 1.586), .737, m.snow[6], n=3)


def spine(m):
    b, cap = m.b, m.cap
    # Pages curl out from a leather spine. Page edges have their own bevels.
    for s in (-1, 1):
        for i in range(3):
            h, y = 52.13+i*.893, 7.133-i*.832
            color = [m.gold[4], m.sand[6], m.milk[6]][i]
            for k in range(8):
                def leaf(t, v):
                    return Vector((72.+s*(t*15.234+.322), y, h+v+2.86*sin(pi*.862*t)))
                a, c = k/8., (k+1)/8.
                b.prism([leaf(a, 0.), leaf(c, 0.), leaf(c, 14.21), leaf(a, 14.21)],
                        -Y*.925, color)
        for j in range(4):
            b.bend([leaf(t/10., 3.241+j*2.59)-Y*1.071 for t in range(2, 9)], .239, m.lime[3], 5)
    b.bore((72., 4.613, 51.348), (72., 4.613, 68.114), .769, m.sand[4], 8)
    b.relief([(77.135, 56.683), (80.641, 57.368), (80.641, 48.316),
              (78.97, 50.148), (77.135, 48.316)], 4.082, .496, m.red[4])
    for x in (32.042, 113.42):
        b.eased((x, 6.037, 4.017), (24.341, 6.242, 1.733), .464, m.sage[1], n=2)
        for j in range(3):
            b.box(x, 8.618, 5.568+1.42*j, 24.287, 1.264, 1.17, m.sand[3+j%2])
        for s in (-1, 1):
            b.eased((x+s*9.637, 6.618, 1.832), (2.086, 4.478, 3.643), .436, m.jet[2], n=2)
        cap.eased((x, 5.977, 5.317), (24.168, 5.374, 1.522), .648, m.snow[6], n=2)


def library():
    m = Lot("bookvault", "Community Library", 160, 128, door=72, town="Minneapolis")
    b, cap = m.b, m.cap
    tall_floors(m, m.sage, m.lime, True)
    b.front((72., 11.831, 50.427), (38.986, 7.249, 46.343), 1.311, m.sage[2], 3)
    for x in (59., 72., 85.):
        panes(b, x, 7.935, 30.742, 9.488, 11.951, m.milk, x == 72., False)
    nameboard(b, m, 'LIBRARY', 72., 4.984, 46.528, 1.122, m.jet[1])
    spine(m)
    barrel_roof(m, (3.122, 11.923, 156.878, 125.796), 75.346, 20.337, m.sage, ribs=12)
    for i in range(14):
        t = (i+.5)*pi/14
        x, h = 80.+72.442*cos(t), 17.426*sin(t)
        b.bore((x, 12.013, 75.416), (x, 12.017, 75.36+h), .734, m.gold[3], 8)
    b.eased((80., 12.53, 75.985), (149.214, 2.727, 1.784), .339, m.lime[5], n=2)
    for j in range(6):
        x = 42.973+j*14.81
        h = 89.11+4.051*sin((j+.5)*pi/6)
        b.eased((x, 72., h), (12.22, 64.11, 9.113), 1.462, m.jet[2], n=2)
        for i in range(6):
            b.eased((x, 46.34+i*10.22, h+4.399), (10.851, 9.259, .826), .332,
                    m.pane[3+(i*j)%2], n=1)
    m.finish()


def championship(m):
    """Tin pennants, gilt marquee, individual porcelain lights and trophy plaque."""
    b, cap = m.b, m.cap
    b.front((72., 11.96, 49.735), (38.355, 8.93, 46.339), 2.377, m.red[2], 3)
    for k in range(9):
        x = 72.+k*3.374-13.496
        b.eased((x, 7.492, 50.728), (2.282, 1.814, 42.693-abs(4-k)*2.452),
                .572, m.red[3+k%2], n=2)
    for x in (55.693, 88.307):
        b.bore((x, 6.587, 29.), (x, 6.587, 71.482), .83, m.gold[4], 10)
        star(b, (x, 5.837, 69.41), 3.37, m.gold)
    cup(m, (72., 6.24, 51.74))
    star(b, (72., 6.072, 67.113), 4.429, m.milk)
    for x in (15.31, 37.696, 103.047, 122.513, 142.498):
        b.bore((x-7.059, 10.854, 48.952), (x+7.059, 10.854, 48.952), .531, m.gold[4], 8)
        colors = m.blue if x in (15.31, 103.047, 142.498) else m.red
        for w, y, h, ink in ((5.687, 10.909, 27.358, m.gold[5]), (5.093, 10.437, 28.681, colors[3])):
            b.relief([(x-w, 48.917), (x+w, 48.917), (x+w, h+5.577), (x, h),
                      (x-w, h+5.577)], y, .849, ink)
        star(b, (x, 9.246, 39.613), 4.176, m.milk)
    nameboard(b, m, 'BATTLE CLUB', 72., 3.574, 32.797, 1.337, m.jet[1], m.cream)
    for i in range(17):
        x = 72.+(i-8)*4.138
        for z in (27.273, 38.304):
            b.bore((x, 3.245, z), (x, 2.345, z), .706, m.gold[3], 7)
            b.bore((x, 2.365, z), (x, 1.679, z), .512, m.warm, 7)
    for z in (26.366, 39.262):
        b.eased((72., 7.217, z), (72.904, 11.211, 1.367), .418, m.gold[3], n=2)
    cap.eased((72., 7.191, 40.36), (72.445, 11.17, 1.51), .705, m.snow[6], n=2)


def club():
    m = Lot("arenaclub", "Battle Club", 160, 128, door=72, town="Minneapolis")
    b, cap = m.b, m.cap
    tall_floors(m, m.jet, m.brick, False)
    championship(m)
    # Stepped limestone parapet round a row of north-facing clerestories.
    b.eased((80., 69.577, 74.103), (153.525, 110.671, 2.831), .453, m.jet[2], n=1)
    cap.eased((80., 69.577, 75.953), (152.548, 109.931, 1.732), .697, m.snow[5], n=2)
    # Open the well all the way down to the roof deck, so the vent
    # casings and the louvers remain visible from the gym's south steps.
    for z, h, ink in ((74.886, 4.824, m.brick[3]), (79.71, 1.17, m.gold[3]),
                      (80.88, .884, m.jet[4])):
        for y in (16.471, 122.641):
            b.eased((80., y, z+h*.5), (153.034, 4.044, h), .27, ink, n=2)
        for x in (5.507, 154.493):
            b.eased((x, 69.556, z+h*.5), (4.038, 102.895, h), .27, ink, n=2)
    for y in (16.471, 122.641):
        cap.eased((80., y, 82.32), (152.984, 4.03, 1.491), .642, m.snow[6], n=2)
    for x in (5.507, 154.493):
        cap.eased((x, 69.556, 82.32), (4.031, 102.822, 1.491), .642, m.snow[6], n=2)
    for x in (27.133, 132.867):
        b.eased((x, 41.826, 80.717), (29.631, 36.934, 11.712), 1.228, m.brick[3], n=2)
        for i in range(3):
            panes(b, x+8.911*(i-1), 22.985, 77.187, 6.683, 7.782, m.jet, i==0, False)
        b.eased((x, 41.898, 87.081), (31.764, 39.247, 1.903), .531, m.jet[3], n=2)
        cap.eased((x, 41.892, 88.271), (31.381, 38.953, 1.677), .732, m.snow[6], n=2)
        for y in (77.813, 103.704):
            b.eased((x, y, 77.729), (21.871, 21.871, 5.284), 1.281, m.jet[4], n=2)
            b.bore((x, y, 80.284), (x, y, 81.416), 8.953, m.jet[1], 18)
            b.hoop((x, y, 81.419), 8.602, .481, m.gold[3], axis=Z, n=20)
            for i in range(9):
                turn = Matrix.Rotation(i*tau/9., 3, "Z")
                b.eased(Vector((x, y, 81.563))+turn@(X*4.86), (5.523, 1.857, .436),
                         .191, m.jet[5], n=1, turn=turn)
            b.bore((x, y, 81.154), (x, y, 82.289), 2.632, m.jet[3], 14)
            cap.bore((x, y, 81.754), (x, y, 83.041), 8.819, m.snow[6], 18)
    for row in range(4):
        y = 34.412+21.417*row
        b.relief([(46.71, 74.106), (113.29, 74.106), (113.29, 83.924), (46.71, 83.924)],
                 y+9.87, 20.112, m.jet[2])
        turn = Matrix.Rotation(-.223, 3, "X")
        for j in range(8):
            x = 50.891+8.317*j
            b.eased((x, y, 86.117), (7.89, 19.874, .876), .368,
                    m.pane[3+(row*3+j)%2], n=1, turn=turn)
            b.eased((x+3.98, y, 86.397), (.824, 20.34, 1.282), .242,
                    m.jet[4], n=1, turn=turn)
        b.eased((80., y-9.878, 88.305), (67.671, 1.047, 1.478), .398, m.jet[4], n=2)
        cap.eased((80., y-9.655, 89.341), (67.388, 2.427, 1.48), .594, m.snow[6], n=2)
    m.finish()


library()
club()
