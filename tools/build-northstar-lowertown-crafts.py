"""Lowertown Crafts. A stitched sign and a working display case on the river walk."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_districts import awning, lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes


def bag(b, m, x, y, z):
    """The proprietor's satchel with Tussnip's braided green strap."""
    p = Vector((x, y, z))
    leather = m.c.walnut
    grass = m.c.leaf
    for side in (-1, 1):
        b.hoop(p + X * (side*4.16) + Z*2, .971, .232, m.gold[4], axis=Y, n=12)
    for j in range(3):
        path = []
        for t in range(29):
            a = t*pi/28
            lane = .418*sin(t*.941+tau*j/3.)
            lift = .232*cos(t*.941+tau*j/3.)
            path.append(p+X*((4.435+lane)*cos(a))+Z*(2.431+(4.23+lane)*sin(a))+Y*lift)
        b.bend(path, .279, grass[2+j], 6)
    b.front(p, (8.72, 3.137, 6.773), 1.325, leather[2])
    b.front(p-Y*.616, (8.272, 2.695, 6.356), 1.138, m.sand[2])
    b.front(p-Y*1.435+Z*1.656, (8.694, 1.943, 3.575), .936, m.sand[4])
    for i in range(6):
        a = p-X*2.853+X*(1.128*i)-Y*2.417+Z*.594
        b.bore(a, a+X*.62, .098, m.cream, 5)
    b.front(p-Y*2.326, (1.28, .471, 3.12), .451, leather[2])
    b.front(p-Y*2.622-Z*.479, (1.568, .328, 1.372), .387, m.gold[4])
    b.bore(p-Y*2.777-Z*.454, p-Y*3.026-Z*.454, .28, m.gold[6], 8)


def display(m):
    b = m.b
    # The bay sits entirely on the stone sill, east of the movement cell.
    for z, height, color in ((3., 6., m.sage[2]), (6., .83, m.lime[5]),
                             (21.05, 1.179, m.sage[3]), (21.85, .81, m.gold[4])):
        b.eased((46.72, 7.64, z), (21.658, 9.671, height), .788, color)
    b.front((46.72, 10.453, 13.39), (20.817, 1.28, 14.927), .97, m.warm)
    b.front((46.72, 9.73, 13.36), (18.927, .315, 13.823), .923, m.blue[1])
    for x in (36.82, 49.44, 56.658):
        b.box(x, 3.713, 13.37, .836, 1.247, 14.328, m.sage[4])
        b.box(x, 6.243, 19.42, .862, 6.738, 1.994, m.milk[4])
    for x in (38.3, 47.513, 55.271):
        b.bore((x, 6.418, 20.735), (x, 6.418, 19.92), .872, m.cream, 8)
    bag(b, m, 43.03, 6.628, 10.78)
    # Half a dozen bright red patches pinned to the dark felt.
    for j in range(6):
        p = (51.583 + 2.727*(j%2), 8.51, 11.721 + 2.983*(j//2))
        b.front(p, (2.614, .443, 2.83), .638, m.c.red[4])
        star(b, Vector(p)-Y*.254, 1.126, m.gold)
    for i, paint in enumerate((m.sage, m.c.iris, m.c.red)):
        b.front((53., 6.67, 7.113+i*1.019), (5.92, 5.33, 1.036), .418, paint[4])
    awning(b, m.cap, m, 46.757, 10.43, 26.13, 23.733, 9.463, 3.978, 7, m.red, m.milk)


def spool(m):
    """A red thread runs off the bobbin and through the open eye."""
    b = m.b
    p = Vector((27.3, 14.03, 56.7))
    axis = Vector((-.243, .087, .965)).normalized()
    b.eased((27.71, 14.03, 51.132), (18., 14., 8.98), .639, m.sage[2])
    b.lathe(p, [(-3., 8.612, m.sand[2]), (-1.3, 8.612, m.sand[4]),
                (-.87, 6.868, m.sand[5]), (11.65, 6.868, m.red[3]),
                (11.968, 8.612, m.sand[2]), (13.693, 8.612, m.sand[5]),
                (14.067, 7.718, m.sand[6]), (14.253, 2.537, m.sand[5]),
                (14.262, 1.869, m.jet[1])], axis=axis, n=18)
    for i in range(10):
        b.hoop(p+axis*(i*1.256+.041), 6.782, .733, m.red[4+i%2], axis=axis, n=17, sides=5)
    q = Vector((44.67, 13.73, 75.48))
    v = Vector((.446, .074, .892)).normalized()
    w = Y.cross(v).normalized()
    b.lathe(q, [(-30., .184, m.gold[3]), (-14., .836, m.gold[5]),
                (-3.48, .958, m.gold[5])], axis=v, n=10)
    b.bend([q+v*(3.72*cos(t*pi/12))+w*(1.479*sin(t*pi/12)) for t in range(25)],
           .728, m.gold[5], 7)
    b.bend([(27., 7.531, 64.), (32.74, 7.57, 65.32), (35.456, 8.181, 69.69),
            (38., 8.803, 73.138), (40.65, 9.236, 75.415), (42.871, 10.569, 76.009),
            q, (46.83, 16.872, 74.943), (49.807, 18.871, 71.54),
            (52.163, 18.416, 67.293), (52.444, 17.34, 63.189),
            (51.825, 15.943, 61.447)], .629, m.c.red[4], 8)


def lowertown():
    m = Lot("stitched", "Lowertown Crafts", 64, 64, door=24, town="St Paul")
    b, cap = m.b, m.cap
    rect = (3.347, 11.068, 60.65, 60.759)
    m.shell(rect, 47.41, m.brick, trim=m.lime, step=8.62, row=3.08)
    m.returns(rect, [8., 31.218], trim=m.lime, spacing=15., w=9.935, h=10.776, arch=True)
    m.door_at(rect[1], paint=m.sage, trim=m.lime)
    for z, h, color in ((26.27, 1.534, m.lime[4]), (27.69, .638, m.lime[6]),
                         (45.96, 1.181, m.sage[2]), (47.752, 1.041, m.sage[4])):
        outline(b, cap, rect, z, h, color, over=1.082)
    m.cornice(rect, 46.083, m.lime)
    for j, x in enumerate((11.41, 24.978, 38.67, 52.483)):
        panes(b, x, 10.763, 30.517, 9.728, 9.24, m.lime, j in (0, 2, 3), True)
    panes(b, 9.213, 10.719, 7.6, 6.46, 9.149, m.lime, True, True)
    m.hip((1.68, 9.53, 62.338, 62.737), 48.614, 10.658, m.sage, ridge=(.581, .446))
    m.stack(52.57, 49.23, 49.653, 63.29, r=2.944)
    display(m)
    lamp(b, m, 13.49, 10.639, 17.32, m.jet)
    lamp(b, m, 34.573, 10.639, 17.32, m.jet)
    nameboard(b, m, "CRAFTS", 22.358, 7.99, 26.992, 1.054, m.blue[1], m.cream)
    for x in (9.61, 34.84):
        b.bore((x, 8.2, 27.), (x, 11.42, 27.), .622, m.jet[2], 7)
    spool(m)
    m.finish()


if __name__ == "__main__":
    lowertown()
