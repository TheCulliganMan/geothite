"""Duluth stoneware kiln, wheel and a cast-iron hearth."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The kiln room")
c=HousePaint()

from northstar_art import paint, ramp

clay=ramp("Fired brick","331521 60292b 84342d 9b4334 ae5133 bf6538 d3834c e0a05d",.93)
mortar=ramp("Sandstone","322328 4e3634 765148 9b6f5c b88d6f cfa47d e8be85 fcd59b",.84)
ember=paint("Live coal","fa3928",.36,0,1.062)
fire=paint("Firebox","ff7117",.45,0,2.316)
hot=paint("Fire centre","ffe557",.48,0,2.542)


def brickwork(b,x,y,z,width,rows,depth,wood=clay):
    b.box(x,y,z+rows*1.003,width-.26,depth-.25,rows*2.006-.134,mortar[1])
    n=max(2,round(width/4))
    step=width/n
    for k in range(rows):
        for j in range(n+k%2):
            a=max(-width/2,-width*.5+step*(j-.5*(k%2)))
            l=min(width/2,-width*.5+step*(j+1-.5*(k%2)))
            b.eased((x+(l+a)*.5,y,z+1.003+2.006*k),
                    (l-a-.071,depth+.089*cos(j*1.03+k*1.902),1.936),.164,
                    wood[2+(j*5+k*7+j*k)%4],n=1)


def kiln():
    b=Joinery("Kiln",c)
    # The rear wall takes the two high brick drawings. The right front
    # quarter carries the fire door, leaving the potter's wheel independent.
    brickwork(b,0,12.571,0,31.902,15,5.737)
    b.eased((0,12.312,30.428),(31.973,6.817,.911),.238,mortar[4],n=2)
    b.eased((0,12.357,31.048),(31.913,6.929,.359),.137,mortar[5],n=1)
    x=6.815
    b.eased((x,3.679,14.676),(6.662,10.534,29.317),.897,c.iron[1])
    for z in (24.6,28.513):
        b.eased((x,3.651,z),(7.104,10.837,.913),.338,c.iron[3])
        for d in (-1,1):
            b.bore((x+2.132*d,-1.713,z),(x+2.132*d,-1.923,z),.261,c.gold[4],8)
    b.eased((x,3.68,29.376),(7.91,11.499,1.072),.373,c.iron[4])
    b.eased((x,3.68,29.971),(6.472,10.342,.451),.464,c.iron[0])
    # Tapering, banded brick shoulders. Flat fired faces and a pale core.
    for i in range(4):
        w=16.984-i*2.762
        d=20.678-i*2.954
        b.eased((x,9.03-d*.5,17.188+1.783*i),(w,d,2.181),.824,
                [mortar[3],clay[3],clay[4],mortar[3]][i],n=3)
        b.eased((x,9.03-d*.5,18.111+1.783*i),(w+.174,d+.169,.517),.523,
                c.iron[3] if i%2 else mortar[4])
    b.eased((x,-1.132,1.383),(17.979,23.816,2.71),.494,mortar[3])
    b.eased((x,-1.152,2.651),(17.84,23.714,.661),.383,mortar[5])
    brickwork(b,x,.772,2.846,17.199,7,17.726)
    # Reveal, lower jambs and independent voussoirs, set around a real
    # recessed mouth so the ash bed and fire remain visible on an oblique.
    b.front((x,-8.203,8.849),(11.721,.544,11.896),4.428,c.iron[1],6)
    b.box(x,-8.471,6.228,10.728,.327,6.693,c.iron[0])
    for d in (-1,1):
        brickwork(b,x+d*6.996,-9.744,2.788,3.173,3,4.326,mortar)
        b.eased((x+d*6.921,-9.936,9.155),(3.609,4.448,.868),.175,mortar[5],n=2)
    for i in range(11):
        a=(i+.033)*pi/11
        t=(i+.966)*pi/11
        r=8.488+(.462 if i==5 else .012)
        loop=[(x+cos(q)*l,-8.001,9.546+sin(q)*l) for q,l in
              ((a,r),(t,r),(t,5.396),(a,5.396))]
        b.prism(loop,(0,-(4.401 if i==5 else 3.861),0),mortar[4+i%3])
    b.front((x,-11.578,16.217),(2.084,.49,1.856),.386,c.gold[2])
    b.bore((x,-11.728,16.267),(x,-12.674,16.267),.598,c.iron[3],12)
    b.bore((x,-12.675,16.267),(x,-12.773,16.267),.415,c.gold[4],9)
    b.eased((x,-11.675,2.874),(13.471,6.852,.985),.431,c.iron[3])
    flames(b,x,-10.138,3.386,1.064)
    # Drying shelf above the slip pails and wash stand.
    for z in (3.27,12.869,24.123):
        b.eased((-8.711,4.973,z),(13.622,9.469,1.182),.239,c.walnut[3],n=2)
        b.box(-8.711,.286,z+.132,13.489,.332,.489,c.oak[5])
        for u in (-14.001,-3.428):
            b.bore((u,8.32,z-3.351),(u,1.179,z-.07),.359,c.iron[2],6)
    for j,ink in enumerate((c.iris,c.plum,c.teal)):
        jars(b,-12.906+j*4.172,4.12,3.877,5+.36*j,1.959,ink)
    for j,ink in enumerate((c.teal,c.ivory,c.juniper)):
        cup(b,-12.906+j*4.106,4.142,24.716,ink,.91,-1,False)
    b.finish()


def flames(b,x,y,z,s):
    for i in range(7):
        p=Vector((x+(i-3)*1.228*s,y+.638*cos(2.414*i)*s,z))
        bead(b,p,Z*(1.41*s),1.229*s,[c.iron[1],ember],7)
        if 0<i<6:
            h=s*([0,4.812,6.817,8.18,5.219,4.481] if s>1 else [0,3.555,7.137,6.02,7.818,4.019])[i]
            stalk(b,[p+Z*.316*s,p+Z*h*.244+X*.288*s,
                     p+Z*h*.523+X*.551*cos(i),p+Z*h*.82-X*.354*s,p+Z*h+X*.245*s],
                    [1.191*s,1.474*s,1.082*s,.64*s,.059*s],fire,8)
            bead(b,p-Y*1.139*s+Z*.391*s,Z*(h*.625)+X*.335*s,.767*s,[ember,hot],8)
    for j in range(6):
        u=x+(j-2.5)*1.813*s
        b.bore((u,y-2.13*s,z),(u,y-2.744*s,z+2.439*s),.176*s,c.iron[3],7)
    for j in range(2):
        b.bore((x-5.143*s,y-(2.133+j*.407)*s,z+(.734+j*1.149)*s),
               (x+5.143*s,y-(2.133+j*.407)*s,z+(.734+j*1.149)*s),.228*s,c.iron[2],8)


def wheel(label,ink,glazed):
    b=Joinery(label,c)
    b.lathe((0,0,0),[(0,4.961,c.iron[0]),(.569,5.347,c.iron[3]),(.971,5.297,c.iron[4]),
            (1.336,3.434,c.juniper[2]),(6.443,2.921,c.juniper[3]),(7.071,3.781,c.juniper[4]),
            (7.487,3.777,c.gold[4]),(7.678,4.739,c.iron[2]),(8.084,5.936,c.iron[3]),
            (9.193,6.167,c.iron[3]),(9.521,6.008,c.iron[5]),(9.512,5.614,c.iron[4]),
            (8.471,5.38,c.iron[1]),(8.449,4.172,c.iron[1]),(9.429,4.193,c.iron[4]),
            (9.637,4.106,c.oak[4]),(9.641,3.839,c.ash[4]),(9.714,3.713,c.oak[5])],24)
    for d in (-1,1):
        b.bore((d*2.822,-1.231,2.692),(d*3.914,-4.953,.552),.324,c.iron[3],8)
    b.eased((0,-5.16,.452),(8.918,2.39,.713),.255,c.walnut[3])
    for j in range(3):
        b.box(0,-5.8+j*.597,.844,8.283,.189,.116,c.oak[5])
    if glazed:
        for j in range(3):
            b.lathe((0,0,9.704+1.403*j),[(0,1.62,ink[2]),(.389,1.871,ink[3]),
                    (1.913,3.371,ink[4]),(2.46,3.582,ink[4]),(2.599,3.681,ink[6]),
                    (2.629,3.174,c.gold[4]),(.723,1.441,c.ivory[4])],18)
    else:
        b.lathe((0,0,9.704),[(0,2.103,ink[2]),(.477,2.351,ink[4]),(.751,2.062,ink[3]),
                (2.659,3.636,ink[4]),(3.744,3.707,ink[4]),(4.612,3.537,ink[5]),
                (5.621,2.441,ink[4]),(6.743,1.603,ink[4]),(7.939,1.986,ink[4]),
                (8.303,2.263,ink[6]),(8.664,2.146,ink[5]),(8.573,1.726,ink[6]),
                (7.678,1.457,ink[3]),(5.812,1.244,ink[1])],18)
        for j in range(3):
            b.lathe((0,0,12.622+.376*j),[(0,3.728,ink[3]),(.172,3.732,ink[5])],18)
    b.finish()


def stove():
    b=Joinery("stove",c)
    for s in (-1,1):
        for d in (-1,1):
            b.bore((6.381*s,5.422*d,0),(5.613*s,4.471*d,2.622),.683,c.iron[2],8,.96)
    b.eased((0,0,5.861),(14.883,13.401,8.27),.983,c.juniper[2])
    b.front((0,-6.658,5.853),(12.691,.574,6.666),.928,c.juniper[4])
    b.front((0,-6.997,5.433),(10.414,.387,4.774),.686,c.iron[1])
    b.front((0,-7.162,5.472),(8.922,.171,3.696),.441,c.iron[3])
    b.box(0,-7.351,7.965,8.573,.456,.483,c.gold[4])
    for j in range(3):
        x=(j-1)*1.814
        b.bore((x,-7.291,4.43),(x,-7.313,5.691),.183,c.iron[1],8)
    b.eased((0,0,10.024),(15.831,14.986,1.122),.635,c.iron[3])
    b.eased((0,0,10.476),(15.337,14.812,.51),.418,c.iron[1])
    for i in (-1,1):
        b.lathe((3.782*i,-i*.932,10.666),[(0,3.288,c.iron[2]),(.441,3.258,c.iron[3]),
                (.481,2.827,c.iron[4]),(.541,2.622,c.iron[3]),(.598,2.119,c.iron[4]),
                (.631,1.885,c.iron[3])],17)
    b.eased((0,6.738,12.093),(15.402,1.438,4.174),.592,c.juniper[3])
    for i in (-1,1):
        for j in (0,1):
            b.knob((i*(3.822+j*1.992),6.131,12.559),.701,c.gold)
    b.front((0,5.974,12.567),(4.573,.237,1.607),.452,c.ivory[5])
    b.box(0,5.813,12.563,2.997,.088,.441,c.iron[3])
    b.finish()


def firebox():
    b=Joinery("flame",c)
    b.eased((0,0,.732),(15.794,15.513,1.46),.511,mortar[2])
    b.eased((0,0,1.417),(15.733,15.479,.629),.481,mortar[4])
    b.eased((0,2.411,7.116),(14.619,10.175,11.426),.882,c.iron[1])
    b.front((0,-2.682,6.262),(12.19,.511,9.105),2.616,c.iron[0])
    for s in (-1,1):
        b.eased((6.094*s,-3.622,6.723),(2.662,4.639,10.231),.439,c.iron[3])
        b.box(6.093*s,-5.946,6.631,1.322,.228,9.816,c.iron[4])
        for j in range(3):
            b.bore((6.093*s,-6.01,3.566+j*3.364),(6.093*s,-6.378,3.566+j*3.364),
                   .385,c.gold[4],9)
    b.eased((0,-.095,12.204),(15.701,14.746,1.674),.637,c.iron[3])
    b.eased((0,-.095,11.704),(15.873,14.842,.344),.173,c.gold[3])
    b.front((0,-7.48,12.114),(4.804,.312,1.361),.339,c.gold[4])
    b.front((0,-7.661,12.114),(4.381,.156,1.043),.275,c.iron[1])
    for i in range(3):
        b.box((i-1)*1.194,-7.788,12.113,.721,.143,.273,c.gold[5])
    for x in (-4.118,4.118):
        b.lathe((x,-2.451,13.001),[(0,2.566,c.iron[2]),(.223,2.552,c.iron[3]),
                (.267,2.114,c.iron[4]),(.286,1.957,c.iron[2]),(.299,1.413,c.iron[3])],16)
    b.lathe((0,4.378,12.91),[(0,2.441,c.iron[2]),(.824,2.287,c.iron[3]),
             (1.314,1.814,c.iron[4]),(7.473,1.757,c.iron[2]),(7.654,1.956,c.gold[4]),
             (8.027,1.933,c.iron[3]),(8.099,1.618,c.iron[5])],14)
    b.bend([(0,4.378,20.551),(0,4.378,21.72),(0,4.62,22.82),
            (0,5.244,23.62),(0,6.274,24.122),(0,7.966,24.122)],1.728,c.iron[2],14)
    flames(b,0,-4.105,1.762,.936)
    b.finish()
    b=Joinery("bricks",c)
    brickwork(b,0,3.133,0,15.971,15,9.448)
    b.eased((0,3.139,30.454),(15.994,9.536,.96),.233,mortar[4],n=2)
    b.eased((0,3.139,31.05),(15.983,9.622,.42),.154,mortar[5],n=1)
    b.eased((0,0,.69),(15.972,15.821,1.382),.324,mortar[4],n=2)
    b.finish()


kiln()
wheel("Throwing",clay,False)
wheel("Finishing",c.teal,True)
stove()
firebox()
export(MODELS/"northstar_furnishings"/"kiln.glb")
items=[("Kiln",-16,0,0),("Throwing",-24.565,-8.283,0),("pitcher",-24.711,4.734,13.473),
       ("bricks",8,8,0),("bricks",24,8,0),("stove",8,-8,0),("flame",24,-8,0),
       ("kettle",11.782,-8.932,11.308,pi),("Finishing",-33,-18.35,0)]
room_studio(scene,source,studio,c,"kiln",items,camera=(21,-112,62),
            focus=(-3.23,-3.12,12.384),lens=48,wall=41,back=17.73,depth=68,
            references={"stoneware":["pitcher","kettle"]},width=1440,height=898)
