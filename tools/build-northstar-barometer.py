"""Grand Marais marine weather console with dial, key, coil cord and yoke mic."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Channel weather")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen


def aneroid(b,x,y,z):
    b.lathe((x,y,z),[(0,4.914,c.iron[1]),(.43,4.865,c.iron[3]),(.653,4.76,c.gold[3]),
            (1.177,4.646,c.gold[4]),(1.415,4.052,c.gold[5]),(1.546,3.996,c.iron[1]),
            (1.598,3.719,c.ivory[5])],40,-Y)
    y-=1.682
    def point(a,r):
        return (x+cos(a)*r,y,z+sin(a)*r)
    for i in range(38):
        a=pi*(1.285-i*.0425)
        ink=c.teal[3] if i<13 else c.sun[4] if i<26 else c.plum[3]
        b.bore(point(a,3.223),point(a-.137,3.223),.185,ink,6)
        b.bore(point(a,2.112 if i%3==0 else 2.557),point(a,2.977),.079,c.iron[3],5)
    b.bore(point(1.274,-1.213),point(1.274,3.466),.138,c.iron[1],8,.065)
    b.bore((x,y-.175,z),(x+1.774,y-.175,z+2.202),.106,c.red[3],6)
    b.bore((x,y+.16,z),(x,y-.436,z),.385,c.gold[3],12,.276)
    for i in range(4):
        a=pi*(.25+i*.5)
        u,w=cos(a)*4.374,sin(a)*4.374
        b.bore((x+u,y+.536,z+w),(x+u,y+.283,z+w),.142,c.gold[1],7)
    b.front((x,y,z-1.82),(1.692,.154,.419),.18,c.teal[2])


def tuner(b):
    x=-5.459
    b.front((x,3.296,23.844),(15.257,.97,6.391),.834,c.gold[4])
    b.front((x,2.702,23.844),(14.726,.434,5.899),.626,c.iron[1])
    b.front((x,2.489,23.844),(13.989,.277,5.161),.42,c.cream)
    for i in range(25):
        u=x+(i-12)*.525
        h=1.76 if i%3==0 else .846
        b.box(u,2.296,25.873-h/2,.139,.146,h,c.iron[3])
        if i%3==0:
            b.box(u,2.281,22.158,.645,.18,.365,c.teal[2])
    b.box(x,2.286,23.356,13.419,.172,.14,c.gold[3])
    b.box(x-1.651,2.154,23.885,.211,.127,4.971,c.plum[3])
    b.box(x-.73,2.124,23.831,4.233,.118,.262,c.teal[2])
    b.front((x,3.368,16.644),(15.25,.835,5.793),1.011,c.iron[1])
    for i in range(5):
        b.front((x,2.937,14.526+i*1.047),(14.548,.851,.623),.241,c.juniper[4],n=2)
    b.front((-1.268,2.342,18.648),(3.784,.397,.832),.229,c.gold[4])
    for i in range(3):
        x=4.612+i*3.525
        b.lathe((x,3.518,15.828),[(0,1.426,c.gold[4]),(.445,1.586,c.gold[4]),
                (.806,1.572,c.juniper[1]),(2.012,1.211,c.iron[2]),(2.33,1.132,c.iron[3]),
                (2.413,.735,c.iron[4])],16,-Y)
        a=pi*(.152+i*.272)
        b.bore((x,1.021,15.828),(x+1.153*cos(a),1.021,15.828+1.153*sin(a)),.12,c.ivory[5],7)


def key(b,x,y,z):
    b.eased((x,y,z+.534),(9.585,11.973,1.084),1.031,c.walnut[1])
    b.eased((x,y,z+1.004),(9.18,11.504,.703),.937,c.ash[3])
    b.eased((x,y,z+1.431),(8.288,9.873,.562),.774,c.iron[2])
    for sign in (-1,1):
        u=x+sign*2.526
        b.bore((u,y+.221,z+1.607),(u,y+.221,z+3.356),.683,c.gold[4],10,.467)
        b.bore((u,y+3.815,z+1.694),(u,y+3.815,z+2.924),.669,c.gold[2],10)
        b.hoop((u,y+3.815,z+2.895),.538,.159,c.gold[5],n=10)
        b.bore((u,y-3.658,z+1.6),(u,y-3.658,z+1.871),.371,c.gold[3],10)
    b.lathe((x,y+2.79,z+1.643),[(0,.641,c.gold[2]),(.491,.934,c.gold[4]),(2.14,.644,c.gold[4]),
            (2.95,.482,c.iron[4]),(3.14,.858,c.gold[3]),(3.599,.832,c.gold[4])],11)
    b.bore((x-3.181,y+.221,z+3.413),(x+3.181,y+.221,z+3.413),.496,c.gold[4],10)
    b.eased((x,y-.392,z+3.533),(1.113,8.585,.661),.347,c.gold[3])
    b.lathe((x,y-3.691,z+3.571),[(0,.585,c.iron[1]),(.583,.881,c.iron[2]),
            (.908,1.718,c.iron[2]),(1.598,1.624,c.iron[3]),(1.783,1.185,c.iron[4])],16)
    b.bend([(x+2.526,y+3.815,z+2.94),(x+2.424,y+6.112,z+1.03),
            (x+1.34,1.583,z+.859),(x,2.634,z+2.273),(x,5.05,z+2.528)],.236,c.walnut[1])


def transmitter(b,x,y,z):
    b.lathe((x,y,z),[(0,4.143,c.iron[1]),(.442,4.229,c.iron[1]),(.738,4.026,c.gold[3]),
            (1.296,3.773,c.juniper[3]),(1.921,1.755,c.juniper[2]),(2.152,1.531,c.gold[4]),
            (2.514,1.021,c.iron[3]),(5.772,.779,c.iron[4]),(6.113,1.014,c.iron[3]),
            (6.637,.935,c.gold[4])],20)
    b.bend([(x-3.273,y,z+12.197),(x-3.273,y,z+8.233),(x-2.142,y,z+6.776),
            (x+2.142,y,z+6.776),(x+3.273,y,z+8.233),(x+3.273,y,z+12.197)],
            .451,c.iron[4],9)
    b.bore((x-3.957,y,z+11.717),(x+3.957,y,z+11.717),.706,c.gold[4],11)
    b.front((x,y,z+11.929),(5.353,3.711,7.341),2.185,c.iron[2])
    b.front((x,y-.677,z+11.929),(5.259,3.033,7.023),1.979,c.gold[4])
    b.front((x,y-1.327,z+11.929),(4.884,2.235,6.493),1.8,c.iron[1])
    for i in range(7):
        w=4.261-max(0,abs(i-3)-1)**2*.37
        b.front((x,y-2.48,z+9.37+i*.85),(w,.667,.477),.214,c.ivory[5],n=2)
    b.front((x,y-2.837,z+11.928),(.664,.406,6.254),.283,c.ivory[4])
    b.bore((x,y-2.99,z+11.925),(x,y-3.464,z+11.925),.802,c.gold[3],12,.628)
    b.bore((x,y-3.456,z+11.925),(x,y-3.576,z+11.925),.463,c.plum[3],11)
    b.bend([(x,y+2,z+11.524),(x,y+2.668,z+10.644),(x-.33,y+2.18,z+7.086),
            (x-1.114,y+.756,z+3.718),(x-3.649,y+.627,z+1.027),(x-4.946,y,z+.886)],
            .202,c.iron[1])
    wire=[]
    for i in range(136):
        t=i/135
        a=30*pi*t
        wire.append((x-4.936+.547*sin(a)-1.643*sin(pi*t),y+10.455*t,z+.899+.589*cos(a)))
    b.bend(wire,.207,c.iron[2],6)
    b.bend([wire[-1],(x-5.16,2.817,z+2.251),(x-5.275,4.776,z+2.451)],.213,c.iron[2])


b=Joinery("Outlook",c)
bench(b,32,32,10.783,top=c.ash,ink=c.juniper,wood=c.walnut)
for x in (-11.334,11.334):
    b.eased((x,9.37,11.445),(3.583,8.773,1.679),.69,c.iron[2])
b.front((0,9.488,20.889),(30.285,11.568,18.042),1.824,c.juniper[2])
b.front((0,4.78,20.889),(29.722,3.452,17.339),1.66,c.gold[3])
b.front((0,3.975,20.889),(29.047,1.974,16.752),1.39,c.juniper[3])
for sign in (-1,1):
    for z in (13.525,28.341):
        b.bore((13.432*sign,3.31,z),(13.432*sign,2.704,z),.282,c.gold[5],9)
for i in range(9):
    b.eased((-7.878+1.965*i,9.557,29.95),(.813,6.594,.173),.368,c.juniper[1],n=2)
for j,ink in enumerate((c.lit,c.cool,c.berry)):
    x=-2.098+j*2.24
    b.bore((x,3.173,28.198),(x,2.737,28.198),.542,c.iron[1],11)
    b.bore((x,2.734,28.198),(x,2.564,28.198),.406,ink,10,.337)
aneroid(b,7.914,3,23.086)
tuner(b)
key(b,7.488,-7.529,10.783)
transmitter(b,-6.324,-8.043,10.783)
b.finish()
export(MODELS/"northstar_furnishings"/"barometer.glb")
room_studio(scene,source,studio,c,"barometer",[("Outlook",0,0,0)],
            camera=(-11,-71,63),focus=(0,-.5,16),lens=59,back=18,wall=51,depth=64,
            width=1040,height=928,samples=18)
