"""The three doors on Mankato's lower gravel path."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead, blade, ray
from northstar_districts import lamp, nameboard, outline, shingled_pitch
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate


def barrel(m, x, y, depth, z, r, rise, paint, vents=False):
    """One half-ellipse of glass. The upper ribs collect light snow."""
    b, cap = m.b, m.cap
    n, rows = 12, 6
    step = depth/rows

    def at(i, j, plume=1.):
        t = pi*i/n
        return Vector((x+plume*r*cos(t), y+j*step, z+rise*plume*sin(t)))

    for i in range(n):
        for j in range(rows):
            glass = int(2.29+2.536*sin(pi*(i+.5)/n)+.659*cos(1.351*(i+3*j)))
            b.panel([at(i,j), at(i,j+1), at(i+1,j+1), at(i+1,j)], m.glaze[glass])
            if i in (2, 3, 4, 8) and (i+j)%5==2:
                b.panel([at(i, j+.07, 1.005), at(i, j+.34, 1.005),
                         at(i+1, j+.59, 1.005), at(i+1, j+.326, 1.005)],
                        m.glaze[min(6, glass+1)])
        b.bore(at(i, 0), at(i, rows), .281, paint[3], 6)
    for j in range(rows+1):
        arch = [at(i,j,1.008) for i in range(n+1)]
        b.bend(arch, .787 if j%3==0 else .474, paint[2], 7)
        b.bend([at(i,j,1.036) for i in range(n+1)], .369,
               m.gold[4] if j in (0, rows) else paint[5], 7)
        cap.bend([at(i,j,1.061)+Z*.16 for i in range(3,n-2)], .647, m.snow[6], 7)
    for j in (0, rows):
        front = j == 0
        hub = Vector((x, y+step*j, z-.031))
        for i in range(n):
            q = [hub, at(i,j), at(i+1,j)]
            b.panel(q if front else q[::-1], m.glaze[2+(i+int(front))%3])
            b.bore(hub, at(i,j), .245, paint[2], 6)
        b.bend([at(i,j,.723)+Y*(-.167 if front else .167) for i in range(n+1)], .339,
               m.gold[4], 7)
    if vents:
        # Leave short gaps between the individual hinged panels.
        for j in range(1, rows-1):
            base = at(6, j+.5)+Z*.682
            tilt = Matrix.Rotation(.131+(j%3)*.104, 3, "Y")
            b.eased(base, (6.486, step-.64, .762), .137, paint[1], n=1, turn=tilt)
            b.eased(base+Z*.462, (5.611, step-1.387, .388), .117, m.glaze[5], n=1, turn=tilt)
            for side in (-1, 1):
                p = base+Y*(side*(step-1.721)*.5)-X*2.816
                b.bore(p-Z*2.651, p+Z*(.49 if j%3 else .241), .216, m.gold[4], 6)
    cap.bore(at(6, 0)+Z*.727, at(6, rows)+Z*.727, .829, m.snow[6], 8)


def pot(m, x, y, z, r, species):
    b = m.b
    p = Vector((x, y, z))
    b.lathe(p, [(0., .767*r, m.brick[2]), (1.201*r, r, m.brick[4]),
                (1.281*r, 1.137*r, m.brick[2]), (1.56*r, 1.137*r, m.sand[3]),
                (1.61*r, r, m.sand[4]), (1.616*r, .913*r, m.c.walnut[1])], n=11)
    q = p+Z*(1.63*r)
    for j in range(6):
        v = ray(j*2.373+species*.33)
        tip = v*(r*(1.247-.108*j))+Z*(r*(.89+.383*j))
        blade(b, q, tip, v.cross(Z)*r*.588, Z*(r*.391), m.c.leaf[1+j%2:4+j%2], broad=True)
    if species%2 == 1:
        c = q+Z*(3.143*r)
        b.bore(q, c, .099*r, m.c.leaf[3], 6)
        for j in range(7):
            a = j*tau/7.
            bead(b, c, Vector((cos(a), -.253, sin(a)))*r*.732, r*.331,
                 (m.c.iris if species%3==0 else m.wheat)[4:6])
        b.bore(c-Y*.419*r, c+Y*.2*r, .331*r, m.sand[2], 9)


def prairie_lab():
    m = Lot("prairieglass", "Prairie Lab", 64, 64, door=24, town="Mankato")
    b, cap = m.b, m.cap
    rect = (3.21, 14.221, 60.79, 60.34)
    m.shell(rect, 27.192, m.sage, trim=m.sage, row=4.)
    # Four banks of glazing, stepped from the stone foundation to the roof ribs.
    for a, q, span, count in ((pi/2., (60.79, 14.221, 0.), 46.119, 4),
                              (pi, (60.79, 60.34, 0.), 57.58, 5),
                              (-pi/2., (3.21, 60.34, 0.), 46.119, 4)):
        rotate(b, a, q)
        for i in range(count):
            panes(b, (i+.5)*span/count, -.323, 6.807, 9.184, 17.51, m.sage, i%3 == 1, False)
        rotate(b)
    for x, size in ((9., 7.44), (40.91, 10.285), (53.85, 10.221)):
        panes(b, x, 13.778, 6.161, size, 17.877, m.sage, x < 46., False)
    for x in (16.904, 47.096):
        barrel(m, x, 11.51, 50.662, 27.336, 15.094, 14.878, m.sage, True)
    for z, color in ((26.228, m.gold[4]), (27.152, m.sage[4])):
        outline(b, cap, rect, z, .889, color, over=1.546, r=.271)
    # A weather mast and two rain gauges above the experimental seed beds.
    for x, h in ((4.851, 41.491), (59.149, 38.211)):
        b.bore((x, 12.547, 25.734), (x, 12.547, h), .59, m.sage[2], 8)
        b.lathe((x, 12.547, h), [(-3.817, 1.317, m.gold[3]), (-2.844, 1.337, m.gold[4]),
                              (2.634, 1.218, m.pane[5]), (4.151, 2.485, m.sage[5]),
                              (4.379, 2.485, m.gold[4]), (4.392, 2.168, m.jet[1])], n=12)
        for j in range(5):
            b.box(x, 11.233, h-1.963+j*.964, 1.234 if j%2 else 1.831, .311, .281, m.cream)
    m.door_at(14.514, paint=m.wheat, trim=m.sage, glass=m.warm)
    for x in (12.459, 35.542):
        b.eased((x, 4.11, 12.282), (1.617, 1.944, 24.547), .484, m.sage[3], n=2)
        b.eased((x, 4.107, 2.244), (2.951, 3.102, 4.471), .384, m.ledge[3], n=2)
        lamp(b, m, x, 5.453, 18.288, m.jet)
    m.shed((10.246, 3.287, 37.754, 14.779), 26.427, 2.613, m.sage, trim=m.sage, count=6)
    nameboard(b, m, "PRAIRIE", 24., 3.674, 28.926, .963, m.sage[1], m.cream)
    for x, w in ((6.114, 8.702), (49.852, 22.812)):
        b.eased((x, 7.137, 2.994), (w, 7.442, 5.98), .837, m.c.ash[3])
        b.eased((x, 7.137, 5.981), (w+.786, 7.878, 1.224), .482, m.c.ash[4], n=2)
        b.eased((x, 7.137, 6.611), (w-.632, 6.634, .372), .457, m.c.walnut[1])
    for i, x in enumerate((6.121, 42.585, 49.875, 56.943)):
        pot(m, x, 7.136, 6.638, 2.417-i*.124, i+1)
        b.bore((x+2.168, 5.072, 6.821), (x+2.212, 4.283, 10.274), .169, m.milk[4], 6)
        b.front((x+2.212, 4.256, 10.277), (2.187, .374, 1.177), .24, m.milk[5], n=2)
    m.finish()


def throw(m):
    """The local pattern repeats three ivory diamonds, with a hand-knotted fringe."""
    b = m.b
    def point(u, v):
        drop = v*.794 + .628*sin(u*pi/23.)
        fold = .636*sin(u*.663)*v/14. + .176*sin(v*.57)
        return Vector((27.741+u*1.271, 2.187+fold, 33.228-drop))
    for v in range(14):
        for u in range(23):
            distance = abs(u%8-3)+abs(v-6)
            if v in (0, 12) or distance == 3:
                ink = m.milk[5]
            elif v in (2, 10) or distance < 3:
                ink = m.c.plum[3]
            else:
                ink = m.c.iris[2]
            b.panel([point(u, v+1), point(u+1, v+1), point(u+1, v), point(u, v)], ink)
    for j in range(0, 23, 2):
        p = point(j+.6, 14.)
        b.bend([p, p-Z*.773, p-Z*(1.413+(j%5)*.172)-Y*.273], .221, m.milk[4], 6)
    for j in range(23):
        a = point(j, 0)
        r = point(j+1, 0)
        b.prism([a, r, r+Y*2.814, a+Y*2.814], -Z*.357, m.c.iris[2])


def weaver():
    m = Lot("shuttlehouse", "The Weaver's Balcony", 64, 64, door=24, town="Mankato")
    b, cap = m.b, m.cap
    rect = (3.851, 12.343, 60.149, 59.748)
    m.shell(rect, 46.828, siding=m.lime, trim=m.c.walnut, row=3.145)
    m.returns(rect, [8.413, 29.29], trim=m.c.walnut, spacing=15.56, w=10.07, h=12.9)
    for x in (10.176, 24.721, 39.311, 53.853):
        panes(b, x, 11.593, 28.461, 9.641, 12.163, m.c.walnut, x > 30., False)
    for x in (9.447, 41.578, 53.291):
        panes(b, x, 11.547, 7.384, 7.943 if x < 10. else 9.663, 13.449,
              m.c.walnut, x < 49., False)
    m.door_at(11.798, paint=m.c.iris, trim=m.c.walnut, glass=m.warm)
    b.eased((32., 8.616, 24.458), (58.246, 11.235, 2.071), .617, m.c.walnut[2])
    for i in range(24):
        x = 4.173+2.421*i
        b.box(x, 8.716, 25.513, 2.316, 11.456, .713, m.c.ash[3+i%2])
        b.box(x, 3.756, 28.863, .672, .673, 6.147, m.c.walnut[3])
    for x in (5.549, 13.837, 34.353, 58.451):
        b.box(x, 4.218, 16.161, 1.876, 1.966, 32.284, m.c.walnut[2])
        cap.eased((x, 4.218, 33.042), (2.598, 2.456, 1.45), .435, m.snow[5])
        b.box(x, 4.216, 2.497, 2.957, 2.941, 4.971, m.ledge[4])
    b.eased((32., 3.816, 32.167), (56.187, 1.636, 1.633), .365, m.c.ash[4])
    cap.eased((15., 3.816, 33.34), (21.483, 1.68, .887), .624, m.snow[6])
    throw(m)
    lamp(b, m, 14.553, 11.852, 17.121, m.jet)
    # Bobbins on the windowsill under the balcony.
    b.eased((47.728, 8.514, 5.74), (19.555, 7.032, 1.254), .427, m.sand[3])
    for j, silk in enumerate((m.sage, m.red, m.c.iris, m.wheat)):
        p = Vector((41.14+j*4.358, 8.614, 6.31))
        b.lathe(p, [(0., 2.131, m.c.walnut[2]), (.681, 2.131, m.c.ash[4]),
                    (.804, 1.728, m.c.ash[3]), (4.377, 1.728, silk[4]),
                    (4.623, 2.131, m.c.ash[3]), (5.063, 2.131, m.c.ash[4]),
                    (5.234, .612, m.c.ash[3]), (5.794, .617, m.c.walnut[1])], n=12)
    # Run the plum ridge across the balcony. Build the pitch in the same
    # joinery space as the wall ends and rotate the finished roof together.
    first = [len(group.points) for group in (b, cap)]
    shingled_pitch(b, cap, m, (1.925, 2.481, 61.63, 62.563), 47.43, 18.243,
                   m.c.ash, m.c.iris, m.c.walnut, seed=161)
    for group, offset in zip((b, cap), first):
        for p in group.points[offset:]:
            p.x, p.y = 64.-p.y, p.x
    m.stack(14.244, 44.158, 50.431, 67.316, m.plum)
    m.finish()


def seed_house():
    m = Lot("claypots", "The Seed House", 64, 64, door=24, town="Mankato")
    b, cap = m.b, m.cap
    # The main cottage has a separate low nursery and a glazed lean-to.
    cottage = (3.691, 12.179, 39.811, 60.243)
    m.shell(cottage, 32.261, siding=m.milk, trim=m.c.ash)
    m.door_at(12.083, paint=m.sage, trim=m.c.walnut)
    for a, q, span in ((-pi/2, (3.691, 60.243, 0.), 48.061),
                        (pi, (39.811, 60.243, 0.), 36.121)):
        rotate(b, a, q)
        for j in range(3):
            panes(b, span*(j+.5)/3., -.814, 7.74, 8.739, 14.447, m.sage, j != 1)
        rotate(b)
    panes(b, 9.751, 11.483, 8.379, 7.149, 12.597, m.sage, True, False)
    shingled_pitch(b, cap, m, (1.62, 5.775, 41.88, 62.574), 33.26, 19.527,
                   m.sand, m.sage, m.c.walnut, seed=306)
    m.stack(11.877, 48.231, 36.748, 53.671, m.plum)
    m.port((21.715, 8.633, 39.238), 4.811, m.c.walnut, lit=True)
    lamp(b, m, 35.911, 11.704, 19.33)
    nameboard(b, m, "SEEDS", 23.667, 8.816, 28.051, 1.021, m.sage[1], m.cream)
    for x in (14., 33.):
        b.bore((x, 9.274, 28.061), (x, 12.742, 28.061), .687, m.c.ash[3], 7)
    # A broad bay for the clay pots and the seed packets. Keep the
    # viewing line through the lower half of the nursery open.
    b.eased((50.245, 36.521, 2.472), (22.561, 48.667, 4.941), .686, m.ledge[4])
    b.eased((50.245, 36.521, 4.842), (23.424, 49.121, 1.271), .667, m.sage[4])
    for j in range(6):
        y = 11.671+j*9.854
        b.bore((60.538, y, 4.443), (60.538, y, 20.484), .75, m.sage[3], 7)
        b.bore((39.36, y, 34.987), (61.996, y, 20.231), .683, m.sage[4], 7)
        if j == 5:
            continue
        b.box(60.539, y+4.923, 12.565, .447, 9.821, 15.046, m.glaze[2+j%2])
        for i in range(3):
            a = 39.324+i*7.491
            z = 34.861-i*4.882
            edge = Vector((7.491, 0., -4.882))
            q = Vector((a, y, z))
            panel = [q, q+edge, q+edge+Y*9.854, q+Y*9.854]
            b.prism(panel, -Z*.427, m.glaze[3+(i+j)%2])
            b.bore(q, q+Y*9.854, .338, m.sage[5], 6)
            if i == 0 or j == 4:
                cap.prism([v+Z*.027 for v in panel], Z*.944, m.snow[6])
    for y in (11.821, 60.762):
        b.relief([(39.351, 20.367), (39.351, 34.761), (61.553, 20.367)],
                 y, .466, m.glaze[3])
        for x in (44.771, 49.969, 55.082):
            b.box(x, y-.497, 20.22+(61.982-x)*.321,
                  .588, .667, (61.982-x)*.652, m.sage[5])
        b.box(50.351, y, 20.087, 22.787, 1.457, 1.592, m.sage[3])
        b.box(50.351, y, 12.317, 1.218, 1.27, 15.731, m.sage[4])
    b.box(50.412, 60.711, 12.514, 21.193, .571, 15.209, m.glaze[2])
    for z in (6.131, 13.315):
        b.eased((50.132, 11.988, z), (20.768, 11.743, .932), .364, m.c.ash[4])
        for i, x in enumerate((42.813, 47.157, 53.221, 57.565)):
            pot(m, x, 10.013, z+.421, 1.497, i if z > 10. else 2)
        for x in (40.523, 59.66):
            b.box(x, 7.131, 7.26, .88, 1.111, 14.474, m.sage[2])
    for i in range(2):
        pot(m, 6.831+5.263*i, 6.659, .04, 2.294, 1+i)
    m.finish()


if __name__ == "__main__":
    prairie_lab()
    weaver()
    seed_house()
