"""Boundary Waters survey station. Field gear, rooftop carry rack and radio array."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_bluff_stores import paddle
from northstar_canoe import canoe
from northstar_districts import lamp, log_walls, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes


def antenna(m):
    b = m.b
    center = Vector((52.496, 35.16, 40.92))
    for i in range(3):
        p = center + Vector((2.451*cos(tau*i/3), 2.451*sin(tau*i/3), -8.6))
        q = center + Vector((2.451*cos(tau*(i+1)/3), 2.451*sin(tau*(i+1)/3), -8.6))
        b.bore(p, p+Z*29.11, .39, m.jet[3], 7)
        for k in range(2, 7):
            a = k*4.131
            b.bore(p+Z*a, q+Z*a, .221, m.zinc[4], 6)
            b.bore(p+Z*a, q+Z*(a+4.131), .183, m.zinc[6], 6)
    b.bore(center+Z*19.63, center+Z*21., 2.719, m.jet[3], 9)
    b.bore(center+Z*20., center+Z*35.5, .563, m.zinc[5], 8)
    rail = center+Z*31.81
    v = Vector((.853, .522, 0.))
    w = Z.cross(v)
    b.bore(rail-v*10., rail+v*9., .442, m.jet[2], 7)
    for j in range(6):
        p = rail+v*(3.16*j-8.193)+Z*.316
        reach = 6.014-.588*j
        b.bore(p-w*reach, p+w*reach, .298, m.zinc[6], 6)
    b.lathe(center+Z*35.14, [(0., 1.274, m.jet[3]), (.68, 1.269, m.jet[3]),
                             (1., .89, m.gold[4]), (2.718, .841, m.c.berry),
                             (2.991, .48, m.c.berry)], n=10)


def carry_rack(m):
    b = m.b
    for y in (17.46, 33.752):
        for x in (15., 49.):
            b.box(x, y, 46.282, 1.88, 1.98, 17.83, m.c.walnut[3])
            b.box(x, y, 52.839, 2.28, 2.18, 1.145, m.gold[3])
        b.eased((32., y, 53.126), (39.13, 2.459, 1.914), .348, m.sand[3], n=2)
    for x in (19.641, 44.359):
        b.eased((x, 25.612, 54.636), (3.211, 22.364, 1.438), .323, m.c.ash[3])
        for y in (20.42, 30.83):
            b.bore((x, y, 54.331), (x, y, 58.183), .491, m.gold[4], 7)
    first = len(b.points)
    canoe(b, m.red)
    tilt = Matrix.Rotation(.184, 3, "X")
    for point in b.points[first:]:
        point.xyz = Vector((32., 25.61, 55.268))+tilt@point*1.812
    # Two straps secured to the supports, across the seats.
    for x in (19.64, 44.36):
        b.bend([(x, 18.345, 54.7), (x, 16.891, 61.28), (x, 17.263, 62.268),
                (x, 30.581, 64.611), (x, 31.438, 63.766), (x, 33.291, 54.772)],
               .387, m.wheat[4], 7)


def table(m):
    b, c = m.b, m.c
    # A pinned depth chart and two folded dry blankets below the window.
    b.front((46.427, 5.336, 14.627), (14.741, 1.003, 10.417), .371, c.walnut[2])
    b.front((46.427, 4.743, 14.627), (13.682, .41, 9.427), .249, c.paper[4])
    b.relief([(40.42, 13.273), (42.701, 11.429), (45.824, 12.394), (47.571, 15.422),
              (50.143, 16.31), (52.936, 19.23), (47.423, 19.23), (46.214, 18.571),
              (44.493, 15.17)], 4.574, .244, m.pane[4])
    b.relief([(45.836, 17.475), (47.131, 18.764), (47.487, 17.621), (46.125, 16.569)],
             4.345, .187, c.leaf[3])
    for x, z in ((42.32, 17.662), (50.901, 12.191), (45.839, 13.267)):
        b.bore((x, 4.391, z), (x, 3.821, z), .607, m.red[5], 8)
    for x in (39.06, 53.764):
        b.box(x, 5.443, 6.229, 1.214, 1.459, 12.455, m.sand[2])
        b.box(x, 6.244, 1.011, 1.631, 7.27, 1.977, m.sand[3])
    b.eased((46.426, 6.311, 4.259), (17.817, 8.16, 1.243), .276, m.sand[3])
    for j, dye in enumerate((m.sage, m.red)):
        x = 42.793+7.241*j
        p = Vector((x, 6.266, 7.311))
        b.bore(p-Y*3.92, p+Y*2.92, 2.481, dye[4], 12)
        b.hoop(p-Y*.161, 2.417, .355, c.walnut[2], n=12, axis=Y)
        b.hoop(p-Y*3.92, 1.777, .242, dye[3], n=12, axis=Y)
        b.bore(p-Y*3.93, p-Y*4.07, .843, dye[2], 10)


def shelter():
    m = Lot("soundingcabin", "Survey Shelter", 64, 48, door=24, town="Boundary Waters")
    b, cap = m.b, m.cap
    rect = (5.311, 14.31, 58.689, 43.221)
    outline(b, cap, rect, .011, 4.731, m.ledge[2], over=1.732)
    outline(b, cap, rect, 4.116, 1.477, m.ledge[5], over=2.192)
    log_walls(b, m, rect, 5.132, 27.331, m.c.ash, row=3.147, seed=6)
    m.returns((3.78, 12.933, 60.184, 44.831), [9.331], m.sand, w=11.38, h=13.117,
              spacing=16.23)
    panes(b, 46.43, 12.482, 9.831, 16.361, 15.091, m.sand, True, False)
    m.door_at(12.746, paint=m.red, trim=m.sand)
    seamed_roof(b, cap, m, (1.561, 3.819, 62.439, 46.147),
                32.624, 17.716, m.sage, m.c.walnut, bays=7)
    b.eased((32., 5.611, 31.994), (55.677, 3.338, 2.814), .439, m.sand[3])
    for x in (6.931, 57.069):
        b.box(x, 5.6, 15.884, 2.684, 2.748, 31.617, m.c.walnut[2])
        b.box(x, 5.6, 2.366, 4.256, 4.21, 4.727, m.ledge[4])
        b.bore((x, 5.681, 22.345), (x, 12.873, 30.644), .897, m.sand[2], 8)
        b.bore((x, 5.621, 24.174), (x+(32.-x)*.3, 5.621, 31.373), .947, m.sand[2], 8)
    for x in (16.384, 31.616):
        b.bore((x, 5.361, 31.834), (x, 5.361, 28.521), .307, m.jet[2], 7)
    nameboard(b, m, "SURVEY", 24., 5.32, 26.293, .969, m.sage[1], m.cream)
    lamp(b, m, 11.36, 12.581, 18.69, m.jet)
    lamp(b, m, 35.663, 12.581, 18.69, m.jet)
    for j, paint in enumerate((m.wheat, m.red)):
        paddle(b, m, 32., 3.336-j*.986, 39.553, (2*j-1)*1.145, paint, .931)
    star(b, (32., 1.622, 39.553), 4.118, m.gold)
    m.stack(13.243, 37.364, 35.471, 51.753, m.plum)
    antenna(m)
    carry_rack(m)
    table(m)
    m.finish()


if __name__ == "__main__":
    shelter()
