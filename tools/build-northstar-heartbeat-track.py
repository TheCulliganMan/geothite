"""Rochester's Heartbeat Track, with a Care Badge stopwatch and enamel split times."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_districts import lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes
from northstar_care import heart, trace
from northstar_docks import barrel_roof


def stopwatch(m):
    b = m.b
    center = Vector((40., 9.63, 37.473))
    for i, (r, ink) in enumerate(((9.47, m.jet[1]), (9.78, m.gold[3]),
                                  (9.079, m.gold[5]), (8.477, m.milk[6]))):
        b.bore(center-Y*i*1.046, center-Y*(i+1)*1.046, r, ink, 36)
    rim = center-Y*4.218
    b.hoop(rim, 8.434, .392, m.jet[2], axis=Y, n=36)
    for j in range(24):
        a = tau*j/24
        d = Vector((cos(a), 0., sin(a)))
        b.bore(rim+d*(6.574 if j%3==0 else 7.115), rim+d*7.851,
               .255 if j%3==0 else .168, m.jet[3], 6)
    for s in (-1, 1):
        d = Vector((.762*s, 0., .647))
        bearing = center + d*9.13 - Y*2.025
        b.bore(bearing, bearing+d*2.186, 1.346, m.jet[3], 10)
        b.bore(bearing+d*1.056, bearing+d*2.8, 1.836, m.red[4], 12)
    b.eased(center+Z*10.162-Y*2.196, (4.988, 3.574, 2.67), .69, m.jet[4], n=2)
    heart(b, rim-Y*.186, 5.921, m.red[2], m.red[5])
    trace(b, 40., 3.873, 37.525, .993, m.cream)
    # Gold split bars sweep away from the watch on both sides.
    for side in (-1, 1):
        for i in range(3):
            x = 40.+side*9.
            z = 37.228-i*1.943
            reach = 16.-i*3.013
            b.relief([(x,z),(x+side*reach,z+.338),(x+side*(reach+1.5),z+2.624),
                      (x,z+1.251)][::side], 8.32, 2.433, m.gold[4-i%2])


def finish_line(m):
    b, cap = m.b, m.cap
    # The awards podium sits entirely in front of the right window.
    for i, (x, height) in enumerate(((64.551, 5.139), (71.983, 7.617), (79.415, 3.249))):
        b.eased((x, 6.337, height*.5), (7.458, 6.252, height), .374, m.blue[3], n=2)
        b.eased((x, 6.337, height), (7.51, 6.338, .802), .299, m.milk[7], n=1)
        cap.eased((x, 6.337, height+.718), (7.294, 6.232, 1.024), .498, m.snow[6], n=2)
        star(b, (x, 3.078, height*.515), min(2.39, height*.343), (m.milk, m.gold, m.sand)[i])
    # A short row of split markers hangs above the triple podium.
    for i in range(3):
        x = 63.701+i*8.282
        length = (7.578, 10.894, 8.652)[i]
        ink = (m.pane[4], m.red[5], m.pane[4])[i]
        b.relief([(x-3.241,23.737),(x-3.241,23.737-length),(x,25.18-length),
                  (x+3.241,23.737-length),(x+3.241,23.737)], 9.044, .643, ink)
        b.hoop((x, 8.247, 20.843), 1.62, .418, m.milk[6], axis=Y, n=14)
    b.bore((58.117, 8.69, 23.674), (85.841, 8.69, 23.674), .586, m.gold[3], 8)
    for x in (4.431, 26.234, 53.766, 91.569):
        b.eased((x, 10.79, 14.981), (3.392, 4.981, 29.962), .442, m.blue[2], n=2)
        for z in (2.263, 25.396):
            b.eased((x, 10.79, z), (4.136, 5.211, 4.41), .448, m.lime[6], n=2)
        lamp(b, m, x, 8.077, 17.169)
    for i in range(2):
        for j in range(8):
            b.box(11.23+1.21*j, 8.744, 20.47+i*1.21, 1.212, 1.232, 1.212,
                  m.jet[1] if (i+j)%2 else m.milk[6])


def track():
    m = Lot("heartbeat", "Heartbeat Track", 96, 64, town="Rochester")
    front = (3.411, 12.882, 92.589, 60.79)
    m.shell(front, 28.348, m.lime, trim=m.blue, row=2.739, step=11.402)
    m.returns(front, (7.273,), m.blue, spacing=16.7, w=12.782, h=14.832, arch=False)
    m.door_at(11.555, paint=m.red, trim=m.blue, double=True)
    for i, x in enumerate((10.861, 19.873, 61.33, 72.389, 83.448)):
        panes(m.b, x, 11.798, 7.34, 7.817 if i<2 else 9.618, 14.712, m.blue, i%2==0, False)
    finish_line(m)
    b, cap = m.b, m.cap
    # Three lanes run around the four walls. The fascia carries the
    # bright pulse from the track entrance into the west return.
    for i in range(7):
        z = 25.711+(.542 if i%2 else 0.)+i//2*1.812
        outline(b, cap, (2.728, 9.914, 93.272, 61.61), z, 1.276 if i%2 else .547,
                m.red[4] if i%2 else m.milk[6], over=.862 if i%2 else .994, r=.172)
    barrel_roof(m, (2.394, 9.055, 93.606, 62.034), 31.647, 13.849, m.red, ribs=7)
    b.front((71.002, 9.266, 35.026), (28.739, 1.733, 6.762), 2.113, m.jet[2], 3)
    trace(b, 71.002, 7.766, 35.001, 1.944, m.sea)
    for x in (15.264, 83.616):
        b.bore((x, 9.885, 28.719), (x, 9.885, 33.91), 1.1, m.gold[3], 10)
    stopwatch(m)
    for x in (30.175, 49.825):
        b.bore((x, 5.113, 27.721), (x, 9.554, 28.741), .754, m.jet[3], 7)
    nameboard(b, m, "GYM", 40., 4.697, 26.873, 1.251, m.blue[2], m.milk[7])
    m.finish()


track()
