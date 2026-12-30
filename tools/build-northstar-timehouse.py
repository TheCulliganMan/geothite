"""A little street clock and the movement in the watchmaker's display case."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead, blade, ray
from northstar_districts import awning, courses, faces, lamp, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import brace, casting, star
from northstar_housewares import Joinery, X, Y, Z
from northstar_navigation import panes, rotate
from northstar_townclock import clock

m = Lot("timehouse", "Escapement • the clockmaker's corner", 64, 64, 24)
b, cap = m.b, m.cap
g, iron, copper = m.gold, m.jet, m.glaze


def wheel(name,x,n,phase,alloy):
    # Same circular pitch and tooth height on the wheel and the pinion.
    a = Joinery(name, m.c)
    r = n*.275
    p = Vector((x,8.553,15.436))
    for j in range(n):
        theta = (j+phase)*tau/n
        ux = X*cos(theta)+Z*sin(theta)
        uz = Z*cos(theta)-X*sin(theta)
        a.prism([p+ux*at+uz*w for at,w in (
            (r-.676,-.465),(r+.383,-.277),(r+.383,.277),(r-.676,.465))], -Y*.773, alloy[4])
    for j in range(n//2):
        angle = (2*j+phase)*tau/n
        q = p-Y*.374
        a.bore(q, q+(X*cos(angle)+Z*sin(angle))*(r-.771), .265, alloy[3],6)
    a.hoop(p-Y*.372,r-.767,.48,alloy[4],axis=Y,n=n*2)
    a.hoop(p-Y*.674,r-1.,.176,alloy[6],axis=Y,n=n*2,sides=5)
    a.lathe(p,[(0.,1.384,alloy[2]),(.731,1.316,alloy[3]),
               (1.121,1.051,alloy[5]),(1.26,.772,alloy[4])],12,-Y)
    b.bore(p+Y*3.811,p-Y*1.853,.527,iron[4],8)
    a.finish()


def display():
    b.front((47.122,11.745,15.656),(22.356,2.514,17.651),2.523,m.lime[4])
    b.front((47.122,10.372,15.656),(21.231,1.135,16.692),1.831,g[4])
    b.front((47.122,9.611,15.656),(20.581,.781,15.613),1.729,iron[1])
    for j in range(8):
        x = 38.437+j*2.475
        b.front((x,9.109,15.74),(2.028,.323,14.131),.567,m.sage[2+j%2],2)
    b.box(47.122,8.863,22.986,18.319,.56,.534,m.cream)
    b.eased((47.122,9.711,6.751),(23.111,7.743,1.461),.773,m.lime[5])
    wheel("MinuteWheel",43.5,20,0.,g)
    wheel("Pinion",52.3,12,.5,m.zinc)
    m.shed((35.816,5.328,59.427,14.26),28.816,2.696,copper,m.lime,count=5)


def belfry():
    # Flared copper cap. Eight standing seams continue over the turned lip.
    p = Vector((24.,22.657,56.186))
    levels = [(0.,16.053),(.855,16.37),(1.799,15.537),(2.257,13.299),
              (3.718,10.457),(7.918,7.387),(14.913,3.491),(18.494,1.463)]
    b.lathe(p,[(h,r,copper[k]) for (h,r),k in zip(levels,(1,2,4,5,3,2,3,4))],
            16,smooth=False)
    for j in range(8):
        v = ray(j*tau/8)
        b.bend([p+v*(r+.032)+Z*z for z,r in levels[1:]],.224,copper[6],6)
    cap.lathe(p,[(z,r,m.snow[k]) for z,r,k in (
        (1.349,16.169,4),(2.318,16.118,5),(3.436,13.385,6),(4.253,11.701,6),
        (7.192,8.53,6),(8.518,7.042,5))],16,smooth=False)
    b.lathe(p,[(17.941,1.661,g[2]),(19.835,1.194,g[3]),(21.167,2.025,g[5]),
               (22.932,.757,g[4]),(28.192,.171,g[6])],12)
    star(b,p+Z*25.618-Y*.586,3.624,g)


rect = (5.788,12.732,58.246,58.217)
m.shell(rect,32.458,m.plum)
m.returns(rect,[8.383],m.lime,h=14.376,w=10.621,arch=True)
m.cornice(rect,32.41)
m.hip((2.175,10.097,61.93,61.237),33.674,13.211,m.jet,ridge=(.471,.143))
m.stack(49.,47.,36.622,53.)
front = (10.761,10.267,37.239,36.127)
m.shell(front,55.684,m.brick,trim=m.lime,row=2.411)
for h in (25.158,30.897,54.441):
    outline(b,cap,front,h,1.341,m.lime[5],.916)
for x in (11.828,36.196):
    b.box(x,9.862,42.74,1.931,2.131,22.874,m.lime[4])
    for z in (32.716,53.681):
        b.eased((x,9.716,z),(2.813,2.713,2.823),.541,g[4],n=1)
m.door_at(10.149,paint=copper)
for x in (12.646,35.414):
    lamp(b,m,x,9.391,17.614,g)
for j in range(7):
    x = 13.849+j*3.38
    b.front((x,9.946,28.721),(2.761,1.24,3.886),.659,iron[2])
    b.front((x,9.254,28.721),(1.949,.452,2.91),.478,m.warm if j%2 else m.cream)
for s in (-1,1):
    rotate(b,s*pi/2,(24.+s*13.232,22.721,0.))
    m.port((0.,-.12,45.79),5.795,m.lime,lit=True)
    rotate(b)
at = (24.,6.491,43.099)
clock(b,m,at,8.351,"ClockmakerDial")
display()
belfry()
m.finish()
