"""North Shore • One more minute."""
from pathlib import Path
import sys
from math import cos, pi, sin
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export
from northstar_districts import faces, nameboard, outline
from northstar_housewares import HousePaint, X, Y, Z
from northstar_storefronts import Storefront
from northstar_navigation import rotate
from northstar_bank_house import bank_house, split_logs
from northstar_copper import metal_hip
from northstar_shore_food import cheddar
from northstar_yard import exhibit


scene,source,studio=begin("North Shore • One more minute")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



# Alder cabin and working cheese racks. Seven broad louvers in the
# monitor, with daylight behind the blades and a capped double flue.
bank_house(m,c.ash,m.red,c.oak,353,eave=32.954)
split_logs(m,8.457,5.21,8.823,n=3)
m.bay(47.651,22.66,m.milk,z=8.144,h=15.734,y=12.292,n=4,bow=.532)
metal_hip(b,s,m,(1.678,2.291,62.322,46.071),33.002,10.577,14.334,12.521,m.tin,bays=9)
chamber=(12.711,16.328,51.289,31.843)
outline(b,s,chamber,44.215,1.336,m.red[2],over=.451)
b.eased((32.,24.081,50.576),(37.462,14.258,10.954),.433,c.walnut[0])
for a,p,span in faces(chamber):
    rotate(b,a,p)
    bays=3 if span>30 else 1
    for i in range(bays+1):
        b.eased((span*i/bays,-.294,50.779),(1.76,2.078,10.552),.201,m.red[4])
    for i in range(7):
        b.eased((span*.5,-.649,46.579+1.281*i),(span,2.224,.684),.173,
                c.ash[3+i%2],n=2,turn=Matrix.Rotation(.424,3,"X"))
    rotate(b)
outline(b,s,chamber,55.024,1.333,m.red[4],over=1.048)
metal_hip(b,s,m,(10.12,13.982,53.88,34.233),56.267,6.094,6.639,5.351,m.tin,bays=6)
for x in (24.831,39.169):
    b.lathe((x,24.116,60.924),[(0.,4.012,m.tin[2]),(.96,4.013,m.tin[2]),
           (1.758,2.973,m.tin[3]),(6.708,2.973,m.tin[3]),(6.929,3.414,c.gold[3]),
           (7.591,3.414,c.gold[4]),(7.603,2.583,m.tin[0])],16)
    for j in range(4):
        p=Vector((x+3.001*cos(j*pi*.5),24.116+3.001*sin(j*pi*.5),68.171))
        b.bore(p,p+Z*2.943,.207,m.tin[3],6)
    b.lathe((x,24.116,70.966),[(0.,4.34,m.tin[2]),(.672,4.34,m.tin[3]),
           (2.242,.324,m.red[4]),(2.814,.372,c.gold[5])],16)
    s.lathe((x,24.116,71.516),[(0.,4.201,m.snow[4]),(.486,4.227,m.snow[5]),
           (2.042,.971,m.snow[6])],16)
nameboard(b,m,"CHEESE",45.748,3.073,26.574,1.044,c.walnut[1],c.sun[6],c.oak[4])
for u in (36.732,58.416):
    b.eased((u,4.847,14.544),(1.628,2.821,28.955),.187,m.red[4])
    for v in (3.386,21.54):
        b.front((u,4.656,v),(2.201,3.027,2.743),.239,c.iron[2])
        b.knob((u,2.989,v),.347,c.gold)
for i in range(3):
    z=5.473+5.521*i
    for j in range(5):
        b.eased((47.666,2.019+1.811*j,z),(25.393,1.68,1.041),.214,c.oak[4-j%2])
    b.eased((47.666,1.332,z-.572),(25.409,1.057,.863),.147,c.walnut[2])
    for j in range(2):
        cheddar(b,(42.197+j*10.973,5.347,z+.521),3.949,-2.018+.183*(i-j),
                dark=(i+j)%2)
# The timer is almost back at the red detent.
p=Vector((23.761,4.349,26.984))
for i,r in enumerate((4.954,4.692,4.244,3.921)):
    b.bore(p-Y*(i*.581),p-Y*(i*.581+1.195),r,(m.tin[1],m.red[3],c.gold[4],m.milk[6])[i],28)
for i in range(12):
    a=i*pi/6
    v=Vector((sin(a),0,cos(a)))
    b.bore(p+v*2.859-Y*2.97,p+v*3.479-Y*2.97,.179,m.red[3] if i==0 else c.iron[2],7)
b.relief([(23.209,26.716),(24.331,26.716),(23.227,29.982)],1.376,.291,m.red[4])
b.knob((23.761,1.058,26.984),.662,c.gold)

m.finish()
export(MODELS/"northstar_furnishings"/"smokehouse.glb")
exhibit(scene,source,studio,c,"smokehouse",camera=(91.,-125.,87.),focus=(32.,27.,34.655),
        lens=48,snow_camera=(-51.,-118.,87.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
