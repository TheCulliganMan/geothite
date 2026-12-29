"""Grand Marais shore power, telemetry, keeper switches and voltmeters."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Shore circuit")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen
from northstar_marine import dial, wheel, lever, light, vent


def enamel(b,w,d,h,top,ink,x=0,y=0):
    b.eased((x,y,.631),(w-.618,d-.483,1.262),.968,c.iron[2])
    b.eased((x,y,1.228),(w-.26,d-.261,.758),.826,c.iron[4])
    b.eased((x,y,.517*h+.346),(w-.698,d-.735,h-1.433),1.221,ink[3])
    b.eased((x,y,h-.711),(w,d,1.35),.985,top[5])
    b.eased((x,y,h-1.076),(w+.021,d+.026,.289),.961,ink[1])
    for s in (-1,1):
        xx=x+s*(w*.5-1.219)
        b.front((xx,y-d/2+.384,h/2),(1.262,.781,h-3.06),.43,ink[4])
        for z in (2.109,h-2.214):
            b.bore((xx,y-d/2,z),(xx,y-d/2-.262,z),.274,c.iron[5],8)


def tracery(b,x,y,z,w,h):
    b.front((x,y,z),(w,.768,h),.684,c.iron[1])
    b.front((x,y-.378,z),(w-1.196,.23,h-1.093),.518,c.teal[1])
    y-=.516
    for j in range(5):
        b.box(x,y,z+(j-2)*h*.149,w-1.72,.088,.068,c.teal[3])
    for i in range(7):
        b.box(x+(i-3)*w*.12,y,z,.071,.091,h-1.64,c.teal[3])
    points=[(x+u*w,y-.167,z+v*h) for u,v in (
        (-.363,-.124),(-.308,-.125),(-.234,.028),(-.14,-.073),
        (-.058,.287),(.031,-.261),(.086,.069),(.146,-.121),
        (.236,.139),(.313,-.046),(.363,-.032))]
    b.bend(points,.107,c.teal[7],6)


def cable(b,x,y,h,dir):
    b.bend([(x,y,h),(x+dir*.416,y,h+.821),(x+dir*1.013,y+.219,h+1.46),
            (x+dir*1.526,y+1.117,h+1.61),(x+dir*1.674,y+2.215,h+1.448),
            (x+dir*1.641,y+3.163,h+.988),(x+dir*1.484,y+3.969,h-1.73)],
           .316,c.iron[1],9)
    b.lathe((x,y,h-.38),[(0,.713,c.iron[1]),(.451,.713,c.gold[3]),(.745,.509,c.gold[5])],8)


def gauge():
    b=Joinery("HarborMeter",c)
    enamel(b,29.47,23.866,7.499,c.ivory,c.teal,y=2)
    for s in (-1,1):
        vent(b,s*9.16,-9.687,3.992,6.54,3)
        b.bend([(s*12.83,-10.03,3.87),(s*12.83,-11.094,2.918),
            (s*12.57,-12.046,3.342),(s*11.963,-12.767,4.618),
            (s*10.341,-12.702,4.773),(s*9.617,-12.384,4.371),
            (s*9.021,-11.048,3.957)],.272,c.iron[1],8)
    b.front((0,-9.838,3.87),(9.164,.653,3.42),.471,c.iron[2])
    for i in (-1,0,1):lever(b,(i*2.63,-10.212,3.535),(0,-2.41,.935),c.red if i==0 else c.ivory)
    b.front((0,6.72,12.52),(25.419,9.132,10.847),2.044,c.iron[1],5)
    b.front((0,4.742,12.52),(24.217,8.72,10.298),1.865,c.ivory[5],5)
    b.front((0,.485,12.52),(23.383,.453,9.332),1.303,c.teal[3])
    dial(b,(0,.119,12.65),4.23,2.146,c.iron)
    for i in (-1,1):
        dial(b,(i*7.814,.086,13.619),2.958,.972 if i==1 else 1.782,c.iron)
        light(b,(i*7.813,.046,9.596))
        b.bend([(i*9.281,-5.72,7.331),(i*9.281,-5.72,8.222),(i*8.964,-6.085,8.642),
                (i*8.964,-7.556,8.62),(i*9.281,-7.966,8.214),(i*9.281,-7.966,7.376)],
               .282,c.iron[3])
    b.eased((0,-5.727,7.741),(13.254,5.574,.517),.552,c.iron[2])
    for i in range(4):
        x=i*3.112-4.668
        b.lathe((x,-5.711,7.927),[(0,1.283,c.iron[1]),(.424,1.2,c.iron[4]),
            (1.458,.963,c.red[4] if not i else c.iron[3]),(1.636,.871,c.iron[5])],16)
        b.box(x,-5.763,9.595,.216,1.357,.143,c.ivory[5],(i-1.1)*.514)
    b.finish()


def feed():
    b=Joinery("Feed",c)
    bench(b,30.882,26.344,7.69,wood=c.teal,count=2)
    for s in (-1,1):
        b.front((s*6.67,5.753,12.106),(12.986,10.312,9.913),.997,c.iron[4])
        b.front((s*6.67,4.933,12.106),(12.464,9.812,9.467),.982,c.ivory[5])
        b.front((s*6.67,.117,12.106),(11.978,.771,8.554),.672,c.teal[2])
    tracery(b,6.688,-.374,12.317,11.344,7.415)
    b.front((-6.679,-.369,12.099),(10.854,.785,7.453),.572,c.iron[2])
    for i in range(3):
        x=-9.98+i*3.279
        light(b,(x,-.763,14.244),s=.865)
        lever(b,(x,-.768,10.646),(.15,-2.346,1.055 if i else -.865),c.red if i==0 else c.sun)
        cable(b,x,3,16.704,1)
    b.eased((4.099,-6.342,7.939),(17.322,6.734,.586),.482,c.iron[1])
    for row in range(3):
        for i in range(9):
            x=i*1.721-2.872+(row-1)*.337
            b.eased((x,-8.103+row*1.83,8.435),(1.453,1.53,.496),.218,
                    c.red[4] if i==8 else c.ivory[5 if row%2 else 4],n=2)
    p=(-9.469,-6.441,7.676)
    b.lathe(p,[(0,3.179,c.iron[1]),(.446,3.179,c.iron[3]),(.638,2.846,c.iron[6]),
               (.718,2.384,c.iron[1]),(.855,2.21,c.red[3]),(1.999,2.291,c.red[4]),
               (2.227,2.139,c.red[5]),(2.571,1.916,c.red[4])],20)
    b.box(-9.262,-6.442,10.252,.459,3.627,.253,c.ivory[6],-.661)
    b.finish()


def station(gear):
    b=Joinery("Breaker" if gear else "Voltage",c)
    enamel(b,14.911,24.495,15.47,c.ivory,c.teal if gear else c.iron,y=2.04)
    face=-10.106
    b.front((0,face,9.938),(11.126,.938,9.087),.82,c.iron[1])
    if gear:
        wheel(b,(0,face-.482,9.948),3.828,16)
    else:
        dial(b,(0,face-.48,9.954),4.248,1.269,c.iron)
    for i in (-1,0,1):
        x=i*3.487
        b.front((x,face,3.477),(3.214,.64,2.737),.466,c.ivory[4])
        if gear:lever(b,(x,face-.343,3.521),(.184,-2.537,1.),c.red if not i else c.iron)
        else:light(b,(x,face-.333,3.485),s=.877)
    b.eased((0,3.838,15.591),(11.788,14.433,.438),.733,c.iron[3])
    for i in range(8):
        b.eased((0,8.955-i*1.562,15.816),(8.601,.777,.327),.319,c.iron[1],n=2)
    for x in (-4.8,4.8):
        b.bend([(x,-5.686,15.302),(x,-5.613,16.695),(x,-4.736,17.351),
                (x,.594,17.351),(x,1.478,16.89),(x,1.582,15.301)],.353,c.iron[4])
    b.finish()


def panel():
    # A 16px rear panel centered on the actual readable sign.
    b=Joinery("Readout",c)
    b.front((0,.966,0),(15.242,1.79,15.831),.983,c.iron[2])
    b.front((0,.125,0),(14.6,.816,15.081),.914,c.ivory[5])
    b.front((0,-.288,0),(13.217,.429,13.814),.698,c.teal[3])
    dial(b,(0,-.513,1.956),4.413,1.329,c.iron)
    b.front((0,-.531,-4.497),(11.285,.536,3.364),.457,c.iron[2])
    for i in (-1,0,1):light(b,(i*3.482,-.813,-4.539),s=.998)
    b.finish()
    b=Joinery("Clockwork",c)
    b.front((0,.779,0),(15.359,1.743,15.458),1.329,c.walnut[2])
    b.front((0,-.179,0),(14.671,.648,14.753),1.263,c.gold[4])
    b.front((0,-.511,0),(13.716,.526,13.877),1.053,c.juniper[1])
    wheel(b,(-1.28,-.816,-1.086),4.838,24,pi/12)
    wheel(b,(3.51,-.808,4.068),2.298,12,pi/8)
    for x in (-5.968,5.968):
        for z in (-6.015,6.015):
            b.bore((x,-.777,z),(x,-1.05,z),.342,c.gold[5],8)
    b.finish()


gauge()
feed()
station(True)
station(False)
panel()
export(MODELS/"northstar_furnishings"/"binnacle.glb")
room_studio(scene,source,studio,c,"binnacle",[
    ("Feed",-4,6,0),("Voltage",-27.669,2,0),("HarborMeter",28.31,2,0),
    ("Readout",-18.48,20.4,26.5),("Clockwork",5,20.4,26.5),("Breaker",-43.991,4,0)],
    camera=(-16,-134,69),focus=(-5,3,13.089),lens=48,wall=56,
    depth=52,back=23,width=1420,height=807,samples=15)
