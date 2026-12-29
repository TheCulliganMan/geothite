"""Grand Rapids mill race with oak buckets, tension bands and a brass bearing."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Arlo's wheel • Grand Rapids")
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

from northstar_art import ramp

# The pivot is measured in source pixels from the southwest corner of the lot.
O=Vector((100.,11.,21.5))
oak=c.ash
iron=c.iron
brass=c.gold
river=ramp("Churn","143346 135464 187478 249ca3 5cc6c2 97dbd0 c1f2dd eaffef",.2,.123)
rotor=Joinery("Wheel",c)
fixed=Joinery("Flume",c)
cap=Joinery("FlumeSnow",c)
water=Joinery("Tailwater",c)
spray=Joinery("Spray",c)


def bucket_wheel(b):
    # Two cheeks, each in twelve interlocked sections with a strip of metal
    # cut into the rim. Offset every bucket lip against the direction of travel.
    for i in range(24):
        a=tau*(i+.125)/24
        u=Vector((cos(a),0,sin(a)))
        v=Vector((-u.z,0,u.x))
        def along(length,offset=0,depth=0):
            return O+u*length+v*offset+Y*depth
        brace(b,along(15.157,-.685),along(18.922,.068),.798,8.331,oak[3+i%2])
        brace(b,along(18.602,.059),along(18.829,-.914),.612,8.451,oak[5])
        brace(b,along(15.296,-2.069),along(15.296,2.069),.633,8.452,c.walnut[3+i%2])
        for sign in (-1,1):
            d=4.31*sign
            if i%2==0:
                # Scarf joints end just before a spoke on the other cheek.
                joint=sign*.593
                brace(b,along(16.105,-4.314+joint,d),along(16.105,4.326+joint,d),
                      3.018,1.52,c.walnut[3+(i//2)%2])
                brace(b,along(1.483,-.227,d),along(15.992,.659,d),1.429,1.462,oak[3])
                brace(b,along(5.52,-.002,d),along(15.251,4.034,d),.77,.907,c.walnut[3])
                b.bore(along(16.211,.272,d),along(16.211,.272,d+sign*1.032),.593,iron[3],8)
                b.bore(along(16.211,.272,d+sign*1.033),along(16.211,.272,d+sign*1.196),.317,brass[4],6)
            else:
                b.bore(along(15.801,0,d),along(15.801,0,d+sign*1.011),.305,iron[4],7)
    for s in (-1,1):
        axis=Y*s
        b.hoop(O+axis*4.984,17.14,.394,iron[3],axis=Y,n=48,sides=6)
        b.hoop(O+axis*4.984,14.977,.305,oak[2],axis=Y,n=48,sides=6)
        b.lathe(O+axis*3.117,[(0,2.869,iron[1]),(.834,4.579,oak[2]),(1.743,4.648,oak[4]),
                              (2.183,4.133,oak[5]),(2.298,3.541,iron[4]),
                              (2.621,3.533,iron[2]),(2.837,2.557,brass[4]),
                              (3.148,2.117,brass[3])],16,axis)
        for i in range(8):
            a=pi*i/4
            u=Vector((cos(a),0,sin(a)))
            p=O+u*3.006+axis*5.818
            b.bore(p,p+axis*.371,.263,brass[4],7)
    b.bore(O-Y*8.692,O+Y*12.553,1.393,iron[3],12)
    b.lathe(O-Y*8.643,[(0,1.87,iron[4]),(.567,1.937,brass[3]),(.774,1.457,brass[4]),
                        (.98,1.154,iron[2])],12,-Y)
    star(b,O-Y*9.698,1.042,brass)


def race(b):
    # Recess the water in a lined spillway and support the front bearing
    # on its own masonry saddle.
    rect=(74.612,.673,126.507,22.892)
    outline(b,cap,rect,.014,1.269,lime[2],.239)
    b.eased((100.44,11.891,1.943),(50.432,20.97,2.609),1.354,river[2])
    for y,width in ((1.47,1.961),(21.717,2.067)):
        for j in range(9):
            x=77.339+5.804*j
            h=4.094+.117*((j*17)%4)
            b.eased((x,y,h*.5),(5.751,width,h),.203,lime[3+(j*37)%3],n=2)
            if j%4!=0 and (j<3 or j>5):
                cap.eased((x,y,h+.351),(5.554,width,.883),.553,snow[5],n=2)
    for x in (75.234,125.714):
        b.eased((x,11.647,2.438),(2.081,18.873,4.539),.322,lime[3],n=2)
    for s in (-1,1):
        p=O-Y*8.491
        brace(b,p+X*(10.228*s)-Z*17.858,p+X*(1.397*s)-Z*.252,2.161,2.423,c.walnut[2])
        brace(b,p+X*(5.268*s)-Z*17.858,p+X*(1.216*s)-Z*5.233,1.143,1.832,oak[4])
        x=100.+s*9.911
        b.eased((x,2.671,5.128),(4.559,3.631,3.236),.547,lime[5],n=2)
        b.bore((x,2.14,5.419),(x,.438,5.419),.521,iron[3],7)
    b.eased((100.,2.651,16.279),(7.871,2.781,2.285),.511,oak[3])
    b.front((100.,2.879,20.418),(6.159,2.344,7.019),1.181,iron[2])
    b.hoop((100.,1.719,21.5),2.287,.378,iron[4],axis=Y,n=20,sides=7)
    for x in (97.848,102.152):
        b.bore((x,2.171,17.937),(x,1.28,17.937),.413,brass[3],6)
    # The elevated race comes out of the east bay before bending down to
    # feed the high side of the wheel.
    for x in (121.453,125.891):
        b.eased((x,17.832,20.001),(1.235,2.106,34.017),.238,c.walnut[2],n=2)
    for y in (6.941,15.077):
        brace(b,(125.91,y,40.873),(114.539,y,38.106),2.335,1.078,oak[4])
        brace(b,(125.984,y,41.832),(114.352,y,39.123),.851,1.1,iron[3])
        brace(b,(125.883,y,28.32),(118.227,y,38.73),1.496,1.127,c.walnut[3])
        b.box(125.659,y,21.153,1.617,1.471,35.886,oak[2])
        b.bore((119.613,y+.538,39.422),(119.613,y-.829,39.422),.454,brass[4],7)
    b.eased((122.762,18.731,39.754),(7.613,12.813,2.169),.448,c.walnut[2])
    for x in (119.394,126.045):
        b.box(x,18.171,41.39,1.061,9.931,2.315,oak[3])
        cap.eased((x,18.129,42.664),(1.25,9.974,.827),.321,snow[6])
    brace(b,(125.914,11,40.013),(114.55,11,37.411),.937,8.002,c.walnut[2])
    b.bore((114.901,6.147,37.651),(114.901,15.888,37.651),.543,iron[3],9)


def run(b):
    # Set the fall just off the bucket lips. Streaks and the broken surface
    # share a travelling highlight, keeping the channel and its walls still.
    b.box(122.7,17.921,41.135,5.767,9.671,.872,river[3])
    for j in range(7):
        y=8.127+.96*j
        p=Vector((125.532,y,41.32))
        q=Vector((114.49,y,38.721+.103*sin(j*4.6)))
        r=Vector((111.768+.457*sin(j),y+.155*cos(j),35.196))
        b.bend([p,q,q+Vector((-1.307,0,-.676)),r],.584,river[3+j%2],7)
        if j%3==0:
            b.bend([p+Z*.597,q+Z*.603,q+Vector((-1.585,0,-.086)),r-X*.498],
                   .118,river[6],6)
    for i in range(27):
        t=(i*.618)%1
        y=5.132+12.145*t
        x=112.568+sin(i*6.74)*5.065
        z=3.545+.316*sin(2.751*i)
        w=1.195+(i*3.873)%2.432
        b.eased((x,y,z),(w,1.322,.42+.264*(i%3)),.446,river[3+i%4],n=2)
        if i%3==0:
            b.bore((x,y,z+.392),(x+1.693,y+.141,z+.977),.227,river[6],7,.103)
    for j in range(11):
        x=81.498+(j*15.71)%32.971
        y=3.971+(j*11.23)%15.09
        b.eased((x,y,3.287),(4.968,.348,.182),.219,river[3+j%3],n=2)
    # Shed from the bucket lips. Every drop starts on a 2.25px interval
    # so the vertex program can advance a whole bead along the same fall.
    for j in range(14):
        t=j/14
        p=Vector((112.+21.*t-10.*t*t,11.+2.855*sin(7*j),34.5-2.25*j))
        v=Vector((.288-.176*t,0,-.623-.229*t))
        spray.bore(p-v*.5,p+v*.5,.249,river[4+j%3],7,.165)


bucket_wheel(rotor)
race(fixed)
run(water)
for b in (rotor,fixed,cap,water,spray):b.finish()
export(MODELS/"northstar_furnishings"/"waterwheel.glb")
exhibit(scene,source,studio,c,"waterwheel",camera=(141.,-85.,54.),focus=(100.,11.,20.5),
        width=1290,height=962,lens=58,samples=16)
