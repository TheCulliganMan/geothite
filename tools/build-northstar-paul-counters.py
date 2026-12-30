"""Saint Paul • window service on West Seventh and in Lowertown."""
from math import cos, pi, sin
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import ramp
from northstar_districts import seamed_roof
from northstar_housewares import X, Y, cup
from northstar_navigation import panes
from northstar_pitched import hip
from northstar_residences import Home
from northstar_winona import flue


def loaf(b, center, size):
    crust = b.c.oak
    shape = [(-2.72,.35,2),(-2.55,.77,3),(-2.02,1.176,4),(-1.239,1.32,5),
             (.776,1.313,5),(1.888,1.239,5),(2.473,.841,4),(2.73,.285,3)]
    b.lathe(center,[(x*size,r*size,crust[i]) for x,r,i in shape],14,axis=X)
    # Three cuts across the crown, with an amber lip at the open crumb.
    for x in (-1.31,0.,1.31):
        def cut(t):
            return Vector(center)+Vector((x+.273*t,-1.262*cos(t),1.282*sin(t)))*size
        for y,dye in ((.083,crust[2]),(-.031,b.c.paper[5])):
            b.bend([cut(j*.307-.59)+Y*y*size for j in range(9)],.171*size,dye,7)


def bakery():
    m = Home("seventhoven","West Seventh • the last butter roll",eave=31.241,back=27.78)
    b,s,c = m.body, m.s, m.c
    cherry = ramp("Morello tin", "421322 5c1b2b 8d1d32 ab2233 c8383f e65651 f08068 fba179")
    m.house(m.brick,m.pale,cherry,seed=423,crown=m.pale,arched=True)
    m.door(m.milk,cherry,light=True)
    hip(b,s,m,m.roof,31.,12.471,6.52,cherry,m.milk,seed=353)
    flue(b,s,m,54.36,18.51,32.13,48.33,m.brick)
    m.bay(8.54,8.33,cherry,h=14.616,bow=1.151)
    m.planter(8.66,4.607,8.71,cherry)
    m.bay(47.38,22.86,cherry,y=11.59,z=7.32,h=15.67,n=3)
    for bracket in (38.43,54.26):
        b.bore((bracket,10.36,22.63),(bracket,3.43,30.88),.693,c.iron[2],7)
    # Crown the display with the round brass sign from the street drawing.
    for i,(radius,paint) in enumerate(((10.28,cherry[1]),(9.686,c.gold[4]),(8.731,cherry[2]))):
        b.bore((46.87,7.29,32.041),(46.87,4.642-i*.531,32.041),radius,paint,36)
    loaf(b,(46.87,3.724,32.041),2.616)
    # Two real sloping wooden tiers with a brass bar at the lip.
    b.front((46.74,7.62,3.72),(24.421,11.23,7.39),.543,cherry[2])
    for x in (40.76,52.72):
        b.front((x,2.016,3.812),(10.952,.68,5.27),.252,cherry[4])
        b.front((x,1.702,3.812),(9.687,.46,4.092),.252,cherry[3])
        b.knob((x,1.323,4.783),.487,c.gold)
    for j in range(2):
        z = 7.623+j*6.14
        b.eased((46.79,6.712,z),(25.794,10.437,.821),.244,c.oak[4])
        b.eased((46.79,1.67,z+1.044),(25.71,.382,.572),.173,c.gold[4])
        for k in range(3):
            loaf(b,(39.57+k*7.26,4.23+j*.33,z+2.),1.162-j*.084)
    for x in (34.56,58.87):
        b.bore((x,1.971,7.653),(x,1.971,19.703),.361,c.gold[3],8)
        b.bore((x,1.971,19.703),(x,11.672,23.174),.447,c.gold[4],8)
        b.knob((x,1.971,19.741),.588,c.gold)
    m.sloping_hood(46.71,1.454,12.13,19.981,26.731,4.498,cherry,m.pale)
    m.save()


