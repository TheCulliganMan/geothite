"""St. Cloud's granite shed and daylight saw bays at (33, 5)."""
from math import atan2, cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import ramp
from northstar_districts import lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate


def north_lights(m):
    b, cap = m.b, m.cap
    # A glazed return behind every saw tooth. The masonry has real thickness
    # at both ends so the roof reads as a workshop from the train as well.
    for j in range(3):
        left = 1.718+30.53*j
        right = left+30.53
        turn = Matrix.Rotation(-atan2(11.253, 30.53), 3, 'Y')
        c = Vector((left+15.265, 34.19, 40.393))
        up = turn@Z
        for y in (7.982, 62.249):
            b.relief([(left, 33.189), (right, 33.189), (right, 46.124),
                      (left, 34.897)], y, 1.385, m.plum[3])
            b.eased((c.x, y-.693, 34.159), (30.876, 2.249, 1.627), .23, m.plum[2], n=2)
            b.eased((c.x, y-.684, c.z), (32.986, 2.763, 2.997), .384,
                    m.plum[2], n=2, turn=turn)
            for k in range(4):
                h = 1.368+k*.641
                b.eased((right-10.7+k*2.179, y-.804, 35.435+h*.5),
                        (1.29, 1.688, h), .131, m.brass[3], n=1)
        b.box(right-.717, 34.32, 39.759, 1.056, 53.517, 11.426, m.jet[1])
        for k in range(8):
            y = 11.375+6.658*k
            b.box(right-.145, y, 40.243, .312, 6.232, 9.523, m.pane[4+(k+j)%2])
            b.box(right+.086, y, 42.616, .288, 6.558, .492, m.jet[3])
            b.box(right+.051, y-3.32, 40.113, .633, .41, 10.882, m.jet[3])
        b.eased(c, (32.81, 58.118, 1.725), .232, m.jet[2], n=2, turn=turn)
        for k in range(9):
            b.eased(c+up*.823+Y*((k-4)*6.4), (32.614, 6.226, .433), .192,
                    m.jet[3+(k+j)%2], n=1, turn=turn)
        for k in range(8):
            b.eased(c+up*1.017+Y*((k-3.5)*6.4), (32.733, .399, .694), .142,
                    m.jet[5], n=1, turn=turn)
        b.bore((right-.051, 4.787, 46.595), (right-.051, 63.376, 46.595), .927,
               m.brass[3], 8)
        cap.eased(c+up*1.893, (32.638, 58.234, 2.099), .892, m.snow[6], n=3, turn=turn)
    for j, r in enumerate((3.7, 3.46)):
        p = Vector((25.743+30.513*j, 42.624-18.*j, 44.326))
        b.lathe(p, [(-2., r, m.jet[1]), (2.48, r, m.jet[4]), (2.81, r+.69, m.jet[3]),
                    (3.348, r+.86, m.jet[4]), (3.93, r-.88, m.jet[2]),
                    (7.619, r-.88, m.jet[1]), (7.854, r+.897, m.jet[3]),
                    (8.134, r+.876, m.brass[3]), (10.686, .168, m.jet[5])], n=14)
        for k in range(4):
            b.hoop(p+Z*(4.291+k*.956), r-.542, .258, m.jet[4], n=14, sides=5)
        cap.lathe(p, [(8.127, r+.766, m.snow[4]), (8.91, r+.666, m.snow[6]),
                      (11.458, .149, m.snow[6])], n=14)


def sample(m, center, w, h, finish, key):
    b = m.b
    x, y, z = center
    b.eased(center, (w, 2.678, h), .455, finish[4], n=2)
    for k in range(15):
        f = (k*19+key*7)%23
        point = Vector((x+(f-11)*w*.036, y-1.335, z+h*.361*sin(k*2.4+key)))
        a = f*.797
        along = X*cos(a)+Z*sin(a)
        up = Z*cos(a)-X*sin(a)
        sz = .128+.043*(k%5)
        b.panel([point-along*sz, point+along*sz*1.482, point+up*sz*1.721-Y*.113],
                finish[(2, 1, 6, 3)[k%4]])


