"""Harbor manor • the masonry wings, tiled roof and cracked-glass projecting gallery."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Duluth • the gallery")
c=HousePaint()

from northstar_farmstead import brace, star
from northstar_gothic import Stone, arch_points, lancet, leaves, stonework
from northstar_navigation import rotate
from northstar_yard import exhibit


m=Stone(c)
stone=m.mauve
trim=m.trim
green=m.green
slate=m.slate
snow=m.snow

from northstar_gothic import gable, shingles


def stacks(b,cap,x,y,z,n):
    b.eased((x,y,z+13.823),(13.317,10.383,31.926),.281,stone[2],n=2)
    for k in range(8):
        b.eased((x,y,z+2.278+3.597*k),(13.931,11.014,3.483),.623,stone[3+k%2],n=1)
        for s in (-1,1):
            b.box(x+(1.551 if k%2 else -2.068),y+s*5.491,z+2.278+3.597*k,.261,.21,3.531,stone[2])
    b.eased((x,y,z+29.525),(15.739,12.928,2.753),.67,trim[4],n=2)
    b.eased((x,y,z+31.562),(15.975,13.173,1.469),.557,green[2])
    cap.eased((x,y,z+32.583),(15.436,12.951,2.283),.936,snow[6])
    for j in (-1,1):
        a=x+j*3.613
        h=6.121+(n+1)*j*.741
        b.lathe((a,y,z+32.093),[(0,2.647,stone[2]),(h,2.119,stone[4]),(h+.859,2.883,stone[5]),
                (h+2.471,2.591,stone[3]),(h+2.49,1.942,stone[5]),(h-.61,1.697,slate[0])],10)


def house(b,cap):
    w=197.277
    d=76.942
    x=112.
    y=75.291
    base=Vector((x,y,0))
    b.eased((x,y,34.474),(w-.471,d-.511,68.819),.963,stone[2],n=3)
    for z,extra,h,ink in [(1.073,4.773,2.775,trim[1]),(3.729,3.674,3.361,trim[3]),
            (6.521,5.641,2.439,trim[5]),(34.433,3.171,3.732,trim[2]),
            (36.471,4.418,1.432,trim[5]),(65.917,4.796,2.221,trim[4]),
            (67.913,8.111,2.184,trim[2]),(69.127,8.333,1.062,green[3])]:
        b.eased((x,y,z),(w+extra,d+extra,h),.643,ink,n=2)
    for j in (1,2,3):
        a=j*pi/2
        span=d if j%2 else w
        p=base+ray(a-pi/2)*.5*(w if j%2 else d)
        rotate(b,a,p+Z*6.816)
        stonework(b,m,span,58.506,j,13.393)
        rotate(b,a,p)
        rotate(cap,a,p)
        count=3 if j%2 else 8
        for i in range(count):
            cx=(i-(count-1)*.5)*(span-11.51)/count
            if j!=2 and (i==0 and j==1 or i==2 and j==3):
                continue
            for l in range(2):
                z=12.447+l*28.313
                lancet(b,m,cx,z,10.279,18.791+l*1.751,1 if (j+i+l)%3==2 else 0,simple=True)
                cap.eased((cx+.444,-2.275,z-.083),(12.447,3.056,1.198),.494,snow[6])
            if i%2==0:
                leaves(b,m,(cx+8.438,-.717,68.745),11,i)
        for s in (-1,1):
            for k in range(14):
                b.eased((s*(span*.5-.827),-.681,8.832+4.104*k),
                        (5.243+.94*(k%2),2.693,4.017),.372,trim[3+k%2],n=1)
    rotate(b)
    rotate(cap)
    # Two chimney stacks rise behind the roof ridge. The low west return
    # disappears into the tall spire at the south-west corner.
    north,south=117.855,32.727
    eave=69.521
    ridge=102.281
    for s in (-1,1):
        ey=south if s<0 else north
        shingles(b,cap,m,(9.871,ey,eave),(9.871,y,ridge),(204.258,0,0),
                 7+s,9,25,[(6,0),(7,1),(9,3),(17,1),(18,2),(19,1)],1.917)
        b.bore((9.096,ey,eave),(214.951,ey,eave),1.171,green[4],10)
        xt=112.+s*100.93
        rotate(b,s*pi*.5,(xt,y,0))
        b.relief([(-42.667,68.931),(42.667,68.931),(0,102.183)],.633,1.634,stone[3])
        lancet(b,m,0,73.821,11.166,20.316)
        for t in (-1,1):
            brace(b,(0,-1.361,ridge),(42.312*t,-1.361,69.178),2.31,2.266,green[4])
            brace(b,(0,-1.723,98.327),(38.886*t,-1.723,68.8),1.358,2.137,trim[4])
        rotate(b)
    b.bore((9.83,y,102.141),(214.688,y,102.141),1.434,green[3],9)
    cap.bore((9.826,y,103.719),(213.487,y,103.719),1.941,snow[6],10)
    for j,ax in enumerate([55.362,163.381]):
        stacks(b,cap,ax,91.834,79.846,j)
    for j in range(10):
        cx=19.+20.62*j
        b.eased((cx,75.281,104.362),(1.773,3.341,2.797),.619,green[3])
        b.bore((cx,75.281,105.891),(cx,75.281,110.259),1.164,green[5],6,.068)


def gallery(b,cap):
    x=146.
    front=14.524
    for z,w,h,ink in [(1.584,52.168,3.647,trim[2]),(5.448,51.192,4.31,trim[3]),
            (7.866,53.163,1.411,trim[5]),(37.842,50.996,2.263,trim[3]),(39.742,51.783,1.846,trim[5]),
            (66.477,52.331,3.016,trim[3]),(68.318,54.06,1.817,trim[5])]:
        reach=w*.5
        edge=14.619-(w-49.)*.53
        profile=[(-reach,edge+8.397),(-9.062,edge),(9.062,edge),(reach,edge+8.397),
                 (reach,42.858),(-reach,42.858)]
        b.prism([(x+u,y,z-h*.5) for u,y in profile],Z*h,ink)
    splay=[(-24.419,23.281),(-8.572,15.229),(8.572,15.229),(24.419,23.281),
           (24.419,41.469),(-24.419,41.469)]
    b.prism([(x+u,y,6.714) for u,y in splay],Z*60.377,stone[2])
    for j in (-1,0,1):
        a=.482*j
        cx=x+j*16.579
        y=front+abs(j)*4.183
        p=Vector((cx,y,0))
        rotate(b,a,p+Z*8.283)
        stonework(b,m,17.991,57.316,5+j,12.213)
        rotate(b,a,p)
        rotate(cap,a,p)
        for k in range(2):
            z=12.341+k*30.93
            lit=2 if (k==1 and j==0) else 1 if j!=0 and k==0 else 0
            lancet(b,m,0,z,10.179,21.114-k*1.841,lit,crack=j==0 and k==1)
            cap.eased((.21,-2.487,z+.031),(12.71,2.93,1.36),.742,snow[6])
        for s in (-1,1):
            b.eased((s*8.229,-1.133,36.725),(2.781,3.079,58.814),.641,trim[3],n=1)
            for z in (9.218,37.838,65.796):
                b.eased((s*8.229,-1.131,z),(3.414,4.421,2.443),.592,trim[5],n=1)
        if j==1:
            leaves(b,m,(7.561,-3.441,39.761),17,j)
            leaves(b,m,(6.41,-3.411,38.992),10,j+4)
    rotate(b)
    rotate(cap)
    gable(b,cap,m,x,13.974,51.114,54.131,69.211,32.156,4)
    rotate(b,0,(x,13.247,0))
    lancet(b,m,0,73.918,9.469,15.733,0,simple=True)
    rotate(b)
    # An iron bracket carries the second roof finial above the crack.
    b.bore((x,13.53,97.37),(x,13.53,106.43),2.269,green[3],8)
    b.eased((x,13.54,106.833),(9.921,10.06,2.626),1.419,trim[5])


b=Joinery("Gallery",c)
cap=Joinery("GallerySnow",c)
house(b,cap)
gallery(b,cap)
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"gables.glb")
exhibit(scene,source,studio,c,"gables",camera=(321,-142,114),focus=(154,34,61),width=1086,height=1011,
        lens=52,samples=15,references={"turret":[("Spires",0,0,0)],
                                     "finials":[("OwletchFinial",146,13.54,108.123)]})
