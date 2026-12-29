"""Duluth • canal winch room and the interlocked shore signal box."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Channel machinery • Duluth")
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

from northstar_marine import dial, light, vent, wheel
from northstar_shipyard import cable, life_ring

m.enamel=milk
m.paint=m.red
blue=m.blue
oxide=m.red
stripe=c.sun
brass=c.gold
iron=m.zinc


def base():
    b=Joinery("Bank",c)
    cap=Joinery("BankSnow",c)
    b.eased((16.,16.,1.572),(28.072,27.769,3.147),.814,m.ledge[3])
    for j in range(6):
        for i in range(4):
            b.eased((5.227+i*7.186,4.268+j*4.686,3.252),(7.073,4.496,.637),.227,
                    m.ledge[4+(j*31+i*41)%2],n=2)
    rect=(5.375,9.842,26.726,25.664)
    outline(b,cap,rect,3.473,16.867,blue[2],.061)
    for f,(a,p,w) in enumerate(faces(rect)):
        rotate(b,a,p)
        if f:
            for k in range(6):
                b.box(w*(k+.5)/6,-.315,12.137,.462,.722,15.991,blue[4])
            if f==2:
                b.front((w*.5,-.72,11.418),(10.226,.867,15.237),.427,iron[3])
                vent(b,w*.5,-1.172,15.463,7.544,6)
                b.knob((w*.5+3.393,-1.313,9.653),.679,brass)
            else:
                vent(b,w*.5,-.813,16.013,10.384,6)
                life_ring(b,m,(w*.5,-1.241,8.784),3.442)
        for x in (.326,w-.326):
            b.eased((x,-.087,11.891),(1.513,1.472,17.054),.231,blue[4],n=2)
            for z in (4.617,19.321):
                b.eased((x,-.174,z),(1.819,1.677,1.844),.277,iron[4],n=2)
                b.bore((x,-.919,z),(x,-1.353,z),.353,tin[2],7)
        rotate(b)
    b.front((16.,9.749,11.913),(19.338,.973,14.218),.494,tin[2],n=2)
    for k in range(4):
        b.box(16.,9.132,6.318+k*3.779,18.617,.462,.532,tin[4])
    for z,r in ((3.743,1.361),(20.167,1.662)):
        outline(b,cap,rect,z,1.125,iron[4],r,.576)
    seamed_roof(b,cap,m,(2.782,6.624,29.331,28.485),21.526,3.832,tin,iron,bays=5)
    for x in (5.597,26.337):
        b.lathe((x,5.792,3.542),[(0.,1.387,tin[2]),(.457,1.443,iron[3]),(.571,.912,stripe[4]),
                (2.612,.89,stripe[4]),(3.548,.887,tin[1]),(4.573,.897,stripe[4]),
                (5.232,.712,brass[4]),(5.466,.298,brass[3])],12)
    b.finish()
    cap.finish()


def west():
    b=Joinery("Brake",c)
    b.front((16.,8.431,11.691),(17.638,1.412,13.685),.736,iron[2])
    for j,(x,z,r,k) in enumerate(((12.884,12.379,5.229,24),(21.069,10.268,3.05,14))):
        p=Vector((x,7.636,z))
        b.bore(p+Y*1.321,p-Y*1.834,r*.313,tin[2],12)
        angle=-.2524+(pi if j else -pi/k)
        wheel(b,p,r,k,angle,spokes=6,ink=brass if not j else iron)
        b.lathe(p-Y*1.386,[(0,r*.383,tin[2]),(.409,r*.403,iron[4]),
                           (.677,r*.34,blue[2]),(1.099,r*.232,brass[3])],12,-Y)
    for x in (8.268,23.593):
        for z in (6.179,17.492):
            b.bore((x,7.817,z),(x,7.438,z),.389,iron[4],6)
    light(b,(21.732,7.862,16.323),s=1.112,ink=c.cream)
    b.finish()


def east():
    b=Joinery("Signal",c)
    b.front((16.,8.254,11.824),(17.756,1.585,12.651),.875,tin[4])
    dial(b,(12.779,7.576,13.547),3.979,.697,iron)
    for j,ink in enumerate((c.berry,m.warm,c.cool)):
        light(b,(19.286,7.539,15.864-j*2.391),s=.774,ink=ink)
    for x in (10.741,13.729,16.712):
        b.bore((x,7.536,7.978),(x,6.774,7.978),.768,tin[1],9)
        b.bore((x,6.782,7.978),(x,5.638,8.943),.221,brass[4],7)
        b.bore((x,5.587,8.738),(x,5.587,9.292),.522,oxide[4],8)
    vent(b,22.477,7.451,12.481,3.531,7)
    for y in (5.951,6.537):
        cable(b,(7.946,y,10.483),(23.163,y,6.913),2.13,.191,tin[1])
    for p in ((7.946,7.77,10.483),(23.163,7.77,6.913)):
        b.lathe(p,[(0,.697,tin[1]),(.623,.696,brass[4]),(.869,.559,tin[2]),
                    (2.014,.566,tin[3]),(2.324,.409,brass[3])],10,-Y)
    b.finish()


base()
west()
east()
export(MODELS/"northstar_furnishings"/"switchhouse.glb")
# The two nodes share one bank in the working file. Split the study after export.
import bpy
for name in ("Bank","BankSnow"):
    original=bpy.data.objects[name]
    other=original.copy()
    other.name="East "+name
    studio.objects.link(other)
    other.location.x=34.
    if name.endswith("Snow"):
        other.name="East canopy Snow in position"
        other.hide_viewport=other.hide_render=True
bpy.data.objects["Signal"].location.x=34.
exhibit(scene,source,studio,c,"switchhouse",camera=(63.,-85.,49.),focus=(32.,15.,11.943),
        width=1335,height=687,lens=47,samples=15,water=(-.14,blue[2]))
