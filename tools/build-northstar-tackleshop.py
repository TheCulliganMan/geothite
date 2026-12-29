"""International Falls • a tin barrel roof, a lure missing from the window."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Tackle • International Falls")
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

from northstar_districts import awning, clapboards

b=Joinery("Tackle",c)
cap=Joinery("TackleSnow",c)
brass=c.gold
case=c.walnut
blue=m.blue
sea=m.sage
red=m.red


def barrel_roof():
    # Standing seams crest the boards in a single sweep from eave to eave.
    def arc(i,back,offset=0):
        u=i/12-1
        return Vector((32.+30.731*u,back,32.481+11.694*(1.-u*u)+offset))
    eave=32.481
    path=[(arc(i,0).x,arc(i,0).z) for i in range(25)]
    b.relief(path+[(62.731,31.998),(1.269,31.998)],61.066,49.956,blue[2])
    for j in range(19):
        x=5.209+2.972*j
        h=11.694*(1.-((x-32.)/30.731)**2)
        b.box(x,10.878,eave+h*.5-.543,2.846,1.352,h+.567,blue[3+j%2])
    for i in range(24):
        p,q,r,s=arc(i,9.618),arc(i+1,9.618),arc(i+1,62.46),arc(i,62.46)
        b.prism([p,q,r,s],Z*1.167,tin[3+i%2])
        if i>0 and i<23:
            cap.prism([v+Z*1.28 for v in (p,q,r,s)],Z*1.63,snow[6])
    for j in range(9):
        y=9.845+j*6.544
        pipe=[arc(i,y,1.21) for i in range(25)]
        b.bend(pipe,.326,tin[6],6)
        if j in (0,8):
            b.bend([p-Z*.555 for p in pipe],.964,milk[5],8)
            b.bend([p-Z*1.879 for p in pipe],.341,brass[3],7)
    for j in (1,23):
        cap.bore(arc(j,10.217,2.074),arc(j,62.159,2.074),.891,snow[6],8)
    for x in (2.742,61.258):
        b.bore((x,9.608,eave-.784),(x,62.093,eave-.784),1.024,sea[3],8)
        b.bend([(x,57.984,eave),(x,57.984,2.119),(x,61.888,1.274)],.773,tin[4],8)
    # Hook and line sit proud of the facade above the shop's own lettering.
    nameboard(b,m,"TACKLE",32.,9.758,35.364,1.131,blue[1],milk[5],brass[4])
    path=[(11.533+j*1.582,9.294,37.545+4.544*sin(j*pi/27)) for j in range(27)]
    b.bend(path,.206,tin[1],8)
    for j in range(4,26,5):
        b.hoop(Vector(path[j])-Z*.333,.303,.091,brass[4],axis=Y,n=10,sides=6)
    b.bore((7.634,9.356,36.154),path[5],.636,c.ash[4],10,.439)
    b.bore(path[0],Vector(path[0])-Y*.616,1.397,brass[4],10)
    b.bore(Vector(path[0])-Y*.654,Vector(path[0])-Y*.969,.716,tin[1],9)
    b.bend([path[-1],(53.616,9.207,34.579),(54.268,9.207,33.741),
            (55.923,9.207,33.802),(56.492,9.207,34.725),(56.489,9.207,35.723)],.183,brass[4])
    b.bore((55.807,9.207,35.095),(56.436,9.207,35.828),.276,brass[4],8,.092)


def front():
    rect=(4.782,15.762,59.218,59.116)
    outline(b,cap,rect,.015,3.941,m.ledge[3],.564)
    clapboards(b,m,rect,3.688,28.711,blue,milk,2.446)
    for z,h,k in [(2.884,1.778,milk[5]),(26.319,1.084,sea[3]),
                (29.637,1.224,milk[4]),(31.28,1.525,tin[2])]:
        outline(b,cap,rect,z,h,k,1.215)
    shopdoor(b,m,24.,14.065,red,milk)
    for x in (13.057,34.586):lamp(b,m,x,14.194,21.499,sea)
    for f,(a,p,w) in enumerate(faces(rect)[1:]):
        rotate(b,a,p)
        n=3 if f==1 else 2
        for j in range(n):
            x=(j+.5)*w/n
            panes(b,x,-1.156,9.764,10.615,12.547,milk,(f+j)%2==0,False)
            b.eased((x,-1.933,8.813),(14.452,3.126,1.335),.268,sea[3],n=2)
        rotate(b)
    awning(b,cap,m,31.962,14.426,28.934,56.461,11.176,3.346,13,sea,milk)
    barrel_roof()


def spoons():
    # DRIFTPEG left the third hook empty. The diagonal leader ends in a
    # broken loop just below the peg, with the painted price plate still on.
    x=46.667
    b.front((x,14.831,15.275),(22.339,2.358,18.066),.867,milk[5])
    b.front((x,13.517,15.241),(20.407,.472,16.573),.487,sea[1])
    for j,pal in enumerate((c.sun,red,None,c.sky)):
        cx=x-7.32+4.88*j
        b.front((cx,13.144,16.25),(4.611,.354,13.314),.454,blue[2])
        b.bore((cx,13.623,21.172),(cx,11.977,21.172),.311,brass[5],7)
        b.hoop((cx,12.171,20.555),.617,.179,brass[4],axis=Y,n=11,sides=6)
        b.front((cx,12.905,8.583),(3.767,.392,1.593),.347,milk[5])
        for k in range(3):
            b.box(cx-1.041+k*.797,12.669,8.66,.443,.113,.66,sea[3])
        if pal is None:
            b.bend([(cx,12.128,20.032),(cx-.411,12.124,18.791),
                    (cx+.677,12.147,18.354),(cx+.881,12.115,19.114)],.128,brass[4],6)
            continue
        b.lathe((cx,12.026,13.196),[(0,.277,brass[3]),(.588,.871,brass[5]),
                (1.508,1.346,pal[3]),(2.897,1.519,pal[4]),(3.218,1.441,milk[5]),
                (3.806,1.354,pal[3]),(5.887,.782,pal[4]),(6.873,.264,brass[5])],12)
        b.bend([(cx,12.071,13.529),(cx,12.071,11.101),(cx-.74,12.071,10.691),
                (cx-1.232,12.071,11.238),(cx-1.232,12.071,11.951)],.153,m.zinc[5],6)
    b.eased((x,13.177,6.426),(22.586,4.324,.997),.369,milk[4],n=2)


def stock():
    # Split cane blanks in a metal-bound cedar tub by the left stile.
    p=Vector((8.677,8.637,.127))
    b.lathe(p,[(0,4.21,case[2]),(.761,4.336,case[3]),(8.428,4.689,c.ash[4]),
              (8.808,4.676,case[3]),(8.862,3.918,tin[1])],14,smooth=False)
    for j in range(14):
        u=ray(j*tau/14)
        b.bore(p+u*4.139+Z*.216,p+u*4.618+Z*8.432,.197,c.ash[3],6)
    for z in (1.391,7.77):b.hoop(p+Z*z,4.221+z*.048,.296,tin[4],Z,14,6)
    for j,pal in enumerate([red,brass,c.teal,c.sky]):
        a=j*tau/4+.259
        u=ray(a)
        base=p+u*1.023
        axis=(u*(.116+j*.013)+Z).normalized()
        side=axis.cross(-Y).normalized()
        b.lathe(base,[(7.24,.71,case[2]),(10.864,.732,c.ash[5]),(11.327,.746,brass[3]),
                (12.347,.518,pal[3]),(15.837,.388,pal[4]),(20.452,.221,case[3]),
                (23.41-j*.673,.126,pal[3])],9,axis)
        for z in (14.211,17.531,20.371):
            b.hoop(base+axis*z+side*.664,.385,.105,brass[5],axis=axis,n=9,sides=5)
    # Braced plinth for the shop's working line reel.
    b.eased((51.614,6.987,.879),(15.496,9.944,1.667),.701,sea[2])
    b.eased((51.614,6.987,1.953),(14.939,9.216,.765),.424,c.ash[4])
    for x in (45.639,57.578):
        b.bore((x,6.443,2.18),(x,6.443,2.47),.327,brass[4],7)


front()
spoons()
stock()
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"tackleshop.glb")
exhibit(scene,source,studio,c,"tackleshop",camera=(96.,-127.,78.),focus=(32.,30.,20.349),
        snow_camera=(-24.,-122.,96.),references={"outfitter":[("reel",51.614,6.987,2.342,.18,.826)]},
        width=1296,height=946,lens=59,samples=17)
