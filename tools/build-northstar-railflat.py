"""The model builder's battery train. Four rigid bodies share a circular track."""

from math import cos, pi, sin, sqrt, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_districts import lamp, outline
from northstar_docks import industrial_sash
from northstar_duluth import Lot
from northstar_farmstead import brace, star
from northstar_housewares import Joinery, X, Y, Z
from northstar_ironrange import hopper
from northstar_navigation import rotate


HUB=Vector((32.,32.,35.496))
RADIUS=23.69
GAUGE=3.842
SCALE=.417
SEPARATION=.621


def track():
    # A circular sleeper deck raised clear of the snow. The small soldered
    # feeder wires disappear into the hood in the middle of the loop.
    for i in range(44):
        a = i*tau/44.
        rotate(b,a,HUB)
        b.box(0.,-RADIUS,-.158,1.481,6.931,.537,m.sand[1+i%2])
        if i%4==0:
            for v in (-1,1):
                b.box(0.,-RADIUS+v*2.231,-2.486,1.673,1.556,4.636,m.jet[4])
        rotate(b)
    for k in (-1,1):
        r=RADIUS+k*GAUGE*SCALE
        b.hoop(HUB-Z*.639,r,.489,m.jet[3],n=72,sides=6)
        b.hoop(HUB+Z*.344,r,.246,m.zinc[5],n=72,sides=6)
    b.lathe(HUB, [(-5.,12.581,m.jet[2]),(-.49,12.186,m.jet[3]),(-.093,12.786,m.red[4]),
        (.763,12.816,m.red[5]),(1.383,11.738,m.red[3]),(3.855,8.769,m.sage[3]),
        (4.991,7.822,m.sage[4]),(5.321,4.274,m.gold[3]),(6.272,4.276,m.gold[4])],18)
    for t in (-1,1):
        b.hoop(HUB+Vector((t*2.11,0.,10.786)),2.271,.636,m.gold[4],Y,16,6)
        b.bore(HUB+Vector((1.365*t,0.,8.996)),HUB+Z*8.376,.581,m.gold[5],8)
        b.bend([HUB+Vector((9.*t,0.,-.511)),HUB+Vector((15.*t,0.,-1.351)),
                HUB+Vector((20.187*t,1.791*t,-1.252)),HUB+Vector(((RADIUS+t*1.632)*t,0.,.361))],
               .186,m.red[4] if t>0 else m.jet[2],6)
    b.bore(HUB+Z*6.,HUB+Z*8.817,.934,m.gold[5],8)


def switcher(q):
    # Short wheelbase to fit the curves. Cab faces back down the consist.
    iron=m.jet
    q.eased((0.,0.,2.917),(14.614,5.257,1.081),.339,iron[3],n=2)
    q.box(0.,0.,3.413,14.716,5.261,.534,m.wheat[4])
    for s in (-1,1):
        for x in (-4.482,4.482):
            q.lathe((x,s*1.678,2.246),[(-.297,1.7,iron[2]),(.122,1.657,iron[4]),
                (.581,1.617,m.zinc[5]),(.649,1.148,m.red[4]),(.881,.446,m.gold[4])],12,Y*s)
        q.bore((-4.5,s*2.638,1.804),(4.5,s*2.638,1.804),.221,m.gold[4],7)
    q.lathe((0.,0.,5.716),[(-2.821,2.034,m.sage[1]),(-1.6,2.043,m.sage[4]),
            (-1.283,2.117,m.gold[5]),(3.42,2.046,m.sage[3]),(3.831,2.141,m.gold[4]),
            (5.969,2.013,m.sage[4]),(6.331,1.783,iron[2]),(6.456,1.188,iron[4])],12,X)
    q.box(-4.548,0.,5.998,4.779,4.846,5.043,m.red[4])
    q.eased((-4.548,0.,8.663),(5.787,5.944,.897),.351,iron[4],n=2)
    for s in (-1,1):
        q.front((-4.548,s*2.405,6.743),(3.131,.36,2.269),.372,m.cream,2)
        q.box(-4.548,s*2.604,6.743,.277,.433,2.327,iron[4])
    for x in (-.522,4.17):
        q.lathe((x,0.,7.424),[(0.,.927,iron[1]),(1.147,.771,iron[4]),
            (1.812,1.281,iron[3]),(2.216,1.298,m.wheat[4]),(2.477,.994,iron[1])],9)
    q.bore((5.76,0.,7.546),(6.619,0.,7.546),.822,m.gold[5],9)
    q.bore((6.617,0.,7.546),(6.732,0.,7.546),.637,m.cream,9)
    for j in range(-3,4):
        q.bore((6.558,.664*j,3.158),(7.946,.558*j,1.443),.24,m.red[4],6)