def cutter(m):
    b = m.b
    # Cooling pipe, safety guard and segmented wet saw beside the display.
    c = Vector((23.253, 5.679, 14.172))
    b.front((23.26, 8.62, 14.124), (33.971, 2.116, 19.233), .662, m.jet[0], 2)
    for i in range(6):
        b.box(10.033+i*5.293, 7.317, 14.522, 4.947, .653, 16.567, m.pane[2+i%2])
    for z in (7., 15.427, 22.647):
        b.box(23.341, 6.867, z, 33.456, .621, .742, m.jet[4])
    b.lathe(c, [(-.551, 6.814, m.tin[2]), (-.228, 7.263, m.lime[6]),
                (.451, 7.244, m.jet[5]), (.487, 6.407, m.tin[6]),
                (.503, 5.891, m.tin[4]), (.513, 1.833, m.tin[5]),
                (1.087, 1.824, m.jet[2]), (1.463, 1.297, m.brass[4]),
                (1.661, .753, m.brass[3])], n=36, axis=-Y)
    for i in range(23):
        a = tau*i/23.
        q = c+(X*cos(a)+Z*sin(a))*7.372
        b.eased(q, (1.11, 1.04, 1.5), .17, m.lime[6], n=1,
                turn=Matrix.Rotation(-a, 3, 'Y'))
    guard = [(c.x+8.75*cos(i*pi/18.), c.z+8.75*sin(i*pi/18.)) for i in range(19)]
    guard.extend((c.x+6.515*cos(i*pi/18.), c.z+6.515*sin(i*pi/18.)) for i in range(18, -1, -1))
    b.relief(guard, 6.917, 3.497, m.sand[4])
    b.bend([(9.672, 4.941, 8.), (9.672, 4.941, 18.846), (11.753, 4.941, 20.753),
            (14.079, 4.941, 20.753), (15.814, 4.941, 18.553)], .662, m.brass[3], 10)
    b.bore((15.266, 4.941, 19.22), (15.918, 4.941, 18.291), .922, m.jet[2], 9)
    b.eased((23.454, 5.526, 5.747), (33.661, 7.453, 2.553), .471, m.jet[2], n=2)
    for i in range(2):
        sample(m, (21.833+i*.672, 3.679, 7.491+1.431*i), 24.558-i*1.861,
               1.398, m.pink, i)
    for x in (8.871, 37.927):
        b.eased((x, 5.537, 2.33), (3.571, 6.661, 4.617), .356, m.jet[3], n=2)


def granite():
    m = Lot("feldspar", "Granite Works", 96, 64, door=56, town="St. Cloud")
    m.pink = ramp("Polished feldspar", "351c29 452430 65404c 96585d b37676 cd9391 eac3b6 f7dacc",
                  .287, .139)
    m.brass = m.c.gold
    b, cap = m.b, m.cap
    rect = (3.011, 9.516, 92.983, 60.924)
    m.shell(rect, 32.792, m.pink, trim=m.jet, step=9.74, row=3.381)
    m.returns(rect, [8.186], m.jet, spacing=15.24, w=11.59, h=16.123, arch=True)
    for z, h in ((5.62, .628), (27.458, .511), (32.826, .91)):
        outline(b, cap, rect, z, h, m.lime[5], over=.662)
    for x in (4.213, 42.878, 68.861, 91.393):
        b.box(x, 8.863, 17.261, 3.218, 2.262, 29.772, m.plum[3])
        for i in range(7):
            b.eased((x, 8.327, 6.88+3.347*i), (3.281, 1.513, 3.173), .133,
                    m.pink[3+i%2], n=1)
        for z in (3.512, 29.346):
            b.eased((x, 8.317, z), (3.899, 3.635, 3.682), .316, m.lime[5], n=2)
    north_lights(m)
    cutter(m)
    panes(b, 79.876, 9.026, 7.052, 14.497, 15.429, m.jet, True, True)
    for i, finish in enumerate((m.pink, m.lime, m.jet)):
        sample(m, (74.379+i*5.465, 5.522-i*.409, 6.418+i*1.158), 5.358,
               9.321+i*2.315, finish, i+3)
    b.eased((79.914, 5.642, 1.311), (18.211, 7.474, 2.598), .342, m.jet[3], n=2)
    b.bore((71.579, 2.181, 5.033), (88.456, 2.181, 5.033), .341, m.brass[3], 8)
    for x in (71.91, 88.18):
        b.bore((x, 2.181, 2.139), (x, 2.181, 6.418), .518, m.brass[3], 8)
    nameboard(b, m, "GRANITE", 23.276, 6.483, 27.895, 1.061, m.jet[1])
    lamp(b, m, 42.878, 7.264, 18.48, m.jet)
    lamp(b, m, 68.861, 7.264, 18.48, m.jet)
    m.door_at(9.363, paint=m.sage, trim=m.lime, double=True)
    m.shed((44.472, 1.763, 67.524, 9.767), 26.696, 2.301, m.sage, trim=m.jet, count=6)
    b.front((56., 8.126, 30.129), (16.144, 3.681, 7.72), .829, m.plum[2], 2)
    star(b, (56., 6.096, 30.184), 4.729, m.brass)
    m.finish()


granite()
