"""Two halves of the Winona river laboratory. The game supplies the recessed atlas panels."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northstar | Winona back wall")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen


def surround(b):
    bench(b,64,32,17,drawers=3)
    frame(b,64,32,18.3,32.5,4.15,c.walnut,split=True)
    # Undercut picture light. Keep the full window and dial visible.
    b.eased((0,12.994,34.256),(63.68,5.124,1.258),.946,c.teal[3])
    b.eased((0,12.989,35.021),(62.621,4.467,.639),.839,c.teal[4])
    b.eased((0,10.672,33.507),(56.772,.741,.457),.278,c.cream)
    for side in (-1,1):
        x=side*30.424
        b.eased((x,12.649,34.866),(1.126,5.497,1.158),.396,c.gold[4])
        b.bore((x,10.139,33.322),(x,9.68,33.322),.448,c.gold[4],10)


def basin(b,x,y,z):
    # Recessed enamel with a rolled rim, drain and double tap.
    b.eased((x,y,z+.591),(21.839,16.627,1.317),2.772,c.iron[5])
    b.eased((x,y,z+1.117),(20.589,15.297,1.009),2.618,c.ivory[6])
    b.eased((x,y,z+1.572),(18.296,13.112,.269),2.466,c.sky[4])
    b.eased((x,y,z+1.721),(17.855,12.719,.115),2.111,c.sky[5])
    b.eased((x,y,z+1.78),(16.36,11.337,.105),2.11,c.teal[6])
    b.lathe((x+2,y-1,z+1.81),[(0,1.413,c.iron[1]),(.071,1.369,c.iron[4]),(.164,.988,c.iron[2])],14)
    for k in range(4):
        b.bore((x+1.23,y-1.333+k*.262,z+1.972),(x+2.77,y-1.333+k*.262,z+1.972),.082,c.iron[6],5)
    for sign in (-1,1):
        xx=x+sign*5.98
        b.lathe((xx,y+7.775,z+1.1),[(0,1.249,c.iron[2]),(.881,1.141,c.iron[5]),
                (1.366,.857,c.iron[4]),(2.88,.736,c.iron[6]),(3.535,.862,c.teal[4] if sign>0 else c.plum[4])],12)
        for u in (X,Y):
            p=Vector((xx,y+7.775,z+4.119))
            b.bore(p-1.797*u,p+1.797*u,.46,c.iron[5],8)
    b.bend([(x,y+7.981,z+1.22),(x,y+7.981,z+6.842),(x,y+7.62,z+7.863),
            (x,y+6.919,z+8.426),(x,y+5.717,z+8.839),(x,y+3.536,z+8.839),
            (x,y+2.35,z+8.317),(x,y+1.281,z+7.553),(x,y+1.021,z+6.186)],.672,c.iron[5],12)
    b.bore((x,y+1.021,z+5.461),(x,y+1.021,z+6.847),.985,c.iron[3],14)
    b.hoop((x,y+1.021,z+5.469),.822,.187,c.gold[4],n=12,sides=6)


b=Joinery("ReceiverBay",c)
surround(b)
basin(b,1.073,-2.731,17.)
b.sprig((-25.373,3.615,17.),3.763,c.plum)
for i in range(3):
    x=-23.779+3.968*i
    jars(b,x,-6.384,17,6.46+i*.866,1.893,[c.sky,c.teal,c.juniper][i])
# Drying rack for the sample flasks.
b.eased((21.229,-1.832,17.338),(15.4,20.443,.673),1.17,c.juniper[3])
for j in range(6):
    b.eased((21.229,6.762-j*3.32,17.617),(14.49,.35,.625),.17,c.teal[5])
for j in range(2):
    for i in range(2):
        x,y=17.843+6.679*i,-5.727+8.694*j
        ink=c.sky if i==j else c.teal
        b.lathe((x,y,17.837),[(0,1.085,c.ivory[4]),(.47,1.179,c.ivory[5]),
            (2.607,.782,ink[6]),(3.586,1.521,ink[5]),
            (5.382,2.583,ink[4]),(6.081,2.449,ink[5]),(6.341,2.132,ink[6])],15)
b.finish()

b=Joinery("SampleBay",c)
surround(b)
# Sealed centrifuge and split-ring cap. A window remains behind the bay.
x,y=-19.554,-1.797
b.eased((x,y,17.566),(18.777,19.668,1.241),2.014,c.iron[3])
b.front((x,y,20.924),(18.382,18.091,6.527),1.956,c.ivory[4])
b.lathe((x,y+.71,24.087),[(0,8.183,c.iron[1]),(.669,8.294,c.iron[4]),
        (1.276,7.913,c.teal[4]),(1.952,6.853,c.teal[5]),(2.173,6.32,c.sky[1])],22)
for j in range(8):
    p=Vector((x,y+.71,26.288))+ray(tau*j/8)*4.32
    b.lathe(p,[(0,1.322,c.iron[3]),(.24,1.334,c.iron[6]),(.441,1.084,c.teal[5] if j%2 else c.sky[3])],10)
b.bore((x,y+.71,26.144),(x,y+.71,26.857),2.119,c.iron[5],16)
b.bore((x,y+.71,26.843),(x,y+.71,27.274),1.38,c.gold[4],16)
b.front((x-2.81,y-9.03,21.003),(9.343,.795,3.563),.833,c.iron[2])
for i in range(6):
    b.box(x-6.327+i*1.417,y-9.454,21.108,.823,.183,1.639,c.cool if i<5 else c.lit)
for i in range(2):
    b.bore((x+3.784+i*2.794,y-8.999,21.142),(x+3.784+i*2.794,y-10.057,21.142),1.043,c.teal[3],12)
# Case files, marked sample pull and an annotation awaiting a signature.
for i in range(3):
    b.folio((.198,3.736,17+1.53*i),13.258,10.972,1.531,[c.plum,c.ash,c.juniper][i],.046*i)
b.eased((.298,-7.303,17.16),(14.011,8.365,.372),.644,c.ash[5])
for i in range(4):
    b.box(-1.015,-4.969-i*1.53,17.377,8.376-i,.419,.121,c.walnut[3])
pen(b,(4.233,-11.147,17.726),(1.313,7.34,0),c.teal)
b.eased((18.922,-.428,17.706),(19.463,21.609,1.54),1.528,c.ash[3])
for j in range(3):
    for i in range(3):
        jars(b,12.997+5.927*i,-7.32+j*6.433,18.403,5.127+j*.964,2.461,
             [c.teal,c.sun,c.juniper,c.plum][(i+2*j)%4])
b.finish()

export(MODELS/"northstar_furnishings"/"surveywall.glb")
from northstar_fieldlab import study
for name,x in [("ReceiverBay",-32),("SampleBay",32)]:
    study(source,studio,c,name,x,0,0)
room_studio(scene,source,studio,c,"surveywall",[("ReceiverBay",-32,0,0),("SampleBay",32,0,0)],
            camera=(12,-145,89),focus=(0,-1,17),lens=43,depth=96,back=18,wall=58,width=1600,height=820)
