"""Submerged Winona gravel, split basalt, water celery and sand ripples."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northstar | Pool six gravel bars")
c=HousePaint()


from random import Random
from northstar_art import blade, ramp

silt=ramp("Blue sand","223444 304455 41676c 568388 71a2a2 88bdb0 a5cebe c6e4cb",.85)
slate=ramp("River tumbled basalt","131936 1a2a40 263f58 365467 516d79 708b91 94adb0 bbc7c0")
leaf=ramp("Water celery","0a3540 10524f 207565 39946c 50b572 8ccb75 c4e689 e4f5be",.6)
cane=ramp("Sunken alder","211d37 2c2735 513439 664139 86543a b57d49 d09561")

def rock(b,x,y,size,m,ink,index,rng):
    turns=rng.uniform(0,tau)
    scale=.16 if size<1. else .34
    outline=[(ray(turns+i*tau/m)*rng.uniform(.81,1.07),rng.uniform(.84,1.11))
             for i in range(m)]
    last=None
    for j,(r,h) in enumerate([(.91,-.25),(1,.09),(.83,.79),(.55,1.08)]):
        section=b.verts((x+size*vec.x*r-.126*h*size,
                         y+size*vec.y*r*.7617+.112*h*size,
                         5.17+scale*h*size*f) for vec,f in outline)
        if last:
            b.connect(last,section,ink[index+(1 if j==3 else 0)])
        else:
            b.face(section[::-1],ink[index])
        last=section
    b.face(last,ink[index+1])


def sand(b,w,d,rng):
    # Broad pale current tracks follow the bed. Narrow light ribs turn
    # up-current at the ends rather than drawing straight stripes.
    b.eased((0,0,4.868),(w-2.58,d-2.58,.28),1.08,silt[3])
    # Join the crests in one undulating surface. Loose gravel settles
    # at the foot of the darker banks along the edges.
    n,m=2*w//3,d
    for j in range(m+1):
        y=(j/m-.5)*(d-3.28)
        high=[]
        for i in range(n+1):
            x=(i/n-.5)*(w-3.28)
            h=.5+.5*sin(1.21*y+1.12*sin(.18*x+.113*y)+2.2*sin(.12*x-.03*y))
            drift=.48+.21*cos(.24*x+.33*y)+.26*sin(.27*y-.13*x)
            shoal=min(1.,min(i,n-i,j,m-j)*.33)
            high.append((x,y,4.964+shoal*(.14+.645*h*h*h*drift)))
        row=b.verts(high)
        if j:
            for i in range(n):
                b.face([last[i],last[i+1],row[i+1],row[i]],silt[4])
                b.polished.append(len(b.polys)-1)
        last=row
    for _ in range(int(w*d/12)):
        x=rng.uniform(3.37-w/2,w/2-3.37)
        y=rng.uniform(3.4-d/2,d/2-3.4)
        ink=rng.choice((slate,silt,silt,c.ash,silt))
        rock(b,x,y,rng.uniform(.39,1.48),6,ink,rng.choice((2,3,4)),rng)


def stands(b,x,y,height,rng):
    for i in range(14):
        a=i*2.4+rng.uniform(-.1,.1)
        flat=ray(a)
        normal=ray(a+pi/2)
        spread=height*rng.uniform(.21,.62)
        start=Vector((x,y,5.04))+flat*rng.uniform(.46,.8)
        lift=height*rng.uniform(.64,1.1)
        lean=flat*spread+X*lift*.21
        blade(b,start,lean+Z*lift,normal*rng.uniform(.21,.62),Z*(spread*.25)-X*.56,
              [leaf[1+i%4],leaf[2+i%4],leaf[1]],i%6==2)


def alder(b,x,y,k):
    origin=Vector((x,y,5.06))
    step=lambda a,h,r:origin+Vector((k*a,r,h))
    stalk(b,[step(-2,-.08,1),step(0,.79,0),step(3,1.5,.8),step(6,2.45,.4),
             step(8,2.9,.15),step(11,3.22,-.65)], [1.85,1.33,1.19,.82,.56,.25],cane[3],8)
    stalk(b,[step(3,.98,.81),step(4.1,2,-.61),step(5,2.2,-2),
             step(7.6,2.11,-3.3)],[.76,.51,.36,.11],cane[4],7)
    stalk(b,[step(6.45,2.4,.41),step(7.25,2.76,1.76),step(9.33,4,2.35)],
             [.48,.36,.12],cane[2],7)
    stalk(b,[step(-.75,.28,-.48),step(1.27,1.48,.12),step(2.96,2.6,1.87),
             step(3.82,3.78,1.536)],[.75,.61,.32,.14],cane[3],7)


for w,d,name in [(64,32,"Riffle"),(96,64,"Pool")]:
    b=Joinery(name,c)
    rng=Random(19*w)
    sand(b,w,d,rng)
    points=[(-w/2+7,d/2-7,5.36),(w/2-6,d/2-8,3.3),(-w/2+7,4-d/2,2.3),
            (.06*w,d/2-6.2,4.74),(.41*w,.0,3.3),(-.015*w,-.23*d,2.1)]
    if w>72:
        points+= [(-.21*w,2,4.14),(.22*w,-.09*d,3.28),(.31*w,5-d/2,2.98)]
    for j,(x,y,r) in enumerate(points):
        rock(b,x,y,r,9,slate,2+j%2,rng)
        for i in range(7):
            p=ray(tau*i/7)*r*.89
            rock(b,x+p.x,y+p.y,r*rng.uniform(.2,.55),7,slate,2+i%3,rng)
            for k in range(4):
                xx=x+p.x*1.39+k*.61
                yy=y+p.y*1.25+k*.24
                if abs(xx)<w/2-2.46 and abs(yy)<d/2-2.46:
                    rock(b,xx,yy,rng.uniform(.33,.86),6,silt,2+(j+k)%3,rng)
        if j in (0,1,3,4,6):
            stands(b,x-1.4,y+.31,5.24 if j in (0,1,3) else 3.4,rng)
            stands(b,x+1.3,y-.45,3.2,rng)
    alder(b,-w/2+9,d/2-6,1)
    alder(b,w/2-6,d/2-9,-1)
    if w>72:
        alder(b,20,-5,1)
    b.finish()

export(MODELS/"northstar_furnishings"/"riverbed.glb")
room_studio(scene,source,studio,c,"riverbed",[("Pool",0,0,-4.751)],
            camera=(10,-112,118),focus=(0,0,2),lens=48,depth=86,back=40)
