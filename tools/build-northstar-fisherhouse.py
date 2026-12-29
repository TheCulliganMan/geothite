"""Leech Lake • The diarist's gauge."""
from pathlib import Path
import sys
from math import cos, pi, sin, tau
from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_arcades import fan
from northstar_art import MODELS, begin, export, ramp
from northstar_farmstead import brace, star
from northstar_housewares import HousePaint, Joinery, X, Y, Z
from northstar_storefronts import Storefront
from northstar_bank_house import bank_house
from northstar_copper import folded, metal_hip
from northstar_winona import flue
from northstar_yard import exhibit


scene,source,studio=begin("Leech Lake • The diarist's gauge")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s


m.pine=ramp("Oiled spruce","182226 22372f 294634 34604b 477752 749665 97b776 c4d7a5")
bank_house(m,m.pine,c.oak,m.red,174,logs=False,eave=31.58)
m.bay(47.362,21.278,m.milk,z=8.519,h=13.224,n=3,bow=.576,y=13.361)
m.planter(8.454,4.568,8.121,m.red)
for x in (36.334,58.978):
    b.eased((x,8.116,14.744),(2.316,3.237,29.451),.281,c.oak[2])
    for z in (2.086,23.231):
        b.eased((x,8.183,z),(2.813,4.281,2.998),.347,m.grey[4] if z<5. else c.iron[2])
        b.knob((x,6.049,z),.34,c.gold)
for j in range(8):
    u=6.204+7.37*j
    b.front((u,7.129,25.764),(7.173,7.433,5.227),.341,m.pine[2+j%2])
    b.box(u,3.53,25.981,6.532,.46,3.77,m.hot if j%3==2 else m.cold)
    b.box(u,3.218,25.981,.674,.512,3.995,c.walnut[3])
b.eased((32.,7.249,28.86),(58.467,9.77,1.677),.552,c.ash[4])
for x in (14.679,33.321,58.978):
    b.box(x,6.213,24.93,1.913,3.538,7.926,c.oak[3])
    b.eased((x,6.212,23.111),(3.184,4.274,1.177),.251,c.ash[5])
    b.knob((x,4.194,22.129),.341,c.gold)
metal_hip(b,s,m,(1.818,2.181,62.182,45.819),31.919,11.431,16.661,14.751,m.sage,
          bays=12,seed=739)
flue(b,s,m,50.328,32.679,37.721,50.315,m.brick)
# Dormer for the landing chart. Notched white eaves lean out over an inset
# stained fanlight and the barge boards follow both slopes to their ends.
b.front((24.,12.721,35.891),(20.438,11.775,8.919),.321,m.pine[4])
b.relief([(12.281,39.328),(35.719,39.328),(24.,47.438)],19.451,12.982,c.walnut[2])
m.enamel=m.tin
fan(b,m,24.,6.567,36.824,8.773,6.73,m.milk)
for j in range(5):
    x=16.887+3.557*j
    b.box(x,6.349,34.275,3.228,1.171,4.483,m.hot if j%2 else m.cold)
    b.box(x-1.751,5.569,34.275,.734,.817,4.864,m.milk[5])
for sign in (-1,1):
    lo=Vector((24.+sign*12.413,3.538,39.552))
    q=Vector((24.,3.538,48.427))
    d=Y*18.525
    folded(b,s,m,(lo,lo+d,q,q+d) if sign>0 else (lo+d,lo,q+d,q),m.tin,5)
    brace(b,lo-Z*.714,q-Z*.714,1.323,1.931,m.milk[5])
star(b,(24.,3.127,43.938),2.21,c.gold)
# Eight-point brass rose and raised red north tip over the four bearings.
x,y,z=35.173,21.383,61.423
b.lathe((x,y,45.218),[(0.,4.117,m.sage[2]),(2.142,4.516,m.sage[3]),
         (3.281,3.617,c.gold[4]),(4.195,2.066,m.sage[3]),(5.477,.841,c.gold[4]),
         (16.885,.493,m.tin[2])],16)
for angle in (0.,pi*.5,pi,pi*1.5):
    v=Vector((cos(angle),sin(angle),0.))
    q=Vector((x,y,50.296))
    b.bore(q,q+v*12.991,.443,m.tin[3],8)
    b.knob(q+v*12.758+Y*.746,.876,c.gold)
center=Vector((x,y-1.337,z))
b.hoop(center,8.747,.613,c.gold[4],axis=Y,n=32,sides=7)
b.hoop(center,7.991,.244,m.tin[1],axis=Y,n=32,sides=6)
for k in range(8):
    a=pi*k/4.
    d=X*sin(a)+Z*cos(a)
    side=X*cos(a)-Z*sin(a)
    r=11.871 if not k%2 else 8.382
    def cut(u):
        p=center+d*(1.238+(r-1.238)*u)
        w=1.572*(1.-.946*u)*(1. if k%2==0 else .737)
        return [p+v*w for v in (side,-Y, -side,Y)]
    ring=cut(0.)
    for t in (.558,1.):
        end=cut(t)
        ink=m.red if k==0 and t==1. else c.gold if k%2==0 else m.sage
        for j in range(4):
            k1=(j+1)%4
            b.panel([ring[j],end[j],end[k1],ring[k1]],ink[(5,2,4,3)[j]])
        ring=end
    b.panel(ring[::-1],c.gold[3])
