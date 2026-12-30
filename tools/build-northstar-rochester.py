"""Rochester. A road frame, a photographer's loft, and a tea porch."""
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import ramp
from northstar_cycles import bicycle
from northstar_districts import seamed_roof
from northstar_housewares import Joinery, Y, Z, cup
from northstar_navigation import panes
from northstar_pitched import hip
from northstar_residences import Home
from northstar_winona import flue


def cyclist():
    m = Home("cyclist", "Rochester • the cyclist", eave=32.6)
    b, s, c = m.body, m.s, m.c
    clay = ramp("Fired tile", "52121d 79231e 993125 b8402a dd5735 f27e50 f99b64 ffc991")
    m.house(m.pale, m.ledge, m.milk, mode="wood", seed=239, arched=False)
    m.door(m.milk, m.sage, light=True)
    hip(b, s, m, m.roof, m.eave-.4, 21.66, 12.07, clay, m.milk, seed=236)
    flue(b, s, m, 50., 38., 34., 55., m.brick)
    # A cross gable carries the colors of the clay tiles across the dormer.
    seamed_roof(b, s, m, (8.26, 1.52, 39.74, 25.56), 35.27, 15.21, clay, m.milk, bays=5)
    b.box(24.,14.1,34.14,28.,22.,4.,m.milk[3])
    for i in (-1, 1):
        panes(b,24.+i*3.6,2.048,35.74,5.11,7.02,m.milk,True,False)
    b.eased((24.,1.89,35.),(16.41,2.12,1.22),.19,clay[4])
    m.bay(8.62, 8.3, m.sage, y=9.56, n=2, h=14.52, bow=1.4)
    m.planter(8.51,5.15,9.21,m.sage)
    # The frame hangs from two brass hooks. Both tires clear the tool drawer.
    b.front((47.2,10.11,15.74),(26.33,5.28,22.),1.08,m.pale[2])
    for i in range(11):
        b.eased((35.53+i*2.34,7.49,15.75),(2.29,.68,19.73),.106,m.milk[4+i%2],n=1)
    b.origin = Vector((0.,0.,4.6))
    bicycle(b,47.28,4.27,clay,c.iron,m.zinc,c.walnut,c.gold,m.red,stand=False)
    b.origin = Vector()
    for x in (41.22,53.34):
        b.bend([Vector((x,7.4,14.13)), Vector((x,4.41,13.76)),
                Vector((x,3.62,13.72)), Vector((x,3.49,14.42))],.254,c.gold[3])
    b.eased((47.16,6.32,3.56),(24.96,7.41,6.86),.68,m.sage[2])
    b.eased((47.16,6.11,6.91),(25.96,8.37,.87),.26,c.walnut[5])
    for x in (41.24,53.12):
        b.front((x,2.48,4.15),(11.16,.81,3.7),.34,m.sage[4])
        b.knob((x,1.73,4.19),.64,c.gold)
    m.sloping_hood(47.,1.58,13.6,24.95,28.68,3.86,clay,m.milk)
    m.save()


def snapshots(m):
    c = m.c
    b = m.body
    prints = Joinery("Snapshots", c)
    def cord(u):
        return Vector((33.62+u*25.78, 3.74, 21.37-3.03*u*(1.-u)))
    b.bend([cord(i/14) for i in range(15)],.147,c.walnut[1])
    for u in (0.,1.):
        p = cord(u)
        b.bore(p-Y*.28, p+Y*4.4,.24,c.iron[2],8)
        b.knob(p-Y*.31,.396,c.gold)
    for i, paint in enumerate((m.sage, m.blue, m.brick)):
        p = cord(.184+i*.316)
        x,y,z = p
        prints.front(p-Z*3.81,(6.34,.32,7.54),.14,c.paper[6],2)
        prints.box(x,y-.18,z-3.31,5.32,.157,5.18,paint[3])
        prints.bore((x-1.,y-.23,z-2.1),(x-1.,y-.35,z-2.1),.77,c.sun[6],10)
        prints.relief([(x-2.62,z-5.85),(x-2.62,z-4.68),(x+.88,z-2.32),
                       (x+2.62,z-4.49),(x+2.62,z-5.85)],y-.29,.137,paint[1])
        b.eased(p-Y*.46,(.691,1.42,1.918),.116,c.oak[5],n=1)
        b.knob(p-Y*1.19,.261,c.gold)
    prints.finish()


