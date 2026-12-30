"""Bemidji • shelf garden and a salvaged anchor from the north dock."""
from math import cos, pi, sin
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import ramp
from northstar_districts import shingled_pitch
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes
from northstar_pitched import hip
from northstar_residences import Home
from northstar_winona import flue


def garden():
    m = Home("shelfgarden","Bemidji • a garden on the shelf",eave=32.14)
    b,s,c = m.body, m.s, m.c
    lavender = ramp("Wild bergamot", "271a31 422242 633258 884164 aa566f d77b85 e99890 ffc494")
    roof = ramp("Twilight", "151833 1b2141 263059 384474 495b8e 667ca8 8a9bc2 b1c1d7")
    m.house(m.sand, m.ledge, m.milk,mode="wood",seed=377,crown=m.milk,arched=False)
    m.door(m.milk, lavender, light=True)
    hip(b,s,m,m.roof,31.84,23.27,13.79,roof,m.milk,seed=424)
    flue(b,s,m,52.,39.36,36.,52.72,m.brick)
    for x in (5.41,36.58,58.37):
        m.porch_post(x,4.52,26.16,m.milk,m.ledge)
    m.sloping_hood(32.,1.67,13.83,26.24,61.16,4.28,roof,m.milk,bays=11)
    # Two trellises under a wide shed dormer whose ridge continues back
    # through the hip. A fan of petals is picked out in the wood above.
    b.box(23.98,18.43,39.49,25.03,21.95,11.63,m.milk[3])
    for i in range(3):
        panes(b,16.42+i*7.53,7.28,35.42,5.45,7.83,lavender,i!=0,False)
    b.eased((24.,6.94,34.77),(27.45,3.26,1.44),.278,m.milk[5])
    m.sloping_hood(24.,5.1,28.83,45.32,28.84,6.71,roof,m.milk)
    m.bay(8.59,7.64,lavender,y=9.88,h=14.61,n=2)
    m.bay(47.38,20.92,lavender,y=10.74,n=3,z=7.12,h=14.92,bow=1.93)
    for x in (41.45,47.32,53.19):
        for sign in (-1,1):
            b.bore((x+sign*2.72,4.762,7.37),(x-sign*2.72,4.762,17.52),
                   .282,m.milk[4],6)
    m.planter(47.41,4.23,18.75,lavender,level=4.46)
    m.planter(10.27,3.95,6.61,lavender,level=3.92)
    p = Vector((24.,2.07,28.69))
    b.bore(p+Y*2,p-Y*.684,4.14,lavender[2],24)
    b.hoop(p-Y*.719,3.74,.32,c.gold[4],Y,23,6)
    for i in range(7):
        d = X*cos(i*2*pi/7)+Z*sin(i*2*pi/7)
        b.bore(p-Y*.874+d*1.03,p-Y*1.144+d*3.074,.741,m.milk[5],8)
    b.knob(p-Y*1.283,1.136,c.sun)
    for x in (5.41,36.58,58.37):
        b.hoop((x,4.51,20.32),1.86,.183,c.gold[4],Z,14,5)
    m.save()


def anchor(b, m, x, y, z):
    c = m.c
    rust = ramp("Iron oxide", "271d22 482827 763427 964228 b55b32 d98645 dfad73")
    p = Vector((x,y,z))
    # Forged shank, palm ends and tapered flukes of an old stocked anchor.
    b.hoop(p+Z*7.72,1.24,.476,rust[3],Y,15,7)
    b.lathe(p,[(-6.73,1.18,rust[1]),(-5.7,.966,rust[3]),(4.11,.64,rust[2]),
               (4.72,.771,rust[4]),(6.55,.722,rust[2]),(6.81,.93,rust[4])],10)
    b.lathe(p+Z*4.17,[(-5.43,.989,rust[2]),(-4.76,.842,rust[4]),
            (-4.36,.932,rust[2]),(4.33,.941,rust[3]),(4.73,.837,rust[5]),
            (5.41,.986,rust[1])],9,axis=X)
    for sign in (-1,1):
        b.bend([p+Vector((sign*u,0.,h)) for u,h in (
            (0.,-6.42),(2.29,-5.52),(4.1,-4.41),(5.43,-2.28),(6.44,-.54))],.78,rust[2],8)
        b.relief([(x+sign*dx,z+dz) for dx,dz in (
            (4.43,-1.12),(6.85,1.42),(7.97,-2.08),(6.32,-1.56))],y+.526,1.53,rust[3])
        for j in range(3):
            at = p+Vector((sign*(2.26+j*.686),-.725,4.05+.24*sin(j*3.419)))
            b.bore(at,at-Y*.176,.142+j*.033,rust[5],5)
    for i in range(4):
        b.hoop(p+Z*(.45*i+.97),.812,.287,c.oak[3+i%2],Z,11,5)


def north_dock():
    m = Home("dockfind","Bemidji • the old anchor",eave=34.07)
    b,s,c = m.body, m.s, m.c
    lake = ramp("Blue shadow", "0f2237 122f48 174357 1e5e70 2c7584 4592a0 6fb3b7 97cbd2")
    m.house(c.ash, m.ledge, lake,mode="logs", seed=57,crown=lake)
    m.door(m.milk,m.red,light=True)
    shingled_pitch(b,s,m,m.roof,33.64,25.722,lake,lake,m.milk,seed=183)
    flue(b,s,m,52.382,41.71,35.62,51.623,m.ledge)
    # Split gable frame and a gold compass star above warm sash lights.
    for sign in (-1,1):
        b.bore((32.+25.31*sign,4.68,34.11),(32.,4.68,55.031),.819,c.oak[4],6)
        b.bore((32.+20.27*sign,4.69,34.27),(32.+11.744*sign,4.69,48.142),.653,c.ash[3],6)
        panes(b,32.+sign*8.176,4.062,34.91,6.491,8.24,m.milk,True,False)
    b.bore((32.,4.18,33.758),(32.,4.18,56.804),1.003,c.oak[3],7)
    b.bore((32.,4.231,48.17),(32.,2.983,48.17),5.819,lake[1],22)
    star(b,(32.,2.824,48.17),5.103,c.gold)
    m.bay(8.83,8.11,lake,y=10.23,h=14.92,bow=1.23)
    m.planter(8.78,5.77,9.23,m.red)
    m.bay(47.39,22.16,lake,y=11.1,n=3,h=15.47,bow=.97,lit=False)
    m.sloping_hood(47.83,2.42,13.26,26.66,26.79,3.15,lake,m.milk)
    m.floorboards(35.4,60.,1.491,11.97)
    for x in (38.52,57.62):
        b.eased((x,6.87,12.39),(2.19,2.15,21.77),.186,c.walnut[2],n=2)
    b.eased((48.21,6.87,23.42),(23.78,2.18,2.),.222,c.walnut[3])
    b.bend([(48.12,6.874,24.113),(48.12,4.624,23.937),
            (48.12,4.624,20.727)],.258,c.oak[4])
    anchor(b,m,48.12,4.647,12.92)
    m.save()


garden()
north_dock()
