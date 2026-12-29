"""Needle Cabin • The last sleeve."""
from pathlib import Path
import sys
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export, ramp
from northstar_districts import lamp, outline, shingled_pitch, shopdoor
from northstar_farmstead import brace, star
from northstar_housewares import HousePaint, Y
from northstar_storefronts import Storefront
from northstar_knitting import ball, sleeve
from northstar_navigation import rotate
from northstar_winona import flue
from northstar_yard import exhibit


scene,source,studio=begin("Needle Cabin • The last sleeve")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



# The roof faces down the clearing. Late-season red boards and ivory
# shutters echo the half-finished sleeve at the knitting bench.
wool=ramp("Cranberry wool","431323 74132a 9c123b bb2149 d83954 f5687b ff979c ffc8bf",.923)
m.eave=32.725
m.rect=(4.251,15.216,59.749,59.337)
m.house(m.red,m.ledge,m.milk,mode="wood",seed=184,arched=False,cornice=False)
m.bay(47.157,19.463,m.milk,z=8.632,h=14.842,y=13.337,n=3,bow=1.428)
m.bay(8.616,7.546,m.milk,z=8.741,h=14.774,y=12.232,n=2)
shopdoor(b,m,24.,9.413,c.juniper,m.milk,z=1.748,glass=m.hot)
b.box(24.,12.746,12.776,17.483,6.271,24.676,m.red[2])
for x in (14.764,33.236,58.664):
    b.eased((x,5.274,14.789),(2.426,2.938,29.628),.275,m.milk[4])
    b.eased((x,5.274,2.114),(3.457,3.719,4.226),.293,m.grey[3])
    for z in (4.367,23.681,26.132):
        b.eased((x,5.274,z),(2.923,3.415,1.148),.289,c.juniper[3])
        b.knob((x,3.5,z),.356,c.gold)
    for sign in (-1,1):
        if x>50 and sign>0:continue
        brace(b,(x,5.32,23.292),(x+sign*5.126,5.32,28.813),1.286,1.487,m.milk[4])
for j in range(6):
    b.eased((24.,3.043+j*1.107,1.753),(16.796,.993,.218),.086,c.ash[3+j%2])
lamp(b,m,33.295,3.601,15.362,m.sage)
m.planter(8.351,5.544,7.259,m.sage,level=3.948)
m.bench(47.064,19.173,6.843,c.ash)
# A ball remains attached to the stitches. A second one is on the floor
# where the end rolled past the bench.
for x in (39.427,48.667):
    b.bend([(x,4.641,27.773),(x,2.761,22.345),(x,2.761,15.268),
            (x,2.387,15.136),(x,2.217,15.658)],.193,c.gold[4],7)
sleeve(b,(44.047,2.782,15.526),7.67,10.973,m.sage,m.milk)
b.bend([(47.771,2.462,15.679),(49.927,2.163,11.732),(50.432,3.217,9.732),
        (51.393,4.414,8.398),(52.79,5.749,7.677)],.217,m.sage[5],7)
ball(b,(52.826,6.012,7.623),2.653,m.sage)
ball(b,(36.163,3.814,2.034),1.953,wool)
outline(b,s,(2.917,3.573,61.083,60.236),28.41,3.113,m.sage[2],over=.821)
outline(b,s,(2.882,3.443,61.118,60.427),31.321,1.339,m.milk[5],over=.81)
for j in range(13):
    x=4.771+j*4.535
    b.box(x,3.652,28.61,1.792,2.721,2.583,m.sage[4])
    star(b,(x,2.254,28.308),.732,m.milk)
shingled_pitch(b,s,m,(1.923,2.346,62.077,63.267),32.663,28.449,c.ash,m.sage,m.milk,seed=712)
flue(b,s,m,14.735,43.348,41.358,58.423,m.grey)
# The needle tips stand proud of the shingles, the yarn ball is held
# in a ring set into the face of the gable.
p=Vector((32.,5.013,45.838))
b.hoop(p-Y*1.314,8.534,.877,c.gold[3],axis=Y,n=36,sides=8)
b.rotation=Matrix.Diagonal((1.,.421,1.))
b.origin=p
ball(b,(0.,0.,0.),9.472,wool,needles=True)
rotate(b)

m.finish()
export(MODELS/"northstar_furnishings"/"needlework.glb")
exhibit(scene,source,studio,c,"needlework",camera=(73.,-121.,81.),focus=(32.,23.,27.935),
        lens=49,snow_camera=(-41.,-131.,96.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
