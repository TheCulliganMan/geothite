"""Split Rock fog signal, exposed gear train, test light and clockwork."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Keep the flame")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen
from northstar_marine import dial, wheel, lever, light, vent
from northstar_marine import compass, table_lamp


def case(b,w=30.156,d=24.139,h=7.627):
    bench(b,w,d,h,ink=c.walnut,top=c.ash,wood=c.ash,count=2)
    b.eased((0,0,h+.078),(w-3.208,d-2.895,.16),1.044,c.gold[3])
    b.eased((0,0,h+.153),(w-3.806,d-3.517,.16),1.014,c.juniper[2])


def lantern():
    b=Joinery("TrialLight",c)
    b.lathe((0,0,0),[(0,13.582,c.iron[1]),(.554,13.934,c.iron[2]),
        (.942,13.752,c.gold[3]),(1.269,13.226,c.walnut[4]),(1.426,12.611,c.ash[5]),
        (1.49,11.766,c.gold[4]),(1.635,11.417,c.juniper[1]),(1.721,10.813,c.juniper[3]),
        (1.983,9.783,c.iron[2]),(2.355,9.629,c.iron[3]),(2.435,8.791,c.gold[5]),
        (2.923,8.444,c.gold[3]),(3.362,7.858,c.iron[2]),(4.715,7.756,c.juniper[2]),
        (5.164,7.867,c.gold[3]),(5.404,7.729,c.gold[5]),(5.739,6.211,c.iron[2])],40)
    for j in range(12):
        a=j*pi/6
        v=ray(a)
        p=v*7.742+Z*4.079
        b.bore(p,p+v*.112,.399,c.gold[4],8)
        b.bore(p+v*.123,p+v*.194,.282,c.iron[0],8)
        b.bore(v*10.088+Z*1.715,v*10.088+Z*1.973,.322,c.gold[4],6)
        if j%2:continue
        p=v*6.285
        b.bore(p+Z*5.051,p+Z*13.169,.233,c.gold[3])
        b.hoop(p+Z*5.814,.245,.106,c.gold[5],n=10)
        b.hoop(p+Z*12.511,.245,.106,c.gold[5],n=10)
    b.lathe((0,0,0),[(5.579,4.882,c.iron[1]),(6.112,4.993,c.gold[3]),
        (6.583,5.296,c.cream),(7.709,5.318,c.lit),(8.866,4.677,c.cream),
        (10.52,3.637,c.lit),(12.562,3.428,c.cream),(12.661,6.174,c.iron[2]),
        (12.986,6.793,c.gold[4]),(13.371,6.993,c.gold[5]),(13.671,6.869,c.gold[2]),
        (14.827,4.362,c.iron[3]),(15.125,3.731,c.iron[1]),(16.367,3.556,c.juniper[3]),
        (16.739,3.831,c.gold[3]),(16.963,3.82,c.gold[4]),(17.356,2.845,c.gold[3]),
        (17.573,1.031,c.gold[5])],32)
    for i in range(10):
        a=tau*i/10
        b.box(*(ray(a)*3.581+Z*15.845),1.08,.432,.768,c.iron[1],a+pi/2)
    b.hoop((0,0,8.341),6.266,.175,c.gold[3],n=32)
    b.hoop((0,0,11.316),6.266,.175,c.gold[3],n=32)
    b.finish()


def drive():
    b=Joinery("Drive",c)
    case(b,h=5.914)
    frame(b,29,22.744,7.128,16.73,5.327,c.walnut)
    b.front((0,6.146,11.921),(25.348,.446,9.843),.291,c.juniper[1])
    for x,r,n,t in ((-9,3.537,18,0),(-1.222,4.267,22,pi/22),
                    (5.667,2.721,14,0),(10.428,2.018,10,.314)):
        wheel(b,(x,5.837,11.877),r,n,t,ink=c.gold if n!=14 else c.iron)
        light(b,(x,5.803,11.877),s=.28,ink=c.iron[2])
    for x in (-11.99,11.99):
        b.lathe((x,-3.87,6.079),[(0,1.407,c.gold[3]),(.77,1.166,c.gold[5]),
            (1.422,.763,c.iron[2]),(3.771,.77,c.iron[3]),(4.199,.961,c.gold[4])])
    b.lathe((-12.394,-3.87,9.064),[(0,.481,c.iron[2]),(23.988,.537,c.gold[3])],14,X)
    for x,s in ((-7.897,1),(6.604,-1)):
        b.lathe((x,-3.87,9.064),[(-2.177,1.517,c.gold[3]),(-1.879,1.532,c.gold[5]),
            (-1.716,1.19,c.walnut[3]),(1.704,1.217,c.walnut[4]),
            (1.871,1.532,c.gold[3]),(2.177,1.514,c.gold[4])],20,X)
        for i in range(6):
            b.hoop((x+(i-2.5)*.524,-3.87,9.064),1.257,.24,c.ash[5],X,n=18,sides=6)
    b.finish()


def fog():
    b=Joinery("FogSignal",c)
    case(b)
    # Rolled horn bell, dark inner throat and compressor cylinder.
    p=Vector((2.571,5.614,12.823))
    v=Vector((.849,-.528,.146)).normalized()
    b.lathe(p,[(-6.418,1.35,c.iron[1]),(-6.162,1.58,c.gold[4]),(-5.238,1.582,c.gold[3]),
        (-4.973,1.269,c.iron[1]),(-1.476,1.278,c.iron[2]),(-1.234,1.529,c.gold[4]),
        (.532,1.72,c.gold[3]),(1.753,1.975,c.gold[4]),(3.61,2.872,c.gold[3]),
        (4.378,3.55,c.gold[4]),(4.885,4.205,c.gold[5]),(5.237,4.272,c.gold[4]),
        (5.336,3.852,c.gold[6]),(4.756,3.49,c.gold[3]),(4.001,2.604,c.gold[2]),
        (2.284,1.837,c.gold[1]),(2.19,1.614,c.iron[1])],36,v)
    b.hoop(p+v*5.119,4.127,.169,c.gold[5],v,n=34)
    for t in (-4.221,1.837):
        q=p+v*t
        b.bore((q.x,q.y,7.731),q,.482,c.iron[2])
        b.bore((q.x,q.y,7.731),(q.x,q.y,8.477),1.067,c.gold[3])
    for i in range(3):
        ink=[c.ash,c.plum,c.juniper][i]
        b.book((-10.63+i*2.615,5.274,7.863),(2.416,6.671,[8.437,10.031,8.774][i]),ink)
    journal(b,-3.421,-3.767,7.856,1.021,-.115,c.red)
    pen(b,(5.383,-8.174,7.899),(2.053,6.658,.106),c.juniper)
    compass(b,(10.754,-6.62,7.854),2.592)
    b.finish()


def winder():
    b=Joinery("Winder",c)
    case(b,h=5.366)
    for s in (-1,1):
        x=7.041*s
        b.eased((x,1.817,6.314),(4.59,15.618,1.446),.648,c.iron[1])
        for t in (-1,1):
            p=Vector((x,1.817+t*5.835,6.329))
            b.bore(p,(x,1.817,11.425),1.306,c.juniper[3],8,1.072)
            b.bore(p+Z*.624,p+Z*.953,.451,c.gold[4],6)
        b.bore((x-1.28,1.817,11.547),(x+1.28,1.817,11.547),2.177,c.iron[3],16)
    a=Vector((0,1.817,11.611))
    b.lathe(a,[(-8.59,.661,c.gold[5]),(-5.866,.92,c.iron[2]),
        (-5.659,3.327,c.gold[3]),(-5.114,3.456,c.gold[4]),(-4.969,2.855,c.iron[2]),
        (4.989,2.855,c.iron[2]),(5.119,3.456,c.gold[5]),(5.663,3.327,c.gold[4]),
        (5.785,.891,c.iron[2]),(10.71,.85,c.gold[4])],20,X)
    # Wind real cord along the axle. Let the loose end drop into the case.
    b.bend([a+Vector((4.939-i*.038,2.91*sin(i*tau/18),2.91*cos(i*tau/18)))
            for i in range(263)],.338,c.ash[6],6)
    b.bend([(-5,-.804,11.61),(-5.043,-1.228,10.727),(-5.043,-1.589,5.441)],
           .331,c.ash[6],6)
    wheel(b,a+X*8.986,5.431,26,axle=X)
    q=a+X*11.013
    b.bore(q-X*.704,q,.71,c.gold[4],10)
    b.bore(q,q-Y*6.711,.584,c.iron[3],8)
    b.lathe(q-Y*6.67,[(-.47,.732,c.gold[3]),(.692,.649,c.gold[4]),
        (1.003,.867,c.walnut[4]),(3.498,.713,c.ash[4]),(3.864,.794,c.gold[5])],14,X)
    for x in (-11.59,-1.534,4.918):
        b.eased((x,-7.423,5.852),(4.331,3.461,.531),.341,c.iron[2])
        b.eased((x,-7.423,6.114),(3.849,2.965,.164),.194,c.gold[4])
    b.finish()


lantern()
drive()
fog()
winder()
export(MODELS/"northstar_furnishings"/"brasswork.glb")
room_studio(scene,source,studio,c,"brasswork",[
    ("TrialLight",-31.64,3,0),("Drive",-.54,4,0),("FogSignal",32.39,-1.5,0),
    ("Winder",1.57,-26.482,0,-.419)],
    camera=(50,-126,81),focus=(0,-4,8.294),lens=51,wall=44,
    depth=85,back=23,width=1450,height=938,samples=17)
