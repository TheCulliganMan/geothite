"""A personal storage terminal, waiting-room diagnostic desk and instrument cart."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("To the right of reception")
c=HousePaint()

from northstar_care import cabinet, console, keyboard


def storage():
    b=Joinery("Storage",c)
    shell=c.ivory
    t=c.teal
    # The player-facing port sits on the PC square in front of the wall.
    for z,h,w,d,r,tone in [(.516,1.024,13.722,12.474,1.913,c.iron[1]),
                           (1.363,.793,14.579,13.227,1.983,t[3]),
                           (5.648,8.273,14.887,13.489,2.018,c.sky[3]),
                           (9.562,.668,15.141,13.88,2.336,t[5]),
                           (10.327,1.166,15.494,14.871,2.245,shell[4])]:
        b.eased((0,.119,z),(w,d,h),r,tone,n=4)
    b.front((0,-6.424,5.453),(12.371,.649,5.743),.759,t[2])
    b.front((0,-6.823,5.451),(11.729,.373,4.661),.613,shell[3])
    b.front((0,-7.076,5.887),(9.713,.324,1.528),.555,c.iron[2])
    b.front((0,-7.206,5.795),(7.953,.238,.594),.199,c.iron[0])
    b.front((0,-7.314,5.836),(5.995,.161,.162),.078,c.cool,n=2)
    for x in (-4.259,4.259):
        b.bore((x,-7.089,4.231),(x,-7.398,4.231),.438,t[3],9)
    keyboard(b,0,-4.265,10.929,11.893,c)
    # Deep casing and turned foot hold the glass over the keyboard.
    b.eased((0,3.163,12.018),(9.826,6.681,1.997),1.137,c.sky[2])
    b.eased((0,3.237,12.664),(9.441,6.497,1.224),1.225,c.sky[4])
    b.front((0,3.543,18.899),(14.695,8.337,11.923),2.295,c.sky[3],n=5)
    b.front((0,1.622,18.994),(15.153,5.938,12.408),2.148,c.sky[4],n=5)
    b.front((0,-.46,19.137),(14.619,2.747,11.621),2.178,shell[5],n=5)
    b.front((0,-1.691,19.655),(13.247,.974,9.337),1.921,t[1],n=5)
    b.front((0,-2.09,19.797),(12.298,.753,8.278),1.694,t[3],n=4)
    b.front((0,-2.445,19.844),(11.584,.283,7.562),1.323,c.sky[5],n=4)
    b.front((0,-2.618,22.787),(9.768,.143,.573),.288,c.cool,n=2)
    for j in range(3):
        for i in range(4):
            x=(i-1.5)*2.447
            h=21.151-1.835*j
            b.front((x,-2.637,h),(2.027,.143,1.514),.316,t[2],n=2)
            b.front((x,-2.771,h),(1.764,.164,1.296),.358,t[4],n=2)
    b.front((-3.666,-2.856,21.144),(2.136,.242,1.634),.44,c.cream,n=2)
    b.front((-3.666,-2.998,21.144),(1.611,.267,1.204),.38,c.red[4],n=2)
    for x in (3.163,4.272,5.379):
        b.bore((x,-1.497,14.618),(x,-1.953,14.618),.352,c.cool if x>5 else t[4],9)
    for i in range(7):
        b.box(-5.094+i*.737,-1.841,14.692,.357,.152,.699,c.iron[4])
    b.finish()




def scope():
    b=Joinery("PulseDesk",c)
    cabinet(b,c.teal)
    b.eased((0,8.,11.051),(26.949,9.511,1.528),1.718,c.teal[3])
    b.front((0,7.211,19.542),(29.018,12.719,14.182),2.671,c.teal[2])
    for s in [-1,1]:
        x=7.265*s
        b.eased((x,6.849,20.114),(14.577,13.913,13.642),1.371,c.teal[4 if s>0 else 3])
        console(b,x,.133,20.644,14.427,10.959,c,"amplitude" if s>0 else "respiration")
        for i in range(4):
            u=x+(i-1.5)*2.689
            b.bore((u,.163,13.889),(u,-.393,13.889),.679,c.ivory[3],9)
            b.bore((u,-.365,13.889),(u,-.617,13.889),.483,c.cool if i==1 else c.iron[4],9)
        b.eased((x,-7.873,10.348),(13.725,10.443,.716),1.24,c.ivory[3])
        keyboard(b,x,-8.827,10.702,11.517,c)
        for j in range(3):
            b.eased((x+3.31*(j-1),-4.741,10.852),(2.817,1.518,.372),.336,
                    c.plum[4] if j==2 else c.teal[3],n=2)
    b.finish()


def cart():
    b=Joinery("Cart",c)
    t=c.teal
    cabinet(b,c.sky)
    b.eased((0,-4.083,10.092),(26.013,17.903,.338),1.863,t[2])
    b.eased((0,-4.062,10.281),(25.343,17.268,.332),1.722,t[4])
    b.eased((0,7.993,11.541),(17.391,7.348,1.512),.922,c.iron[3])
    b.front((0,7.426,14.712),(18.413,7.991,7.447),1.513,c.ivory[4])
    console(b,0,3.612,14.664,16.762,7.418,c,"scan")
    keyboard(b,-4.526,-6.788,10.45,12.882,c)
    b.eased((7.314,-6.196,10.796),(6.347,8.396,.728),1.128,c.sky[2])
    b.cushion((7.277,-6.592,11.615),3.291,4.832,2.312,c.ivory[6],c.teal[4])
    b.bend([(7.231,-4.763,11.711),(7.344,-1.567,11.453),(10.322,1.077,10.746),
            (10.597,6.173,11.03),(8.683,7.441,13.343)],.137,c.iron[3],6)
    for s in (-1,1):
        for j in range(3):
            x=s*12.016
            y=5.677+j*2.836
            b.lathe((x,y,10.646),[(0,.872,t[1]),(2.352,.846,c.ivory[5]),
                    (2.86,.938,c.plum[5]),(3.331,.771,c.ivory[6])],10)
    b.finish()


storage()
scope()
cart()
export(MODELS/"northstar_furnishings"/"healthdesk.glb")
room_studio(scene,source,studio,c,"healthdesk",[
    ("TerminalBay",-33,8,0),("Storage",-33,-8,0),("PulseDesk",-8.81,0,0),
    ("Cart",26.151,-1.731,0,-.125)],
    camera=(17,-122,78),focus=(0,-.553,11.463),lens=49,depth=56,back=19,wall=28,
    width=1584,height=832,references={"vitreous":["TerminalBay"]})
