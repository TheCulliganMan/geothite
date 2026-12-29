"""Eli’s cabin • A following wind."""
from pathlib import Path
import sys
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export
from northstar_districts import lamp, shopdoor
from northstar_farmstead import brace
from northstar_housewares import HousePaint, Z
from northstar_storefronts import Storefront
from northstar_navigation import rotate
from northstar_stalls import kiosk
from northstar_bluff_stores import paddle
from northstar_districts import seamed_roof
from northstar_winona import flue
from northstar_yard import exhibit


scene,source,studio=begin("Eli’s cabin • A following wind")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



# Single-bay return above the water. The two painted paddle blades
# have different shoulders, one long enough for ELI and one for BIRCHIT.
kiosk(m,m.blue,m.milk,m.ledge,152,eave=31.668)
shopdoor(b,m,24.,8.791,c.oak,m.milk,z=1.722,glass=m.hot)
b.box(24.,10.975,12.924,17.178,4.31,24.207,c.walnut[2])
m.bay(47.225,21.942,m.milk,z=8.273,h=14.379,y=10.734,n=3,bow=1.111)
m.bay(8.671,7.477,m.milk,z=8.356,h=14.376,y=10.571,n=2,bow=.549,lit=False)
for i in range(4):
    b.eased((24.,4.541+i*1.092,1.755),(16.893,1.042,.216),.083,c.ash[4+i%2])
for u in (14.665,33.334,59.922):
    b.lathe((u,4.999,.046),[(0.,1.782,m.ledge[2]),(3.632,1.782,m.ledge[4]),
             (3.671,1.311,c.ash[2]),(4.861,1.249,c.ash[3]),
             (5.438,1.481,c.sun[4]),(6.338,1.163,c.oak[3]),
             (22.837,1.013,c.oak[4]),(23.916,1.331,c.oak[5]),
             (24.349,1.331,c.walnut[2]),(27.627,1.996,c.walnut[3])],
             8,smooth=False)
    for sign in (-1,1):
        if u>55 and sign>0:continue
        brace(b,(u,5.092,22.65),(u+sign*5.223,5.092,27.563),1.072,1.633,c.oak[4])
lamp(b,m,33.358,4.017,15.531,m.tin)
m.planter(8.393,4.541,7.419,c.oak,level=2.914)
seamed_roof(b,s,m,(1.947,2.116,62.053,30.615),31.946,18.838,m.red,m.milk,bays=6)
flue(b,s,m,51.856,22.278,35.371,48.413,m.brick)
paddle(b,m,31.621,2.122,36.777,-1.239,m.sage,1.214)
paddle(b,m,32.631,1.173,37.648,1.157,m.blue,.851)
b.knob((32.,.933,37.082),.481,c.gold)
# A bread board and the empty seconds bowl along the low window.
for u in (38.133,54.533):
    for v in (2.633,9.123):
        b.eased((u,v,3.469),(1.448,1.6,6.953),.262,c.walnut[2])
b.eased((46.32,5.877,5.712),(19.839,7.113,1.857),.243,c.oak[3])
b.eased((46.32,5.914,7.093),(21.319,9.675,1.113),.327,c.ash[5])
b.eased((42.364,5.571,7.864),(10.683,7.479,.483),.884,c.oak[4])
b.rotation=Matrix.Rotation(.223,3,"Z")@Matrix.Diagonal((1.531,1.,1.))
b.origin=Vector((42.373,5.493,8.106))
b.lathe((0.,0.,0.),[(0.,2.263,c.oak[2]),(.637,2.857,c.oak[3]),
         (1.722,2.683,c.sun[2]),(2.832,1.626,c.sun[3]),(3.023,.649,c.oak[4])])
for x in (-1.,0.,1.):
    b.bend([(x+.086*k,k*.657,3.061-.145*k*k-.123*x*x) for k in range(-2,3)],.251,c.sun[6],7)
rotate(b)
b.lathe((52.317,5.633,7.669),[(0.,1.456,c.sky[2]),(.369,2.291,c.teal[3]),
         (1.729,3.42,c.teal[4]),(2.584,3.542,c.teal[5]),
         (2.739,3.472,c.ivory[6]),(2.682,3.187,c.ivory[5]),(1.766,3.093,c.ivory[4]),
         (.561,1.39,c.ivory[4])],20)

m.finish()
export(MODELS/"northstar_furnishings"/"lakecabin.glb")
exhibit(scene,source,studio,c,"lakecabin",camera=(75.,-114.,71.),focus=(32.,15.,23.791),
        lens=55,snow_camera=(-24.,-114.,73.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
