"""Pine Country • Net duty."""
from pathlib import Path
import sys
from math import pi, sin, tau
from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import MODELS, begin, export
from northstar_farmstead import casting
from northstar_housewares import HousePaint, Y, Z
from northstar_storefronts import Storefront
from northstar_route_porches import bamboo, glass_float, workshop
from northstar_winona import flue
from northstar_districts import seamed_roof
from northstar_wintercraft import mitten
from northstar_bank_house import split_logs
from northstar_navigation import rotate
from northstar_yard import exhibit


scene,source,studio=begin("Pine Country • Net duty")
c=HousePaint()
m=Storefront(c,"Dwelling")
b,s=m.body,m.s



# Three generations of cork above a shake-clad net loft.
workshop(m,c.ash,m.blue,c.oak,634,wood="logs",eave=35.626)
m.bay(46.127,21.011,m.milk,z=10.578,h=14.858,y=14.022,n=3,bow=.776)
split_logs(m,8.713,5.582,8.441,n=4)
seamed_roof(b,s,m,(1.961,2.739,62.039,62.793),36.128,26.816,m.red,m.blue,bays=11)
flue(b,s,m,52.303,42.351,41.222,52.391,m.ledge)
b.eased((32.,4.789,40.421),(33.611,6.638,1.246),.412,c.oak[4])
for j in range(3):
    x=20.776+j*11.224
    v=45.044 if j!=1 else 46.071
    b.rotation=Matrix.Diagonal((1.,.651,1.))
    b.origin=Vector((x,3.466,v))
    glass_float(b,(0.,0.,0.),3.537 if j!=1 else 4.437,(m.red,c.sun,m.sage)[j])
    rotate(b)
    u=48.45 if j!=1 else 52.431
    b.bore((x,3.344,41.),(x,3.344,u),.347,c.oak[2],9)
b.front((32.,2.634,37.253),(34.187,2.612,4.12),.644,m.tin[2])
for j in range(3):
    pts=[(18.26+27.48*i/40,1.261,37.267+.185*(j-1)+.921*sin(tau*3*i/40))
         for i in range(41)]
    b.bend(pts,.133,m.milk[5],6)
# Four pairs hung up to dry. A bright replacement thumb on the
# shortest one sits closest to the door.
b.eased((46.536,5.686,22.808),(23.223,2.936,1.741),.324,c.oak[3])
for i,pal in enumerate((m.sage,c.sun,m.red,m.blue)):
    for j in (-1,1):
        u=37.936+5.647*i+j*1.248
        scale=.364+.052*i
        b.bore((u,6.184,22.692),(u,3.364,22.692),.184,c.gold[3],8)
        b.knob((u,3.764,22.692),.28,c.gold)
        mitten(b,(u,3.918,22.862),pal,scale,pi+j*.048,j,pattern=True,
               thumb=m.red if i==0 and j==-1 else None)
# Jointed casting rods, brass-and-enamel reels and the long-handled net.
for j in range(2):
    bamboo(b,(39.48+6.167*j,6.394,.792),25.842-4.417*j,-.181,m.red if j else m.sage)
b.eased((46.574,5.649,1.216),(22.847,7.77,2.354),.592,c.ash[3])
b.eased((46.574,2.186,2.246),(23.427,.933,.661),.182,c.ash[5])
for u in (36.282,56.557):
    b.eased((u,3.462,5.676),(1.361,1.391,7.493),.151,m.blue[3])
    b.knob((u,2.716,8.316),.373,c.gold)
b.bore((36.151,3.377,8.234),(56.716,3.377,8.234),.392,c.oak[5],9)
p=Vector((52.911,6.227,13.872))
b.hoop(p,4.436,.352,c.gold[4],axis=Y,n=24)
b.bore(p-Z*4.271,p-Z*12.411,.532,c.oak[4],9)
for j in range(-3,4):
    v=1.203*j
    d=(4.431**2-v*v)**.5
    for sgn in (-1,1):
        a=Vector((sgn*.707,0,.707))
        normal=Vector((-.707,0,sgn*.707))
        b.bend([p+a*(d*i/4)+normal*v+Y*(1.593*(1.-(i/4)**2)*d/4.431)
                for i in range(-4,5)],.105,c.wool[4],5)

m.finish()
export(MODELS/"northstar_furnishings"/"deckguru.glb")
exhibit(scene,source,studio,c,"deckguru",camera=(74.,-137.,84.),focus=(32.,28.,29.421),
        lens=52,snow_camera=(-40.,-132.,82.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={})
