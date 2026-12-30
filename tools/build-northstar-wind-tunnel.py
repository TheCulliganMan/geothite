"""Wind tunnel and upper catwalk at Saven's St. Cloud gym."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_districts import lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_housewares import Joinery, X, Y, Z
from northstar_navigation import panes
from northstar_docks import barrel_roof


def rotor(m):
    b = m.b
    # A stationary intake ring and an independently turning pitched fan.
    p = Vector((40., 8.938, 42.))
    b.bore(p+Y*4.2, p-Y*.151, 12.669, m.jet[1], 36)
    for y, r, w, color in ((.435, 13.054, 1.742, m.jet[4]), (1.61, 12.858, 1.039, m.milk[5]),
                            (2.472, 12.11, .813, m.red[4]), (1.213, 11.522, .636, m.jet[2])):
        b.hoop(p-Y*y, r, w, color, axis=Y, n=36)
    for j in range(12):
        a = tau*j/12.
        q = p+Vector((cos(a)*13.646, -2.362, sin(a)*13.646))
        b.bore(q, q-Y*.461, .374, m.gold[4], 8)
    for side in (-1, 1):
        brace = p+X*side*10.619-Z*6.721
        b.bore(brace, brace+Y*10.131, 1.48, m.jet[3], 10)
        b.bore(brace, brace+X*side*4.516-Z*5.419, .936, m.milk[5], 8)
    f = Joinery("WindRotor", m.c)
    for i in range(6):
        def blade(t, offset):
            a = i*tau/6.-t*t*.416+offset*(.189+.174*(1.-t))
            r = 2.121+8.385*t
            return p+Vector((r*cos(a), -1.94+.802*offset, r*sin(a)))
        for j in range(6):
            lo, hi = j/6., (j+1)/6.
            strip = [blade(lo, -1), blade(hi, -1), blade(hi, 1), blade(lo, 1)]
            ink = m.sand[5] if j==5 else m.milk[6] if j==4 else m.glaze[3+(i%2)]
            f.prism(strip, Y*.495, ink)
            f.bore(strip[0], strip[1], .207, m.milk[6], 6)
    f.bore(p-Y*.66, p-Y*3.275, 3.284, m.jet[4], 18)
    f.bore(p-Y*3.219, p-Y*4.551, 2.932, m.red[4], 16, 1.956)
    f.bore(p-Y*4.533, p-Y*4.919, 1.961, m.gold[4], 16, 1.414)
    f.finish()


def windsock(m):
    b = m.b
    p = Vector((24.442, 28.711, 65.543))
    b.bore(p-Z*24., p, .657, m.jet[3], 10)
    b.bore(p-Z*2.68, p+Z*.471, .947, m.red[4], 9)
    b.bore(p+Z*.242, p+Z*1.731, .787, m.c.berry, 9)
    b.bore(p, p+X*4.337, .437, m.milk[5], 8)
    sleeve = Joinery("HarborFlag", m.c)
    def point(t, i):
        a = tau*i/12.
        r = 4.311-2.539*t
        return p+Vector((4.311+27.248*t, r*cos(a)+1.713*sin(4*t),
                          r*sin(a)-4.384-5.883*t**1.842))
    b.hoop(p+X*4.311-Z*4.384, 4.321, .278, m.jet[4], axis=X, n=12)
    for j in range(15):
        for i in range(12):
            lo, hi = j/15., (j+1)/15.
            quad = [point(lo, i), point(lo, i+1), point(hi, i+1), point(hi, i)]
            base = m.sand if j//3%2==0 else m.milk
            sleeve.panel(quad, base[4+(1 if i<6 else 0)])
            sleeve.panel(quad[::-1], base[2])
    sleeve.finish()


def control(m):
    b = m.b
    q = Vector((78.653, 25.414, 0.))
    b.lathe(q, [(0., 11.461, m.jet[4]), (6.141, 10.772, m.lime[4]), (30., 9.337, m.milk[4]),
                (37.471, 9.066, m.red[4]), (45.76, 9.342, m.milk[5]),
                (47.203, 13.679, m.jet[4]), (48.918, 13.799, m.sand[5]),
                (49.256, 11.434, m.jet[2]), (58.629, 14.02, m.pane[3]),
                (59.033, 14.697, m.milk[5]), (60.674, 14.011, m.red[4]),
                (62.639, 2.277, m.jet[3]), (63.923, .01, m.jet[1])], n=10, smooth=False)
    for i in range(10):
        a = tau*i/10.
        d = Vector((cos(a), sin(a), 0.))
        b.bore(q+d*11.04+Z*48.938, q+d*14.14+Z*59.482, .569, m.milk[6], 8)
        b.bore(q+d*9.69+Z*42.471, q+d*13.02+Z*47.821, .737, m.jet[4], 7)
    b.bore(q+Z*61., q+Z*69.343, .518, m.milk[5], 8)
    b.bore(q+Z*67.214, q+Z*69.641, 1.133, m.c.berry, 10)
    m.cap.bore(q+Z*60.423, q+Z*63.212, 14.034, m.snow[6], 10, 1.591)


def hangar():
    m = Lot("tailwind", "Wind tunnel", 96, 64, town="St Cloud")
    rect = (3.483, 14.85, 92.517, 60.484)
    m.shell(rect, 30.581, siding=m.blue, trim=m.jet, row=3.551)
    m.returns(rect, (7.613,), m.milk, spacing=19.04, w=12.616, h=15.821)
    m.door_at(12.885, paint=m.sand, trim=m.milk, double=True)
    b = m.b
    for x in (4.821, 26.623, 53.377, 71.449, 91.179):
        b.eased((x, 12.88, 14.92), (3.093, 5.567, 29.839), .454, m.jet[2], n=2)
        for j in range(3):
            b.box(x, 9.996, 4.144+2.168*j, 3.261, 1.064, 1.007, m.sand[5])
        lamp(b, m, x, 9.621, 19.64)
    for i, x in enumerate((15.849, 62.577, 81.348)):
        panes(b, x, 13.91, 8.347, 15.611 if i!=1 else 12.75, 15.378, m.milk, i==1, False)
    for x in (15.849, 71.984):
        width = 19.996 if x < 40 else 35.147
        b.eased((x, 9.37, 25.627), (width, 8.848, 1.114), .393, m.jet[3], n=1)
        m.rail((x-width*.49, 5.375, 26.038), (x+width*.49, 5.375, 26.038),
               h=4.461, trim=m.sand, pitch=4.542)
    for z, h, ink in ((29.69, 1.452, m.milk[6]), (31.13, 1.78, m.red[4]),
                      (32.891, 1.033, m.milk[5])):
        outline(b, m.cap, (3.229, 12.614, 92.771, 60.627), z, h, ink, over=1.011)
    barrel_roof(m, (1.922, 11.969, 94.078, 62.182), 33.748, 16.922, m.blue, ribs=6)
    control(m)
    windsock(m)
    rotor(m)
    nameboard(b, m, "GYM", 40., 6.122, 25.996, 1.283, m.jet[2], m.milk[7], m.sand[4])
    m.finish()


hangar()
