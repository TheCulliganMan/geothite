"""Minneapolis • North Loop Co-op."""
from pathlib import Path
import sys
from math import cos, pi, sin, tau
from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_arcades import gallery
from northstar_art import MODELS, begin, export
from northstar_districts import courses, nameboard, outline, shopdoor
from northstar_housewares import HousePaint, Joinery, Y
from northstar_market import Market
from northstar_copper import metal_hip
from northstar_marine import wheel
from northstar_yard import exhibit


scene,source,studio=begin("Minneapolis • North Loop Co-op")
c=HousePaint()
m=Market(c)
b,s=m.body,m.s


m.enamel=c.iron
m.rect=(3.583,15.586,92.417,59.66)
m.eave=34.374
m.house(m.brick,m.ledge,m.tin,seed=447,arched=False,crown=c.iron)
gallery(m,22.836,30.658,5.192,16.589,n=5,bow=.45)
b.eased((56.,13.468,13.141),(21.859,5.791,25.829),.327,c.iron[2])
shopdoor(b,m,56.,10.361,c.teal,c.ash,z=1.935,double=True,glass=m.hot)
for x in (44.734,67.266):
    m.hanging(x,6.848,24.75,7.959)
for x in (3.742,40.557,71.443,92.331):
    b.eased((x,6.417,14.812),(2.689,3.544,29.524),.253,c.iron[3])
    for dz in (1.756,4.337,22.685,24.131):
        b.eased((x,6.436,dz),(3.466,4.423,1.813),.195,c.iron[2])
        for sign in (-1,1):
            b.knob((x+sign*.97,4.067,dz),.254,m.zinc)
    b.box(x,4.414,13.407,1.463,.644,16.749,c.iron[2])
b.box(48.,11.661,27.696,89.102,10.337,6.852,c.iron[2])
for j in range(17):
    u=6.511+5.188*j
    b.front((u,6.228,27.49),(4.627,.756,5.669),.418,c.oak[2])
    b.front((u,5.681,27.524),(3.993,.411,4.967),.261,m.hot if j%4 else m.cold)
    b.box(u,5.461,28.041,4.287,.527,.533,c.ash[3])
for j in range(2):
    v=23.241+1.114*j
    b.eased((48.,8.431,v),(92.363,12.969,1.271),.346,c.gold[4] if j else c.iron[1])
s.eased((48.,8.518,25.527),(92.336,12.696,1.141),.528,m.snow[6])
# Climbing cable in a pair of yellow hooks. The outer length is hitched
# twice around the iron pegs before dropping into the rope bin.
x,y=81.898,7.73
m.bay(x,14.813,m.tin,y=13.51,n=3,lit=True)
b.eased((x,y,2.266),(15.53,10.444,4.534),.331,c.oak[3])
b.eased((x,y,4.721),(16.027,10.639,.963),.362,c.oak[5])
for j in range(5):
    b.box(x+(j-2)*2.942,y-5.126,2.296,2.693,.691,3.339,c.walnut[4+j%2])
for j in (-1,1):
    u=x+j*3.41
    b.bend([(u,13.662,19.184),(u,4.776,19.184),(u,4.228,19.624),
            (u,4.228,20.937)],.453,c.gold[4],8)
for j in range(8):
    def knot(t):
        a=tau*t
        return Vector((x+(4.829+.227*cos(a*2))*cos(a),10.113-.637*j,
                       13.965+(5.112+.182*j)*sin(a)))
    b.bend([knot(i/32.) for i in range(33)],.462,c.oak[4+j%2],8)
for side in (-1,1):
    q=Vector((x+4.793*side,7.997,14.182))
    b.lathe(q,[(-1.379,2.867,m.sage[2]),(-.963,2.944,m.sage[3]),
               (.942,2.934,m.sage[4]),(1.219,2.896,c.gold[4])],12)
    b.knob(q-Y*2.899,.42,c.gold)
b.bend([(x-2.617,5.259,9.012),(x-2.163,4.152,6.17),(x-2.926,1.525,4.414),
        (x-2.894,1.51,3.137)],.421,c.oak[4],7)
b.bore((x-2.912,1.51,3.947),(x-2.894,1.51,2.372),.567,m.red[4],9)
# A broad brick machine house behind the two cogs, with an iron lintel.
outline(b,s,(4.257,9.13,91.743,60.956),33.569,2.587,m.tin[3],over=1.441,snow=m.snow[6])
courses(b,m,(4.754,12.268,53.791,58.791),34.347,56.586,m.brick,seed=411)
for side in (4.847,53.698):
    b.eased((side,12.731,44.276),(3.321,4.166,22.877),.576,m.ledge[4])
    b.eased((side,12.621,54.731),(4.637,5.496,2.853),.636,m.ledge[6])
for level in (55.713,57.111):
    outline(b,s,(3.174,9.536,55.371,60.291),level,1.681,m.tin[3 if level>56 else 2])
metal_hip(b,s,m,(2.157,9.115,56.41,61.538),58.933,9.616,19.776,6.137,m.tin,bays=11)
for j in range(3):
    for i in range(2):
        u=62.886+10.174*j
        v=21.177+21.062*i
        b.eased((u,v,36.355),(9.483,18.688,2.448),.667,m.tin[2])
        b.front((u,v-9.173,37.441),(7.421,2.947,2.676),.487,c.ash[3])
        for k in range(3):
            b.eased((u,v+5.658*(k-1),37.654),(8.418,5.298,1.731),.284,m.pane[4-(j+k)%2])
        s.eased((u,v,38.953),(9.221,17.863,1.024),.642,m.snow[6])
# The pitch circles are tangent. Twelve teeth on the driven shaft mesh with
# twenty on the winding drum. The small wheel begins half a tooth ahead.
for label,u,r,n,a,paint in (("Pinion",13.442,8.28,12,pi/12,m.zinc),
                             ("Drum",36.187,13.8,20,0.,c.gold)):
    rotor=Joinery(label,c)
    b.bore((u,14.33,51.264),(u,7.044,51.264),r*.521,c.iron[2],17)
    b.hoop((u,10.294,51.264),r*.689,.912,m.tin[3],axis=Y,n=24,sides=6)
    wheel(rotor,(u,7.412,51.264),r,n,a,spokes=5 if n==20 else 4,ink=paint)
    rotor.finish()
b.eased((71.479,9.239,36.354),(30.685,7.361,4.673),.538,c.iron[2])
for u in (56.686,86.272):
    b.bore((u,6.729,34.344),(u,6.728,44.512),.886,c.iron[3],8)
    b.bore((u,6.158,43.926),(u,13.927,35.583),.591,c.iron[2],8)
nameboard(b,m,"NORTH LOOP",59.621,2.597,30.06,.947,m.tin[1])
nameboard(b,m,"CO-OP",70.871,4.64,40.613,1.148,m.tin[1],c.sun[5])
m.finish()
export(MODELS/"northstar_furnishings"/"supplycoop.glb")
exhibit(scene,source,studio,c,"supplycoop",camera=(119.,-146.,92.),focus=(48.,26.,29.381),
        lens=51,snow_camera=(-42.,-149.,86.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={"drygoods":[("storeChest",16.882,8.523,5.431,-.073,.882)],
                    "merchants":[("mplsBallPair",29.226,8.664,5.431,.141,.886)]})