def photographer():
    m = Home("darkroom", "Rochester • the photographer's attic", eave=32.84)
    b, s, c = m.body, m.s, m.c
    m.house(m.brick, m.pale, m.milk, seed=265, crown=m.pale)
    m.door(m.pale, c.iris, light=True)
    seamed_roof(b,s,m,m.roof,m.eave,23.92,m.tin,m.pale,bays=13)
    # The central sash rises higher than the pair beside it.
    b.relief([(4.,32.42),(32.,54.74),(60.,32.42)],3.54,.64,m.brick[3])
    for i in range(9):
        w = 48.51-5.56*i
        z = 33.87+2.22*i
        b.eased((32.,2.86,z),(w,.413,2.119),.125,m.brick[3+i%2],n=1)
    for j in (-1,0,1):
        x = 32.+j*10.74
        panes(b,x,2.27,34.19,8.53,13.69-abs(j)*5.6,m.milk,j!=1,False)
    b.eased((32.,1.47,33.52),(35.73,2.11,1.32),.26,m.pale[5])
    m.bay(8.68,8.44,c.iris,y=9.78,bow=.78)
    m.planter(8.55,4.71,9.47,c.iris)
    m.bay(46.86,22.66,m.tin,y=9.72,z=6.27,h=16.72,n=3)
    for x in (34.34,59.12):
        m.porch_post(x,6.32,25.92,c.iris,m.pale)
    m.sloping_hood(46.68,1.35,13.71,25.72,29.95,3.361,m.tin,m.pale)
    m.bench(46.72,20.76,5.67,c.ash)
    snapshots(m)
    m.save()


def teacup():
    m = Home("teaporch", "Rochester • afternoon tea", eave=31.48)
    b, s, c = m.body, m.s, m.c
    slate = ramp("Pine slate", "0f1b2b 142438 15394a 19515d 276773 398184 599a93 88b3a0")
    m.house(m.milk, m.ledge, m.sage, mode="wood",seed=399,crown=m.milk,arched=False)
    m.door(m.sage,c.walnut,light=True)
    hip(b,s,m,m.roof,m.eave-.22,20.48,13.217,slate,m.milk,seed=87)
    flue(b,s,m,12.,31.87,33.,53.86,m.brick)
    # Shed dormer with three side-by-side casements under one copper lip.
    b.box(37.24,18.88,38.4,25.17,20.08,10.65,m.sage[3])
    for i in range(3):
        panes(b,29.84+i*7.43,8.31,34.78,5.88,7.052,m.milk,i>0,False)
    b.eased((37.24,8.16,34.17),(25.62,2.73,1.36),.22,m.milk[5])
    m.sloping_hood(37.24,6.52,30.84,43.79,28.62,6.25,slate,m.milk)
    m.sloping_hood(22.,1.54,13.21,25.88,41.36,3.07,slate,m.milk)
    for x in (5.9,36.7):
        m.porch_post(x,5.32,25.62,m.milk,m.ledge)
        for sign in (-1,1):
            if x<6. and sign<0: continue
            b.bore((x,5.32,20.61),(x+sign*4.58,5.32,25.93),.61,m.milk[5],6)
    m.floorboards(34.49,60.64,1.16,12.65)
    m.bay(48.65,19.22,m.sage,y=10.18,z=7.512,h=14.86,n=3,bow=1.47)
    m.bay(9.96,6.87,m.sage,y=9.601,h=14.12)
    m.planter(10.32,4.362,6.8,m.sage)
    # A turned pedestal, contrasting saucer and a teaspoon on the table.
    x, y = 48.6, 5.62
    b.lathe((x,y,1.78),[(0,4.1,c.walnut[2]),(.8,3.8,c.walnut[3]),(1.24,1.78,c.walnut[4]),
                (4.64,1.17,c.walnut[3]),(5.49,2.38,c.walnut[5]),(6.46,3.,c.walnut[3])],12)
    b.eased((x,y,8.57),(15.33,8.37,1.24),.59,c.walnut[4])
    b.lathe((x-1.,y,9.18),[(0,2.7,m.sage[2]),(.37,3.64,m.sage[5]),
                             (.542,3.63,c.ivory[5]),(.45,2.68,c.ivory[4])],20)
    cup(b,x-1.,y,9.64,m.sage,1.46)
    b.bore((x+4.78,y-2.06,9.26),(x+5.58,y+1.64,9.29),.206,c.gold[4],7)
    b.eased((x+5.62,y+1.86,9.38),(1.023,1.59,.27),.286,c.gold[5])
    m.save()


cyclist()
photographer()
teacup()
