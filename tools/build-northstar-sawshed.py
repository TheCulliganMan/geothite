"""Route 2 • Second shelf by the saw."""
from pathlib import Path
import sys
from math import sin
from mathutils import Matrix

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export
from northstar_districts import lamp, outline, shopdoor
from northstar_farmstead import brace
from northstar_housewares import HousePaint, Joinery, Z
from northstar_storefronts import Storefront
from northstar_bank_house import split_logs
from northstar_copper import folded
from northstar_winona import flue
from northstar_yard import exhibit


scene,source,studio=begin("Route 2 • Second shelf by the saw")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



m.eave=33.728
m.rect=(4.358,15.675,91.642,59.206)
m.house(c.ash,m.ledge,m.blue,mode="wood",seed=812,arched=False,cornice=False)
shopdoor(b,m,40.,9.48,m.red,m.blue,z=1.941,glass=m.hot,double=True)
b.box(40.,13.145,13.673,21.424,7.081,26.55,c.walnut[2])
for j in range(5):
    b.eased((40.,3.371+j*1.145,1.968),(19.318,1.111,.197),.087,c.oak[4+j%2])
m.bay(16.482,21.103,m.milk,z=8.522,h=14.684,y=10.121,n=3,bow=.737)
split_logs(m,16.124,4.554,19.842,n=7)
for u in (4.51,28.724,51.276,91.424):
    b.eased((u,5.238,15.64),(3.192,3.873,31.266),.217,m.blue[3])
    b.eased((u,5.352,2.487),(4.212,4.661,4.946),.379,m.grey[4])
    for z in (5.248,24.171,28.229):
        b.eased((u,5.21,z),(3.496,4.242,1.596),.206,c.ash[2])
        b.knob((u,3.044,z),.363,c.gold)
    for j in (-1,1):
        if not 0<u+8*j<96:continue
        brace(b,(u,5.352,24.57),(u+j*6.921,5.352,30.772),1.592,1.852,c.ash[3])
for x in (28.724,51.276):lamp(b,m,x,4.568,14.429,m.tin)
# Split roof with a glazed north light and a long drip edge.
outline(b,s,(2.375,3.868,93.625,60.217),29.146,3.311,c.ash[2],over=.482)
outline(b,s,(2.047,3.352,93.953,60.736),32.024,1.691,m.blue[4],over=.782)
for x in (4.369,91.631):
    b.prism([(x-1.,2.361,33.484),(x-1.,61.939,33.484),
             (x-1.,33.744,57.376),(x-1.,33.744,44.33)],(2.,0.,0.),c.ash[3])
    for j in range(3):
        y=39.511+j*5.129
        b.box(x,y,41.238,2.489,3.447,7.566-j*1.982,m.hot)
for ends in [((1.703,2.123,33.739),(94.297,2.123,33.739),
              (1.703,34.573,44.873),(94.297,34.573,44.873)),
             ((94.297,62.056,33.739),(1.703,62.056,33.739),
              (94.297,32.134,57.996),(1.703,32.134,57.996))]:
    folded(b,s,m,ends,m.blue,14)
b.eased((48.,35.659,49.261),(88.534,5.731,15.282),.337,c.walnut[2])
for j in range(11):
    x=9.253+j*7.749
    b.front((x,32.462,50.644),(7.183,1.17,10.783),.252,c.oak[4])
    b.box(x,31.798,50.598,6.137,.443,9.456,m.hot if j%5 else m.cold)
    b.box(x,31.527,49.944,6.337,.32,.642,c.oak[3])
    b.box(x-1.32,31.493,52.802,.456,.309,5.223,c.oak[3])
b.eased((48.,32.071,44.736),(89.772,4.472,1.447),.351,m.milk[4])
b.eased((48.,32.179,56.981),(92.931,3.911,1.637),.371,m.milk[5])
flue(b,s,m,82.667,46.879,39.273,58.486,m.brick)
b.origin.z=-1.741
# A long ripsaw hangs above the door. Each tooth, the fastening rivets,
# the grip cutout and its lanyard are separate profiles.
b.front((40.,3.226,30.19),(29.799,2.267,10.271),1.236,c.walnut[2])
b.front((40.,1.999,30.19),(28.338,.438,8.993),.826,m.blue[2])
b.relief([(29.103,30.238),(29.103,31.717),(47.347,32.693),(47.347,29.167)],
         1.814,.373,c.iron[6])
for j in range(15):
    x=29.184+1.196*j
    z=30.336-.061*(x-29.184)
    b.relief([(x,z+.164),(x+.845,z-1.161),(x+1.369,z+.131)],1.827,.397,c.iron[6])
for path in (((46.147,27.781),(48.41,30.219),(46.791,32.983),(49.55,32.983),
               (52.483,31.648),(51.86,29.261),(49.119,27.781)),
             ((49.559,29.369),(48.925,31.454),(50.594,31.361),(50.8,30.146))):
    inner=len(path)==4
    b.relief(path,1.152 if inner else 1.822,.384 if inner else .739,
             c.walnut[1] if inner else c.oak[4])
for x in (28.167,47.631,52.76):b.knob((x,1.311,30.473),.447,c.gold)
b.origin.z=0.
# Workshop doors open onto two shelves, a saw bench and cut boards.
b.box(71.436,14.171,15.05,36.621,4.882,25.916,c.walnut[1])
for z in (9.112,16.548,23.991):
    b.eased((71.412,10.453,z),(36.846,7.134,1.276),.251,c.ash[4])
for j in range(7):
    x=57.431+j*4.712
    if j==2:
        # A shining disc in its square paper sleeve, on the second shelf.
        b.front((x,9.836,19.772),(5.362,2.421,5.437),.428,c.ivory[4])
        b.bore((x,8.763,19.872),(x,8.513,19.872),2.138,c.ivory[2],20)
        disc=Joinery("CutDisc",c)
        disc.bore((x,8.828,19.872),(x,8.331,19.872),2.116,c.sky[5],18)
        disc.bore((x,8.331,19.872),(x,8.136,19.872),.727,c.gold[4],14)
        disc.finish()
        continue
    b.lathe((x,9.508,17.188),[(0.,1.868,c.iron[2]),(.494,1.894,c.iron[5]),
          (4.069+(j%3)*.586,1.846,(m.red,c.juniper,c.sun)[j%3][3]),
          (4.177+(j%3)*.586,1.991,c.iron[4]),(4.518+(j%3)*.586,1.917,c.iron[5])],10)
for j in range(6):
    b.eased((72.462,8.618,10.262+.922*j),(26.397+1.407*sin(j),3.888,.838),
            .16,c.oak[3+j%3],turn=Matrix.Rotation(.043*sin(j*3.81),3,"Z"))
for u in (60.827,81.385):
    for v in (2.621,6.369):
        for sign in (-1,1):
            brace(b,(u+sign*3.462,v,.413),(u-sign*.568,v,8.689),1.284,1.487,c.ash[4])
            b.knob((u,v-.777,7.186),.291,c.gold)
b.eased((71.367,4.502,9.051),(34.782,6.815,1.492),.296,c.oak[4])
b.eased((76.457,3.916,10.619),(18.113,4.907,1.649),.298,c.ash[5])

m.finish()
export(MODELS/"northstar_furnishings"/"sawshed.glb")
exhibit(scene,source,studio,c,"sawshed",camera=(105.,-152.,79.),focus=(48.,29.,26.442),
        lens=51,snow_camera=(-35.,-147.,98.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
