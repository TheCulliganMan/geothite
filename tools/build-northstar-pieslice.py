"""North Shore • a slice of blueberry."""
from pathlib import Path
import sys
from math import pi
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export, ramp
from northstar_districts import nameboard
from northstar_farmstead import star
from northstar_housewares import HousePaint, X
from northstar_storefronts import Storefront
from northstar_navigation import panes
from northstar_districts import shingled_pitch
from northstar_shore_food import lattice
from northstar_winona import flue
from northstar_yard import exhibit


scene,source,studio=begin("North Shore • a slice of blueberry")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



berry=ramp("Bilberry roof","111735 202047 312b66 423f88 5056a7 7275c2 878ccb abacd7",.72)
cream=m.milk
m.eave=34.43
m.rect=(3.611,15.931,60.389,59.358)
m.house(cream,m.ledge,berry,mode="wood",seed=767,crown=berry,arched=False)
m.door(berry,m.red,light=True)
shingled_pitch(b,s,m,(1.972,2.088,62.028,63.343),34.427,24.347,cream,berry,cream,seed=382)
flue(b,s,m,53.237,46.316,35.713,51.962,m.brick)
m.bay(9.151,8.762,berry,z=7.665,h=15.891,y=11.725,bow=.577)
m.planter(8.631,5.463,8.892,berry,level=4.247)
# Serving window. The case has a bowed brass frame with separate upper
# and lower shelves and a little white plate under each pie.
m.bay(46.662,23.253,berry,z=6.914,h=17.855,y=13.274,n=3,bow=.425)
m.hood(46.73,13.298,25.062,25.926,11.325,3.537,m.red,cream,n=7)
b.front((46.677,9.199,2.882),(24.235,11.885,5.646),.636,berry[2])
for x in (41.014,52.395):
    b.front((x,3.314,2.846),(10.791,.732,4.445),.469,berry[4])
    b.front((x,2.991,2.877),(9.831,.382,3.611),.369,berry[2])
    star(b,(x,2.687,2.848),1.614,c.gold)
for i in range(3):
    z=5.985+5.724*i
    b.eased((46.684,8.071,z),(25.202,12.61,.791),.581,cream[5] if i==1 else c.oak[3])
    b.eased((46.684,2.041,z+.034),(24.137,.557,.393),.193,c.gold[4])
    if i==2:continue
    for j in range(2):
        x=40.894+11.719*j
        b.lathe((x,7.653,z+.385),[(0.,3.847,c.ivory[3]),(.384,5.02,c.ivory[6]),
                                  (.65,4.978,c.ivory[5])],16)
        lattice(b,(x,7.653,z+1.025),4.439)
for x in (35.174,46.654,58.134):
    b.bore((x,2.405,6.198),(x,2.405,17.326),.317,c.gold[3],8)
    b.knob((x,2.43,16.882),.483,c.gold)
# Match the enamel badge to the real lattice and crimp on the pies below.
for i,r in enumerate((10.364,9.982,9.418)):
    b.bore((32.,5.736-.689*i,45.423),(32.,4.277-.689*i,45.423),
           r,(berry[1],c.gold[5],berry[2])[i],40)
b.rotation=Matrix.Rotation(pi*.5,3,"X")
b.origin=Vector((32.,5.158,45.423))
lattice(b,(0,0,0),8.842,sign=True)
b.rotation=Matrix.Identity(3)
b.origin=Vector()
nameboard(b,m,"PIE",24.,2.538,30.627,1.194,berry[2],cream[6],c.gold[4])
for sign in (-1,1):
    x=32.+sign*13.816
    panes(b,x,5.119,36.37,6.761,6.398,berry,True,True)
    b.eased((x,4.467,35.892),(8.213,2.586,1.149),.238,cream[4])
    b.bore((x,3.347,35.918),(x,2.496,35.918),.361,c.gold[4],8)

m.finish()
export(MODELS/"northstar_furnishings"/"pieslice.glb")
exhibit(scene,source,studio,c,"pieslice",camera=(75.,-127.,82.),focus=(32.,29.,27.619),
        lens=53,snow_camera=(-41.,-122.,91.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
