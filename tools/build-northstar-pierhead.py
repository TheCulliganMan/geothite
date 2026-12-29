"""Grand Marais. Riveted sheet iron light with paired compression horns and a pier winch."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Grand Marais pier light")
c=HousePaint()

from northstar_art import ramp
from northstar_marine import wheel
from northstar_navigation import entry, exhibit, lantern, panes, rings, rotate


white=ramp("Porcelain enamel","313849 545963 808995 c2c5c2 e8e6dc fff6df fffdf9",.37,.18)
stone=ramp("Pier granite","1b2230 293340 404c56 535d62 737c82 949da0 b3c4cb",.84)
b=Joinery("Tower",c)
snow=Joinery("Winter",c)
h=57.51


def base():
    # The captain's walk and its retaining stones stay inside the dry block.
    b.eased((7.984,0,.527),(63.875,31.93,1.054),.452,stone[2])
    for row in range(4):
        for col in range(8):
            x,y=-20+col*8,12-row*8
            b.eased((x,y,1.36),(7.924,7.952,.671),.197,stone[3+(row+col*7)%3],n=1)
    for s in (-1,1):
        b.eased((s*10.34,0,2.38),(6.97,26.91,1.81),.44,white[3])
        for sy in (-1,1):
            for i in (0,1):
                b.bore((s*12.74,sy*(11.62-i*2.37),3.273),
                       (s*12.74,sy*(11.62-i*2.37),3.911),.437,c.iron[2],6)
    for x in [-19.61,35.94]:
        for y in [-11.717,11.71]:
            b.lathe((x,y,1.619),[(0,2.758,stone[2]),(.821,2.612,c.iron[2]),
              (1.02,1.402,c.iron[3]),(3.342,1.398,c.iron[1]),(3.478,2.197,c.red[3]),
              (4.117,2.32,c.red[4]),(4.578,1.65,c.red[5])],16)
    for side in (-1,1):
        x=35.94 if side==1 else -19.61
        path=[Vector((x,(i-6)*1.957,4.818-1.869*sin(i*pi/12))) for i in range(13)]
        b.bend(path,.286,c.oak[4],7)
    for x in (-19.61,35.94):
        snow.eased((x,0,1.89),(7.86,29.858,.566),.759,c.ivory[5])


def ironwork():
    levels=[(1.235,12.23,stone[2]),(4.352,12.23,white[2]),(4.635,12.036,white[4]),
        (24.382,11.78,white[4]),(24.811,12.239,white[2]),(25.794,12.29,c.red[4]),
        (26.131,11.72,c.red[2]),(27.021,11.374,white[3]),(38.58,9.31,white[4]),
        (38.822,9.463,c.red[1]),(39.486,9.345,c.red[4]),(42.101,8.88,c.red[3]),
        (42.363,8.748,c.red[1]),(51.775,7.073,white[5]),
        (52.196,7.687,white[2]),(52.99,8.29,c.red[3]),(55.568,9.831,c.red[2])]
    rings(b,levels,4,pi/4)
    for j in range(4):
        rotate(b,j*pi/2)
        for s in (-1,1):
            b.eased((s*11.694,-11.79,13.62),(1.531,1.284,21.998),.247,white[3],n=2)
            for i in range(8):
                b.bore((s*11.697,-12.389,4.342+2.71*i),(s*11.697,-12.613,4.342+2.71*i),
                     .212,c.iron[3],6)
            for z in (7.17,14.658,21.624):
                b.box(0,-11.937,z,23.378,.537,.343,white[2])
            for z0,z1,r0,r1,ink in [(26,38.723,11.712,9.377,white),(38.443,42.375,9.458,8.744,c.red),
                                     (42.291,51.975,8.753,7.068,white)]:
                b.bore((s*r0,-r0,z0),(s*r1,-r1,z1),.679,ink[4],8,.553)
                for i in range(5):
                    a=(i+.5)/5
                    r=r0+(r1-r0)*a
                    z=z0+(z1-z0)*a
                    b.bore((s*r,-r-.403,z),(s*r,-r-.818,z),.156,ink[2],6)
        if j:
            for x in (-4.887,4.887):
                panes(b,x,-12.124,9.71,5.217,8.135,c.red,j==3,False)
        if j!=2:
            # The windows of the watch stand incline with its sides.
            prev=b.rotation.copy()
            b.origin=prev@Vector((0,-10.939,29.212))
            b.rotation=prev@Matrix.Rotation(-.175,3,"X")
            panes(b,0,0,0,5.982,6.047,c.red,j!=1,False)
            rotate(b,j*pi/2)
        for s in (-1,1):
            b.bore((5.74*s,-8.962,42.611),(-5.389*s,-7.462,51.733),.229,white[2],6)
        # A raised eight-point mariner's compass on each cross-brace.
        z=46.972
        b.bore((0,-7.715,z),(0,-9.019,z),2.664,c.iron[2],20)
        b.hoop((0,-9.066,z),2.537,.144,c.gold[3],-Y,n=24,sides=6)
        for k in range(8):
            a=k*pi/4
            tip=2.36 if k%2==0 else 1.49
            left=(.673*sin(a-.388),-9.129,z+.673*cos(a-.388))
            right=(.673*sin(a+.388),-9.129,z+.673*cos(a+.388))
            t=(tip*sin(a),-9.18,z+tip*cos(a))
            b.panel([left,(0,-9.617,z),t],c.gold[4] if k%2 else white[5])
            b.panel([t,(0,-9.617,z),right],c.gold[2] if k%2 else white[2])
        b.bore((0,-9.21,z),(0,-9.666,z),.339,c.red[4],9)
    rotate(b)
    entry(b,-12.619,True)
    for s in (-1,1):
        b.bend([Vector((s*3.179,12.862,18.11)),Vector((s*3.179,12.863,25.53)),
               Vector((s*3.179,8.617,53.01)),Vector((s*3.179,8.617,56.647))],.222,c.red[3])
    for i in range(14):
        z=19.554+i*2.652
        y=12.862-min(27.48,max(0,z-25.53))*.15436
        b.bore((-3.179,y,z),(3.179,y,z),.168,c.red[4],7)


def signal():
    # Separated bell mouths, common manifold and an exposed valve wheel.
    b.eased((23.692,1.871,2.688),(19.528,20.093,2.137),.789,c.iron[2])
    b.eased((23.692,1.871,10.557),(18.816,19.361,13.787),.983,c.red[3])
    b.front((23.691,-7.862,10.413),(15.856,1.069,11.97),.797,c.red[1])
    for i in range(8):
        b.eased((23.689,-8.62,5.919+i*1.326),(13.941,.716,.914),.234,c.red[4],n=2)
    for i in range(4):
        z=5.367+i*3.42
        b.box(33.22,1.886,z,.487,18.281,.36,c.red[2])
    b.eased((23.694,1.871,17.275),(20.86,20.866,1.361),.669,white[5])
    b.eased((23.696,1.871,18.175),(20.274,20.493,.829),.636,c.red[3])
    snow.eased((23.694,1.871,18.917),(19.929,20.281,1.027),.914,c.ivory[5])
    b.bore((23.717,7.42,18.079),(23.717,7.42,28.637),1.544,c.iron[2],12)
    b.bore((18.965,7.42,26.292),(28.469,7.42,26.292),1.671,c.iron[3],12)
    for s in (-1,1):
        x=23.717+s*4.752
        b.lathe((x,8.76,26.292),[(0,2.68,c.iron[3]),(.725,3.201,c.iron[2]),(2.189,3.202,c.red[4]),
            (3.418,2.45,c.red[3]),(7.136,1.958,c.red[2]),(11.164,2.642,c.red[4]),
            (14.162,3.617,c.red[4]),(16.59,4.588,c.red[3]),(17.181,4.598,white[5]),
            (17.303,4.098,white[4]),(14.391,3.067,c.iron[2]),(10.571,1.943,c.iron[1]),
            (9.118,1.197,c.iron[0])],22,-Y)
        for y in (-2.144,6.414):
            b.bore((x,y,18.365),(x,y,24.319),.644,white[2],7)
            b.eased((x,y,19.377),(4.635,2.664,.591),.147,c.red[4],n=2)
    b.bend([Vector((24.624,7.34,23.192)),Vector((34.978,7.34,23.192)),
            Vector((36.172,7.34,21.411)),Vector((36.172,7.34,11.702)),
            Vector((36.172,4.856,9.981)),Vector((32.922,4.856,9.981))],.726,c.gold[3],8)
    wheel(b,(36.172,7.34,14.467),2.972,9,.377,axle=X,ink=c.iron)
    b.front((19.438,-9.166,9.76),(5.853,1.24,7.272),.538,c.iron[2])
    b.front((19.438,-9.815,9.886),(4.839,.619,6.221),.361,white[3])
    for j in range(3):
        b.box(19.43,-10.185,8.133+j,3.799,.289,.536,c.iron[3])
    b.bore((19.424,-10.093,11.922),(19.424,-10.465,11.922),.783,c.iron[2],12)
    b.bore((19.424,-10.466,11.922),(19.424,-10.658,11.922),.591,c.cool,12)


base()
ironwork()
signal()
lantern(b,snow,h,True)
b.finish()
snow.finish()
export(MODELS/"northstar_furnishings"/"pierhead.glb")
exhibit(scene,source,studio,c,"pierhead",h,True,camera=(69,-161,77),focus=(6.5,0,43),winter=True)