b.lathe(center,[(-1.991,2.132,c.gold[1]),(1.284,2.417,c.gold[3]),(1.512,2.211,c.gold[5]),
                (1.621,1.584,m.tin[1]),(2.154,1.45,c.teal[4]),(2.352,.861,c.teal[6])],15,axis=-Y)
# Hang the same measuring rope over the bucket that appears in the diary.
x,y=46.158,6.924
b.bore((36.16,y,21.412),(59.116,y,21.412),.678,c.iron[2],10)
for j in range(12):
    b.hoop((40.219+j*.758,y,21.412),2.037,.422,c.oak[4+j%2],axis=X,n=14,sides=6)
for u in (39.299,49.498):
    b.bore((u-.317,y,21.412),(u+.317,y,21.412),3.331,c.ash[3],16)
b.lathe((54.869,6.47,21.412),[(.043,3.669,m.tin[2]),(.754,3.783,c.gold[3]),
        (1.139,3.293,m.tin[3]),(1.644,2.678,m.hot)],15,axis=-Y)
for j in range(10):
    a=j*tau/10.
    b.bore((54.869+2.076*sin(a),4.742,21.412+2.076*cos(a)),
           (54.869+2.689*sin(a),4.719,21.412+2.689*cos(a)),.176,c.walnut[1],6)
brace(b,(54.869,4.628,21.412),(55.987,4.628,23.352),.329,.463,m.red[2])
b.knob((54.869,4.426,21.412),.45,c.gold)
b.bend([(x-2.818,y-2.041,21.631),(x-2.641,y-2.213,19.83),(x-.764,y-1.001,18.157),
        (x,y,16.87),(x,y,13.197)],.533,c.oak[5],8)
b.lathe((x,y,13.11),[(-.818,.613,c.ash[2]),(-.527,.892,c.oak[4]),(.677,.792,c.oak[4]),
        (.916,.712,c.ash[2]),(1.129,.566,c.ash[3])],10)
for j in range(4):
    b.hoop((x,y,12.714+.334*j),.832,.184,c.walnut[3],n=11,sides=6)
# The bead starts buried in this knot. An optional second phase descends
# to the floor of the pail while the handrail and winch stay still.
for label,dx in (("FirstDrop",-.11),("SecondDrop",.118)):
    drop=Joinery(label,c)
    drop.lathe((x+dx,y,13.111),[(-.521,.163,c.teal[3]),(-.407,.331,c.teal[5]),
        (-.173,.394,c.teal[6]),(.213,.234,c.teal[4]),(.741,.043,c.teal[5])],10)
    drop.finish()
# Coopered pail with a pivoting bail against the back rim.
b.eased((x,7.542,.497),(11.921,10.773,.996),.467,c.walnut[2])
b.lathe((x,y,1.004),[(0.,3.224,c.walnut[2]),(.337,3.491,c.oak[3]),(6.194,4.362,c.ash[4]),
       (6.637,4.472,c.oak[5]),(6.648,3.891,c.ash[5]),(.816,3.098,c.walnut[2])],18)
for j in range(18):
    a=tau*j/18.
    d=Vector((cos(a),sin(a),0.))
    q=Vector((x,y,1.272))
    b.bore(q+d*3.429,q+Z*6.268+d*4.416,.103,c.walnut[2],6)
for v in (2.335,6.994):
    b.hoop((x,y,v),3.421+.154*(v-1.),.33,m.tin[2],n=18,sides=7)
b.bend([(x+4.273*cos(pi*j/16),y+3.319*sin(pi*j/16),6.729+3.454*sin(pi*j/16))
        for j in range(17)],.224,c.iron[2],7)
for j in range(5):
    for a in (-1,1):
        b.box(55.617+.337*a,4.215,6.21+2.341*j,.527,.668,1.941,c.wool[3] if j%2 else m.red[3])
b.eased((55.627,4.845,10.898),(2.769,1.263,19.994),.325,c.oak[3])
b.box(55.398,4.141,3.38,1.082,.494,4.811,m.red[3])
for i in range(15):
    b.box(56.49,4.027,3.731+i*.921,1.088 if i%3==0 else .684,.39,.241,c.walnut[1])
m.finish()
export(MODELS/"northstar_furnishings"/"fisherhouse.glb")
exhibit(scene,source,studio,c,"fisherhouse",camera=(94.,-126.,85.),focus=(32.,19.,35.118),
        lens=48,snow_camera=(-41.,-119.,82.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