def circuit():
    q=Joinery("RailSet",m.c)
    previous=None
    for i in range(4):
        a=.912-i*SEPARATION-(.052 if i else 0.)
        first=len(q.points)
        axle = 4.482 if i==0 else SCALE*7.133
        # The axle ends meet the rail on the chord, the car body sits just inside it.
        radius=sqrt(RADIUS*RADIUS-axle*axle)
        turn=Matrix.Rotation(a,3,"Z")
        center=HUB-turn@Y*radius
        if i==0:
            switcher(q)
        else:
            # The last hopper is full of crumbs. Use the same foundry pattern
            # as the ore yard, scaled down at the wheel and coupler centres.
            hopper(m,0.,0.,0.,(m.plum,m.sage,m.wheat,m.red)[i],False,miniature=q)
            if i==3:
                for j in range(19):
                    p=((j%6-2.5)*3.791,3.112*sin(j*2.421),17.036)
                    q.lathe(p,[(0.,2.026,m.sand[2]),(1.484+.724*cos(j),1.149,m.wheat[4+j%3]),
                               (2.017+.638*cos(j),.757,m.sand[6])],5,smooth=False)
        for p in q.points[first:]:
            if i:
                p*=SCALE
            p[:]=center+turn@p
        if previous is not None:
            q.bore(previous,center+turn@X*4.718+Z*2.393,.346,m.jet[3],7)
        previous=center-turn@X*4.718+Z*2.393
    q.finish()


m=Lot("railflat","The model builder",64,64,24)
b,cap,iron=m.b,m.cap,m.jet
rect=(5.481,10.386,58.519,56.817)
m.shell(rect,29.518,m.brick,trim=iron)
outline(b,cap,rect,29.129,1.691,iron[2],over=2.417)
outline(b,cap,rect,30.673,.782,m.red[4],over=2.772,snow=m.snow[6])
b.eased((32.,8.38,30.517),(29.22,7.228,2.387),.448,m.jet[2])
cap.eased((32.,8.38,32.027),(29.,7.141,.917),.323,m.snow[6],n=2)
m.returns(rect,[7.344],m.lime,w=9.,h=12.858,arch=True)
m.door_at(10.386,paint=m.sage,trim=m.lime,glass=m.cream)
lamp(b,m,11.657,9.839,16.518)
industrial_sash(m,45.611,9.829,9.653,18.163,12.643,posts=4,lit=True)
m.shed((8.731,4.411,56.517,11.132),25.846,2.786,m.red,iron,11)
for x in (10.185,36.792,55.183):
    b.box(x,5.694,11.793,1.274,1.211,23.564,iron[2])
    b.box(x,5.694,1.342,2.317,2.113,2.684,m.lime[3])
    for t in (-1,1):
        brace(b,(x,5.694,17.89),(x+t*4.312,5.694,23.412),1.116,.786,iron[4])
# Red and green switch levers with an enamel builder's plate.
for i,x in enumerate((41.,47.,52.)):
    b.box(x,5.369,1.874,3.737,5.483,3.632,iron[4])
    b.bore((x,3.648,3.226),(x,7.263,3.226),1.441,iron[2],10)
    t=Vector((x+(-1.229 if i==0 else 1.175),5.369,10.346))
    b.bore((x,5.369,3.054),t,.316,m.zinc[5],7)
    b.bore(t-Z*.917,t+Z*.936,.81,m.red[4] if i else m.sage[5],8)
star(b,(24.,3.732,26.816),3.289,m.gold)
b.lathe((24.,7.119,26.816),[(0.,4.486,iron[1]),(2.927,4.486,iron[2]),
        (3.149,4.261,m.gold[4]),(3.326,3.783,m.sage[2])],22,-Y)
track()
circuit()
m.finish()
