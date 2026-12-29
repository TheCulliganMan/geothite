"""A warm half-timbered house airing a quilt above Winona’s west road."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Winona • Quilter’s house")
c=HousePaint()

from northstar_districts import District, courses, faces, lamp, nameboard, outline, seamed_roof, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_navigation import panes, rotate
from northstar_yard import exhibit

m=District(c)
tin=m.tin
snow=m.snow
lime=m.lime
milk=m.milk

from northstar_art import blade, ramp
from northstar_pitched import hip, pitch, ridge
from northstar_winona import FRONT, ROOF, WALL, dormer, fanlight, flowers, flue, porch

b=Joinery("Quilter",c)
s=Joinery("QuilterSnow",c)
v=Joinery("QuilterBloom",c)
roof=ramp("Aubergine tile","191831 231838 331e40 482650 5c3766 6d4877 8f608b b67997",.75)
wood=ramp("Rose maple","36171c 522128 72312d 984a39 a95a43 c87756 de9d78 eec7a1",.848)
porch(b,s,m,m.milk,wood,35.52,half=19.358)
hip(b,s,m,ROOF,35.52,5.44,8.,roof,wood,seed=31,run=16.8)
flue(b,s,m,49.174,47.113,36.,44.931,m.lime)
dormer(b,s,m,14.95,36.219,6.219,roof,wood,width=13.36)
fanlight(b,m,24.,wood,m.lime,z=11.531)
lamp(b,m,33.743,FRONT-.817,12.543,roof)
for x in (10.677,23.617):
    panes(b,x,FRONT-.972,22.68,7.531,8.277,wood,x<20,False)
    for sign in (-1,1):
        b.box(x+sign*4.23,FRONT-1.647,26.77,.446,1.331,10.626,wood[3])
    flowers(b,s,v,m,x,4.582,20.877,10.72,wood,int(x*.925))
for x,w in ((10.543,7.395),(44.921,12.07)):
    h=8.243 if x<20 else 5.711
    panes(b,x,FRONT-.951,7.095,w,h,wood,x>20,False)
    flowers(b,s,v,m,x,4.174,4.002,w+2.14,c.walnut,int(x*.548))
    for sign in (-1,1):
        b.front((x+sign*(w/2+1.838),FRONT-1.314,7.1+h*.5),
                (1.716,.791,h+1.198),.126,roof[3],n=2)
        for j in range(5):
            b.box(x+sign*(w/2+1.838),FRONT-1.778,7.1+(j+.5)*h*.2,
                  1.535,.409,.286,roof[5])
for x in (5.51,16.61,30.953,58.69):
    b.box(x,FRONT-.726,10.617,1.587,1.218,15.28,wood[3])
    for z in (4.616,17.918):
        b.eased((x,FRONT-.751,z),(2.149,1.824,.631),.142,wood[4],n=2)
for x in (17.727,28.711):
    brace(b,(x,5.928,31.669),(x+2.162,5.928,33.652),1.067,1.46,wood[4])
    for j in (0,1):
        b.knob((x+.487+j*1.267,5.124,32.091+j*1.171),.197,c.gold)

# Spindles and a chamfered rail support the quilt. The embroidery and both
# faces of the binding use the same cloth displacement in the renderer.
for x in (34.55,56.463):
    b.front((x,5.117,31.98),(1.06,4.738,2.118),.39,c.walnut[3])
    b.bend([(x,7.08,29.62),(x,4.198,30.851),(x,3.52,32.362),
            (x,3.52,34.158)],.277,c.gold[4])
    b.hoop((x,3.52,33.924),.554,.214,c.gold[3],X)
b.bore((33.949,3.52,33.924),(57.07,3.52,33.924),.373,wood[3],10)
for sign in (-1,1):
    b.lathe((45.527+sign*11.29,3.52,33.924),
            [(0.,.721,c.gold[2]),(.334,.747,c.gold[4]),(.541,.567,c.gold[3]),
             (1.109,.747,c.gold[5]),(1.519,.343,c.gold[4])],n=10,axis=X*sign)
    b.bore((45.527+sign*11.29,6.971,19.54),(45.527+sign*11.29,5.241,19.54),
           .262,wood[2],7)
    b.box(45.527+sign*11.29,5.241,22.12,.493,.646,5.434,wood[3])
b.bore((34.126,5.241,24.643),(56.836,5.241,24.643),.378,wood[1],8)
for obj in (b,s,v):obj.finish()
export(MODELS/"northstar_furnishings"/"quilthouse.glb")
exhibit(scene,source,studio,c,"quilthouse",camera=(81.1,-110.,63.),focus=(32.,25.,19.919),
        width=1292,height=1030,lens=58,samples=18,snow_camera=(-31.,-93.,79.),
        summer_only=("QuilterBloom",),references={"quiltworks":[("LakeCompass",45.527,3.52,33.581)]})
