"""City clinic telemetry desk with a swept phosphor trace and patch leads."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Telemetry • roundhouse")
c=HousePaint()

from northstar_care import trace


def telemetry():
    b=Joinery("Telemetry",c)
    i=c.ivory
    t=c.teal
    for z,w,d,h,r,dye in [(1.377,60.069,22.717,2.754,2.978,t[2]),
                          (2.597,62.227,25.018,.855,2.143,t[4]),
                          (6.893,62.385,25.329,8.473,2.105,i[3]),
                          (11.035,63.723,27.688,1.462,2.186,t[3]),
                          (11.812,63.541,27.252,.693,2.103,i[6])]:
        b.eased((0,.621,z),(w,d,h),r,dye,n=5)
    for n in range(4):
        x=(n-1.5)*15.082
        b.front((x,-11.987,6.755),(14.632,1.604,6.814),.902,i[5])
        b.front((x,-12.828,7.544),(8.275,.632,1.783),.577,t[2])
        b.front((x,-13.173,7.488),(6.957,.711,.928),.373,t[4])
    b.eased((0,5.246,13.163),(58.139,17.731,2.274),1.737,t[1])
    b.front((0,5.827,22.224),(62.944,18.291,18.862),2.778,t[3],n=5)
    b.front((0,-3.189,22.217),(62.116,2.939,18.211),2.397,i[4],n=5)
    for x in (-21,19.411):
        for j in range(6):
            b.eased((x+j*1.203,7.197,31.657),(.551,8.478,.238),.25,t[2],n=2)
    for y,w,h,r,d,ink in [(-4.681,38.067,16.334,2.366,1.686,c.iron[3]),
                          (-5.361,37.648,15.81,2.12,1.379,i[6]),
                          (-6.152,35.985,14.817,1.954,1.497,t[1]),
                          (-6.828,34.767,13.563,1.711,.72,c.sky[1])]:
        b.front((-11.71,y,22.248),(w,d,h),r,ink,n=6)
    for j in range(15):
        b.box(-11.71+2.2*(j-7),-7.208,22.248,.091,.154,11.371,c.sky[2])
    for j in range(5):
        b.box(-11.71,-7.238,22.248+2.203*(j-2),32.213,.089,.088,c.sky[2])
    # A bank of recessed controls. Two flexible leads from the ports
    # return to their actual sockets on the slab below.
    for j in range(3):
        x=11.584+j*7.279
        b.lathe((x,-4.392,25.65),[(0,2.916,t[1]),(.729,2.968,t[2]),(1.052,2.775,t[4]),
                (1.113,2.047,c.iron[1]),(1.728,1.552,c.plum[4] if j==2 else t[4]),
                (1.821,1.204,i[6])],16,-Y)
        v=ray(.702+j*.817)
        b.bore((x,-6.229,25.65),(x+v.x,-6.229,25.65+v.y),.204,t[2],6)
    for s in (-1,1):
        x=18.839+s*4.932
        dye=t if s<0 else c.plum
        b.front((x,-4.756,18.605),(7.49,1.182,5.681),1.046,t[2])
        b.front((x,-5.387,19.855),(5.294,.477,.695),.277,c.cool if s<0 else c.berry)
        b.lathe((x,-5.18,17.937),[(0,1.494,t[1]),(.782,1.391,c.iron[2]),
                (1.057,1.006,dye[5]),(1.792,.937,dye[4])],10,-Y)
        a=x+s*2.37
        b.lathe((a,-8.968,12.082),[(0,1.657,t[2]),(.725,1.397,dye[4]),
                (1.388,1.133,i[5])],10)
        b.bend([(x,-6.884,17.924),(x,-8.163,17.873),(x,-9.076,17.367),
                (a-.368*s,-9.739,16.433),(a,-9.689,15.732),(a,-9.228,14.824),
                (a,-8.97,13.11)],.317,dye[2],8)
    b.eased((-11.727,-8.572,12.482),(34.919,5.438,.899),.982,t[2])
    for j in range(10):
        x=-11.727+(j-4.5)*3.264
        b.eased((x,-8.734,13.121),(2.744,3.026,.998),.72,t[4] if j<8 else i[5],n=2)
    b.finish()
    b=Joinery("Trace",c)
    trace(b,-11.707,-7.601,22.412,2.543,c.cool)
    b.finish()


telemetry()
export(MODELS/"northstar_furnishings"/"monitors.glb")
room_studio(scene,source,studio,c,"monitors",[("Telemetry",0,0,0),("Trace",0,0,0)],
            camera=(16,-91,55),focus=(0,-.046,15.668),lens=49,depth=61,back=18,wall=36,
            width=1280,height=832)
