"""Cordage, scarlet floats and a new knot above the Net House door."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Winona • Mender’s porch")
c=HousePaint()

from northstar_districts import District, courses, faces, lamp, nameboard, outline, seamed_roof, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_navigation import panes, rotate
from northstar_yard import exhibit

m=District(c)
tin=m.tin
snow=m.snow
lime=m.lime
milk=m.milk

from northstar_art import blade, ramp
from northstar_pitched import hip, pitch, ridge
from northstar_winona import FRONT, ROOF, WALL, dormer, fanlight, flowers, flue, porch

b=Joinery("Mender",c)
s=Joinery("MenderSnow",c)
v=Joinery("MenderBloom",c)
t=Joinery("Braid",c)
roof=m.sage
wood=ramp("Yellow cedar","3b201c 603325 83452d 9f603a b97443 cc8a53 e7b06c ffe1a1")
porch(b,s,m,wood,c.walnut,27.68)
hip(b,s,m,ROOF,27.68,8.32,11.6,roof,c.walnut)
flue(b,s,m,51.676,40.443,28.,39.6,m.brick)
dormer(b,s,m,15.38,28.129,7.471,roof,wood)
fanlight(b,m,24.,c.red,wood,12.579)

for x in (10.549,43.564):
    panes(b,x,FRONT-.863,7.732,7.32,10.311,milk,x>20,False)
    flowers(b,s,v,m,x,3.82,3.218,10.478,c.walnut,int(x))
    for sign in (-1,1):
        b.box(x+4.734*sign,FRONT-1.825,13.15,.736,1.037,12.242,roof[3])
lamp(b,m,33.91,FRONT-.931,14.15)
for x in (5.31,52.91):
    b.front((x,3.64,12.7),(1.693,2.421,25.4),.136,c.walnut[2],2)
    b.box(x,2.511,12.595,1.139,.521,22.94,wood[4])
    for z,h in ((1.184,2.342),(19.294,.764),(24.92,1.196)):
        b.eased((x,3.562,z),(2.331,2.729,h),.124,m.ledge[4] if z<3 else wood[5],n=2)
        b.knob((x,2.08,z),.293,m.tin)
    brace(b,(x,3.83,16.923),(x,3.83,21.74),1.858,1.462,wood[3])
b.box(29.19,3.85,25.784,49.336,1.946,1.161,c.walnut[2])

# Keep the net open. The repair cinches four shortened diamonds to a replacement cork.
x0,x1=5.316,52.902
dx=(x1-x0)/26
height=1.043
def line(i,j):
    u=i/26
    sag=4.*u*(1.-u)
    repair=max(0.,1.-abs(i-20)/3.)
    return Vector((x0+dx*i+.224*sin(j*1.263)*repair,
                   2.03-.625*sag+.173*sin(4.71*u+j*1.26),
                   25.287-j*height-1.013*sag+.329*repair*(1.-abs(j-2.)*.5)))
for i in range(27):
    for j in range(5):
        if (i+j)%2 or (j==4 and (i==0 or i==26)):continue
        p=line(i,j)
        if j!=4:
            for n in (-1,1):
                if not 0<=i+n<=26:continue
                q=line(i+n,j+1)
                knot=abs(i-20)+abs(i+n-20)<4
                t.bore(p,q,.135 if knot else .102,m.wheat[5] if knot else m.milk[4],6)
        if j!=4:
            bead(t,p+Z*.202,-Z*.438,.201,wood[3:5] if i!=20 else c.sun[4:6],5)
for j in (0,4):
    t.bend([line(i,j) for i in range(27)],.182,m.milk[4] if not j else c.walnut[3])
for i in range(1,27,3):
    p=line(i,0)
    ink=c.sun if i==19 else c.red
    t.lathe(p,[(-.812,.289,ink[1]),(-.581,.612,ink[3]),(.013,.703,ink[4]),
               (.238,.674,c.ivory[5]),(.627,.61,c.ivory[5]),(.798,.294,c.ivory[4]),
               (.835,.182,c.walnut[3])],10)
p=line(20,2)-Y*.106
for sign in (-1,1):
    t.bend([p-Y*.237,p+X*(.543*sign)-Z*.381,p+X*(.878*sign)-Z*.21,
            p+X*(.772*sign)+Z*.287,p+Z*.167-Y*.058],.124,c.sun[5],5)
t.hoop(p,.289,.149,c.sun[4],X,n=9,sides=6)
for x in (x0,x1):
    for j in range(3):t.hoop((x,3.4,21.027+.355*j),1.298,.159,m.milk[4],Z,n=11,sides=5)

# Tapered pot and a clipped evergreen on the lee side of the porch.
b.lathe((57.697,3.889,.01),[(0.,2.66,c.walnut[2]),(.427,2.711,c.walnut[4]),
        (3.02,2.999,c.walnut[3]),(3.128,3.223,c.walnut[1]),(3.74,3.24,wood[4]),
        (3.769,2.76,c.walnut[1])],12,smooth=False)
b.bore((57.71,3.798,3.51),(57.664,3.635,14.827),.585,c.walnut[3],7,.172)
for j in range(7):
    pt=Vector((57.721,3.93,4.52+j*1.737))
    w=2.857-j*.243
    for i in range(9):
        a=i*2.4+j
        leaf=ray(a)
        blade(b,pt+Z*1.052,leaf*w-Z*(1.+.16*sin(j)),Z.cross(leaf)*w*.476,
              Z*.862,c.leaf[1+(i+j)%2:4+(i+j)%2],True)
    if j%2==0:
        s.lathe(pt,[(.77,w*.83,snow[2]),(1.062,w*.89,snow[4]),(1.827,w*.34,snow[5]),
                (1.881,.14,snow[5])],n=9,smooth=False)
for piece in (b,s,v,t):piece.finish()
export(MODELS/"northstar_furnishings"/"netmender.glb")
exhibit(scene,source,studio,c,"netmender",camera=(86.,-104.,62.),focus=(32.,26.,17.86),
        width=1312,height=1006,lens=58,samples=17,snow_camera=(-34.,-86.,81.),
        summer_only=("MenderBloom",))
