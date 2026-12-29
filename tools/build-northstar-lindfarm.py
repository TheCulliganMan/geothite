"""Lind farm • Three more beans."""
from pathlib import Path
import sys
from math import cos, sin, tau
from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export
from northstar_farmstead import brace
from northstar_housewares import HousePaint, Y, Z
from northstar_storefronts import Storefront
from northstar_navigation import panes
from northstar_bank_house import bank_house
from northstar_art import bead
from northstar_copper import folded
from northstar_winona import flue
from northstar_yard import exhibit


scene,source,studio=begin("Lind farm • Three more beans")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



# The first two rows of the native roof drawing are open grass. This
# shortened gambrel, right down to its back cap, fits behind the cart.
bank_house(m,m.milk,c.ash,m.red,23,logs=False,eave=33.714)
m.bay(47.631,21.621,m.sage,z=9.796,h=15.217,y=11.413,bow=.819,n=3)
m.planter(8.392,4.861,8.118,c.ash,level=3.413)
b.relief([(1.756,33.388),(10.314,49.377),(32.,57.808),
          (53.686,49.377),(62.244,33.388)],44.334,39.181,m.red[3])
for j in range(17):
    x=7.18+j*3.102
    h=min(55.831-abs(x-32.)*.392,30.692+1.838*min(x-1.756,62.244-x))-33.417
    if h>0:
        b.eased((x,5.113,33.211+.5*h),(2.989,1.45,h),.136,m.red[3+j%2],n=1)
for sign in (-1,1):
    def point(x,z):return Vector((32.+x*sign,2.431,z))
    ridge=point(0.,57.848)
    elbow=point(21.571,49.4)
    foot=point(30.236,33.557)
    for a,v in ((foot,elbow),(elbow,ridge)):
        d=Y*43.992
        folded(b,s,m,(a,a+d,v,v+d) if sign>0 else (a+d,a,v+d,v),m.tin,7)
        brace(b,a-Z*.579,v-Z*.579,1.913,1.676,m.milk[5])
        brace(b,a-Z*1.882,v-Z*1.882,.703,.772,c.ash[3])
        b.bore(a-Y*.248,v-Y*.248,.393,m.milk[6],7)
    b.bore(elbow-Y*.714,elbow+Y*44.112,.811,m.tin[3],9)
    x=32.+sign*15.183
    panes(b,x,4.769,37.334,7.371,7.028,m.milk,True,False)
    b.eased((x,4.416,36.673),(9.16,2.543,1.2),.328,m.milk[5])
b.bore((32.,1.583,57.651),(32.,46.331,57.651),1.097,m.tin[3],10)
s.bore((32.,1.515,58.718),(32.,46.359,58.718),.863,m.snow[6],10)
flue(b,s,m,48.548,33.,48.313,59.175,m.brick)
# Embossed cut pod with three gold seeds over the hayloft.
p=Vector((32.,4.242,44.075))
b.bore(p+Y,p-Y*.577,8.216,c.walnut[2],28)
b.hoop(p-Y*.602,7.864,.423,c.oak[5],axis=Y,n=28)
b.relief([(26.,39.413),(26.972,44.173),(30.208,47.143),(36.761,47.826),
          (38.244,48.878),(37.592,45.227),(34.117,41.082),(30.834,39.644)],3.857,.874,c.leaf[3])
b.bend([(26.25,2.89,39.513),(28.992,2.687,42.083),(32.147,2.688,44.027),
        (35.363,2.686,45.687),(37.721,2.921,47.993)],1.331,c.leaf[2],8)
for j in range(3):
    u=28.941+3.129*j
    v=41.998+1.846*j
    b.lathe((u,1.871,v),[(0.,1.497,c.oak[4]),(.729,1.527,c.sun[4]),
        (1.432,1.162,c.sun[5]),(1.624,.621,c.sun[6])],12,-Y)
# Half-load of beans parked beside a wheel chock and the long traces.
for j in range(3):
    b.eased((47.824,7.369,6.162+j*1.451),(18.773+.318*j,7.313+j*.356,1.311),
            .23,c.ash[3+j%2])
for u in (40.352,49.293,55.284):
    b.eased((u,3.311,7.513),(1.3,1.184,5.467),.216,c.walnut[3])
    b.knob((u,2.638,8.779),.318,c.gold)
b.eased((47.876,7.391,9.579),(19.972,8.376,.891),.261,c.oak[4])
for y in (2.143,12.513):
    center=Vector((47.29,y,4.711))
    b.hoop(center,4.394,.411,c.iron[2],axis=Y,n=24)
    b.hoop(center,3.983,.448,c.oak[4],axis=Y,n=24)
    for i in range(10):
        v=Vector((cos(i*tau/10),0,sin(i*tau/10)))
        b.bore(center,center+v*4.019,.257,c.oak[4],7)
    b.bore(center+Y,center-Y*1.33,1.111,c.walnut[3],10)
    b.knob(center-Y*1.317,.465,c.gold)
for j in range(3):
    for i in range(8-j):
        p=Vector((40.516+2.036*i+j*.848,5.073+j*2.175,9.678+.492*sin(2.41*i+j)))
        bead(b,p,Vector((.332,.196,2.14)),1.137,c.oak[3+i%2:6+i%2],8)
b.eased((51.214,2.165,.562),(2.275,2.946,1.116),.236,c.walnut[4])

m.finish()
export(MODELS/"northstar_furnishings"/"lindfarm.glb")
exhibit(scene,source,studio,c,"lindfarm",camera=(83.,-127.,84.),focus=(32.,24.,26.262),
        lens=52,snow_camera=(-51.,-118.,88.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
