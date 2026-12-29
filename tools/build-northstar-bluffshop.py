"""Winona Mart, a glazed brick corner store with the street clock set into its blue hip."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Winona • Market under the clock")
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

from northstar_districts import awning
from northstar_carving import oval

b=Joinery("Bluffshop",c)
s=Joinery("BluffshopSnow",c)
v=Joinery("BluffshopBloom",c)
from northstar_market import river, satchel
indigo=river()
awningblue=ramp("Sailcloth","142546 164675 1e598a 21699e 308fc8 50add1 99d4db",.921)
brass=c.gold
rect=(3.168,10.546,60.832,59.47)
deck=(1.92,8.126,62.08,60.872)
outline(b,s,deck,0.,1.865,m.ledge[3])
courses(b,m,rect,1.849,29.174,row=2.377,step=6.244,seed=219)
outline(b,s,rect,2.539,.766,lime[5],over=1.042)
outline(b,s,(2.341,6.24,61.659,61.421),26.834,2.154,indigo[2],over=.487)
outline(b,s,(2.571,6.49,61.429,61.612),28.57,.571,c.gold[4],over=1.379)
outline(b,s,(2.126,6.12,61.874,61.82),29.096,.98,indigo[4],over=.753)
for j,(a,p,w) in enumerate(faces(rect)):
    if j==0:continue
    rotate(b,a,p)
    for i in range(3):
        x=w*(i*2+1)/6.
        panes(b,x,0.,7.631,8.847,11.733,lime,(i+j)%2==1)
        b.box(x,-.731,5.592,10.711,1.146,1.553,indigo[2])
        for k in range(6):
            b.box(x+(k-2.5)*1.612,-1.354,5.571,1.272,.211,1.142,indigo[3+k%2])
    for i in (0.,w):
        b.box(i,0.,14.97,2.714,1.384,23.72,lime[5])
        for k in range(5):
            b.box(i,-.126,4.388+k*4.837,4.129,1.481,2.116,lime[4+k%2])
    rotate(b)

shopdoor(b,m,24.,9.892,indigo,brass,z=1.753,double=True)
panes(b,8.722,9.617,6.287,6.674,13.91,brass,True,False)
for x in (13.246,34.854):
    lamp(b,m,x,8.336,14.986,tin)
# Double-depth display, with fluted brass mullions and a split awning.
b.front((44.17,9.638,13.288),(17.921,2.832,19.362),.687,indigo[2])
b.front((44.17,8.262,13.383),(16.413,.411,17.748),.341,m.pane[2])
for i in range(4):
    x=38.146+i*4.032
    b.box(x,7.972,14.021,3.896,.221,15.517,m.pane[3+i%2])
    b.box(x,7.817,19.966,3.883,.172,3.437,m.warm)
    b.box(x-1.932,7.691,13.582,.379,.694,17.613,brass[4])
for z in (4.682,17.895,22.117):
    b.eased((44.173,7.681,z),(17.197,1.291,.691),.341,brass[5])
b.eased((44.193,5.818,2.944),(16.362,7.791,3.574),.462,indigo[3])
b.eased((44.193,5.818,4.848),(16.793,7.822,.543),.367,indigo[1])
b.eased((44.193,5.818,5.173),(16.979,7.967,.366),.275,brass[5])
for i in range(3):
    b.front((38.883+5.31*i,1.898,2.804),(4.672,.37,2.792),.284,indigo[4])
    b.knob((38.887+5.31*i,1.674,3.341),.347)
for i,x in enumerate((8.02,57.032)):
    flowers(b,s,v,m,x,4.188,2.146,8.273,indigo,i+47)

for x in (4.186,13.931,34.038,52.52,59.712):
    b.box(x,9.361,14.64,.974,1.684,24.421,brass[4])
    b.eased((x,9.287,24.147),(1.724,2.318,1.943),.237,indigo[3])
awning(b,s,m,32.,9.324,26.731,59.429,7.686,3.337,13,awningblue,milk,brass)
nameboard(b,m,"MART",24.,3.122,26.557,.699,indigo[2],milk[6],brass[4])
# The source pennant to the right of the display.
x=56.827
b.bore((x-3.62,7.437,21.84),(x+3.62,7.437,21.84),.227,brass[4])
for k in (-1,1):
    b.bore((x+k*2.619,7.439,21.854),(x+k*2.619,10.38,22.335),.18,brass[2],6)
    b.knob((x+k*3.468,7.43,21.84),.364,brass)
b.relief([(x-2.995,13.97),(x,11.42),(x+2.995,13.97),(x+2.995,21.71),(x-2.995,21.71)],
         7.525,.286,c.red[3])
star(b,(x,7.109,16.934),1.979,milk)
hip(b,s,m,(1.098,5.016,62.902,62.804),30.513,11.075,16.636,indigo,brass,seed=23)

# Clock drum set in a gabled, copper-capped dormer.
from northstar_townclock import clock, set_time

x=14.56
b.box(x,13.257,36.856,18.415,16.507,13.892,indigo[2])
b.relief([(x-9.154,43.772),(x+9.154,43.772),(x,49.28)],21.37,16.41,indigo[3])
b.eased((x,5.115,31.897),(21.139,4.184,1.256),.431,brass[3])
b.eased((x,5.066,32.631),(20.738,4.331,.421),.267,brass[5])
for sign in (-1,1):
    e=Vector((x+sign*10.692,3.628,44.418))
    a=Vector((x,3.628,50.079))
    d=Y*18.32
    edge=(e+d,e,a+d,a) if sign<0 else (e,e+d,a,a+d)
    pitch(b,s,m,*edge,tin,brass,w=3.714,h=2.637,cut=.194)
    brace(b,e-Z*.473,a-Z*.473,1.319,1.086,brass[5])
    b.eased((x+sign*8.671,4.829,38.034),(1.396,2.532,11.324),.227,indigo[5])
    b.box(x+sign*8.667,4.17,42.987,1.961,1.662,.872,brass[4])
ridge(b,s,m,(x,3.628,50.079),(x,21.876,50.079),tin,.642)
at=(x,2.821,39.84)
plate=clock(b,m,at,5.821,"MarketDial")
star(b,(x,4.67,47.982),.871,brass)

# Octagonal sign on its own brackets, with raised enamel satchel and studs.
satchel(b,44.24,5.394,36.96,indigo,brass,milk)

for piece in (b,s,v):piece.finish()
export(MODELS/"northstar_furnishings"/"bluffshop.glb")
set_time(c,plate,at,5.821,10,13)
exhibit(scene,source,studio,c,"bluffshop",camera=(87.,-113.,72.),focus=(32.,24.,22.715),
        width=1320,height=1036,lens=58,samples=17,snow_camera=(-35.,-97.,83.),
        summer_only=("BluffshopBloom",),
        references={"provisions":[("storeHarvest",40.057,4.982,5.357,-.086,.593),
                                   ("storePreserves",48.37,5.892,5.359,.087,.647)]})
