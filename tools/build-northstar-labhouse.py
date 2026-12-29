"""Tamarack’s Winona Field Station with a pair of high lookouts and the glazed east gallery."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Winona • Pineries field station")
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

from northstar_districts import clapboards

b=Joinery("FieldStation",c)
s=Joinery("FieldStationSnow",c)
v=Joinery("FieldStationBloom",c)
roof=ramp("Indigo slate","0a1d2c 0f2c44 133953 174965 235679 316e8e 739fb4",.719)
pine=ramp("River siding","3c221d 48241f 673421 884c2d 9c5d3a b27448 c58858",.873)
trim=m.sand
wall=(3.216,10.017,92.784,58.229)
veranda=(2.364,1.861,93.636,61.367)
courses(b,m,veranda,.048,3.116,lime,row=1.663,step=8.133,seed=111)
outline(b,s,veranda,2.985,.591,m.ledge[3],over=.329)
for j in range(4):
    b.eased((48.,2.73+j*2.117,3.791),(91.299,2.046,.603),.11,pine[3+(j%3)])
clapboards(b,m,wall,3.581,22.844,pine,trim,width=2.676)
for j,(a,p,w) in enumerate(faces(wall)):
    if j==0:continue
    rotate(b,a,p)
    count=5 if j==2 else 3
    for i in range(count):
        x=(i+.5)*w/count
        panes(b,x,-.626,8.642,9.946,10.636,trim,(j+i)%3==1,False)
        b.eased((x,-1.228,19.97),(13.556,2.697,1.102),.196,roof[3])
        b.box(x,-.857,7.688,11.84,1.521,.874,pine[2])
    rotate(b)

# Original thresholds. The platform steps run back into the existing door.
for j in range(3):
    b.eased((40.,1.591+1.022*j,.672+1.13*j),(23.87-j*1.512,3.13,1.248),.241,lime[5-j])
shopdoor(b,m,40.,9.127,roof,trim,z=2.137,double=True)
for i,(x,w) in enumerate(((13.76,14.56),(64.24,13.76),(82.64,12.))):
    panes(b,x,9.314,8.712,w,12.947,milk,i!=2,False)
    b.eased((x,8.013,22.251),(w+2.713,2.488,.819),.311,pine[2])
    for sign in (-1,1):
        b.bore((x+sign*w*.308,8.067,9.031),(x+sign*w*.308,8.067,21.452),.201,milk[5],6)
    if i==1:
        flowers(b,s,v,m,x,5.117,5.57,16.615,roof,58)
for x in (28.847,51.227):
    lamp(b,m,x,8.957,17.722)
# Deep porch with chamfered pine posts and paired scarf braces.
for i,x in enumerate((4.64,25.593,54.88,73.76,91.36)):
    b.eased((x,4.357,5.471),(2.821,3.114,3.191),.327,lime[4])
    b.eased((x,4.357,14.792),(1.778,2.062,17.197),.266,trim[3])
    for z,h,w,ink in ((6.698,.881,2.586,pine[2]),(22.845,1.539,2.838,pine[3]),
                       (23.848,1.023,3.588,trim[4])):
        b.eased((x,4.357,z),(w,w,h),.16,ink)
    for sign in (-1,1):
        if (i==0 and sign<0) or (i==4 and sign>0):continue
        brace(b,(x,4.381,18.652),(x+sign*5.792,4.381,24.773),1.027,1.249,trim[4])
    for z in (18.806,22.987):
        b.knob((x,3.219,z),.297,c.gold)
b.box(48.,4.231,25.125,93.426,4.684,2.116,c.walnut[2])
b.box(48.,2.183,24.944,93.873,1.389,.66,m.wheat[5])
for i in range(14):
    x=3.712+i*6.812
    b.box(x,5.332,25.827,1.362,8.736,1.652,pine[3])
    b.knob((x,1.032,25.71),.269,trim)

# A long slate roof. Each lookout pierces the slope, with fitted sills.
for side in (-1,1):
    e=Vector((.927 if side<0 else 95.073,32.+side*29.25,27.04))
    d=-X*(94.146*side)
    p=Vector((e.x,32.,34.56))
    pitch(b,s,m,e,e+d,p,p+d,roof,pine,seed=24+side,w=5.437,h=3.512)
    y=3.214 if side<0 else 92.786
    b.prism([Vector((y,4.286,25.887)),Vector((y,59.714,25.887)),Vector((y,32.,34.26))],
            X*(1.713*side),pine[3])
    b.box(y,32.,25.982,2.903,57.627,1.873,c.walnut[2])
    for sign in (-1,1):
        a=Vector((y+side*1.206,32.+27.883*sign,26.034))
        b.bore(a,(a.x,32.,33.56),.527,trim[5],7)
ridge(b,s,m,(.976,32.,34.56),(95.024,32.,34.56),roof,.827)

for j,(x,y,w,d,lo,top) in enumerate(((13.68,20.8,13.76,14.08,28.6,41.6),
                                    (79.44,26.517,20.96,21.36,28.91,41.76))):
    rect=(x-w*.5,y-d*.5,x+w*.5,y+d*.5)
    clapboards(b,m,rect,lo,top-lo,pine,trim,2.108)
    outline(b,s,rect,34.618,.687,milk[4],over=.968)
    for k,(a,p,span) in enumerate(faces(rect)):
        rotate(b,a,p)
        n=3 if j else 1
        for i in range(n):
            panes(b,(i+.5)*span/n,-.573,35.713,4.515 if j else 8.16,4.159,
                  milk,(i+k)%3!=0,False)
        rotate(b)
    outline(b,s,rect,41.376,.881,c.walnut[2],over=1.181)
    outline(b,s,rect,42.216,.442,trim[5],over=1.287)
    outline(b,s,rect,42.601,.926,roof[2],over=1.477,snow=snow[5])
    for i in range(-2,3):
        b.box(x+i*w*.222,y,43.586,.419,d+1.826,.311,roof[4])
# Plate and handrails support the brass tripod without touching the emblem.
for x in (48.671,61.727):
    for y in (25.861,38.139):
        b.eased((x,y,33.292),(1.677,1.886,2.496),.196,tin[2])
        b.eased((x,y,33.491),(1.96,2.146,.314),.182,m.zinc[3])
b.eased((55.2,32.,34.99),(17.29,17.369,1.447),1.35,tin[1])
for i in range(7):
    b.eased((55.2,32.+(i-3)*2.286,35.907),(16.082,2.196,.624),.147,pine[3+i%2])
for sign in (-1,1):
    xx=55.2+sign*7.873
    for jj in (-1,0,1):
        y=32.+jj*7.934
        b.bore((xx,y,35.669),(xx,y,39.115),.278,tin[4],8)
    for z in (37.84,39.125):
        b.bore((xx,23.931,z),(xx,40.073,z),.203,tin[4],8)
        if sign>0:b.bore((47.31,40.03,z),(63.12,40.03,z),.201,tin[3],8)
    s.eased((xx,31.983,39.368),(.507,16.101,.437),.188,snow[6])
# Bolted braces and original eight tiers of the Field Station pine.
x=39.76
for sign in (-1,1):
    u=x+sign*7.462
    b.box(u,8.191,32.384,1.841,2.931,11.067,pine[2])
    b.bore((u,7.816,38.949),(u,21.812,31.231),.492,tin[4],8)
    b.bore((u,8.542,39.313),(u,8.569,35.943),1.178,trim[3],8)
b.front((x,7.535,39.16),(22.431,3.569,14.16),.982,c.walnut[2])
b.front((x,5.801,39.16),(20.87,1.19,12.419),.561,c.gold[4])
b.front((x,5.113,39.16),(18.618,.765,10.448),.312,milk[5])
b.eased((x,7.355,46.343),(23.458,5.881,.826),.427,pine[3])
s.eased((x,7.355,46.988),(23.469,5.919,1.174),.682,snow[5])
last=43.84
for i,w in enumerate((.4,1.6,2.96,2.,4.08,2.88,5.28,.88)):
    h=1.338 if i==7 else 1.126
    b.eased((x,4.637,last-h*.5),(w*2,.855,h+.035),.094,
            c.walnut[3] if i==7 else c.juniper[2+i%2])
    last-=h
for sign in (-1,1):
    star(b,(x+sign*6.815,4.643,40.366),1.339,c.gold)
    for z in (33.73,44.52):
        b.knob((x+sign*9.787,5.148,z),.285,tin)
# Schools leave spare sizes on the sheltered wooden rack.
for y in (2.784,7.244):
    for x in (7.786,20.868):
        b.box(x,y,4.729,1.224,1.364,1.747,c.walnut[3])
for j in range(4):
    b.eased((14.367,2.417+j*1.659,5.798),(15.795,1.593,.714),.136,trim[3+j%2])

for piece in (b,s,v):piece.finish()
export(MODELS/"northstar_furnishings"/"labhouse.glb")
exhibit(scene,source,studio,c,"labhouse",camera=(102.,-163.,90.),focus=(48.,24.,24.34),
        width=1460,height=946,lens=57,samples=17,snow_camera=(-44.,-141.,97.),
        summer_only=("FieldStationBloom",),
        references={"outfitter":[("boots",10.316,4.988,6.168,-.09,.697),
                                  ("boots",18.691,4.329,6.168,.131,.489)],
                    "optics":[("CliffScope",55.2,32.,36.192,-1.89,.947)]})
