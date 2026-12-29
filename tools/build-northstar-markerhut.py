"""Border Pines • Both ways home."""
from pathlib import Path
import sys
from math import cos, pi, sin
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_arcades import fan, gallery
from northstar_art import MODELS, begin, export, ramp
from northstar_districts import faces
from northstar_housewares import HousePaint, X, Z
from northstar_storefronts import Storefront
from northstar_navigation import rotate
from northstar_ranger_huts import lodge, pine_mark, stack
from northstar_districts import shingled_pitch
from northstar_outpost import backpack, flask
from northstar_yard import exhibit


scene,source,studio=begin("Border Pines • Both ways home")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



ochre=ramp("Fresh blaze","592414 8a371e b04618 d96416 f57f22 ffad43 ffd475 fff597",.438)
lodge(m,m.sage,c.ash,ochre,1745,eave=38.981,logs=False)
for i in range(2):
    m.bay(47.793+27.841*i,19.323,m.milk,z=11.816,h=16.521,n=3,y=18.263,
          bow=1.891,lit=i==1)
shingled_pitch(b,s,m,(2.017,2.856,93.983,95.111),39.161,36.457,c.ash,m.sage,m.milk,seed=452)
stack(m,77.672,69.663,45.167,66.043,m.brick)
# A row of carved trees in the upper gallery. One lit lookout pane
# faces south and a barrel-shaped attic shutter closes either side.
m.enamel=m.tin
fan(b,m,48.,5.664,51.179,12.271,14.659,ochre)
for j in range(5):
    x=38.179+j*4.919
    b.box(x,5.874,47.319,4.715,2.322,7.943,m.hot if j%3 else m.pane[2])
    b.box(x-2.417,4.588,47.451,.784,1.081,8.971,ochre[4])
b.eased((48.,4.283,42.884),(27.281,3.381,1.322),.312,ochre[4])
for sign in (-1,1):
    for j in range(3):
        x=48.+sign*(16.411+5.981*j)
        pine_mark(b,(x,5.049,44.028),c.leaf,1.087-.184*j)
    u=48.+sign*23.287
    b.eased((u,4.356,40.633),(19.367,2.13,1.529),.354,c.oak[4])
    s.eased((u,4.173,41.599),(19.397,2.243,1.097),.513,m.snow[5])
# Reversible wooden markers hang by two rings from a common bracket.
# The arrow, its border and the screw heads are stamped on each side.
def blaze(x,y,z,side,angle):
    rotate(b,angle,(x,y,z))
    for u in (-5.981,5.981):
        b.hoop((u,0.,3.743),1.273,.273,c.iron[3],axis=X,n=12)
        b.bore((u,0.,4.671),(u,0.,7.647),.273,c.iron[2],7)
    pts=[(u*side,v) for u,v in ((-11.381,-3.522),(6.711,-3.522),
                                 (11.237,0.),(6.711,3.522),(-11.381,3.522))]
    b.relief(pts,.821,1.642,c.oak[4])
    for turn in (1,-1):
        b.relief([(u*.931,v*.814) for u,v in pts],.931*turn+.18,.362,ochre[4])
        b.relief([(u*side,v) for u,v in ((-6.486,-.563),(3.931,-.563),
                   (3.034,-2.134),(8.292,0.),(3.034,2.134),(3.931,.563),(-6.486,.563))],
                 1.171*turn+.153,.347,m.milk[6])
        b.bore((-8.781*side,.815*turn,0.),(-8.781*side,1.397*turn,0.),.451,c.gold[3],8)
    rotate(b)
blaze(47.738,7.248,26.637,-1,.193)
blaze(75.482,7.248,26.637,1,-.213)
# Slashed bench top, wet brush, spare cans and a returned pack.
for j in range(2):
    for u in (39.155,57.146):
        b.eased((u,8.66+j*7.222,8.238),(1.672,1.817,6.341),.158,c.oak[3])
    b.eased((48.161,8.316+j*5.042,11.831),(22.724,4.841,1.431),.317,c.ash[4+j])
for j,pal in enumerate((ochre,m.milk)):
    u=42.348+7.431*j
    b.lathe((u,10.611,12.558),[(0.,2.791,c.iron[3]),(.53,2.896,c.iron[5]),
            (.814,2.723,pal[4]),(5.338,2.723,pal[4]),(5.661,2.88,c.iron[4]),
            (5.996,2.891,c.iron[5]),(6.113,2.477,c.iron[6]),(5.472,2.477,c.iron[1]),
            (5.381,2.321,pal[4])],14)
    b.bend([(u+2.766*cos(i*pi/11),10.561-1.86*sin(i*pi/11),
            16.466+2.701*sin(i*pi/11)) for i in range(12)],.151,c.iron[5],6)
b.rotation=Matrix.Rotation(.193,3,"Z")
b.origin=Vector((55.437,11.281,13.226))
b.eased((0.,-1.561,0.),(1.981,3.276,1.271),.211,ochre[4])
b.eased((0.,.329,0.),(2.144,.997,1.427),.261,c.iron[5])
b.bore((0.,.721,0.),(0.,5.514,0.),.512,c.oak[4],8)
rotate(b)
backpack(b,(73.697,11.835,5.108),ochre)
flask(b,(82.825,11.137,5.108),m.red)

m.finish()
export(MODELS/"northstar_furnishings"/"markerhut.glb")
exhibit(scene,source,studio,c,"markerhut",camera=(132.,-177.,123.),focus=(48.,42.,33.915),
        lens=51,snow_camera=(-51.,-172.,128.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