def drink_jar(b, x, c):
    # Juice urn. Fluted rim, band of blueberries and a brass spigot.
    b.lathe((x,5.647,8.49),[(0,2.984,c.iron[3]),(.773,2.92,c.gold[3]),
            (1.27,1.79,c.iron[2]),(2.147,2.01,c.iron[3]),(2.669,2.67,c.ivory[3]),
            (3.359,2.871,c.plum[3]),(8.841,2.876,c.plum[4]),(9.61,2.481,c.ivory[5]),
            (9.993,1.947,c.iron[3]),(10.42,2.429,c.gold[4]),(10.974,1.417,c.gold[3])],20)
    b.knob((x,5.647,19.771),.743,c.gold)
    b.bore((x,3.147,12.32),(x,1.854,12.32),.52,c.gold[3],8)
    b.lathe((x,1.963,12.111),[(-.93,.414,c.gold[2]),(.17,.491,c.gold[5]),
                       (1.163,.211,c.gold[3]),(1.547,.466,c.walnut[2])],9)
    for i in range(10):
        a = i*pi/5.
        b.knob((x+2.864*cos(a),5.647+2.864*sin(a),15.689),.519,c.sky)


def cafe():
    m = Home("berrycafe","Lowertown • a cup for the climb",eave=34.84,face=14.54)
    b,s,c = m.body,m.s,m.c
    mint = ramp("Spearmint", "123139 153d42 175454 207264 339779 62b68a 94d5a2 b9e4b6")
    m.house(m.lime,m.ledge,mint,seed=169,crown=mint)
    m.door(mint,c.walnut,light=True)
    seamed_roof(b,s,m,m.roof,34.61,22.98,m.sage,m.milk,bays=9)
    flue(b,s,m,51.382,34.77,35.164,52.25,m.brick)
    m.bay(8.821,8.564,mint,z=7.849,h=16.611,bow=1.34)
    m.bay(47.3,22.71,mint,z=7.311,h=16.937,y=12.82,n=4)
    m.planter(8.81,4.577,8.41,mint)
    m.hood(47.13,13.211,26.272,25.731,11.397,3.11,c.plum,m.milk,n=9)
    # Projecting enamel cup under the copper pitch. Steam curls are bent
    # rods, not a screen decal, and catch a highlight from the west.
    p = Vector((32.,3.41,42.48))
    for j,r in enumerate((11.358,10.731,10.247)):
        b.bore(p+Y*1.21,p-Y*(.519+j*.411),r,(mint[1],c.gold[4],mint[2])[j],36)
    b.eased((31.63,1.747,36.296),(13.987,2.143,1.379),.611,c.gold[5])
    b.relief([(24.997,44.18),(35.688,44.18),(34.736,38.942),
              (32.927,37.278),(27.658,37.278),(25.826,38.942)],2.384,1.272,c.plum[4])
    b.hoop((35.896,1.613,41.448),2.29,.581,m.milk[5],Y,18,7)
    b.eased((30.379,.979,44.12),(11.758,1.213,.984),.328,m.milk[5])
    for x in (28.145,32.179):
        b.bend([(x+.652*sin(i*.689),1.29,45.578+i*.566) for i in range(9)],
               .452,c.ivory[5])
    for x in (16.86,47.14):
        panes(b,x,3.23,35.11,5.42,5.09,m.milk,True,False)
    b.front((47.14,6.872,4.047),(24.57,10.046,7.903),.651,mint[3])
    for x in (41.146,53.14):
        b.front((x,1.747,4.217),(10.412,.692,5.737),.382,mint[5])
        b.front((x,1.48,4.217),(9.139,.379,4.631),.336,mint[2])
    b.eased((47.22,6.177,7.852),(25.626,10.747,1.273),.521,c.ash[4])
    drink_jar(b,53.351,c)
    for i in range(2):
        cup(b,39.53+i*5.941,4.682,8.483,m.milk if i==0 else c.plum,1.09)
    m.save()


bakery()
cafe()
