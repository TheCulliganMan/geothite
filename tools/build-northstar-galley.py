"""The red icebox, stovepipe range and berry pie at the Baptism River cabin."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Pie for two at the Baptism River")
c=HousePaint()


def range_top(b,x):
    b.eased((x,5.832,6.292),(15.701,17.972,11.418),1.191,c.iron[2])
    for s in (-1,1):
        for t in (-1,1):
            b.lathe((x+s*6.18,5.832+t*7.511,0),[(0,1.098,c.iron[3]),
                (.34,1.067,c.iron[4]),(.59,.826,c.iron[2]),(1.775,.703,c.iron[2])],10)
    b.eased((x,5.71,11.934),(15.887,18.456,.805),1.126,c.iron[5])
    b.eased((x,5.71,12.427),(15.739,18.294,.477),1.084,c.iron[1])
    b.front((x,14.839,14.531),(15.431,1.798,6.866),.854,c.iron[3])
    b.front((x,13.796,14.993),(13.227,.733,3.587),.587,c.iron[1])
    for i in range(-5,6):
        b.front((x+i*1.061,13.363,15.127),(.521,.28,2.037),.217,c.iron[3])
    # Cast rings with radial pot rests. The front left takes the kettle.
    for i in (-1,1):
        for j in (-1,1):
            p=Vector((x+3.846*i,5.227+j*4.121,12.614))
            b.lathe(p,[(0,3.453,c.iron[3]),(.26,3.376,c.iron[3]),
                     (.321,3.25,c.iron[4]),(.321,2.893,c.iron[3]),
                     (.202,2.613,c.iron[1]),(.204,1.648,c.iron[1]),
                     (.517,1.514,c.iron[0])],16)
            b.hoop(p+Z*.436,1.553,.143,c.iron[4],n=14,sides=5)
            for k in range(6):
                a=k*tau/6
                b.box(*(p+ray(a)*2.265+Z*.57),2.174,.39,.618,c.iron[2],a)
    b.front((x,-3.29,5.648),(14.934,1.18,8.932),1.073,c.iron[4])
    for width,height,offset,ink in [(13.991,8.136,0,c.iron[2]),(11.834,4.871,.17,c.ivory[3]),
                                    (11.201,4.342,.334,c.iron[0]),(10.467,3.735,.479,c.sky[1])]:
        b.front((x,-3.904-offset,5.231),(width,.595,height),.747,ink)
    for s in (-1,1):
        b.bore((x+s*5.74,-3.926,8.847),(x+s*5.74,-5.377,8.847),.548,c.gold[3])
    b.bore((x-5.763,-5.388,8.847),(x+5.763,-5.388,8.847),.38,c.walnut[4])
    b.front((x,-3.367,11.115),(15.315,1.412,2.393),.539,c.ivory[3])
    for i in range(5):
        xx=x+(i-2)*2.702
        b.lathe((xx,-4.016,11.081),[(0,.913,c.iron[5]),(.22,.883,c.gold[3]),
            (.379,.674,c.iron[1]),(.934,.664,c.iron[2]),(1.063,.589,c.iron[3])],12,-Y)
        b.front((xx,-5.118,11.323),(.182,.132,.558),.079,c.ivory[5])
    # The flue makes a quarter turn into the wall above the range.
    centers=[(x+2.32,13.143,z) for z in (17.293,27.12)]
    centers.extend((x+2.32-3.652*(1-cos(pi*i/14)),13.143,27.12+3.652*sin(pi*i/14))
                   for i in range(1,8))
    centers.extend((x-3.366-2.037*sin(pi*i/10),13.143+2.037*(1-cos(pi*i/10)),30.772)
                   for i in range(6))
    b.bend(centers,1.696,c.iron[2],14)
    for z in (18.246,25.318):
        b.lathe((x+2.32,13.143,z),[(0,1.9,c.iron[4]),(.59,1.872,c.iron[4])],14)
    b.lathe((x-5.403,14.713,30.772),[(0,2.177,c.iron[4]),(1.112,2.177,c.iron[3])],14,Y)
    b.box(x,15.748,16.64,15.948,.481,33.28,c.walnut[2])
    for k in range(5):
        b.eased((x,15.484,18.991+k*3.112),(15.933,.64,3.072),.141,c.ash[3+k%2])
    b.eased((x,15.123,33.383),(15.981,1.667,.859),.22,c.walnut[4])


def icebox(b,x):
    b.eased((x,6.891,1.14),(13.065,15.383,2.28),1.22,c.iron[2])
    b.eased((x,6.335,15.095),(15.539,18.518,27.884),2.492,c.red[1],edge=1.107,n=6)
    b.eased((x,6.767,15.678),(15.686,17.939,27.229),2.445,c.red[2],edge=1.177,n=5)
    b.front((x,-2.473,15.114),(15.234,2.226,27.527),1.904,c.iron[1])
    for z,h,grab in [(10.238,17.572,16.614),(24.292,9.873,21.769)]:
        b.front((x,-4.273,z),(15.596,3.841,h),1.976,c.red[3],n=6)
        b.front((x,-5.796,z),(14.029,1.022,h-1.246),1.68,c.red[4],n=6)
        for s in (-1,1):
            b.front((x+6.95,-4.991,z+s*(h/2-1.872)),(1.549,2.648,1.473),.364,c.iron[5])
        b.front((x-4.383,-6.434,grab),(3.719,.786,1.421),.631,c.iron[3])
        b.bend([(x-5.443,-6.008,grab),(x-5.072,-7.278,grab),(x-4.292,-7.731,grab),
                (x-1.775,-7.731,grab),(x+.117,-7.292,grab)],.471,c.iron[6],10)
        b.bore((x-5.36,-7.331,grab),(x-5.36,-7.76,grab),.346,c.iron[4])
    # Chrome chevron with a raised four-pointed star.
    for s in (-1,1):
        b.bend([(x,-6.472,25.352),(x+1.88*s,-6.472,25.991),
                (x+3.62*s,-6.472,26.061)],.151,c.ivory[4],6)
    b.relief([(x+cos(i*pi/4)*(.463 if i%2 else 1.28),25.993+sin(i*pi/4)*
              (.463 if i%2 else 1.342)) for i in range(8)],-6.31,.41,c.gold[5])
    for i in range(-4,5):
        b.front((x+i*1.381,-6.318,3.406),(.804,.244,1.321),.303,c.red[2])


def pie(b,z):
    # Crimped edge, plum filling, and two latticed strips over each row.
    b.lathe((0,0,z),[(0,4.258,c.teal[2]),(.249,4.58,c.teal[3]),
         (1.039,5.047,c.teal[4]),(1.172,5.538,c.teal[5]),(1.321,5.517,c.teal[6]),
         (1.33,4.663,c.ivory[4]),(1.678,4.693,c.plum[2]),(1.85,4.226,c.plum[2]),
         (1.97,2.276,c.plum[3])],28)
    for i in range(27):
        a=tau*i/27
        p=ray(a)*4.779+Z*(z+1.68)
        b.bore(p-Z*.481,p+Z*.293,.675,c.oak[5],7,.492)
    for j in range(2):
        for i in range(-2,3):
            y=1.719*i
            length=(4.693**2-y*y)**.5
            pts=[(x*length/7,y,z+2.104-.013*((x*length/7)**2+y*y)
                 +.089*cos(pi*x*length/(7*1.719)+pi*i+pi*j)) for x in range(-7,8)]
            b.bend([(yy,xx,h) if j else (xx,yy,h) for xx,yy,h in pts],.389,c.oak[5-j],6)


def bar():
    b=Joinery("Bar",c)
    for x in (-13.63,13.63):
        for y in (-5.434,5.434):
            b.lathe((x,y,0),[(0,1.079,c.walnut[2]),(.517,1.299,c.walnut[3]),
                  (1.066,1.224,c.walnut[4]),(1.268,.995,c.gold[3]),
                  (6.697,.926,c.walnut[4]),(7.247,1.209,c.walnut[3]),
                  (7.681,1.105,c.walnut[4]),(11.819,1.115,c.walnut[3])],10)
        b.box(x,0,3.078,1.133,10.856,1.358,c.walnut[3])
    b.bore((-13.716,-5.421,3.131),(13.716,-5.421,3.131),.406,c.gold[4],10)
    b.eased((0,.131,10.384),(29.44,12.733,3.158),.721,c.walnut[3])
    for x in (-7.135,7.135):
        b.drawer(x,-6.424,10.331,12.112,2.831,c.ash)
    b.eased((0,0,11.873),(31.728,15.851,1.086),.911,c.walnut[2])
    b.eased((0,0,12.719),(31.938,15.938,1.042),.952,c.oak[4])
    for x in (-10.891,10.891):
        b.lathe((x,.463,13.237),[(0,2.723,c.walnut[3]),(.23,2.794,c.ash[3]),
                (.307,2.639,c.ash[4])],14)
        cup(b,x,.463,13.54,c.ivory if x<0 else c.teal,1.16,1 if x>0 else -1)
    pie(b,13.237)
    b.finish()


def chair():
    b=Joinery("Stool",c)
    for x in (-4.464,4.464):
        for y in (-3.831,3.831):
            b.bore((1.166*x,1.16*y,0),(x,y,7.727),.683,c.walnut[3],8,.881)
            b.lathe((1.166*x,1.16*y,0),[(0,.831,c.iron[2]),(.497,.831,c.gold[3])],8)
        b.bend([(x,-3.831,7.016),(x,-4.136,10.038),(x,-5.244,15.721)],.702,c.walnut[4],8)
        b.bore((x*1.108,-4.053,2.221),(x*1.108,4.053,2.221),.477,c.walnut[4],8)
    b.bend([(x,-4.189-.811*sin(pi*i/12),2.969) for i,x in
            enumerate([5.079-j*.8465 for j in range(13)])],.408,c.gold[4],8)
    b.bore((-4.853,4.037,3.013),(4.853,4.037,3.013),.572,c.walnut[4],8)
    b.eased((0,.326,7.042),(11.884,10.487,1.634),1.379,c.walnut[3])
    b.cushion((0,.479,8.468),11.039,9.226,2.055,c.teal[2],c.teal[5])
    for x in range(-3,4):
        b.bore((x,-4.091,9.91),(x,-5.029,14.371),.344,c.ash[4+x%2],7)
    for i in range(4):
        q=i/3
        b.bend([(j/2,-4.23-.652*q+.267*(-1)**(j+i),10.597+q*3.01)
                for j in range(-9,10)],.279,c.oak[4+i%2],6)
    for i in (-1,1):
        b.front((0,-4.62-.653*i,12.471+2.957*i),(10.572,1.597,1.814),.687,c.walnut[4])
    b.finish()


b=Joinery("Kitchen",c)
range_top(b,-8)
icebox(b,8)
b.finish()
bar()
chair()
export(MODELS/"northstar_furnishings"/"galley.glb")
room_studio(scene,source,studio,c,"galley",
    [("Kitchen",-17.191,0,0),("kettle",-29.037,1.106,13.493,.312,.873),
     ("Bar",17.124,-.446,0),("Stool",9.124,-16.446,0,-.119),
     ("Stool",25.124,-16.446,0,.111)],
    camera=(-21,-108,62),focus=(0,-1.38,12.691),lens=51,back=16.971,
    depth=62,wall=52,width=1450,height=854,samples=16,references={"stoneware":["kettle"]})
