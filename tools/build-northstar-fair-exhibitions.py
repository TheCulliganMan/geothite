"""Three buildings on the State Fair loop, in source pixels from each entrance."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_districts import lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_farmstead import bale, brace, star
from northstar_housewares import Joinery, X, Y, Z
from northstar_navigation import panes, rotate


def canopy(m, x, w, y, z, color, stripe):
    """The only projecting, lit canopy on each hall is over its real threshold."""
    b = m.b
    front = 1.724
    b.eased((x, (front+y)/2, z), (w, y-front, 2.384), .981, color[2])
    for i in range(9):
        u = x + w*((i+.5)/9. - .5)
        b.eased((u, (front+y)/2, z+1.196), (w/9. - .062, y-front, .84), .248,
                (color if i%2==0 else stripe)[5], n=1)
        b.bore((u, front+.252, z), (u, front-.513, z), .551, m.cream, 8)
    m.cap.eased((x, (front+y)/2, z+2.013), (w-.251, y-front-.216, .764), .865, m.snow[6])
    for side in (-1, 1):
        at = x + side*(w*.5-1.764)
        b.lathe((at, front+1.647, 0.), [(0., 1.595, color[2]), (3.12, 1.595, color[3]),
                (3.71, 1.029, m.gold[3]), (z-4.1, .877, color[4]),
                (z-3.247, 1.295, m.gold[4]), (z-.67, 1.468, color[2])], n=8)
        b.bore((at, front+1.647, z-6.172), (at-side*5.441, front+1.647, z-1.), .513, color[5], 7)


def bulbs(m, start, end, n, radius, palette):
    for j in range(n):
        p = Vector(start).lerp(Vector(end), j/(n-1))
        m.b.bore(p+Y*.144, p-Y*.357, radius, palette[j%len(palette)], 8, radius*.846)


def milk(m, x, y, z, s=1.):
    """Rolled shoulder, raised glass rings and a ribbed screw cap."""
    b = m.b
    p = Vector((x, y, z))
    rim, cool, red = m.milk, m.blue, m.red
    profile = [(0., 7.621, rim[2]), (.412, 8.634, rim[4]), (1.172, 8.982, rim[5]),
               (4.728, 8.982, rim[6]), (4.809, 9.173, cool[2]), (5.343, 9.231, cool[5]),
               (17.133, 9.231, cool[4]), (17.681, 9.194, cool[5]), (17.712, 8.982, cool[2]),
               (19.813, 8.982, rim[5]), (21.589, 8.743, rim[6]), (23.118, 7.733, rim[6]),
               (25.313, 5.987, rim[6]), (27.341, 5.237, rim[6]), (30.6, 5.237, rim[5]),
               (30.644, 5.796, red[2]), (31.697, 5.917, red[5]),
               (34.813, 5.917, red[4]), (35.218, 5.232, red[6]), (35.287, 4.712, red[4])]
    b.lathe(p, [(d*s, r*s, ink) for d, r, ink in profile], n=22)
    for i in range(18):
        at = p + Vector((5.879*cos(i*tau/18), 5.879*sin(i*tau/18), 31.764))*s
        b.bore(at, at+Z*(2.746*s), .131*s, red[6], 5)
    face = p + Vector((0., -9.06, 11.36))*s
    b.bore(face+Y*.7*s, face-Y*.3*s, 5.554*s, rim[6], 20)
    b.bore(face-Y*.244*s, face-Y*.573*s, 4.862*s, cool[2], 20)
    star(b, face-Y*.606*s, 4.115*s, m.gold)
    m.cap.lathe(p+Z*(35.266*s), [(0., 5.556*s, m.snow[4]), (.817*s, 5.081*s, m.snow[6]),
                                (1.373*s, 2.998*s, m.snow[6])], n=16)


def can(m, x, y, z, s):
    b, metal = m.b, m.zinc
    p = Vector((x, y, z))
    b.lathe(p, [(h*s, r*s, metal[i]) for h, r, i in (
        (0., 3.58, 1), (.62, 3.58, 3), (.73, 3.33, 1), (7.81, 3.32, 5),
        (8.42, 3.01, 6), (9.62, 1.94, 5), (10.39, 1.997, 3), (10.733, 2.645, 4),
        (11.401, 2.638, 6), (11.661, 2.083, 5))], n=14)
    for side in (-1, 1):
        b.bend([p+Vector((side*dx, 0., h))*s for dx, h in
                ((2.253, 9.139), (4., 9.247), (4.451, 8.619), (4.451, 7.11), (3.126, 6.7))],
               .219*s, metal[2], 6)
    b.bend([p+Vector((dx, 0., h))*s for dx, h in
            ((-1.182, 11.437), (-1.043, 12.721), (1.043, 12.721), (1.182, 11.437))],
           .337*s, m.c.ash[4], 7)


def ribbon(m, x, y, z, s, silk):
    b = m.b
    for side in (-1, 1):
        b.relief([(x+side*u*s, z+h*s) for u, h in
                  ((-.43, -.797), (3.056, -1.223), (4.085, -9.461),
                   (2.38, -8.11), (.883, -9.113))], y, s*.641, silk[4])
    at = Vector((x, y-.619*s, z))
    for i in range(12):
        a = tau*i/12.
        p = at + Vector((cos(a), -.024, sin(a)))*s*3.75
        b.bore(p, p-Y*.86*s, 1.555*s, silk[4+i%2], 7)
    b.bore(at, at-Y*(1.55*s), 3.632*s, m.gold[4], 16)
    b.bore(at-Y*1.54*s, at-Y*1.8*s, 3.113*s, silk[2], 16)
    star(b, at-Y*1.81*s, 2.923*s, m.gold)


def dairy():
    m = Lot("dairyexhibition", "The Dairy Exhibition", 192, 64, door=24, town="State Fair")
    b, cap = m.b, m.cap
    # A central cold room with two lower cream brick wings. The south face
    # of the display is set behind the sidewalk, entirely inside the lot.
    for left, right in ((4.174, 73.72), (118.28, 187.826)):
        rect = (left, 14.237, right, 59.441)
        m.shell(rect, 31.84, m.milk, trim=m.blue, step=10.66, row=4.322)
        outline(b, cap, rect, 4.529, 1.377, m.blue[4], over=1.041)
        outline(b, cap, rect, 26.823, 2.664, m.blue[3], over=.872)
        outline(b, cap, rect, 28.837, .527, m.gold[4], over=1.075)
        m.hip((left-2.318, 10.671, right+2.318, 62.), 32.077, 11.231, m.blue,
              ridge=(.722, .443), trim=m.milk)
        # Side returns have their own glazing but no doors.
        if left < 10.:
            a, q = -pi/2, (left, 59.441, 0.)
        else:
            a, q = pi/2, (right, 14.237, 0.)
        rotate(b, a, q)
        for i in range(3):
            panes(b, (i+.5)*15.062, -.234, 7.31, 10.221, 11.64, m.blue, i != 1)
        rotate(b, pi, (right, 59.441, 0.))
        for i in range(4):
            panes(b, (i+.5)*17.386, -.411, 7.331, 11.133, 12.176, m.blue, i == 1, False)
        rotate(b)
    for x in (46.11, 61.22, 130.782, 145.89, 161., 176.11):
        panes(b, x, 13.863, 7.66, 11.073, 11.41, m.blue, x < 140. or x > 170.)
    for x in (6.147, 39.02, 68.279, 123.729, 153.424, 185.853):
        b.eased((x, 13.153, 15.716), (2.148, 2.479, 26.971), .346, m.milk[4], n=2)
        lamp(b, m, x, 12.086, 20.38, m.blue)
    for x in (23.753, 168.247):
        p = Vector((x, 35.667, 42.664))
        b.lathe(p, [(-4.674, 10.889, m.blue[2]), (.683, 10.889, m.blue[3]),
                    (1.549, 11.47, m.milk[4]), (2.55, 11.47, m.milk[5]),
                    (2.91, 9.925, m.gold[4])], n=16)
        milk(m, x, 35.667, 45.55, 1.051)
    m.door_at(13.792, paint=m.blue, trim=m.milk, double=True, glass=m.warm)
    canopy(m, 24., 29.467, 14.34, 23.637, m.blue, m.milk)
    nameboard(b, m, "ENTER", 24., 3.228, 28.762, 1.034, m.blue[1], m.cream)
    can(m, 44.711, 5.791, .04, .918)
    can(m, 52.697, 7.784, .04, .81)
    can(m, 173.378, 5.825, .04, .88)
    # North Star tower and refrigerated plinth. The active Buttermuse
    # sculpture is mounted by the game's regional model bank.
    center = (71.23, 23.916, 120.77, 60.892)
    m.shell(center, 46.106, m.lime, trim=m.blue, step=11.247, row=4.382)
    m.hip((68.911, 10.07, 123.089, 62.68), 46.572, 8.486, m.blue,
          ridge=(.68, .612), trim=m.milk)
    b.front((96., 23.753, 18.49), (42.228, 2.417, 32.381), 3.79, m.jet[1])
    for i in range(11):
        b.front((96.+(i-5)*3.337, 22.401, 19.513),
                (3.147, .339, 26.731), .291, m.pane[2+i%2], 1)
    for x in (73.17, 118.83):
        b.eased((x, 16.847, 22.706), (5.341, 16.718, 45.407), .878, m.milk[4])
        b.eased((x, 16.847, 4.115), (6.442, 17.472, 8.23), .494, m.blue[3], n=2)
        b.eased((x, 16.847, 32.091), (6.813, 17.696, 2.257), .472, m.gold[4], n=2)
        ribbon(m, x, 8.327, 25.553, .808, m.red)
    b.eased((96., 13.66, 2.089), (45.343, 22.033, 4.173), 4.807, m.jet[3])
    b.eased((96., 13.66, 4.456), (45.721, 22.469, 1.455), 4.418, m.milk[5])
    b.eased((96., 13.66, 5.739), (42.512, 21.394, 1.199), 4.236, m.sea)
    b.eased((96., 14.98, 35.112), (52.393, 20.634, 3.016), 1.185, m.blue[2])
    for x in (83., 96., 109.):
        b.bore((x, 11., 34.167), (x, 11., 33.113), 2.843, m.cream, 10)
    nameboard(b, m, "DAIRY", 96., 6.47, 42.027, 2.03, m.blue[2], m.cream)
    for h in (33.841, 50.221):
        bulbs(m, (71.388, 5.553, h), (120.612, 5.553, h), 15, .639, (m.c.lit, m.cream))
    # The central water tower has an exposed trestle and steel hoops.
    for side in (-1, 1):
        at = 96.+side*7.782
        for y in (31.617, 45.142):
            b.bore((at, y, 53.52), (at, y, 65.947), 1.051, m.jet[2], 7)
            b.bore((at, y, 54.784), (192.-at, y, 65.641), .421, m.jet[4], 6)
    b.eased((96., 38.43, 65.923), (21.853, 20.348, 1.438), .641, m.jet[3])
    b.lathe((96., 38.43, 66.537),
            [(0., 9.487, m.jet[2]), (1.09, 9.487, m.gold[4]), (13.423, 9.487, m.milk[5]),
             (14.313, 9.487, m.gold[4]), (14.381, 10.796, m.jet[2]),
             (21.147, .386, m.blue[4]), (22.334, .387, m.gold[4])], n=18, smooth=False)
    for z in (68.537, 76.95):
        b.hoop((96., 38.43, z), 9.467, .337, m.jet[4], n=18, sides=5)
    m.finish()


def gambrel(m, left, right, eave):
    b, cap = m.b, m.cap
    # Continuous rolled zinc on four pitches. Keep both broken slopes
    # and their cap strips legible when looking down the avenue.
    profile = [(8.75, eave), (16.721, eave+13.255), (35.746, eave+19.5),
               (54.772, eave+13.255), (62.948, eave)]
    for x in (left+1.34, right-1.34):
        turn = Matrix.Rotation(pi*.5, 3, 'Z')
        b.prism([(x-.84, y, z-.419) for y, z in profile], X*1.68, m.red[3])
        b.eased((x, 35.746, eave+7.435), (1.892, 9.717, 9.927), .631, m.milk[4])
        for i in range(5):
            b.eased((x, 35.746, eave+4.274+i*1.513), (7.827, 2.271, .931),
                    .241, m.jet[3], n=1, turn=turn)
    for i in range(4):
        y, z = profile[i]
        v, w = profile[i+1]
        a = Vector((left, y, z))
        t = Vector((left, v, w))
        step = X*(right-left)
        b.prism([a, a+step, t+step, t], -Z*1.377, m.jet[3+i%2])
        cap.prism([a+Z*.05, a+step+Z*.05, t+step+Z*.05, t+Z*.05], Z*1.261, m.snow[5+i%2])
        for j in range(21):
            p = X*(.435+(right-left-.87)*j/20.)
            b.bore(a+p, t+p, .963 if j in (0, 20) else .281,
                   m.milk[4] if j in (0, 20) else m.jet[5], 7)
        b.bore(a, a+step, .812, m.jet[5], 8)
    b.bore((left, 35.746, eave+19.477), (right, 35.746, eave+19.477), 1.263, m.milk[4], 8)


def turbine(m):
    b = m.b
    p = Vector((80., 34.922, 49.35))
    b.lathe(p, [(-9.35, 8.634, m.c.walnut[2]), (1.212, 8.656, m.red[3]),
                (3.13, 8.662, m.milk[5]), (20.92, 6.357, m.red[4]),
                (21.412, 7.331, m.milk[5]), (25.915, 7.331, m.milk[4]),
                (26.152, 8.594, m.jet[1]), (32.13, .581, m.jet[4]),
                (33.58, .54, m.gold[4])], n=12, smooth=False)
    for i in range(12):
        v = X*cos(i*tau/12.)+Y*sin(i*tau/12.)
        b.bore(p+v*8.496+Z*2.947, p+v*6.339+Z*20.957, .298, m.milk[4], 6)
    hub = Vector((80., 17.877, 72.))
    b.bore(hub+Y*12.707, hub, 1.291, m.tin[3], 10)
    f = Joinery("WindRotor", m.c)
    for i in range(4):
        a = .664+i*tau/4
        u = X*cos(a)+Z*sin(a)
        w = X*sin(a)-Z*cos(a)
        f.bore(hub+u*2., hub+u*17.817, .597, m.c.walnut[3], 6)
        for j in range(5):
            d = 5.12+j*2.491
            start = hub+u*d+w*.165
            end = start+u*2.411
            shade = m.red[5] if j == 4 else m.milk[6]
            f.prism([start, end, end+w*4.417+Y*1.082, start+w*4.417+Y*1.082],
                    -Y*.34, shade)
        f.bore(hub+u*5.063+w*4.493+Y*1.09, hub+u*17.557+w*4.493+Y*1.09,
               .248, m.c.walnut[3], 6)
    f.bore(hub+Y*1.196, hub-Y*1.411, 2.66, m.gold[4], 12)
    f.bore(hub-Y*1.373, hub-Y*2.181, 1.937, m.red[4], 12, 1.586)
    f.finish()


def silo(m, x):
    b, cap = m.b, m.cap
    at = Vector((x, 33.157, 43.118))
    b.lathe(at, [(-5.516, 10.434, m.red[2]), (1.083, 10.434, m.red[4]),
                 (1.914, 10.843, m.red[4]), (23., 10.843, m.milk[5]),
                 (24.212, 11.966, m.jet[1]), (27.818, 11.076, m.sage[3]),
                 (31.053, 8.979, m.sage[4]), (33.046, 5.483, m.sage[4]),
                 (34.141, 1.341, m.sage[4]), (35.639, 1.331, m.gold[4])], n=20)
    for h in (6., 15.24, 21.93):
        b.lathe(at+Z*h, [(0., 10.918, m.red[2]), (1.361, 10.931, m.red[5])], n=20)
    cap.lathe(at, [(30., 9.326, m.snow[4]), (33.882, 5.483, m.snow[5]),
                   (35.071, 1.341, m.snow[6])], n=20)


def barn():
    m = Lot("championbarn", "The Oatlet Barn", 160, 64, door=24, town="State Fair")
    b = m.b
    wall = (4.334, 20.872, 155.666, 59.264)
    m.shell(wall, 32.11, siding=m.red, row=4.217)
    m.returns(wall, [9.891], trim=m.milk, w=11.95, h=12.67, spacing=17.51)
    # A row of open stanchions with white braces. All lower panels
    # continue across at sill height except at the operating entrance.
    for x in (6.432, 39.889, 62.22, 85.778, 126.385, 152.51):
        b.eased((x, 12.991, 15.836), (2.846, 2.875, 31.57), .301, m.milk[4], n=2)
        b.box(x, 13.037, 2.866, 3.847, 3.791, 5.721, m.ledge[4])
        b.bore((x, 13., 21.321), (x, 20.839, 30.314), 1.021, m.sand[3], 7)
        for s in (-1, 1):
            if 6. < x+s*6.768 < 154.:
                brace(b, (x, 13.2, 22.517), (x+s*6.768, 13.2, 31.219), 1.469, 1.611, m.milk[5])
    for x in (51., 73.991, 139.153):
        panes(b, x, 20.412, 12.914, 14.37, 11.878, m.milk, x < 60. or x > 90., False)
        b.front((x, 19.378, 8.083), (17.41, 2.027, 9.138), .639, m.red[3])
        for s in (-1, 1):
            brace(b, (x+7.938*s, 18.132, 4.433), (x-7.938*s, 18.132, 11.721),
                  .97, .82, m.milk[4])
    m.door_at(20.114, paint=m.red, trim=m.milk, double=True)
    canopy(m, 24., 27.01, 20.44, 24.303, m.red, m.milk)
    nameboard(b, m, "ENTER", 24., 3.338, 29.114, .972, m.red[1], m.cream)
    for x in (10.422, 36.687, 118.717):
        lamp(b, m, x, 20.361, 19.891)
    for x in (19.847, 140.153):
        silo(m, x)
    gambrel(m, 2.222, 157.778, 32.44)
    turbine(m)
    nameboard(b, m, "BARN", 79.989, 10.517, 39.97, 2.167, m.red[2], m.cream, m.milk[5])
    for x in (59., 101.):
        b.bore((x, 11., 39.629), (x, 22., 39.629), .923, m.jet[2], 7)
    bulbs(m, (55.222, 9.409, 48.338), (104.778, 9.409, 48.338), 17, .649, (m.cream, m.c.lit))
    # A small hay platform and the reclaimed oak board supporting Oatlet.
    for i in range(2):
        for j in range(2):
            bale(b, (99.582+i*12.836, 7.77+j*7.737, .392), 1.279, 0., m, j*2+i)
    b.eased((106., 11.737, 7.558), (29.81, 18.348, 1.774), .843, m.sand[3])
    ribbon(m, 85.778, 11.53, 25.376, 1.005, m.blue)
    ribbon(m, 126.385, 11.53, 25.376, .93, m.blue)
    bale(b, (51.673, 9.589, .124), 1.132, -.233, m, 41)
    m.finish()


def box_office(m, x, open_window):
    b = m.b
    b.front((x, 13.74, 15.494), (24.77, 2.49, 22.816), 1.029, m.jet[2])
    b.front((x, 12.644, 16.216), (22.793, 1.179, 19.388), 1.577,
            m.warm if open_window else m.pane[3])
    for side in (-1, 1):
        at = x+side*8.648
        b.front((at, 11.574, 16.113), (4.927, 1.01, 19.298), .734,
                m.red[3] if open_window else m.blue[2])
        b.bore((at, 10.869, 14.122), (at, 10.869, 25.891), .71, m.red[4] if open_window
               else m.blue[4], 6)
        b.box(x+side*5.663, 11.621, 17.396, .692, 1.041, 16.979, m.gold[4])
        b.box(x+side*9.1, 11.111, 15.328, 4.63, 1.367, .834, m.gold[5])
    b.box(x, 11.006, 21.184, 11.368, .851, .668, m.jet[2])
    b.eased((x, 10.438, 5.333), (24.389, 7.412, 10.462), 1.498, m.blue[2])
    for offset in (-8., 0., 8.):
        b.front((x+offset, 6.593, 5.633), (6.527, .759, 6.375), .457, m.blue[4], n=2)
    b.eased((x, 9.977, 10.679), (24.68, 10.722, 1.758), 1.245, m.gold[4])
    b.eased((x, 9.861, 11.713), (24.852, 10.964, .793), .983, m.milk[5])
    if open_window:
        b.eased((x-2.738, 8.341, 12.729), (4.18, 3.613, 1.27), .471, m.c.ash[2])
        for i in (0, 1):
            b.bore((x-2.794, 8.314, 13.42+i*.87), (x-2.794, 8.314, 14.231+i*.87),
                   1.673, (m.sage, m.red)[i][4], 10)
        b.front((x+2.53, 9.738, 14.251), (4.656, 1.032, 4.343), .334, m.jet[3])
        star(b, (x+2.534, 9.193, 14.226), 1.711, m.gold)
    else:
        # A closed shutter inside the counter. The sill still reads as a solid barrier.
        for j in range(6):
            b.box(x, 11.995, 12.861+j*1.433, 11.236, .989, 1.372, m.sage[2+j%2])


def grandstand():
    m = Lot("midwaystage", "Grandstand", 224, 64, door=24, town="State Fair")
    b, cap = m.b, m.cap
    rect = (4.478, 14.389, 219.522, 60.65)
    m.shell(rect, 49.339, m.blue, trim=m.milk, step=14.928, row=5.418)
    m.returns(rect, [8., 31.24], m.milk, spacing=19.316, w=12.717, h=11.571)
    for z, h, color, brim in ((25.691, 1.343, m.blue[1], 1.374),
                               (27.028, 2.379, m.milk[4], 2.466),
                               (29.412, .921, m.gold[4], 2.831),
                               (46.238, .816, m.gold[4], 1.159),
                               (48.468, 1.967, m.jet[2], 2.299)):
        outline(b, cap, rect, z, h, color, over=brim)
    outline(b, cap, rect, 50.335, .665, m.jet[4], over=1.094, snow=m.snow[6])
    for i in range(6):
        box_office(m, 54.+i*28., i in (0, 1, 4))
    for i in range(7):
        x = 40.+i*28.
        b.eased((x, 11.465, 12.873), (3.311, 5.87, 25.749), .638, m.milk[5])
        b.eased((x, 11.863, 2.736), (4.84, 7.176, 5.451), .586, m.lime[4], n=2)
        lamp(b, m, x, 9.027, 19.542, m.jet)
        if i < 6:
            b.eased((x+14., 9.77, 26.619), (28., 11.335, 2.592), .641, m.blue[3])
            for j in range(7):
                b.box(x+2.+j*4., 4.05, 25.802, 4., .721, 2.23,
                      m.milk[5] if j%2 else m.sage[4])
    for x in (7.651, 216.349):
        b.eased((x, 13.292, 26.399), (11.413, 20.631, 52.798), 3.812, m.blue[2])
        for i in range(3):
            b.eased((x+3.144*(i-1), 3.147, 29.), (1.875, 1.294, 44.363-4.89*abs(i-1)),
                    .601, m.milk[4])
        for k in range(3):
            b.eased((x, 13.042, 51.02+k*1.76), (12.89-k*2.338, 22.368-k*2.306, 1.748), 2.321,
                    m.gold[4] if k == 1 else m.milk[4])
        b.lathe((x, 12.483, 55.136), [(.08, 3.458, m.jet[2]), (2.151, 3.453, m.jet[4]),
                   (2.326, 2.923, m.gold[4]), (7.313, 2.916, m.cream),
                   (8.221, 3.413, m.jet[4]), (11.124, .271, m.gold[4])], n=12)
        cap.eased((x, 18.89, 55.738), (7.316, 4.328, 1.429), .962, m.snow[6])
    # The west bay is the only entrance in the authored event grid.
    m.door_at(13.857, paint=m.red, trim=m.milk, double=True, glass=m.warm)
    canopy(m, 24., 25.996, 14.456, 23.662, m.red, m.milk)
    nameboard(b, m, "ENTER", 24., 3.328, 28.949, 1.022, m.red[2], m.cream)
    for x in (24., 40., 56., 196.):
        panes(b, x, 13.77, 33.536, 10.869, 10.231, m.milk, x != 40., False)
    # Stepped enamel marquee and two brass music notes.
    for width, h, y, paint in ((119.661, 18.74, 11.577, m.gold[3]),
                                (113.841, 22.161, 11.493, m.gold[4]),
                                (101.639, 25.942, 11.408, m.gold[4]),
                                (118., 16.631, 10.83, m.jet[1]),
                                (111.91, 20.034, 10.742, m.jet[1]),
                                (99.84, 24.041, 10.657, m.jet[1])):
        b.front((124., y, 40.496), (width, 4.816, h), .837, paint, n=2)
    nameboard(b, m, "GRANDSTAND", 124., 8.772, 40.457, 1.961, m.blue[1], m.cream, m.jet[1])
    for z in (30.43, 50.677):
        bulbs(m, (76.65, 8.183, z), (171.35, 8.183, z), 29, .583, (m.cream, m.c.lit))
    for x in (71.349, 174.651):
        b.bore((x, 8.466, 37.063), (x, 7.23, 37.063), 2.355, m.gold[5], 12)
        b.box(x+1.955, 7.899, 41.076, .813, .873, 8.814, m.gold[5])
        b.relief([(x+1.627, 45.617), (x+5.421, 44.173), (x+5.641, 41.184),
                  (x+1.846, 43.074)], 8.24, .865, m.gold[4])
    m.finish()


if __name__ == "__main__":
    dairy()
    barn()
    grandstand()
