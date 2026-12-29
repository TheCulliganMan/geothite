"""Baptism River • Ryan's cabin."""
from pathlib import Path
import sys
from math import cos, sin, tau
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export, ramp
from northstar_farmstead import brace, star
from northstar_housewares import HousePaint, Y
from northstar_storefronts import Storefront
from northstar_bank_house import bank_house, split_logs
from northstar_copper import folded
from northstar_districts import lake_chair, shingled_pitch
from northstar_winona import flue
from northstar_yard import exhibit


scene,source,studio=begin("Baptism River • Ryan's cabin")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s


m.shake=ramp("Sunset shakes","301627 481c27 702224 8d3526 ab4b2f ca6b43 e08757 ffb974",.858)
bank_house(m,c.ash,m.sage,c.oak,487,eave=33.628)
m.bay(46.623,18.343,m.milk,z=9.727,h=14.792,n=3,bow=1.113,y=12.136)
m.planter(8.761,5.533,8.481,m.sage,level=3.475)
split_logs(m,52.446,8.061,11.872,n=4)
lake_chair(b,41.369,5.867,.067,-.117,m.red,.612)
for u in (35.216,58.262):
    b.eased((u,11.474,17.252),(2.331,2.276,15.628),.281,m.sage[2])
    for i in range(6):
        b.box(u,10.289,11.127+i*2.117,2.636,.745,1.387,m.sage[4])
    b.knob((u,9.849,22.421),.287,c.gold)
for j in range(12):
    x=4.37+5.02*j
    b.box(x,9.443,27.645,4.839,9.517,7.166,c.walnut[2+j%2])
b.eased((32.,6.752,30.012),(59.179,5.393,1.624),.321,m.sage[3])
# Door roof projects over the boarding, with brass pins and cut ends.
for u in (14.674,33.326):
    brace(b,(u,5.29,19.818),(u,5.29,25.479),1.488,2.182,m.sage[4])
b.relief([(12.633,24.843),(35.367,24.843),(24.,29.712)],7.831,4.881,c.walnut[2])
for j in (-1,1):
    lo=(24.+j*12.176,2.21,24.62)
    hi=(24.,2.21,30.852)
    a=Vector(lo)
    q=Vector(hi)
    depth=Y*11.72
    folded(b,s,m,(a,a+depth,q,q+depth) if j>0 else (a+depth,a,q+depth,q),m.sage,4,seed=4+j)
    brace(b,(a.x,2.333,a.z-.876),(q.x,2.333,q.z-.91),1.327,1.168,c.oak[5])
b.bore((24.,2.111,30.471),(24.,13.934,30.471),.756,m.sage[4],9)
star(b,(24.,2.612,26.594),1.951,c.gold)
shingled_pitch(b,s,m,(1.622,1.382,62.378,46.432),33.814,24.814,c.walnut,m.shake,m.milk,
               seed=17,thaw=.285)
flue(b,s,m,49.517,31.462,40.832,54.163,m.grey)
# Six small copper fittings on the six board ends. Read from the river
# toward the eastern firs, in order of Ryan's original final party.
def badge(u,z,partner):
    q=Vector((u,3.934,z))
    b.rotation=Matrix.Scale(.911,3)
    b.origin=q-b.rotation@q
    b.lathe(q,[(-1.013,3.156,c.walnut[1]),(.413,3.294,c.gold[2]),
                (.767,2.981,c.gold[4]),(.783,2.541,m.sage[1])],12,axis=-Y)
    x,y,v=q-Y*.901
    def mark(points,ink):
        b.relief([(x+a,v+h) for a,h in points],y+.187,.426,ink)
    if partner=="Paddarray":
        mark([(-.324,2.177),(1.548,2.177),(.24,.273),(1.673,.287),
              (-.946,-2.181),(-.221,-.429),(-1.532,-.396)],c.sun[5])
    if partner=="Gloamowl":
        b.bore((x-.204,y+.193,v),(x-.204,y-.137,v),1.91,c.iris[6],16)
        b.bore((x+.538,y-.119,v+.452),(x+.538,y-.281,v+.452),1.692,m.sage[1],16)
    if partner=="Mosquitan":
        mark([(-1.811,-1.512),(-1.512,.297),(-.321,1.479),(1.847,1.743),
              (1.45,-.532),(.391,-1.43)],c.leaf[4])
        b.bore((x-1.515,y-.37,v-1.562),(x+1.312,y-.37,v+1.267),.211,c.leaf[1],7)
    if partner=="Waywolf":
        star(b,(x,y,v),2.309,c.paper)
    if partner=="Borealynx":
        mark([(-1.891,-1.657),(-1.521,.571),(-.69,-.127),(.42,2.266),
              (.952,.49),(1.61,.871),(1.758,-1.327),(.633,-1.996)],m.red[5])
        b.relief([(x-.862,v-1.821),(x+.327,v+.731),(x+.897,v-1.821)],y-.189,.244,c.sun[5])
    if partner=="Crappeller":
        for j in (-1,1):
            b.bend([(x+k*.582,y-.152,v+.71*j+.368*sin(k*1.499))
                    for k in range(-3,4)],.313,c.teal[6],7)
for name,x in zip(("Paddarray","Gloamowl","Mosquitan","Waywolf","Borealynx","Crappeller"),
                                (15.569,22.168,28.694,35.306,41.832,48.431)):
    badge(x,36.674,name)
    b.rotation=Matrix.Identity(3)
    b.origin=Vector()
# Round amber gable window. Each pane has a separate frame, so its four
# lights remain visible under the drifting shade of the ridge.
x,y,z=32.,4.426,46.572
for i,r in enumerate((7.421,6.946,6.467,5.719)):
    b.bore((x,y+1.624-.641*i,z),(x,y+.722-.641*i,z),r,
           (c.walnut[1],c.gold[4],m.sage[3],m.warm)[i],32)
for k in range(4):
    a=tau*k/4
    b.bore((x,2.948,z),(x+5.894*cos(a),2.948,z+5.894*sin(a)),.41,c.walnut[2],8)
b.hoop((x,2.788,z),3.163,.212,c.oak[4],axis=Y,n=24,sides=6)
b.knob((x,2.644,z),.941,c.gold)
m.finish()
export(MODELS/"northstar_furnishings"/"ryans.glb")
exhibit(scene,source,studio,c,"ryans",camera=(74.,-114.,71.),focus=(32.,20.,28.934),
        lens=53,snow_camera=(-30.,-116.,79.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
