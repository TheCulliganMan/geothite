"""Brainerd • Canoe camp."""
from pathlib import Path
import sys
from math import atan2, cos, pi, sin, tau
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_arcades import fan, gallery, lantern, lantern_stoop
from northstar_art import MODELS, begin, export, ramp
from northstar_districts import courses, faces, lamp, nameboard, outline, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_housewares import HousePaint, Joinery, X, Y, Z
from northstar_market import Market
from northstar_navigation import panes, rotate
from northstar_townclock import clock, set_time
from northstar_yard import exhibit


scene,source,studio=begin("Brainerd • Canoe camp")
c=HousePaint()
m=Market(c)
b,s=m.body,m.s
tin,stone,gold=m.tin,m.lime,c.gold


from northstar_canoe import canoe
from northstar_copper import metal_hip
from northstar_market import display
from northstar_stalls import kiosk

m.enamel=c.juniper
kiosk(m,c.oak,c.walnut,m.ledge,875)
m.door(c.walnut,c.juniper,light=True,lanterns=False)
m.window(c.walnut,m.sage,n=4,bow=.771,h=15.626,slats=True)
m.corner(c.ash,n=2,bow=.612,lit=False,flowers=False)
for u in (4.127,13.77,34.23,60.27):
    b.lathe((u,5.823,0.),[(0.,1.447,m.tin[1]),(3.221,1.522,m.tin[3]),(4.156,1.711,m.tin[3]),
        (4.63,1.243,c.oak[2]),(23.593,1.058,c.oak[3]),(24.317,1.472,c.oak[5]),
        (24.586,1.396,c.walnut[2]),(26.169,1.397,c.walnut[3])],8,smooth=False)
    for v in (6.674,22.793):
        b.hoop((u,5.823,v),1.212,.218,c.walnut[2],n=10,sides=6)
for u in (13.77,34.23):
    lamp(b,m,u,5.732,17.123,m.tin)
b.eased((32.,7.779,24.314),(58.957,9.996,1.813),.572,c.walnut[3])
for j in range(11):
    u=5.338+5.346*j
    b.front((u,3.775,26.735),(4.888,.928,3.248),.482,c.oak[3])
    b.front((u,3.236,26.719),(4.239,.426,2.771),.412,m.hot if j%4 else m.cold)
# Cedar portage display sits lengthwise in two felted saddles on the ridge.
metal_hip(b,s,m,(1.626,2.472,62.374,30.548),31.018,8.044,10.191,5.962,m.tin,
          bays=9,seed=16)
for x in (20.432,47.568):
    b.eased((x,16.742,37.061),(2.928,18.237,2.669),.369,c.oak[4])
    for j in (-1,1):
        a=16.742+j*7.014
        b.bore((x,a,37.123),(x,a,43.464),.746,c.walnut[2],9)
        b.hoop((x,a,42.561),.764,.152,c.gold[4],n=11,sides=6)
        b.bore((x,16.742,38.724),(x,a,40.587),.824,m.tin[3],9)
        b.bore((x,a,37.214),(x,a-.289*j,34.221),.839,c.walnut[2],9)
    # Shoulder straps buckle below the gunwale, clear of the seat webbing.
    b.bend([(x,9.793,41.927),(x,9.648,45.964),(x,10.832,46.68),(x,22.406,46.68),
            (x,23.747,45.964),(x,23.891,41.927)],.372,c.ash[2],8)
    b.front((x,9.331,41.593),(2.031,.721,2.214),.326,c.gold[4])
    b.front((x,8.911,41.572),(1.271,.469,1.584),.218,c.walnut[2])
b.rotation=Matrix.Scale(1.637,3)
b.origin=Vector((34.,16.742,38.49))
canoe(b,m.red)
rotate(b)
# Keep the merchant's satchel on the door axis, leaving the east bay for lettering.
m.sign(24.,37.914,y=3.648,scale=.788,paint=m.sage)
for u in (21.491,26.509):
    b.bore((u,4.828,36.144),(u,7.414,31.169),.638,c.walnut[3],8)
nameboard(b,m,"CAMP",46.768,2.484,29.188,.987,c.walnut[1],m.milk[6])
for u in (36.786,56.75):
    b.bore((u,4.638,30.735),(u,6.652,31.536),.626,c.walnut[3],8)
star(b,(8.206,1.921,27.173),2.692,c.gold)

m.finish()
export(MODELS/"northstar_furnishings"/"brainerdgear.glb")
exhibit(scene,source,studio,c,"brainerdgear",camera=(87.,-115.,74.),focus=(32.,14.,25.61),
        lens=54,snow_camera=(-22.,-114.,74.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references=display(("Pack","Chest")))
