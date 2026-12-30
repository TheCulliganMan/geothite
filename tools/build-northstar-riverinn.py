"""The River Inn. A Minneapolis lodging house facing both bridges."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_arcades import lantern
from northstar_districts import awning, faces, lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate


def stairs(m,x):
    """Green glazed pilasters step up over the flanking towers."""
    b, cap = m.b, m.cap
    for i in (-1,0,1):
        px = x+4.914*i
        z = 79.356-5.192*abs(i)
        b.front((px,13.063,z*.5+2.416),(4.979,7.726,z-4.831),.725,m.sage[2+i%2],2)
        for side in (-1,1):
            b.bore((px+side*1.681,9.227,4.613),(px+side*1.681,9.227,z-.147),
                   .291,m.sage[5],6)
        b.eased((px,12.612,z),(5.349,8.768,1.337),.352,m.gold[4])
        cap.eased((px,12.611,z+.994),(5.435,8.822,1.177),.397,m.snow[6])
    for z in (7.312,27.314,46.716,64.863):
        b.box(x,11.873,z,15.536,6.883,1.637,m.lime[4])
    lamp(b,m,x,8.614,17.937)
    star(b,(x,8.754,69.196),3.664,m.gold)


def rounded_bay(m,x):
    b, cap = m.b, m.cap
    for y in (27.67,47.84):
        b.lathe((x,16.82,y),[(0.,8.273,m.lime[2]),(1.446,10.026,m.lime[4]),
                  (2.437,10.147,m.lime[6]),(4.587,9.155,m.sage[3]),
                  (5.168,9.471,m.gold[4]),(15.414,9.427,m.pane[4]),
                  (16.275,9.536,m.sage[1]),(18.356,10.037,m.sage[3]),
                  (19.421,10.526,m.sage[5]),(20.293,10.578,m.gold[4])],n=20,smooth=False)
        for j in range(11):
            a = (j-5)*pi/10
            q = Vector((x+9.412*sin(a),16.82-9.412*cos(a),y+4.731))
            b.bore(q,q+Z*11.614,.534,m.sage[2],6)
            b.bore(q-Y*.154*cos(a)+X*.154*sin(a),q+(q-Vector((x,16.82,q.z)))*.016+Z*11.457,
                   .376,m.gold[3],6)
        b.hoop((x,16.82,y+12.116),9.516,.292,m.sage[2],n=20,sides=5)
    cap.lathe((x,16.82,68.084),[(0.,10.516,m.snow[3]),(.873,10.617,m.snow[6]),
              (1.216,9.493,m.snow[6])],n=20)


def welcome(m):
    """A projecting marquee and bell cart. Wheels touch the tiled stoop."""
    b, cap = m.b, m.cap
    m.door_at(16.089,paint=m.sage,trim=m.lime,double=True,glass=m.warm)
    for x in (75.835,100.165):
        b.lathe((x,5.418,0.),[(0.,1.459,m.ledge[1]),(3.186,1.382,m.ledge[4]),
                 (3.774,1.583,m.gold[4]),(4.367,.927,m.sage[1]),
                 (22.513,.867,m.sage[3]),(23.284,1.361,m.gold[4]),
                 (24.469,1.748,m.sage[3])],n=10)
        b.bend([(x,5.418,16.375),(x,6.428,19.681),(x,10.647,23.814)],.53,m.gold[4],7)
        lamp(b,m,x,15.336,18.64,m.jet)
    b.eased((88.,9.416,25.11),(31.971,15.366,2.641),1.926,m.glaze[3])
    b.eased((88.,9.461,26.526),(32.115,15.511,.894),2.139,m.gold[4])
    cap.eased((88.,9.461,27.442),(32.197,15.436,1.278),2.391,m.snow[6])
    for j in range(11):
        q = Vector((74.219+j*2.761,2.688,24.314))
        b.bore(q,q-Z*.882,.474,m.warm,8)
    nameboard(b,m,"INN",88.,3.126,27.373,1.147,m.jet[1])
    x,y = 63.16,7.0
    for s in (-1,1):
        for d in (-1,1):
            q = Vector((x+s*6.,y+d*2.441,1.343))
            b.bore(q-Y*.463,q+Y*.463,1.343,m.jet[1],10)
            b.bore(q-Y*.536,q+Y*.516,.661,m.gold[3],8)
    b.eased((x,y,3.179),(16.26,8.037,1.287),.846,m.red[3])
    b.bend([(x-7.,y,3.),(x-7.,y,16.45),(x-5.,y,18.63),
            (x+5.,y,18.63),(x+7.,y,16.45),(x+7.,y,3.)],.483,m.gold[5],8)
    for j,ink in enumerate((m.c.ash,m.blue)):
        u = x+j*1.18
        h = 5.911+j*4.428
        b.front((u,y,h),(11.533-j*3.514,6.79,4.353),.694,ink[3])
        for s in (-1,1):
            b.box(u+s*(3.721-j*1.537),y,h,.671,6.953,4.406,m.sand[5])
        b.front((u,y-3.454,h),(1.474,.493,1.314),.147,m.gold[4],n=1)


def waves(m):
    """Two copper waves flank the morning star on the parapet."""
    b = m.b
    nameboard(b,m,"RIVER INN",64.,13.447,69.383,1.412,m.sage[1],m.milk[6])
    for s in (-1,1):
        for j in range(2):
            b.bend([(64.+s*(32.34+i*1.638),13.585,67.433+j*3.333+sin(.857*i))
                    for i in range(9)],.631,m.glaze[6-j],7)
    b.lathe((64.,14.416,77.315),[(0.,5.371,m.sage[1]),(.657,5.522,m.gold[4]),
              (1.212,4.876,m.sage[2])],n=16,axis=-Y)
    star(b,(64.,13.061,77.315),4.423,m.gold)


m = Lot("riverinn","River Inn",128,96,door=88,town="Minneapolis")
b, cap = m.b, m.cap
lot = (4.116,16.328,123.884,91.829)
m.shell(lot,65.529,m.brick,trim=m.lime,step=8.757,row=3.137)
m.returns(lot,[8.387,31.924,50.326],m.lime,spacing=16.,w=9.726,h=11.244,arch=True)
for z in (26.533,45.491):
    outline(b,cap,lot,z,1.329,m.lime[5],over=.941)
    outline(b,cap,lot,z+1.23,.769,m.sage[3],over=1.337)
for x in (29.128,45.341,61.58,108.031):
    panes(b,x,15.982,8.67,11.182 if x<100 else 7.813,13.522,m.lime,True,False)
for x in (41.772,55.457,72.544,86.228):
    for z in (31.561,50.667):
        panes(b,x,15.966,z,9.355,11.621,m.milk,(x<45)==(z<40),False)
        b.front((x,15.283,z-2.484),(9.716,1.757,2.146),.397,m.sage[3],2)
        for s in (-1,1):
            brace(b,(x,14.166,z-3.262),(x+s*4.397,14.166,z-1.743),.38,.526,m.gold[4])
for x in (11.834,116.166):
    stairs(m,x)
awning(b,cap,m,43.457,15.866,24.785,47.389,9.269,3.986,11,m.sage,m.milk)
for x in (28.038,99.962):
    rounded_bay(m,x)
welcome(m)
m.cornice(lot,65.34,m.lime)
outline(b,cap,lot,65.596,1.811,m.sage[2],over=1.679,snow=m.snow[5])
for a,p,w in faces(lot):
    for part in (b,cap):
        rotate(part,a,p)
    b.box(w*.5,.659,69.377,w,1.941,4.437,m.sage[2])
    b.eased((w*.5,.659,71.786),(w+.747,2.564,1.117),.312,m.gold[3],n=1)
    cap.eased((w*.5,.73,72.871),(w+.791,2.694,1.364),.383,m.snow[6],n=2)
    for part in (b,cap):
        rotate(part)
# Morning room set back from the street and a glazed ridge.
attic = (25.153,31.651,102.847,76.381)
outline(b,cap,attic,67.214,14.367,m.sage[2])
for side,(a,p,w) in enumerate(faces(attic)):
    rotate(b,a,p)
    count = round(w/10.77)
    for j in range(count):
        x = w*(j+.5)/count
        b.box(x,-.752,75.37,w/count-1.34,1.162,10.177,
              m.warm if (j-side)%4==0 else m.pane[4+j%2])
        b.box(x,-1.421,77.614,w/count-1.143,.475,.473,m.sage[2])
    rotate(b)
outline(b,cap,attic,81.473,1.313,m.gold[3],over=1.873,snow=m.snow[6])
m.body, m.s = b, cap
lantern(m,64.,34.78,83.18,46.416,39.279,9.74,bays=7)
waves(m)
m.stack(17.726,73.483,67.,84.583,m.brick,r=3.477)
m.finish()
