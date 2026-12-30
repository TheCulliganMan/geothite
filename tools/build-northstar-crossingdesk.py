"""Glazed cedar service counters and check-in implements."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

import bpy
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, SOURCE, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars


scene,source,studio=begin("The crossing desk")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen


def badge(b,x,y,z,ink):
    b.bore((x,y,z),(x,y-.581,z),4.157,c.gold[3],32)
    b.bore((x,y-.553,z),(x,y-.772,z),3.816,c.juniper[2],32)
    b.hoop((x,y-.838,z),3.422,.141,c.gold[5],Y,n=30,sides=6)
    for i in range(3):
        h=z+.128+i*.815
        w=2.129-.449*i
        b.relief([(x-w,h-.731),(x+w,h-.731),(x,h+1.089)],y-.832-i*.11,.157,ink)
    b.bore((x,y-.931,z-.626),(x,y-.931,z-1.582),.211,c.gold[4],7)
    b.bend([(x-1.726,y-.946,z-2.192),(x-1.144,y-.946,z-1.933),
            (x+.453,y-.946,z-2.27),(x+1.672,y-.946,z-1.973)],.129,c.ivory[5])


def desk(name,w,wood,emblem):
    b=Joinery(name,c)
    b.eased((0,0,.74),(w-2.562,13.229,1.48),.864,c.walnut[1])
    b.eased((0,0,1.453),(w-1.397,13.866,1.129),.797,wood[3])
    b.eased((0,0,5.858),(w-1.841,12.453,8.41),.874,c.walnut[2])
    b.eased((0,0,9.891),(w-1.467,12.967,.627),.936,c.walnut[4])
    b.eased((0,0,10.432),(w-.034,15.907,.542),.742,c.gold[3])
    b.eased((0,0,11.115),(w-.031,15.946,1.083),.837,wood[4])
    b.eased((0,0,11.496),(w-.017,15.893,.633),.644,wood[5])
    b.eased((0,0,1.962),(w-1.441,13.874,.362),.512,c.gold[3])
    n=round(w/16)
    for j in range(n):
        x=(j+.5-n/2)*15.428
        for s in (-1,1):
            b.front((x,6.119*s,5.978),(14.816,1.089,7.649),.838,c.juniper[2])
            b.front((x,6.617*s,5.978),(13.452,.368,6.768),.565,c.juniper[4])
            b.front((x,6.838*s,5.978),(12.974,.186,6.197),.546,c.juniper[3])
            for i in (-1,1):
                b.front((x+i*5.917,6.984*s,5.978),(.312,.136,4.091),.143,wood[4])
            if n>1:
                b.eased((x,6.843*s,11.837),(14.921,.397,.101),.195,c.gold[4])
    if emblem:
        badge(b,0,-6.907,6.221,c.gold[5])
        for side in (-1,1):
            b.front((side*10.576,-7.071,6.095),(12.949,.359,.557),.186,c.gold[4])
            b.front((side*9.167,-7.071,4.682),(9.944,.334,.375),.183,c.gold[3])
    for sign in (-1,1):
        x=(w*.5-1.069)*sign
        b.eased((x,0,5.911),(1.451,13.227,8.539),.456,wood[4])
        for s in (-1,1):
            b.eased((x,6.476*s,6.083),(1.582,1.433,8.507),.386,c.walnut[4])
            b.bore((x,6.476*s,8.994),(x,6.476*s,9.333),1.026,c.gold[3],9)
    b.finish()


def bell():
    b=Joinery("Bell",c)
    b.eased((0,0,.318),(11.835,10.436,.636),1.259,c.walnut[3])
    b.eased((0,0,.746),(11.383,10.144,.432),1.111,c.juniper[2])
    b.lathe((0,0,.924),[(0,4.342,c.iron[1]),(.412,4.647,c.iron[2]),
            (.899,4.516,c.gold[4]),(1.281,4.061,c.walnut[2]),(1.61,3.389,c.iron[1]),
            (1.835,3.989,c.gold[3]),(2.344,3.852,c.gold[5]),(3.517,3.447,c.gold[4]),
            (4.445,2.821,c.gold[4]),(4.943,1.761,c.gold[5]),(5.095,.894,c.gold[4]),
            (5.945,.466,c.iron[3]),(6.246,1.278,c.red[2]),(6.722,1.267,c.red[3]),
            (6.935,.815,c.red[4])],26)
    for j in range(10):
        unit=ray(j*tau/10)
        b.bore(unit*3.511+Z*4.215,unit*3.75+Z*4.215,.199,c.walnut[2],8)
    b.finish()


def instruments():
    b=Joinery("Gauge",c)
    b.eased((0,1.506,.699),(12.326,7.664,1.398),1.051,c.walnut[3])
    b.eased((0,1.503,1.176),(11.934,7.427,.581),.97,c.gold[4])
    b.front((0,1.433,3.016),(6.978,5.414,3.692),.953,c.teal[2])
    b.lathe((0,3.68,6.919),[(0,4.823,c.teal[1]),(.887,5.307,c.teal[3]),
            (3.692,5.376,c.teal[2]),(4.229,5.477,c.gold[3]),
            (4.88,5.304,c.gold[4]),(5.211,4.627,c.gold[5]),
            (5.284,4.321,c.iron[1]),(5.37,4.041,c.ivory[5])],32,-Y)
    for i in range(21):
        a=pi*(1.196-i*.069)
        r=3.51 if i%5 else 2.766
        b.bore((cos(a)*3.861,-1.766,6.919+sin(a)*3.861),
               (cos(a)*r,-1.766,6.919+sin(a)*r),.116,c.teal[3] if i<=14 else c.plum[3],6)
    b.bore((-.496,-1.973,6.331),(2.64,-1.973,9.626),.203,c.plum[3],8,.107)
    b.bore((0,-1.6,6.919),(0,-2.371,6.919),.451,c.gold[3],11)
    b.front((0,-1.707,4.964),(2.739,.331,.863),.263,c.teal[2])
    pen(b,(-5.245,-3.39,.312),(9.317,-1.946,0),c.red)
    b.finish()

    b=Joinery("Notes",c)
    journal(b,-.642,-.917,0,.856,.127,c.juniper)
    pen(b,(6.524,-5.752,.265),(-1.113,10.174,0),c.red)
    b.finish()

    b=Joinery("Ledger",c)
    b.folio((.625,1.476,0),12.146,9.811,1.496,c.juniper,-.066)
    b.folio((-.665,1.771,1.506),11.034,8.114,1.119,c.plum,.159)
    b.eased((-.962,1.776,2.696),(5.464,2.851,.176),.369,c.paper[5],
            turn=Matrix.Rotation(.159,3,"Z"))
    b.box(-1.333,1.769,2.81,3.917,.381,.134,c.teal[1],.159)
    pen(b,(-5.439,-5.431,.226),(10.852,.736,0),c.teal)
    b.finish()


def passenger_door():
    """North-facing return to the route, between the two landscape windows."""
    b = Joinery("Arrival", c)
    # The spring line lines up with the window head on both sides.
    b.box(0, 1.86, 16.13, 32.034, 5.832, 32.26, c.walnut[3])
    b.box(0, -1.331, 11.61, 24.5, .672, 23.22, c.iron[0])
    b.eased((0, 1.631, 32.424), (32.585, 8.451, 1.963), .482, c.oak[4])
    b.eased((0, 1.611, 33.534), (32.887, 8.885, .529), .26, c.oak[6])
    for sign in (-1, 1):
        x = 13.96 * sign
        b.eased((x, -.461, 11.236), (3.521, 5.413, 22.472), .324, c.ash[4])
        b.eased((x, -3.197, 12.), (1.446, .628, 16.934), .191, c.walnut[3])
        b.bore((x,-3.642,4.666),(x,-3.642,19.31),.13,c.gold[5],7)
        for z, w, h, color in [(1.651,4.,3.302,c.walnut[2]),(3.451,3.988,.543,c.oak[5]),
                               (21.27,3.883,1.082,c.ash[5]),(22.,4.1,.481,c.gold[4])]:
            b.eased((x, -.333, z), (w, 6.44, h), .185, color)
        x = 5.922 * sign
        b.front((x,-1.263,10.548),(11.61,1.942,21.096),.286,c.juniper[2])
        b.front((x,-2.311,10.91),(10.97,.298,19.998),.183,c.juniper[4])
        b.front((x,-2.537,5.318),(8.977,.339,7.363),.287,c.juniper[1])
        b.front((x,-2.733,5.448),(7.716,.236,5.946),.278,c.juniper[3])
        b.front((x,-2.92,5.548),(6.751,.152,4.986),.274,c.juniper[4])
        b.eased((x,-2.523,.652),(10.63,.363,1.282),.17,c.gold[3])
        b.front((x,-2.573,14.907),(9.56,.232,9.859),.319,c.gold[4])
        b.box(x,-2.733,14.907,8.866,.116,9.275,c.sky[5])
        b.relief([(x-4.376,14.821),(x+.257,19.483),(x+2.821,19.483),
                  (x-4.376,12.273)],-2.802,.08,c.sky[6])
        b.box(x,-2.922,14.939,.383,.39,9.444,c.juniper[2])
        b.box(x,-2.922,16.923,9.28,.39,.42,c.juniper[2])
        b.eased((x,-2.783,9.523),(10.57,.781,.616),.211,c.juniper[5])
        x = 1.721 * sign
        b.front((x,-3.015,9.227),(1.753,.421,4.257),.591,c.gold[2])
        for z in (7.599,10.839):
            b.bore((x,-3.037,z),(x,-4.455,z),.324,c.gold[5],10)
        b.bore((x,-4.455,7.34),(x,-4.455,11.142),.419,c.gold[4],12)
    def arc(i, radius):
        angle = pi*i/28
        return (cos(angle)*radius, 21.421 + sin(angle)*radius*.724)
    curve = [arc(i, 11.944) for i in range(29)]
    b.relief(curve, -1.629, .654, c.cream)
    for i in range(0,29,4):
        x, z = curve[i]
        b.bore((0,-2.422,21.411),(x,-2.422,z),.211,c.walnut[3],7)
    for radius, y, r, color in [(12.414,-2.27,1.259,c.oak[3]),
                                (11.358,-2.886,.39,c.gold[6]),
                                (13.511,-2.446,.372,c.walnut[1])]:
        b.bend([(x,y,z) for x,z in (arc(i, radius) for i in range(29))],r,color,8)
    b.eased((0,-2.287,21.611),(25.697,2.116,1.477),.29,c.oak[4])
    b.bore((0,-2.853,23.686),(0,-3.848,23.686),3.66,c.gold[3],24)
    b.bore((0,-3.773,23.686),(0,-4.074,23.686),3.127,c.juniper[1],24)
    for i in range(4):
        a = i*pi/2
        b.relief([(cos(a+t)*r,23.686+sin(a+t)*r) for t,r in [
            (-pi/4,.87),(0,2.779),(pi/4,.87),(pi,.273)]],-4.143,.223,c.gold[6])
    b.eased((0,-2.433,.148),(24.127,6.128,.296),.32,c.gold[3])
    b.finish()


desk("Counter",96,c.ash,True)
desk("Booth",64,c.oak,True)
desk("Join",16,c.ash,False)
bell()
instruments()
passenger_door()
export(MODELS/"northstar_furnishings"/"crossingdesk.glb")
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE/"crossingdesk.blend"), compress=True)
