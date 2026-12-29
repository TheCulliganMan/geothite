"""Saint Paul • Riverside Supplies."""
from pathlib import Path
import sys
from math import cos, pi, sin, tau
from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export
from northstar_districts import nameboard
from northstar_farmstead import brace
from northstar_housewares import HousePaint, X, Y, Z
from northstar_market import Market
from northstar_art import stalk
from northstar_copper import folded
from northstar_districts import shingled_pitch
from northstar_market import display
from northstar_winona import flue
from northstar_yard import exhibit


scene,source,studio=begin("Saint Paul • Riverside Supplies")
c=HousePaint()
m=Market(c)
b,s=m.body,m.s


m.enamel=c.teal
m.eave=34.41
m.house(c.ash,m.ledge,c.walnut,mode="wood",seed=718,crown=c.teal,arched=False)
m.door(c.walnut,m.red,light=True,lanterns=False)
m.window(c.teal,c.ash,n=4,h=16.375,bow=1.777,slats=True)
m.corner(m.sand,n=2,h=13.222,bow=1.28,lit=True,flowers=False)
for x in (3.818,13.221,34.779,60.191):
    b.lathe((x,4.733,0.),[(0.,1.257,m.tin[2]),(2.921,1.392,m.tin[2]),(4.23,1.424,c.oak[3]),
             (21.591,1.138,c.ash[3]),(22.779,1.393,c.oak[4]),(24.734,1.679,c.walnut[3])],9,
             smooth=False)
    for j in range(4):
        b.hoop((x,4.733,6.142+j*.491),1.417,.257,c.wool[4+j%2],n=11,sides=6)
for x in (15.973,32.027):
    m.hanging(x,6.827,23.453,6.861)
for j in range(3):
    b.eased((32.,7.728,23.346+.869*j),(60.344,10.927,.926),.254,
            c.teal[3+j] if j!=1 else c.gold[4])
b.box(32.,8.653,27.981,58.216,8.31,5.813,m.sage[1])
for j in range(14):
    u=4.939+4.165*j
    b.front((u,4.267,27.693),(3.918,.783,4.677),.441,c.oak[4])
    b.front((u,3.871,27.759),(3.33,.341,3.917),.373,m.hot if j%3 else m.cold)
b.eased((24.,6.287,24.754),(19.841,4.36,1.531),.416,c.walnut[3])
nameboard(b,m,"RIVERSIDE",24.,2.051,28.881,.851,c.teal[1],m.milk[6])
# The clay roof and folded green shed share a valley to the right of the door.
folded(b,s,m,[(62.478,7.611,34.539),(62.478,61.938,34.539),
               (32.621,7.611,46.541),(32.621,61.938,46.541)],m.sage,11)
b.relief([(30.252,33.619),(61.172,33.619),(61.172,34.407),(30.252,46.812)],
         61.487,51.991,c.ash[2])
def rake(u):
    return 33.971+(62.478-u)*.402
for j in range(9):
    a=30.291+j*3.428
    q=a+3.28
    b.relief([(a,33.876),(q,33.876),(q,rake(q)),(a,rake(a))],10.012,1.833,c.oak[3+j%2])
brace(b,(31.792,7.53,46.248),(62.682,7.53,33.924),1.631,1.452,m.sage[3])
shingled_pitch(b,s,m,(1.676,6.448,46.324,62.161),34.187,17.489,c.oak,m.red,c.ash,seed=628,thaw=.256)
flue(b,s,m,36.774,42.328,43.064,51.613,m.grey)
for x in (12.334,35.666):
    b.front((x,8.629,37.326),(5.932,1.891,6.832),.426,c.walnut[2])
    b.front((x,7.651,37.318),(4.763,.487,5.824),.29,m.hot)
    b.box(x,7.379,37.316,5.339,.456,.576,c.ash[4])
# A brass hand reel bolts to both cheeks and carries the line up through
# each guide on the bent cane. A striped cork hangs over the east display.
x,y,z=23.988,4.518,46.697
b.lathe((x,y,z),[(-3.178,7.273,c.walnut[1]),(-.482,7.676,c.walnut[2]),(.46,7.814,c.gold[4]),
        (.977,7.453,c.gold[5]),(1.438,6.732,m.tin[2]),(1.994,6.127,c.teal[2]),
        (2.063,4.982,c.wool[4]),(2.094,3.762,c.wool[4]),(2.208,3.669,m.tin[3])],27,axis=-Y)
for i in range(9):
    a=tau*i/9
    u=x+5.992*cos(a)
    h=z+5.992*sin(a)
    b.bore((u,y-1.673,h),(u,y-2.267,h),.519,c.gold[5],10)
for r in (4.261,4.694,5.043):
    b.hoop((x,y-2.051,z),r,.191,c.wool[6],axis=Y,n=26,sides=6)
brace(b,(x,1.937,z),(x-2.881,1.937,z-3.981),1.082,.86,c.gold[4])
for u,h in ((x,z),(x-2.881,z-3.981)):
    b.bore((u,1.979,h),(u,.639,h),.969,c.walnut[2],11)
    b.bore((u,.674,h),(u,.419,h),.577,c.gold[5],10)
def point(t):
    return Vector((6.642+49.291*t,7.284,42.693+18.641*t+5.639*sin(pi*t)))
cane=[point(i/24) for i in range(25)]
stalk(b,cane,[1.186-.864*i/24 for i in range(25)],c.oak[4],9)
for j in range(11):
    b.bore(point(j/43.),point((j+.976)/43.),1.745,c.walnut[2+j%2],10)
for u in (.28,.493,.639,.767,.927,.997):
    b.bore(point(u-.009),point(u+.008),1.544-.864*u,c.gold[4],9)
    b.hoop(point(u)-Z*1.141,.746,.189,m.tin[2],axis=X,n=10,sides=6)
cord=[Vector((26.553,2.816,49.284))]
cord.extend(point(u)-Z*1.399 for u in (.493,.639,.767,.927,.997))
cord.append(Vector((55.764,7.263,52.109)))
b.bend(cord,.174,c.wool[5],6)
b.lathe((55.764,7.263,42.849),[(-1.693,.23,c.gold[2]),(.073,.518,c.gold[3]),
        (.576,1.554,c.teal[1]),(2.21,2.437,c.teal[3]),(3.717,2.774,m.milk[6]),
        (4.643,2.691,m.red[4]),(6.187,1.874,m.red[5]),(6.721,.39,m.red[4]),
        (9.677,.271,c.gold[4])],17)
for j in range(2):
    u=.053+.166*j
    p=point(u)
    b.bore(p,Vector((p.x,7.284,33.371)),1.198,c.walnut[2],8)
    b.hoop(p,1.793,.36,c.gold[4],axis=point(u+.01)-p,n=14,sides=7)
m.finish()
export(MODELS/"northstar_furnishings"/"rivershop.glb")
exhibit(scene,source,studio,c,"rivershop",camera=(87.,-111.,81.),focus=(32.,27.,29.438),
        lens=48,snow_camera=(-33.,-111.,87.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references=display(("Flasks","Letters")))
