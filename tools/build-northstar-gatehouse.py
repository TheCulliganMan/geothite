"""North woods timber gate frames, local title courses and bronze lamps."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Gatehouse transoms")
c=HousePaint()

from northstar_gates import case, compass, miniature


def column(b,x):
    b.eased((x,.724,11.117),(15.86,12.889,22.179),.641,c.walnut[2])
    for z,h,w,d,ink in [
        (1.013,1.997,15.996,14.691,c.walnut[3]),(2.283,.712,15.985,14.346,c.gold[3]),
        (3.138,1.023,15.947,13.825,c.ash[4]),(18.869,1.183,15.826,13.476,c.walnut[4]),
        (20.411,2.144,15.989,14.511,c.walnut[3]),(21.784,.625,15.993,14.687,c.gold[4])]:
        b.eased((x,0,z),(w,d,h),.677,ink)
    b.front((x,-5.518,11.096),(13.216,1.084,14.64),.866,c.walnut[4])
    b.front((x,-6.024,11.096),(11.92,.633,13.728),.741,c.juniper[2])
    b.front((x,-6.445,11.096),(10.582,.632,12.341),.637,c.juniper[3])
    for s in (-1,1):
        b.box(x+s*4.514,-6.738,11.081,.421,.218,10.676,c.gold[4])
    for j in range(3):
        y=9.512+j*2.127
        w=4.137-j*.669
        b.relief([(x-w,y-1.701),(x+w,y-1.701),(x,y+2.116)],
                 -6.815-j*.267,.294,c.oak[5+j%2])
    b.box(x,-6.901,7.367,.781,.577,1.693,c.gold[4])


def sign():
    b=Joinery("Transom",c)
    for side in (-1,1):
        column(b,side*40)
    b.front((0,1.177,30.624),(95.961,12.602,16.462),.813,c.walnut[2])
    # Surface at y=-5.124. All six native title squares meet on a single plane.
    for z in (22.27,39.022):
        b.eased((0,.355,z),(95.923,13.153,.675),.707,c.gold[4])
    b.eased((0,.193,39.718),(95.976,14.25,1.187),.873,c.walnut[3])
    b.eased((0,.193,40.415),(95.995,14.871,.68),.956,c.ash[4])
    for side in (-1,1):
        x=side*46.912
        b.front((x,-5.187,30.617),(1.981,1.742,16.456),.367,c.walnut[4])
        for z in (23.351,37.795):
            b.bore((x,-5.63,z),(x,-6.412,z),.389,c.gold[4],9)
    b.finish()


def roof():
    b=Joinery("SideRoof",c)
    # Rear casing meets the pilasters. Shelves are lower than the cornice.
    b.eased((0,13.841,20.14),(31.973,4.289,40.161),.369,c.walnut[2])
    for i in range(6):
        b.front(((i-2.5)*5.3,11.708,20.13),(5.189,.824,40.015),.268,c.ash[3+i%2])
    for side in (-1,1):
        x=14.614*side
        b.eased((x,10.986,20.124),(2.722,7.148,40.133),.577,c.walnut[4])
        for z in (2.22,30.642,38.576):
            b.eased((x,10.97,z),(2.753,7.693,.823),.655,c.gold[3])
    b.eased((0,10.27,39.562),(31.944,11.239,1.718),.824,c.walnut[3])
    b.eased((0,10.181,40.415),(31.996,11.627,.68),.896,c.ash[4])
    b.finish()


def lantern():
    b=Joinery("TrailLamp",c)
    b.bend([(0,11.225,36.784),(0,6.577,36.98),(0,4.972,36.764),(0,4.223,36.042),
            (0,4.224,35.005)],.374,c.iron[1])
    b.hoop((0,4.189,35.177),.923,.186,c.gold[4],Y,n=12)
    b.lathe((0,4.184,27.675),[(0,.746,c.iron[1]),(.365,1.284,c.iron[2]),
            (.776,2.246,c.iron[2]),(1.163,2.298,c.gold[3]),(1.482,1.984,c.walnut[2]),
            (4.697,2.442,c.cream),(5.277,2.463,c.cream),(5.621,3.026,c.gold[3]),
            (6.026,2.938,c.juniper[2]),(6.467,1.989,c.juniper[3]),(7.013,.644,c.juniper[2]),
            (7.381,.579,c.gold[3])],8)
    for i in range(8):
        a=ray(tau*i/8)
        p=Vector((0,4.184,27.675))
        b.bore(p+a*1.891+Z*1.024,p+a*2.584+Z*5.569,.161,c.iron[3],6)
    b.finish()


def endblock(label,side):
    b=Joinery(label,c)
    for z,w,d,h,r,ink in (
        (.564,29.401,28.985,1.128,1.917,c.walnut[1]),
        (1.333,30.288,29.865,.815,1.827,c.gold[3]),
        (2.774,29.762,29.246,2.461,1.962,c.walnut[3]),
        (3.921,30.82,30.28,.648,1.769,c.walnut[2]),
        (4.337,31.831,31.204,.451,1.317,c.gold[4]),
        (4.571,31.364,30.74,.531,1.317,c.ash[4]),
        (4.839,30.372,29.61,.26,1.283,c.walnut[2]),
        (5.004,29.903,29.073,.218,1.224,c.walnut[4])):
        b.eased((0,0,z),(w,d,h),r,ink)
    for i in range(7):
        x=(i-3)*4.18
        b.eased((x,0,5.138),(4.117,28.496,.249),.366,c.ash[4-(i%3==0)])
    for i in (-1,1):
        for j in (-1,1):
            x=13.608*i
            y=13.131*j
            b.eased((x,y,5.297),(2.241,2.083,.437),.447,c.walnut[2])
            b.bore((x,y,5.492),(x,y,5.734),.716,c.gold[4],9)
            b.box(x,y,5.757,.911,.143,.071,c.gold[2],i*j*.787)
        b.eased((11.728*i,0,5.381),(.431,24.847,.237),.196,c.gold[4])
        b.eased((0,12.198*i,5.381),(23.934,.411,.241),.181,c.gold[4])
    b.lathe((0,0,5.246),[(0,9.719,c.walnut[3]),(.346,9.682,c.gold[3]),
            (.658,9.448,c.gold[4]),(.727,8.84,c.gold[5]),(.838,8.56,c.juniper[2])],40)
    for j in range(3):
        points=[(side*(-5.633+.565*u),-3.175+1.976*j+.741*sin(u*.477+j*.394),6.249) for u in range(21)]
        b.bend(points,.393,c.gold[4+j%2],7)
    b.bore((2.168*side,4.092,6.071),(2.168*side,4.092,6.681),1.925,c.gold[5],18)
    for j in range(3):
        b.eased((-2.979*side,2.353+j*1.364,6.356),(4.131-j*1.537,.531,.499),.26,c.ivory[5])
    b.finish()


endblock("WestSeal",-1)
endblock("EastSeal",1)
sign()
roof()
lantern()

export(MODELS/"northstar_furnishings"/"gatehouse.glb")

from northstar_gates import title
title(source,studio,c,"MnItascaGatehouse",(0,0,0))
parts=[("Transom",0,0,0),("riverView4x0",0,0,0,0,(1,1,.718))]
for i in range(4):
    parts.append(("North",16*i-24,0,0,0,(1,1,.718)))
for s,label in ((-1,"West"),(1,"East")):
    parts.append(("North"+label,s*24,0,0,0,(1,1,.718)))
    parts.append(("SideRoof",s*64,-8,0))
    parts.append(("TrailLamp",s*64,-8,0))
room_studio(scene,source,studio,c,"gatehouse",parts,
            camera=(10,-177,97),focus=(0,-2,20.18),lens=40,back=9,wall=72,depth=86,
            width=1664,height=741,samples=17,
            references={"casements":["North","NorthWest","NorthEast"],"riverviews":["riverView4x0"]})
