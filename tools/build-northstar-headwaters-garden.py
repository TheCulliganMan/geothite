"""Headwaters Garden. The walking line at Bemidji's gym is eight pixels west of center."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead, blade, ray, ramp
from northstar_districts import lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes


def conservatory(m):
    """Cast ribs hold curved banks of graduated glass over the nursery.
    Keep the glass visible in winter where heat melts the snow."""
    b, cap = m.b, m.cap
    for z, h, reach, ink in ((29.448, 2.041, 1.99, m.sage[2]), (31.466, .674, 2.316, m.gold[4]),
                             (32.078, 1.213, 2.024, m.sage[4])):
        outline(b, cap, (3.24, 11.337, 92.76, 60.451), z, h, ink, over=reach)
    def q(t, y, r=1.):
        return Vector((48.+45.717*r*cos(pi*t), y, 33.182+26.512*r*sin(pi*t)))
    # Each bay has individual glazing bars, overlapping the lower sheet.
    n = 18
    for j in range(6):
        lo = 10.444+j*8.611
        for i in range(n):
            a, c = i/n, (i+1)/n
            tint = int(2+2.42*sin((i+.5)*pi/n)+.62*sin((i*5+j*2)*.8))
            b.panel([q(a, lo), q(a, lo+8.613), q(c, lo+8.613), q(c, lo)], m.glaze[tint])
            b.bore(q(a, lo), q(a, lo+8.645), .288, m.sage[2], 7)
        for x in (3.724, 92.276):
            b.bore((x, lo, 33.455), (x, lo+8.694, 33.455), 1.44, m.sage[3], 9)
            cap.bore((x, lo, 34.57), (x, lo+8.634, 34.57), .84, m.snow[6], 9)
    for j in range(7):
        y = 10.455+j*8.604
        arch = [q(i/n, y) for i in range(n+1)]
        b.bend(arch, 1.081 if j in (0, 6) else .662, m.sage[1], 8)
        b.bend([q(i/n, y, 1.015) for i in range(n+1)], .561,
               m.gold[4] if j in (0, 6) else m.sage[5], 7)
        cap.bend([q(i/n, y, 1.022)+Z*.551 for i in range(3, n-2)],
                 .833 if j in (0, 6) else .629, m.snow[5+j%2], 7)
    for y in (10.557, 61.973):
        # Fanlights with an inner row of curved leaded panes.
        hub = Vector((48., y, 33.013))
        sign = -1 if y < 30. else 1
        for i in range(n):
            end = q(i/n, y)
            a = [hub, end, q((i+1)/n, y)]
            b.panel(a if sign < 0 else a[::-1], m.glaze[2+(i+1)%3])
            b.bore(hub, end, .297, m.sage[1], 7)
        b.bend([q(i/n, y+sign*.113, .822) for i in range(n+1)], .396, m.gold[3], 8)
        b.bend([q(i/n, y+sign*.19, .75) for i in range(n+1)], .374, m.sage[5], 8)
    # North-south ridge vent, with paired opening panels.
    b.eased((48., 36.181, 59.375), (12.318, 36.677, 2.186), .532, m.sage[1], n=2)
    for i in range(5):
        y = 22.142+i*7.012
        for side in (-1, 1):
            turn = Matrix.Rotation(side*.314, 3, "Y")
            p = Vector((48.+side*3.241, y, 61.89))
            b.eased(p, (7.023, 6.72, .794), .14, m.glaze[4+i%2], n=1, turn=turn)
            b.eased(p+Y*3.312, (7.121, .553, 1.149), .151, m.sage[3], n=1, turn=turn)
    b.bore((48., 16.96, 63.), (48., 55.644, 63.), .784, m.gold[4], 9)
    cap.eased((48., 36.133, 63.612), (2.34, 37.854, 1.71), .648, m.snow[6], n=2)


def badge(m):
    b = m.b
    # The Pine Badge is set in a ring of brass seeds. Its stepped
    # branches are separate pieces with a raised fold down each center.
    anchor = Vector((40., 8.84, 45.125))
    for i, (radius, ink) in enumerate(((11.114, m.sage[1]), (10.512, m.gold[3]),
                                       (9.783, m.sage[3]))):
        b.bore(anchor-Y*i, anchor-Y*(i+1.044), radius, ink, 36)
    b.hoop(anchor-Y*3.112, 9.684, .349, m.gold[5], axis=Y, n=36)
    for i in range(20):
        radial = Vector((cos(i*tau/20.), 0., sin(i*tau/20.)))
        bead(b, anchor+radial*8.481-Y*3.112, radial*.946-Y*.073, .292, (m.gold[2], m.gold[5]))
    b.box(40., 5.453, 39.241, 1.781, 1.384, 3.134, m.sand[4])
    for level in range(3):
        radius = 6.312-1.287*level
        z = 40.294+3.27*level
        for side in (-1, 1):
            rim = [(40., z+6.879), (40.+radius*side, z), (40., z+.872)]
            if side == 1:
                rim.reverse()
            b.relief(rim, 5.687-level*.526, 1.32, m.milk[5] if side==1 else m.milk[7])
    star(b, (40., 3.755, 52.375), 1.822, m.gold)
    # The copper leaves below the glass echo the plants in the beds.
    for j in range(7):
        a = .22+j*.408
        root = Vector((69.113, 8.313, 34.238))
        size = 9.62+2.178*sin(2*a)
        blade(b, root, Vector((cos(a), 0., sin(a)))*size,
              Vector((-sin(a), 0., cos(a)))*1.481, -Y*1.212, m.gold[2:5])
    nameboard(b, m, "GYM", 40., 3.633, 29.851, 1.361, m.sage[1], m.cream)
    for x in (29.122, 50.878):
        b.bore((x, 4.254, 34.563), (x, 8.741, 35.718), .57, m.gold[3], 8)
        lamp(b, m, x, 6.773, 16.761)


def sprout(m, p, height, i):
    b = m.b
    # Warm the starter trays behind the low sill even during the snow season.
    b.lathe(p, [(0., 1.431, m.plum[3]), (2.611, 1.995, m.plum[5]),
                (2.762, 2.172, m.brick[4]), (3.175, 2.128, m.sand[4]),
                (3.191, .021, m.jet[1])], n=9)
    q = p+Z*3.104
    b.bore(q, q+Z*height, .132, m.green[3], 6)
    for j in range(4):
        a = j*2.354+i*.71
        d = ray(a)
        reach = height*(.93-j*.096)
        blade(b, q+Z*(height*(.13+.216*j)), d*reach+Z*reach*.76,
              d.cross(Z)*reach*.41, Z*reach*.233,
              m.green[1+j:4+j], broad=True)


def garden():
    m = Lot("nurseryhouse", "Headwaters Garden", 96, 64, town="Bemidji")
    m.green = ramp("Nursery flats", "112b22 1f4b2e 337341 538f3d 82ad3b 9cc54c cdda5a e5e17e")
    body = (3.331, 11.354, 92.669, 60.418)
    m.shell(body, 29.416, m.brick, trim=m.sage, row=2.952)
    m.returns(body, (7.738,), m.sage, spacing=14.21, w=10.924, h=15.287, arch=True)
    b = m.b
    m.door_at(10.452, paint=m.red, trim=m.milk, double=True)
    for i, x in enumerate((10.28, 21.913, 58.166, 71.518, 84.87)):
        panes(b, x, 10.514, 8.84, 9.754 if i<2 else 10.912, 14.377, m.sage, i%3 != 0, True)
    for x in (3.763, 27.856, 52.144, 92.237):
        b.eased((x, 10.162, 16.321), (2.923, 3.732, 30.084), .363, m.sage[3], n=2)
        for z in (2.441, 26.983):
            b.eased((x, 10.162, z), (4.347, 4.714, 4.775), .271, m.milk[5], n=2)
            b.eased((x, 10.162, z+2.178), (4.641, 4.943, .631), .212, m.gold[3], n=2)
    for x, count in ((15.578, 4), (72.183, 7)):
        w = count*4.944
        b.eased((x, 5.893, 3.074), (w, 5.786, 6.112), .42, m.sage[1], n=2)
        b.eased((x, 5.829, 6.255), (w+.865, 6.724, 1.011), .273, m.sand[4], n=2)
        for j in range(count):
            pos = x+(j+.5-count*.5)*4.944
            b.front((pos, 2.841, 3.155), (4.563, .833, 4.695), .35, m.sage[3+j%2], 2)
            sprout(m, Vector((pos, 5.317, 6.673)), 2.93+1.53*sin(j*2.2+.758), j)
        # Small wooden plant label.
        b.box(x+w*.397, 3.114, 10.331, .411, .33, 7.676, m.milk[5])
        b.front((x+w*.397, 2.719, 13.173), (3.761, .478, 2.631), .238, m.milk[7], 2)
        for j in range(2):
            b.box(x+w*.397, 2.391, 12.713+j*.852, 2.413-.62*j, .176, .296, m.sage[3])
        m.cap.eased((x, 2.617, 6.882), (w+.283, 1.228, .961), .429, m.snow[6], n=2)
    conservatory(m)
    badge(m)
    m.finish()


garden()
