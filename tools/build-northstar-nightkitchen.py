"""Duluth Community Kitchen. The serving window faces the night shift."""

from math import pi
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_districts import awning, lamp, nameboard, outline, seamed_roof
from northstar_docks import industrial_sash
from northstar_duluth import Lot
from northstar_farmstead import brace
from northstar_housewares import Y, Z
from northstar_navigation import panes
from northstar_nightshift import supper
from northstar_winona import flowers


def hatch():
    # The three bowls sit in the shelter of the raised sash.
    x=71.182
    industrial_sash(m,x,14.818,8.837,30.778,17.392,posts=5,rows=2,lit=True,frame=m.sage)
    b.box(x,13.517,13.207,30.127,.886,8.617,m.c.walnut[1])
    b.box(x,13.127,15.328,29.673,.761,3.327,m.warm)
    for j in range(5):
        u=x+(j-2)*5.986
        b.box(u,12.822,21.611,5.292,.474,6.424,m.cream)
        b.box(u,12.488,22.331,5.587,.484,.532,m.sage[2])
    for s in (-1,1):
        u=x+s*15.604
        b.box(u,13.436,13.461,1.611,3.883,26.843,m.sage[3])
        b.box(u,7.413,4.096,1.471,1.529,8.182,m.sage[2])
        b.bore((u,7.421,3.646),(u,12.219,8.731),.593,m.sage[4],6)
    b.box(x,12.118,17.834,32.163,1.637,1.331,m.sage[3])
    b.eased((x,8.627,8.301),(35.617,12.214,1.614),.728,m.c.oak[3])
    b.box(x,2.513,8.392,34.519,.277,.496,m.gold[4])
    for i,who in enumerate(("Alma","Gus","Nora")):
        at=x+(i-1)*10.183
        b.eased((at,8.467,9.177),(9.312,9.754,.181),.419,m.milk[5],n=2)
        supper(b,at,8.631,9.262,who)
    awning(b,cap,m,x,15.11,29.183,35.119,12.663,3.716,9,m.red,m.milk)


def kettle():
    """Blue enamel stockpot and a wooden spoon mounted in the gable."""
    p=Vector((40.,7.295,40.372))
    for s in (-1,1):
        d=Vector((s*.611,0.,.812)).normalized()
        b.bore(p-d*9.251,p+d*7.177,.649,m.sand[3],9)
        b.eased(p+d*8.091-Y*.628,(4.314,5.612,1.283),2.149,m.sand[4],
                turn=Matrix.Rotation(pi/2,3,"X") @ Matrix.Rotation(-s*.643,3,"Z"))
        b.bend([p+Vector((s*u,-1.108,z)) for u,z in
               ((5.812,.181),(8.674,.181),(9.318,.939),(9.318,2.217),(5.921,2.217))],
               .557,m.jet[3],9)
    b.front(p-Y*1.618-Z*1.617,(13.411,4.416,9.351),2.718,m.glaze[3],5)
    b.front(p-Y*1.619+Z*2.664,(14.128,4.177,1.619),.543,m.milk[5],3)
    b.front(p-Y*1.612+Z*3.754,(14.596,4.476,1.286),.547,m.glaze[4],3)
    b.front(p-Y*1.619+Z*4.672,(11.311,3.813,1.438),.711,m.glaze[4],4)
    b.lathe(p-Y*1.679+Z*5.311,[(0.,.912,m.jet[3]),(.731,1.473,m.jet[3]),
            (1.591,1.437,m.gold[4]),(1.932,1.134,m.gold[5])],12)
    for j in (-1,0,1):
        b.bend([p+Vector((j*2.969+u,-3.907,-2.11+v))
                for u,v in ((-.561,-1.259),(.33,-.627),(-.414,.399),(.446,1.253))],
               .247,m.milk[4],7)


m=Lot("nightkitchen","Community Kitchen",96,64)
b,cap=m.b,m.cap
rect=(5.296,15.624,90.637,57.731)
m.shell(rect,32.837,m.brick,trim=m.milk)
m.returns(rect,[9.184],m.milk,h=14.298,w=11.937,arch=True)
m.cornice(rect,33.437,trim=m.lime)
m.hip((2.483,12.861,93.431,60.491),33.817,11.146,m.sage,trim=m.lime)
m.door_at(15.431,paint=m.red,trim=m.milk,glass=m.warm)
for x in (28.328,51.672):
    lamp(b,m,x,13.965,15.227)
panes(b,15.427,15.074,8.115,12.674,14.726,m.milk,True,True)
flowers(b,cap,m.garden,m,15.537,12.158,6.169,14.811,m.sage,104)
b.box(40.,22.317,32.612,25.889,24.771,7.638,m.lime[4])
for x in (27.733,52.267):
    b.box(x,11.749,14.891,2.417,4.377,29.762,m.lime[4])
    b.box(x,7.178,12.612,2.071,2.081,25.224,m.sage[3])
    b.box(x,7.171,2.811,2.893,2.847,5.617,m.ledge[4])
    brace(b,(x,7.13,19.487),(x+(1 if x<40. else -1)*4.617,7.13,25.971),
          1.113,1.113,m.sage[4])
outline(b,cap,(25.917,4.022,53.081,15.893),24.644,2.644,m.sage[3],over=.388,snow=m.snow[5])
nameboard(b,m,"KITCHEN",39.297,3.271,26.712,.812,m.red[2],m.cream)
seamed_roof(b,cap,m,(22.518,7.277,57.482,43.082),36.431,17.493,m.red,m.milk,6)
hatch()
kettle()
for x,z in ((14.,47.196),(74.,56.718)):
    m.stack(x,39.,33.191,z,m.brick,3.169)
m.finish()
