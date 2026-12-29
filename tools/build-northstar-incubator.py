"""Hinged double raceway with sixteen turned cups, bypass manifold and heat indicators."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northstar | Warm nursery")
c=HousePaint()


from northstar_aquarium import clear_material
from northstar_art import Work

b=Joinery("Incubator",c)
for z,w,d,h,r,ink in [
        (1.201,61.612,29.727,2.402,2.195,c.iron[1]),(2.73,62.015,30.015,.934,1.982,c.teal[4]),
        (8.538,61.953,29.936,11.82,2.757,c.teal[2]),(12.73,62.483,30.239,.779,1.831,c.gold[3]),
        (14.097,63.129,31.384,2.542,2.322,c.ivory[5]),(15.396,61.356,29.728,.426,1.84,c.sky[1]),
        (15.563,60.058,28.46,.371,1.614,c.juniper[3])]:
    b.eased((0,0,z),(w,d,h),r,ink)
for side in (-1,1):
    for j in range(7):
        b.front((side*(27.032-j*1.699),-14.905,7.85),(1.075,.52,6.12),.514,c.teal[1])
        b.front((side*(27.032-j*1.699),-15.148,7.85),(.535,.164,5.26),.261,c.iron[0])
    b.front((side*11.64,-15.065,7.865),(4.645,.78,5.647),.63,c.ivory[4])
    for k in range(3):
        b.box(side*11.64,-15.526,6.64+k*1.387,2.983,.216,.694,c.cool if k<2 else c.lit)
    for s in (-1,1):
        x,y=s*30.134,side*14.226
        b.lathe((x,y,15.12),[(0,1.06,c.iron[1]),(1.041,1.016,c.teal[4]),
                (1.494,.577,c.gold[4]),(5.245,.58,c.iron[5]),(5.8,.977,c.teal[3])],12)
    b.eased((0,side*14.31,21.08),(62.17,2.16,1.06),.84,c.teal[3])
    b.eased((30.128*side,0,21.06),(1.84,29.77,1.02),.653,c.teal[3])
    b.eased((0,side*14.32,21.647),(60.23,.996,.367),.392,c.ivory[6])
    b.lathe((21.351*side,14.31,21.422),[(-3.627,.693,c.iron[2]),(-3.129,1.041,c.gold[4]),
            (3.129,1.041,c.gold[4]),(3.627,.693,c.iron[2])],12,X)
    b.bore((-29.03,side*11.492,16.172),(29.03,side*11.492,16.172),.377,c.iron[5],9)
    for j in range(7):
        x=(j-3)*7.38
        b.bend([(x,side*11.472,16.146),(x,side*10.316,16.87),
                (x,side*8.331,16.87),(x,side*7.878,16.335)],.261,c.gold[4],7)
    for k in range(4):
        x=4.15+6.61*k
        b.eased((side*x,0,16.26),(5.846,1.384,.832),.496,c.teal[6])
b.front((0,-15.136,7.831),(15.666,.713,6.432),1.06,c.iron[3])
b.front((0,-15.552,7.831),(14.593,.241,5.526),.89,c.iron[0])
for i in range(7):
    b.box(-5.681+1.084*i,-15.731,7.872,.721,.141,2.469+i*.187,c.cool)
b.lathe((4.24,-15.541,7.91),[(0,2.259,c.iron[1]),(.151,1.94,c.iron[4]),
        (.269,1.667,c.gold[4]),(.386,1.39,c.gold[5])],17,-Y)
b.bend([(-5.26,-13.99,21.17),(-5.26,-14.229,22.84),(-4.356,-14.229,23.545),
        (4.356,-14.229,23.545),(5.26,-14.229,22.84),(5.26,-13.99,21.17)],.485,c.gold[4],10)
b.bore((-3.9,-14.23,23.56),(3.9,-14.23,23.56),.692,c.iron[3],12)
for row in range(2):
    for i in range(8):
        x,y=(i-3.5)*7.41,(1-2*row)*5.958
        b.lathe((x,y,15.37),[(0,3.049,c.teal[2]),(.719,3.269,c.teal[5]),(1.109,2.927,c.teal[6]),
                  (1.267,2.493,c.ivory[5]),(1.031,2.04,c.juniper[1])],15)
        b.hoop((x,y,16.142),3.034,.162,c.gold[4] if i%3==row else c.ivory[4],n=15,sides=5)
        # Cream shells with small asymmetric mineral freckles.
        shell=c.ivory if (i+row)%3 else c.paper
        b.lathe((x,y,16.14),[(0,1.33,shell[2]),(.672,1.902,shell[3]),(1.39,2.062,shell[4]),
              (2.116,1.961,shell[5]),(2.88,1.71,shell[5]),(3.66,1.108,shell[5]),
              (4.014,.611,shell[6]),(4.09,.25,shell[6])],15)
        for j in range(4):
            a=j*2.399+row*1.832+i*.672
            direction=ray(a)
            radius=(.326,.486,.256,.59)[j]
            height=(.92,1.994,1.679,2.65)[j]
            p=Vector((x,y,16.14+height))+direction*[1.961,1.96,2.036,1.76][j]
            b.lathe(p,[(-.2,radius*.84,c.oak[4]),(.012,radius,c.oak[4]),(.096,.136,c.oak[5])],
                    7,direction+Z*(height-1.38)*.336)
b.finish()
export(MODELS/"northstar_furnishings"/"incubator.glb")

b=Work("Openable cover glass")
b.panel([(-29,-13.5,21.1),(29,-13.5,21.1),(29,13.5,21.1),(-29,13.5,21.1)],clear_material())
o=b.finish()
source.objects.unlink(o)
studio.objects.link(o)
room_studio(scene,source,studio,c,"incubator",[("Incubator",0,0,0)],
            camera=(12,-76,73),focus=(0,-2,11),lens=48,depth=72,back=21)
