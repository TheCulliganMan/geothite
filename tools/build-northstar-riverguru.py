"""Minnesota River • Mark of last spring."""
from pathlib import Path
import sys
from math import pi, sin
from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export
from northstar_districts import outline
from northstar_farmstead import casting
from northstar_housewares import HousePaint, Joinery, Z
from northstar_storefronts import Storefront
from northstar_route_porches import bamboo, glass_float, workshop
from northstar_winona import flue
from northstar_copper import metal_hip
from northstar_yard import exhibit


scene,source,studio=begin("Minnesota River • Mark of last spring")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



# Dark timber up to the old high water mark. The mud line follows all
# four sides of the building and the still visible porch posts.
workshop(m,m.sage,c.ash,m.red,38,wood="logs",eave=34.427)
m.bay(46.397,21.267,m.milk,z=10.138,h=14.423,y=14.484,n=3,bow=.681)
for v in (5.877,6.421):
    outline(b,s,(3.856,16.146,60.144,59.962),v,.313,c.ash[2] if v<6 else c.ash[4],over=.628)
for u in (14.574,33.426,58.871):
    b.eased((u,6.566,6.368),(2.737,3.113,.321),.243,c.ash[5])
m.planter(7.988,5.887,8.498,c.oak)
metal_hip(b,s,m,(1.91,2.032,62.09,62.042),34.497,12.526,21.738,18.213,m.blue,bays=11)
flue(b,s,m,51.614,38.137,41.631,59.386,m.brick)
# Paired floats on a copper davit above the transom.
b.front((28.637,16.797,46.116),(28.226,15.422,16.641),1.043,c.oak[3])
for j in range(10):
    b.box(16.254+2.752*j,8.807,46.155,2.603,.593,15.732,c.ash[2+j%2])
outline(b,s,(13.829,4.661,43.444,25.583),53.769,1.61,c.oak[4],over=.648,snow=m.snow[5])
b.eased((28.654,7.757,41.23),(29.111,5.338,1.146),.336,c.oak[5])
for j,x in enumerate((22.68,34.739)):
    b.bore((x,9.491,53.996),(x,2.768,53.996),.38,c.gold[4],8)
    b.knob((x,2.961,53.996),.45,c.gold)
    glass_float(b,(x,6.261,46.296),4.338,(m.red,c.sun)[j])
# Tie all the diamond knots to one sagging mesh. The cream cord on
# the lower edge is the row replaced after the flood.
net=Joinery("Mended",c)
def knot(i,j):
    t=i/16.
    return Vector((33.444+25.402*t,4.256-.673*sin(pi*t),
                   21.424-j*.944-1.371*sin(t*pi)))
for j in range(10):
    for i in range(j%2,17,2):
        p=knot(i,j)
        ink=c.wool[5] if j>=8 else c.ash[5]
        for side in (-1,1):
            if 0<=i+side<=16:net.bore(p,knot(i+side,j+1),.109,ink,5)
for j in (0,10):
    net.bend([knot(i,j) for i in range(17)],.192,c.wool[5 if j else 3],6)
for i in (1,4,7,10,13,15):
    p=knot(i,0)
    net.bore(p-Z*.693,p+Z*.619,.522,m.red[4] if i==10 else c.oak[4],8)
net.finish()
bamboo(b,(55.638,8.791,.098),30.47,-.312,m.sage)
# The worn casting float and two spares lie in the front tray.
b.eased((45.741,5.442,2.316),(16.428,7.217,4.616),.751,m.blue[2])
b.eased((45.741,5.442,4.882),(16.996,7.581,.638),.452,c.oak[4])
for j,x in enumerate((40.527,45.74,50.927)):
    b.hoop((x,4.634,5.236),1.272,.254,c.wool[5],n=12)
    glass_float(b,(x,4.631,6.559),1.736,(m.red,m.blue,c.sun)[j])
    if j==2:
        for i in range(3):
            b.bore((x-.647+.642*i,3.152,7.284),(x-.488+.53*i,2.934,7.416),.243,c.oak[4],6)

m.finish()
export(MODELS/"northstar_furnishings"/"riverguru.glb")
exhibit(scene,source,studio,c,"riverguru",camera=(79.,-132.,81.),focus=(32.,28.,27.312),
        lens=54,snow_camera=(-41.,-127.,98.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
