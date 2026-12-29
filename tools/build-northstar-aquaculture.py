"""Leech Lake • paired biofilters and clear-water overflow on the north deck."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Leech Lake • water plant")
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

from northstar_marine import dial, wheel
from northstar_shipyard import rail

b=Joinery("Filters",c)
cap=Joinery("FiltersSnow",c)
ink=c.teal
brass=c.gold
zinc=m.zinc
z=32.294


def pipe(path,r,tone):
    # Tangent return elbows sized from both adjacent straight lengths.
    path=list(map(Vector,path))
    outline=[path[0]]
    for a,p,q in zip(path,path[1:],path[2:]):
        w=min((a-p).length*.439,(q-p).length*.439,r*2.527)
        u=p+(a-p).normalized()*w
        v=p+(q-p).normalized()*w
        for j in range(6):
            t=j/5
            outline.append(u*(1.-t)**2+v*t*t+p*(2*t*(1.-t)))
    outline.append(path[-1])
    b.bend(outline,r,tone[4],10)
    for a,p in zip(path,path[1:]):
        if (a-p).length<r*5.412:continue
        v=(p-a).normalized()
        q=(a+p)*.5
        b.lathe(q,[(-r*.798,r,tone[2]),(-r*.531,r*1.287,tone[3]),
                   (r*.581,r*1.287,tone[5]),(r*.743,r,tone[2])],12,v)


def tank(s):
    x=17.778 if s<0 else 107.456
    y=76.968
    rise=26.912 if s<0 else 32.635
    rotate(b,0,(x,y,z))
    rotate(cap,0,(x,y,z))
    r=11.874
    b.lathe((0,0,0),[(-.42,r+.781,tin[2]),(1.215,r+.821,tin[4]),(1.728,r+.184,zinc[5]),
             (3.53,r+.122,milk[5]),(4.277,r-.09,ink[2]),(rise-3.396,r-.09,ink[3]),
             (rise-3.279,r+.377,zinc[5]),(rise-1.534,r+.377,milk[5]),(rise-1.114,r,milk[4]),
             (rise,r-.531,zinc[5]),(rise+1.806,9.172,tin[4]),(rise+2.923,5.742,tin[5]),
             (rise+3.332,1.979,tin[4])],28)
    for j in range(3):
        up=5.699+(rise-10.916)*.5*j
        b.lathe((0,0,up),[(0,r+.122,tin[3]),(.195,r+.314,zinc[4]),
                           (.834,r+.314,zinc[5]),(.987,r+.18,zinc[3])],28)
    cap.lathe((0,0,0),[(rise-1.641,r+.132,snow[4]),(rise-.381,r+.615,snow[5]),
              (rise+1.213,r-.241,snow[6]),(rise+2.881,9.164,snow[6]),
              (rise+3.991,6.821,snow[6]),(rise+4.653,2.193,snow[6])],28)
    # A graduated inspection glass faces the little maintenance deck.
    b.front((0,-r-.277,rise*.492),(7.232,1.773,rise-9.322),2.461,tin[1],4)
    b.front((0,-r-1.114,rise*.492),(6.124,.634,rise-10.545),2.313,zinc[5],4)
    b.front((0,-r-1.484,rise*.492),(5.347,.445,rise-11.269),1.792,m.pane[3],4)
    h=rise*(.304 if s<0 else .492)
    b.front((0,-r-1.778,6.011+h*.5),(4.859,.26,h),1.367,m.pane[5],3)
    b.front((0,-r-1.888,5.921+h),(4.496,.297,.612),.194,m.sea,2)
    for j in range(6):
        up=7.162+j*(rise-14.586)/5
        b.box(1.288+.388*(j%2),-r-2.011,up,2.248-.876*(j%2),.251,.311,milk[5])
    for j in range(9):
        a=tau*j/9+.243
        v=ray(a)*r
        b.bore(v+Z*(rise-2.386),v*1.077+Z*(rise-2.386),.342,brass[5],6)
    # The upper pipe runs to the diffusers below. The return takes a
    # different route, leaving the glazed roof clear on the lake side.
    pipe([(0,0,rise+2.455),(0,0,rise+8.69),(-s*15.837,0,rise+8.69),
          (-s*15.837,0,5.685),(-s*15.837,9.713,5.685),(-s*15.837,9.713,-.557)],1.317,brass)
    b.lathe((-s*15.837,9.713,0),[(-.427,2.343,tin[2]),(1.273,2.341,tin[3]),
            (1.863,1.778,zinc[4]),(2.671,1.771,brass[3])],14)
    pipe([(s*9.452,0,9.647),(s*14.649,0,9.647),(s*14.649,-15.011,9.647),
          (s*14.649,-15.011,0.)],1.141,zinc)
    wheel(b,(s*14.649,-8.741,9.647),3.462,12,axle=Z,ink=m.red)
    for j in range(3):
        v=Vector((s*14.649,-3.755-j*4.25,1.243))
        b.bore(v,v+Z*7.747,.388,tin[3],6)
    p=(-s*15.832,-1.656,17.627)
    b.lathe(p,[(-1.322,3.331,tin[3]),(1.516,3.331,tin[4])],20,-Y)
    dial(b,(p[0],p[1]-1.49,p[2]),3.238,2.16+s*.622,brass)
    rotate(b)
    rotate(cap)
    rail(b,m,[(x+s*14.53,y-5.,z),(x+s*14.53,y-19.,z),(x-s*12.452,y-19.,z)],
         4.818,7.995,m.sage[3])


tank(-1)
tank(1)
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"aquaculture.glb")
exhibit(scene,source,studio,c,"aquaculture",camera=(107.,-116.,131.),focus=(61,75,51.),
        water=(z-.02,tin[2]),width=1290,height=623,lens=53)
