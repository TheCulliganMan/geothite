"""The headwaters at Itasca in layered wood and blue resin."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Headwaters exhibit")
c=HousePaint()

from northstar_gates import case, compass, miniature

from northstar_art import ramp

reed=ramp("Dyed maple","244433 386546 62904b 86aa54 a5c568 cfd988 e2e7a3")
water=ramp("Resin","173744 215761 207a84 2c9aa3 50bcc1 70dacf abeee1 e0ffff",.238,.154)
b=Joinery("Headwaters",c)
case(b,c.juniper[2])
b.eased((0,0,5.018),(90.624,27.476,.314),1.199,water[3])

# The points come from the Itasca interpretation panel in 16ths of its
# width. Widen the channel only where it opens into Lake Itasca.
plan=[(.52,5.011),(.852,5.245),(1.1,6.3),(2.2,10.4),(4.4,8.2),(6.7,9.8),(9.5,6.6),
      (12.2,10.4),(14.65,5.5),(15.48,5.674)]
controls=[Vector(((x-8)*6,(8-v)*1.924)) for x,v in plan]
controls=[controls[0],*controls,controls[-1]]


def stream(x):
    a=next(i for i in range(1,len(controls)-2) if x<=controls[i+1].x+.0001)
    p,q,r,s=controls[a-1:a+3]
    u=(x-q.x)/(r.x-q.x)
    d=(r.y-p.y)/(r.x-p.x)*(r.x-q.x)
    e=(s.y-q.y)/(s.x-q.x)*(r.x-q.x)
    y=q.y+(r.y-q.y)*u*u*(3-2*u)+d*u*(1-u)**2-e*(1-u)*u*u
    lake=max(0.,1.-((x+40.077)/5.201)**2)**.5
    return y+lake*1.142,1.175+(x+45)*.0186+.224*sin(x*.417)+3.527*lake


def land(side):
    intervals=103
    for j,(z,w,ink) in enumerate([(5.153,0.,c.ash[6]),(5.419,.838,reed[3]),
                                  (5.694,1.723,reed[4]),(6.04,2.811,reed[5])]):
        last=None
        for i in range(intervals):
            x=(i/(intervals-1)-.5)*89.419
            y,r=stream(x)
            margin=max(.171,w+.261*sin(.517*x+j*.631+side)+.177*cos(x*.294+side))
            edge=y+side*(r+margin)
            outer=side*(13.419-.241*j)
            edge=side*min(edge*side,abs(outer)-.374)
            a,h=sorted((edge,outer))
            start=.052 if j==0 else 0
            bar=b.verts([(x,a,z-start),(x,h,z-start),(x,h,z+.339),(x,a,z+.339)])
            if last:
                b.connect(last,bar,ink)
            else:
                b.face(bar[::-1],ink)
            last=bar
        b.face(last,ink)
land(1)
land(-1)

# A ribbon of lighter resin set into the winding river. Narrow breaks
# around the whitecaps let the two materials reflect independently.
for side,j in ((1,0),(-1,1)):
    pts=[]
    for i in range(104):
        x=i/103*88.96-44.48
        y,r=stream(x)
        pts.append((x,y+side*r*(.533+.106*sin(x*.278)),5.182))
    b.bend(pts,.094,water[5+j],6)
for i in range(14):
    x=5.915*i-41.713
    y,r=stream(x)
    b.eased((x,y+.226*cos(i*2),5.209),(1.655,.252,.113),.1,water[6],n=2,
            turn=Matrix.Rotation(.305*cos(i),3,'Z'))

for i,(x,y,h) in enumerate([
    (-38.6,-9.34,5.854),(-36.47,-7.621,4.213),(-29.68,-10.166,4.433),
    (-33.31,7.827,5.174),(-29.659,6.086,7.738),(-25.561,8.571,9.994),
    (-23.114,6.327,6.993),(-20.113,8.837,7.137),
    (-20.153,-8.571,5.115),(-12.897,-9.601,6.217),(-10.511,-8.177,4.664),
    (-6.211,6.386,5.967),(-.619,8.774,8.374),(2.355,7.491,5.846),
    (11.413,-7.526,6.612),(15.526,-9.352,8.64),(18.132,-6.563,6.115),
    (19.353,-9.46,5.711),(21.768,5.717,6.832),(24.163,8.913,7.227),
    (26.866,5.415,5.974),(31.384,7.55,4.338),(34.567,-7.519,4.728),
    (36.516,-9.938,6.918),(38.676,-7.461,8.301),(41.763,-10.213,6.719)
]):
    miniature(b,(x,y,5.899),h,(i+i//3)%2)
for i,(x,sign) in enumerate([(-38,1),(-31,-1),(-22,1),(-12,1),(-6,-1),
                              (2,-1),(5,-1),(14,1),(20,1),(28,-1),(32,-1),(41,1)]):
    y,r=stream(x)
    b.eased((x,y+sign*(r+.584),5.664),(2.28,.96,1.253),.434,c.iron[5+i%2],n=2,
            turn=Matrix.Rotation(cos(i)*.856,3,'Z'))


def bridge(x):
    y,_=stream(x)
    for side in (-1,1):
        for j in (-1,1):
            dx=x+j*2.395
            dy=y+side*4.133
            b.bore((dx,dy,5.349),(dx,dy,8.326),.335,c.walnut[3],7)
            b.bore((dx,dy,8.26),(dx,dy,8.726),.422,c.gold[4],9)
        for h,ink in ((6.581,c.walnut[2]),(8.383,c.plum[3])):
            b.bend([(x+side*2.401,y+j*4.756,h+.677*(1-j*j)) for j in (-1,-.47,0,.47,1)],
                   .243,ink,6)
    for i in range(11):
        v=(i-5)*.882
        b.box(x,y+v,6.763+.642*(1.-(v/4.76)**2),4.792,.874,.545,c.oak[4+i%2])
bridge(-16.615)
compass(b,1.071,-8.169,6.329,3.934)
# Slender red-white gauge beside the source.
b.eased((-34.565,3.756,8.843),(1.242,1.045,5.937),.23,c.ivory[5])
for j in range(3):
    b.box(-34.565,3.756,7.621+j*1.773,1.256,1.068,.816,c.red[3])
b.lathe((-34.565,3.756,11.77),[(0,.916,c.walnut[2]),(.237,.873,c.gold[3]),(.819,.1,c.gold[4])],8)
b.finish()
export(MODELS/"northstar_furnishings"/"headwaters.glb")
room_studio(scene,source,studio,c,"headwaters",[("Headwaters",0,0,0)],
            camera=(12,-68,103),focus=(0,0,6),lens=41,back=32,wall=48,depth=81,
            width=1536,height=756,samples=17)
