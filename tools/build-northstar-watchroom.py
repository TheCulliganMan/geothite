"""Coal range, six-drawer chest, signal library and steel lockers."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Keeper essentials")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen
from northstar_marine import dial, wheel, lever, light, vent
from northstar_marine import table_lamp


def range_hearth():
    b=Joinery("Range",c)
    b.eased((-7.621,0,.326),(15.727,23.837,.654),.99,c.iron[3])
    b.eased((-7.621,0,.652),(15.306,23.417,.286),.97,c.iron[2])
    for x in (-12.602,-3.325):
        for y in (-7.516,7.519):
            b.bore((x,y,.684),(x,y,2.59),.663,c.iron[3],8,1.044)
    b.eased((-7.901,0,6.566),(12.582,17.619,9.173),1.688,c.iron[2])
    for z in (2.431,10.995):
        b.eased((-7.906,0,z),(13.813,19.328,1.159),1.592,c.iron[3])
        b.eased((-7.906,0,z+.157),(13.897,19.37,.303),1.637,c.gold[3])
    for x in (-13.654,-2.203):
        b.bore((x,-8.069,2.549),(x,-8.069,10.986),.442,c.iron[4])
    b.front((-7.918,-8.912,7.187),(10.331,1.142,5.835),1.146,c.iron[4])
    b.front((-7.911,-9.361,7.259),(9.46,.741,5.159),.886,c.iron[1])
    b.front((-7.952,-9.749,7.33),(7.876,.266,3.746),.413,c.walnut[1])
    for i in range(8):
        x=-11.354+i*.963
        z=6.136+.414*cos(2.155*i)
        bead(b,Vector((x,-9.955,5.651)),Z*(z-4.611),.699,[c.berry,c.lit],7)
    for i in range(5):
        x=-11.324+1.699*i
        b.bore((x,-10.133,5.468),(x,-10.133,9.251),.204,c.iron[2],8)
    for h in (5.672,9.059):
        b.box(-7.917,-10.212,h,8.536,.429,.367,c.iron[3])
    b.knob((-12.352,-9.773,7.414),.592)
    b.front((-7.942,-9.286,3.714),(9.363,.786,1.222),.266,c.iron[3])
    b.bore((-10.286,-10.021,3.756),(-5.683,-10.021,3.756),.195,c.gold[4])
    b.lathe((-8.817,5.172,11.43),[(0,2.713,c.iron[1]),(.972,2.615,c.iron[3]),
        (1.273,2.114,c.gold[4]),(4.08,2.093,c.iron[2]),(4.273,2.227,c.iron[4]),
        (4.777,2.227,c.iron[3]),(5.071,2.065,c.iron[2]),(7.147,2.046,c.iron[2]),
        (7.239,1.766,c.iron[4]),(7.117,1.647,c.iron[0])],20)
    # Enamel coffeepot on the front ring.
    p=Vector((-7.997,-3.436,11.596))
    b.lathe(p,[(0,3.486,c.iron[1]),(.198,3.473,c.iron[4]),(.22,2.544,c.iron[1]),
        (.42,2.427,c.ivory[5]),(3.916,1.918,c.ivory[4]),(4.297,1.87,c.iron[2]),
        (4.321,2.183,c.ivory[6]),(4.735,1.115,c.ivory[5]),(4.782,.492,c.iron[2]),
        (5.288,.392,c.iron[1])],20)
    b.bend([p+Vector((x,0,z)) for x,z in ((-1.554,1.356),(-2.911,1.843),
            (-3.281,2.732),(-3.921,3.253),(-4.615,3.283))],.606,c.ivory[5])
    b.bend([p+Vector((x,0,z)) for x,z in ((1.942,.963),(3.362,1.361),
            (3.815,2.297),(3.413,3.355),(1.841,3.566))],.353,c.iron[2])
    b.origin=X*7.774
    bench(b,15.388,22.478,11.659,ink=c.walnut,top=c.ash,wood=c.oak,count=1,drawers=3)
    cup(b,.758,-4.876,11.669,c.ivory,.855,1)
    b.folio((0,4.628,11.674),9.831,7.668,1.414,c.juniper,.052)
    b.finish()


def books(drawers):
    b=Joinery("Linen" if drawers else "Library",c)
    h=9.094 if drawers else 6.833
    bench(b,30.98,23.586,h,ink=c.walnut,top=c.ash,wood=c.oak if drawers else c.ash,
          drawers=3 if drawers else 1,count=2)
    top=18.366 if drawers else 17.669
    b.front((0,10.581,(h+top)/2),(28.649,1.223,top-h),.618,c.walnut[2])
    for x in (-13.896,0,13.896):
        b.eased((x,6.583,(h+top)/2),(1.067,9.573,top-h),.271,c.walnut[4])
    b.eased((0,6.486,top-.294),(30.737,10.678,.997),.487,c.walnut[4])
    b.eased((0,6.487,top-.566),(30.818,10.806,.226),.511,c.gold[4])
    for s in (-1,1):
        for i in range(6):
            x=s*(1.876+1.951*i)
            tall=top-h-1.403-(1+sin(21.5*i+s))*.793
            angle=.163*s if i==1 else 0.
            if i==2:continue
            b.book((x,6.235,h),(1.819,6.447,tall),
                [c.juniper,c.red,c.oak,c.ash,c.teal,c.plum,c.walnut][(i+2*s)%7],angle)
    if drawers:
        for i in range(3):
            b.cushion((-6.526,-4.237,h+.651+i*1.289),13.311,7.633,1.558,
                    c.wool[5-i],c.teal[4],Matrix.Rotation(i*.021,3,'Z'))
        b.sprig((7.147,-4.362,h),1.822,c.ivory)
    else:
        b.folio((4.021,-4.365,h),12.626,7.723,1.818,c.plum,.051)
        b.folio((5.418,-4.568,h+1.811),11.731,6.856,1.624,c.juniper,-.089)
        table_lamp(b,(-7.628,-4.051,h),.992)
    b.finish()


def steel(heat):
    b=Joinery("AirHandler" if heat else "StormLockers",c)
    h=12.863 if heat else 14.027
    b.eased((0,0,.596),(28.244,21.839,1.183),.791,c.iron[2])
    b.eased((0,0,h/2+.273),(29.728,22.461,h-1.384),.897,c.iron[3] if heat else c.teal[3])
    b.eased((0,0,h-.485),(30.314,23.145,.963),.636,c.ivory[4])
    b.eased((0,0,h-.769),(30.427,23.182,.247),.616,c.iron[4])
    if heat:
        vent(b,-2.694,-11.358,6.839,22.687,10)
        b.front((11.482,-11.317,6.769),(5.177,.649,9.386),.673,c.ivory[4])
        dial(b,(11.472,-11.66,8.409),2.163,.721,c.iron)
        lever(b,(11.498,-11.689,4.618),(0,-1.861,-.87),c.red)
        for x in (-8.611,2.036):
            b.lathe((x,0,h),[(0,4.168,c.iron[3]),(.258,4.183,c.iron[2]),
                (.316,3.744,c.iron[1])],26)
            for i in (1,2,3):b.hoop((x,0,h+.448),i*1.212,.146,c.iron[4],n=22,sides=5)
            for i in range(3):
                v=ray(i*pi/3)*3.991
                b.bore(Vector((x,0,h+.588))-v,Vector((x,0,h+.588))+v,.123,c.iron[3],6)
    else:
        # Rolled pier charts on the storm gear locker lid.
        for j in range(3):
            p=Vector((-10.666,4.011+j*2.911,h+1.302))
            v=Vector((14.671+j*1.23,-3.361,0))
            b.bore(p,p+v,1.28,c.paper[4-j],16)
            b.bore(p+v*.642,p+v*.681,1.373,c.plum[3],14)
            b.bore(p+v*.997,p+v*1.002,.737,c.ash[2],12)
        for s in (-1,1):
            x=s*7.141
            b.front((x,-11.241,7.343),(14.011,.47,11.589),.461,c.iron[2])
            b.front((x,-11.486,7.343),(13.626,.43,11.244),.477,c.teal[3 if s>0 else 4])
            vent(b,x,-11.684,10.107,10.871,4)
            b.front((x-1.636,-11.716,5.959),(5.346,.358,1.944),.24,c.gold[4])
            b.front((x-1.636,-11.921,5.959),(4.565,.122,1.349),.247,c.paper[5])
            b.bend([(x+4.363,-11.63,3.547),(x+4.361,-12.625,3.658),
                    (x+4.411,-12.867,4.168),(x+4.411,-12.858,6.277),
                    (x+4.35,-12.683,6.767),(x+4.363,-11.634,6.863)],.313,c.iron[4])
            b.bore((x+4.396,-11.557,5.272),(x+4.396,-12.444,5.274),.419,c.gold[3])
    b.finish()


range_hearth()
for kind in (True,False):
    books(kind)
    steel(kind)
export(MODELS/"northstar_furnishings"/"watchroom.glb")
room_studio(scene,source,studio,c,"watchroom",[
    ("Range",-33,8,0),("Library",0,8,0),("Linen",33,8,0),
    ("StormLockers",-18,-21,0),("AirHandler",18,-21,0)],
    camera=(27,-127,82),focus=(0,-5,7.577),lens=48,depth=80,wall=61,
    back=21,width=1508,height=928,samples=18)
