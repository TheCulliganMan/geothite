"""The port rigging loft. A salvaged snatch block hangs over the west leaf."""

from math import cos, sin, tau
from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_districts import faces, outline
from northstar_docks import barrel_roof
from northstar_duluth import Lot
from northstar_housewares import Y
from northstar_farmstead import star
from northstar_ironrange import girder, louver
from northstar_navigation import panes, rotate


def roof_vent(x,y,z):
    b.lathe((x,y,z),[(0.,4.94,steel[1]),(2.,4.722,steel[5]),(2.62,3.274,steel[3]),
            (8.67,3.274,steel[1]),(9.716,4.191,steel[3]),(10.362,4.389,steel[5]),
            (11.946,1.276,steel[3])],12)
    for i in range(4):
        h=z+3.5+i*1.277
        b.bore((x,y,h),(x,y,h+.471),3.981,steel[5],12,3.387)
    cap.lathe((x,y,z+10.1),[(0,4.127,m.snow[6]),(.762,3.971,m.snow[5]),
              (2.473,2.027,m.snow[6]),(2.912,.49,m.snow[6])],12)


m = Lot("orebins","Rigging loft",96,96,40)
b,cap,steel=m.b,m.cap,m.jet
rect=(5.641,10.574,90.359,89.296)
m.shell(rect,38.124,m.brick,trim=steel,step=8.624,row=3.256)
outline(b,cap,rect,16.294,1.254,m.lime[4],over=1.387,snow=m.snow[5])
for i,(angle,p,w) in enumerate(faces(rect)):
    rotate(b,angle,p)
    n=3 if i%2==0 else 4
    for j in range(n):
        x = w*(j+.5)/n
        if i == 0 and j == 1:
            continue
        louver(m,x,-.284,10.772,w/n*.637,6.727)
        panes(b,x,-.214,19.911,w/n*.569,8.08,m.lime,(i+j)%4==2,True)
    for j in range(n+1):
        x = 1.441+(w-2.882)*j/n
        if i == 0 and j == 1:
            x -= 4.781
        b.box(x,-.435,19.416,3.217,2.893,37.693,m.brick[3])
        b.box(x,-1.846,21.437,1.582,.745,30.715,m.brick[5])
        b.box(x,-.983,3.236,3.768,3.816,6.36,steel[2])
        b.box(x,-1.471,36.871,3.931,3.295,2.236,m.lime[5])
        if i%2==0:
            star(b,(x,-2.313,20.),1.625,m.gold)
    for x0, x1 in ([(.017,24.), (47.47,w-.017)] if i == 0 else [(.017,w-.017)]):
        girder(m,(x0,-2.186,15.616),(x1,-2.186,15.616),1.18)
    rotate(b)

m.door_at(9.414, paint=m.glaze, trim=m.lime, glass=m.warm)
b.eased((40.,6.634,25.074),(22.642,7.671,1.686),.419,steel[4])
cap.eased((40.,6.621,26.047),(22.791,7.761,1.558),.531,m.snow[5])
for x in (31.662,48.337):
    b.bore((x,8.416,20.461),(x,3.917,24.81),.549,m.gold[3],8)
# Keeper strap, timber cheeks, brass axle and the line reeved around the block.
b.bore((40.,9.541,33.553),(40.,4.363,33.553),.92,steel[2],10)
b.hoop((40.,5.107,36.268),1.557,.476,m.gold[4],axis=Y)
b.front((40.,6.437,31.618),(9.422,4.112,10.699),2.36,m.c.walnut[3],3)
b.bore((40.,5.6,31.645),(40.,2.393,31.645),3.92,steel[3],20)
b.bore((40.,3.061,31.645),(40.,1.761,31.645),2.926,m.gold[4],16)
b.bore((40.,1.97,31.645),(40.,1.063,31.645),1.193,steel[1],8)
for strand in range(3):
    rope = []
    for k in range(79):
        a = k * tau / 78
        phase = 14 * a + strand * tau / 3
        r = 4.74 + .26 * cos(phase)
        rope.append((40. + r*cos(a),3.612 + .27*sin(phase),31.645 + r*sin(a)))
    b.bend(rope,.377,m.c.oak[3+strand],5)
for j in (0,1):
    left = 3.893+44.107*j
    mid = left+22.0535
    barrel_roof(m,(left,7.949,left+44.107,91.381),38.37,9.574,
                m.red,8)
    louver(m,mid,8.451,41.652,11.628,4.744,steel)
    for y in (29.511,68.128):
        roof_vent(mid,y,46.781)
for y in (8.051,91.266):
    b.bore((4.121,y,38.262),(91.879,y,38.262),.851,steel[5],8)
for x in (4.883,48.,91.117):
    b.bore((x,9.311,38.271),(x,90.225,38.271),.987,steel[4],8)
m.finish()
