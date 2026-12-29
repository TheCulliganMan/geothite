"""Driftless • Forty summers."""
from pathlib import Path
import sys
from math import cos, sin, tau
from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export
from northstar_housewares import HousePaint, Z
from northstar_storefronts import Storefront
from northstar_route_porches import bamboo, glass_float, workshop
from northstar_winona import flue
from northstar_districts import lake_chair, shingled_pitch
from northstar_yard import exhibit


scene,source,studio=begin("Driftless • Forty summers")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



workshop(m,m.sand,m.sage,c.ash,8,eave=33.167)
m.bay(47.134,21.338,m.milk,z=8.566,h=14.814,y=13.326,n=3,bow=1.076)
m.planter(8.512,5.921,8.337,m.sage)
shingled_pitch(b,s,m,(1.921,2.423,62.079,63.176),33.117,23.484,c.ash,m.sage,m.milk,seed=952)
flue(b,s,m,51.121,45.189,37.41,51.166,m.ledge)
# One old float still in service. The line exits a ring fastened
# into the ridge plate and lays slack against the wood at its foot.
b.bore((32.,6.411,43.782),(32.,2.711,43.782),1.161,c.oak[3],10)
glass_float(b,(32.,5.881,42.248),5.441,m.red)
b.bore((32.,5.621,52.421),(32.,1.646,52.421),.373,c.gold[4],9)
b.knob((32.,1.764,52.421),.452,c.gold)
for sign in (-1,1):
    for j in range(2):
        pts=[]
        for i in range(16):
            u=i/15.
            v=36.937+3.117*j+1.616*cos(u*tau*1.34)
            pts.append((32.+sign*(6.312+9.042*u),4.864,v))
        b.bend(pts,.454,m.milk[5],7)
# Weathered chair, a basket of spare corks and an unreeled cane pole.
lake_chair(b,41.384,6.467,.098,-.104,m.red,.736)
p=Vector((54.116,6.138,.128))
b.lathe(p,[(0.,3.085,c.ash[3]),(4.948,4.218,c.oak[3]),(5.551,4.286,c.oak[4]),
           (5.669,3.721,c.ash[2]),(4.666,3.625,c.walnut[2])],18)
for j in range(6):
    b.hoop(p+Z*(.761+j*.898),3.348+j*.177,.243,c.oak[3+j%2],n=18,sides=5)
for j in range(3):
    a=j*tau/3
    glass_float(b,p+Vector((1.782*cos(a),1.782*sin(a),5.486)),1.494,
                (m.sage,c.sun,m.blue)[j])
bamboo(b,(51.616,8.711,3.273),26.301,-.247,c.iron,reel=False)
b.bend([(45.346,8.711,28.762),(44.319,8.357,23.119),(43.413,7.418,19.301),
        (43.138,6.941,16.936)],.101,c.wool[4],6)

m.finish()
export(MODELS/"northstar_furnishings"/"driftguru.glb")
exhibit(scene,source,studio,c,"driftguru",camera=(79.,-131.,79.),focus=(32.,27.,25.916),
        lens=53,snow_camera=(-42.,-127.,86.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
