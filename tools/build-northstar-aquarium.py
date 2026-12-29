"""River survey tanks with cast corner shoes, working returns and a glazed light rail."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northstar | Pilot hatchery")
c=HousePaint()


def rim(b,w,d,z,h,ink,r=1.16):
    for s in (-1,1):
        b.eased((0,s*(d*.5-1.24),z),(w-.97,1.44,h),r,ink,n=4)
        b.eased((s*(w*.5-1.24),0,z),(1.44,d-2.79,h-.035),r,ink,n=4)


def powerhead(b,x,y):
    # The return bends over the rim above the intake.
    b.front((x,y,18.26),(7.38,4.48,2.68),.61,c.iron[2])
    b.eased((x,y,19.54),(7.68,4.88,1.2),1.03,c.teal[3])
    b.eased((x,y,20.21),(7.25,4.58,.38),.8,c.ivory[5])
    b.eased((x,y,20.41),(4.66,3.49,.18),.74,c.iron[1])
    for k in range(7):
        b.eased((x-1.91+k*.633,y,20.493),(.33,3.2,.25),.14,c.teal[5],n=2)
    for k in (-1,1):
        b.lathe((x+2.81*k,y,20.31),[(0,.44,c.gold[2]),(.26,.4,c.gold[4]),(.33,.26,c.gold[5])],8)
    for i in range(3):
        b.bore((x-2.42+i*.96,y-2.2,18.32),(x-2.42+i*.96,y-2.33,18.32),.23,
               c.cool if i!=2 else c.lit,9)
    # S-bend in the outflow below the water line.
    path=[(x+1.36,y-.8,17.68),(x+1.36,y-2.8,17.68),(x+1.36,y-3.65,17.43),
          (x+1.36,y-4.05,16.65),(x+1.36,y-4.05,13.2),(x+1.36,y-4.36,12.78),
          (x+1.36,y-5.42,12.78)]
    b.bend(path,.49,c.teal[5],10)
    b.bore((x+1.36,y-5,12.78),(x+1.36,y-5.66,12.78),.739,c.iron[3],12)
    b.hoop((x+1.36,y-5.69,12.78),.597,.114,c.gold[3],Y,n=14)
    # Ribbed intake and its captive basket.
    b.bore((x-1.75,y-1,9.7),(x-1.75,y-1,17.6),.637,c.iron[5],12)
    b.lathe((x-1.75,y-1,6.21),[(0,.8,c.iron[3]),(.3,1.26,c.teal[3]),(3.23,1.26,c.iron[1]),
                               (3.56,1.365,c.teal[4]),(4,.72,c.teal[3])],14)
    for j in range(7):
        b.bore((x-1.75,y-1,6.8+j*.37),(x-1.75,y-1,6.966+j*.37),1.29,c.teal[3],12)


def casting(b,x,y,z):
    for i,(h,r,ink) in enumerate([(0,.62,c.iron[3]),(.28,.56,c.gold[3]),(.59,.39,c.gold[5])]):
        b.bore((x,y,z+h),(x,y,z+h+.31),r,ink,10)
    b.box(x,y,z+.89,.64,.14,.05,c.iron[0],.9)


def case(b,w,d):
    b.eased((0,0,.802),(w-2.22,d-2.227,1.604),2.72,c.iron[1])
    b.eased((0,0,2.595),(w-.81,d-.81,2.562),2.48,c.teal[2])
    b.eased((0,0,2.37),(w-.35,d-.35,.55),2.38,c.teal[5])
    b.eased((0,0,4.06),(w-.24,d-.24,1.31),1.785,c.ivory[4])
    b.eased((0,0,4.62),(w-.672,d-.672,.31),1.52,c.iron[3])
    rim(b,w,d,5.029,.725,c.teal[3])
    rim(b,w,d,5.4,.241,c.gold[4])
    rim(b,w,d,16.919,.46,c.teal[2])
    rim(b,w,d,17.495,.81,c.ivory[5])
    rim(b,w,d,17.912,.234,c.teal[5])
    for s in (-1,1):
        y=s*(d*.5-1.22)
        for sign in (-1,1):
            x=sign*(w*.5-1.22)
            b.lathe((x,y,4.98),[(0,.918,c.iron[1]),(1.14,.927,c.teal[4]),(1.37,.641,c.gold[4]),
                                    (2.2,.41,c.ivory[5]),(10.971,.41,c.iron[5]),(11.6,.714,c.ivory[4]),
                                    (11.9,.92,c.gold[4]),(12.5,.92,c.teal[3])],12)
            casting(b,x,y,17.89)
            for a in (0,1,2):
                step=2.36+.72*a
                b.eased((x-sign*step,y,17.997),(.42,1.68,.33),.13,c.gold[4])
        # Thin central glazing splice and the water-level scale.
        if w==96:
            b.bore((0,y,5),(0,y,17.21),.285,c.iron[5],10)
            casting(b,0,y,17.89)
        x=w/2-3.34
        b.front((x,y+s*.32,11.2),(1.86,.29,11.67),.357,c.teal[1])
        for j in range(17):
            width=1.31 if not j%4 else .62
            b.box(x+.84-width*.5,y+s*.479,6.265+.61*j,width,.07,.19,c.cream if j==15 else c.ivory[4])
        for k in (-1,1):
            x=k*(w/2-7.3)
            b.front((x,y+s*.52,2.81),(7.26,.688,2.95),.54,c.teal[3])
            for i in range(6):
                b.front((x-2.61+i*1.056,y+s*.884,2.917),(.56,.15,1.84),.22,c.iron[1],n=2)
    y= d/2-3.25
    for x in (-w/2+10.,w/2-11.28):
        powerhead(b,x,y)
    beam=w-27
    for h,r,ink in [(18.24,.865,c.iron[2]),(18.42,.72,c.teal[4])]:
        b.bore((-beam/2,y,h),(beam/2,y,h),r,ink,12)
    b.front((0,y-.667,18.19),(beam,.557,.857),.245,c.cool)
    for sign in (-1,1):
        x=sign*(beam*.5-2.7)
        b.lathe((x,y,18.23),[(-.73,.863,c.gold[1]),(-.62,1.093,c.gold[3]),
                (.62,1.093,c.gold[4]),(.73,.863,c.gold[2])],16,X)
    b.front((0,-d/2+.77,2.93),(15.87,1.03,3.725),1.09,c.iron[1])
    b.front((0,-d/2+.256,2.93),(15.02,.216,3.136),.92,c.gold[3])
    b.front((0,-d/2+.105,2.93),(14.346,.09,2.48),.83,c.teal[2])
    for s in (-1,1):
        b.bore((5.97*s,-d/2+.17,2.96),(5.97*s,-d/2+.01,2.96),.455,c.gold[5],10)
    for h in (2.46,3.46):
        b.bend([(i*.18,-d/2+.02,h+.28*sin(i*pi/12)) for i in range(-24,25)],
               .158,c.cool,5)


for w,d,label in [(96,64,"Brood"),(64,32,"Nursery")]:
    b=Joinery(label,c)
    case(b,w,d)
    b.finish()

export(MODELS/"northstar_furnishings"/"aquarium.glb")

from northstar_aquarium import tank
tank(source,studio,c,96,64)
room_studio(scene,source,studio,c,"aquarium",[("Brood",0,0,0),("Pool",0,0,0)],
            camera=(18,-121,105),focus=(0,-2,9),lens=43,depth=111,back=38,width=1540,height=986,
            samples=20,references={"riverbed":["Pool"]})
