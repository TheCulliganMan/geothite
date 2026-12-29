"""Modular general-store cabinets with low islands, linen back panels and ticket rails."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The merchant's shelves")
c=HousePaint()


def wood(b,x,y,z,w,d,h,tone,axis=0):
    b.box(x,y,z,w,d,h,tone[3])
    for j in [-1,1]:
        if axis==0:
            b.box(x,y-.5*d-.018,z+h*.314*j,w-.284,.048,.098,tone[4 if j>0 else 2])
        else:
            b.box(x+j*.323*w,y-.5*d-.018,z,.096,.048,h-.178,tone[4 if j>0 else 2])


def ticket(b,x,y,z,ink):
    b.front((x,y,z),(4.079,.384,1.612),.201,c.gold[4])
    b.front((x,y-.201,z),(3.591,.192,1.236),.166,c.paper[4])
    b.front((x-1.12,y-.324,z),(.624,.073,.696),.167,ink[4])
    for i in range(2):
        b.box(x+.46-i*.16,y-.303,z+.206-i*.419,1.846-i*.332,.073,.167,c.walnut[2])


def block(name,h,ink,back=False):
    b=Joinery(name,c)
    o,w,g=c.oak,c.walnut,c.gold
    b.box(0,0,.376,15.379,12.73,.746,w[1])
    b.eased((0,0,.974),(15.967,13.55,.641),.238,w[3],n=2)
    b.box(0,0,h*.512,15.681,13.118,h-1.117,w[2])
    for u in (-1,1):
        b.box(u*7.836,0,h*.513,.152,12.743,h-1.94,ink[2])
        b.box(u*7.854,0,h*.519,.197,10.871,h-2.984,ink[3])
    for z in [1.358,h-1.031]:
        wood(b,0,-6.486,z,15.927,.432,.52,o)
        b.bore((-7.952,6.483,z),(7.952,6.483,z),.17,g[3],7)
    for i in range(-2,3):
        wood(b,i*2.959,6.518,h*.515,2.741,.232,h-1.81,w,1)
    b.eased((0,0,h-.503),(15.985,14.287,1.006),.184,o[4])
    for y in (-3.721,0,3.721):
        b.box(0,y,h+.009,15.723,.058,.038,o[2])
    for s in [-1,1]:
        b.bore((-7.966,s*7.156,h-.779),(7.966,s*7.156,h-.779),.143,g[3],8)
    if h>6:
        for k in (-1,1):
            b.drawer(k*3.594,-6.731,h*.491,6.982,h-3.215,ink)
        for x in [-7.542,0,7.542]:
            wood(b,x,-6.651,h*.5,.499 if x else .31,.475,h-2.932,w,1)
        ticket(b,0,-7.103,h-.554,ink)
    else:
        b.front((0,-6.721,h*.489),(15.349,.54,h-1.747),.336,ink[3])
        b.box(0,-6.987,h*.494,14.868,.119,.849,ink[2])
        for s in (-1,1):
            b.box(s*4.823,-7.083,h*.51,4.3,.123,.266,ink[5])
            b.knob((s*7.083,-7.061,h*.51),.187,g)
        ticket(b,0,-7.099,h*.526,ink)
    if back:
        b.box(0,6.237,14.624,15.592,.958,13.746,w[2])
        for i in range(-3,4):
            wood(b,i*2.203,5.753,14.572,2.116,.345,13.673,ink,1)
        for s in [-1,1]:
            b.box(s*7.456,2.446,14.361,1.083,8.815,13.046,w[3])
            wood(b,s*7.44,-2.422,14.217,1.114,.971,12.771,o,1)
            b.eased((s*7.396,-2.432,8.514),(1.182,1.537,1.497),.268,g[3])
            b.eased((s*7.396,-2.432,19.842),(1.182,1.571,1.632),.271,g[4])
            b.bend([(s*7.374,-2.536,16.956),(s*7.374,-3.115,18.612),
                    (s*7.374,-5.284,20.436)],.334,w[3],6)
        b.eased((0,.523,20.737),(15.981,12.983,1.236),.216,w[3])
        b.box(0,-5.922,20.456,15.881,.511,.392,g[4])
        b.eased((0,.361,21.289),(15.984,13.687,.64),.243,o[4])
        b.eased((0,-3.908,20.059),(11.734,1.484,.189),.144,c.cream)
        for i in range(-4,5):
            x=1.741*i
            p=ink[4] if i%2 else c.wool[4]
            b.box(x,-6.441,20.136,1.736,.139,1.583,p)
            b.front((x,-6.482,19.482),(1.729,.216,1.617),.783,p)
    b.finish()


block("Backroom",7.965,c.juniper,True)
block("Sundown",7.965,c.red,True)
block("Dresser",7.645,c.juniper)
block("Commode",7.645,c.sky)
block("Table",4.328,c.red)
block("Bin",4.328,c.juniper)
export(MODELS/"northstar_furnishings"/"shopfloor.glb")
pieces=[]
for x,name,a,b in [(-24,"storeLetters","Backroom","Dresser"),(-8,"storeFlasks","Backroom","Commode"),
                   (8,"storeChest","Sundown","Dresser"),(24,"storeRolls","Sundown","Commode")]:
    pieces.extend([(a,x,13,0),(name,x,11.443,7.99,0,.898),(b,x,-12,0)])
for i,(name,a,n) in enumerate([("storePack","Bin","storeLetters"),("storeLantern","Bin","storeChest"),
                                ("storePreserves","Table","storeHarvest"),("storeBread","Table","storeFlowers")]):
    x=(i-1.5)*16
    pieces.extend([(name,x,-12,7.677,0,.921),(a,x,-28,0),(n,x,-28,4.36,0,.748)])
room_studio(scene,source,studio,c,"shopfloor",pieces,camera=(21,-118,75),focus=(0,-6,7.865),
            depth=88,back=25,lens=47,references={
                "drygoods":["storePack","storeFlasks","storeLetters","storeRolls","storeChest","storeLantern"],
                "provisions":["storeHarvest","storeBread","storePreserves","storeFlowers"]})
