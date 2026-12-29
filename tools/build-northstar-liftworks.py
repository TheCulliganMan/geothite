"""The lift span's riveted skirts, deck piers and channel lights • Duluth."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The canal rails • Duluth")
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

from northstar_art import paint

iron=m.zinc
zinc=m.tin
oxide=m.brick
gold=c.gold
warm=paint("West channel ruby","fe4828",.2,0,.872)
cold=paint("East channel emerald","77f7b6",.2,.05,.752)
b=Joinery("LiftEdge",c)
cap=Joinery("LiftEdgeSnow",c)


def light(b,x,y,z,ink,s=1.):
    p=Vector((x,y,z))
    b.lathe(p,[(h*s,r*s,color) for h,r,color in [
        (0.,1.238,zinc[1]),(.476,1.271,zinc[4]),(.718,.932,gold[4]),
        (1.312,.879,gold[2]),(1.467,1.098,iron[2]),(1.993,1.084,ink),
        (3.197,1.04,ink),(3.643,.821,ink),(3.996,.445,ink),(4.128,.037,ink)]],14)
    b.hoop(p+Z*(2.734*s),1.108*s,.117*s,gold[3],n=12,sides=6)
    for j in range(4):
        u=ray(j*tau/4+.523)
        b.bend([p+u*(s*1.112)+Z*(s*1.291),p+u*(s*1.126)+Z*(s*3.361),
                p+u*(s*.651)+Z*(s*4.021),p+Z*(s*4.221)],.103*s,zinc[2],5)


def pier():
    # Walkable source strips begin 16px from the curb. Leave their original
    # surface and footing alone, including the near tower foundations.
    b.box(64.,7.948,.661,127.982,15.584,1.322,m.ledge[2])
    for j in range(16):
        x=(j+.5)*8
        b.eased((x,7.835,1.916),(7.937,15.346,1.562),.216,lime[3+(j*7)%3],n=1)
        b.box(x,13.749,2.704,7.941,2.191,.116,m.ledge[3])
        if 1<j<14:
            for k in range(4):
                b.eased((x+(k-1.5)*1.633,13.753,2.768),(.526,1.472,.123),.133,zinc[2],n=1)
        if j%5 in (0,3):
            cap.eased((x,10.217,3.162),(7.811,4.328,1.154),.871,snow[6])
    for x in (8.276,119.614):
        b.eased((x,7.738,3.588),(15.833,14.212,1.956),.293,iron[3],n=2)
        b.eased((x,7.738,4.421),(14.341,13.82,.489),.181,iron[5],n=2)
        for k in (x-6.524,x+6.524):
            for y in (2.136,13.049):
                b.bore((k,y,4.458),(k,y,4.951),.448,zinc[4],6)
        light(b,x,2.022,4.613,warm if x<64 else cold,.849)
    for x in (16.266,111.817):
        b.lathe((x,8.038,2.771),[(0.,1.341,zinc[2]),(.539,1.286,iron[4]),(1.233,.911,zinc[1]),
                  (4.286,.767,zinc[2]),(4.727,1.061,gold[3]),(5.292,1.014,gold[5])],10)


def steel():
    # Overlap the cut edge of the land by less than a pixel, so the
    # continuous web goes below the water datum on either terrace.
    b.box(64.,.266,-4.874,127.946,1.196,10.477,zinc[2])
    for j in range(8):
        x=(j+.5)*16.
        b.eased((x,-.352,-3.976),(15.898,.421,7.911),.171,zinc[3+j%2],n=1)
        for z in (-.192,-7.117):
            b.eased((x,-.463,z),(15.952,1.083,.994),.173,iron[3],n=1)
        for k in range(2):
            x0=x+(k-.5)*7.611
            brace(b,(x0-3.926,-.71,-6.683 if k==0 else -.566),
                  (x0+3.926,-.71,-.566 if k==0 else -6.683),.723,.614,iron[3])
        for y in (-1.377,-5.815):
            for side in (-1,1):
                p=Vector((x+6.662*side,-.594,y))
                b.bore(p,p-Y*.273,.269,iron[5],6)
        if j:
            b.box(x-8.,-.636,-3.981,1.367,.826,7.281,zinc[1])
            b.box(x-8.,-.917,-3.988,.633,.641,7.232,iron[4])
    for x in (4.011,11.234,116.719,123.974):
        b.eased((x,-.72,-3.743),(2.794,1.863,10.46),.441,c.walnut[2])
        for z in (-.218,-3.627,-7.097):
            b.eased((x,-.965,z),(3.314,2.058,.918),.182,iron[3],n=1)
            b.bore((x,-1.963,z),(x,-2.172,z),.293,iron[5],7)
    for j in range(1,13):
        x=15.118+j*7.499
        b.eased((x,6.863,5.987),(.865,1.033,6.691),.124,zinc[3],n=1)
        b.box(x,6.887,3.063,1.421,1.547,.909,iron[4])
        b.bore((x,6.413,7.461),(x,6.124,7.461),.257,iron[4],7)
    for z,r,ink in [(5.247,.261,iron[4]),(8.927,.553,zinc[4])]:
        b.bore((10.939,6.85,z),(117.725,6.85,z),r,ink,9)
    for i in range(3):
        x=22.831+22.535*i
        cap.bore((x,6.853,9.383),(x+16.677,6.853,9.411),.483,snow[6],7)


pier()
steel()
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"liftworks.glb")
exhibit(scene,source,studio,c,"liftworks",camera=(115.,-121.,57.),focus=(63.1,7.,1.862),
        width=1342,height=471,lens=36,samples=15,water=(-8.51,c.teal[3]))
