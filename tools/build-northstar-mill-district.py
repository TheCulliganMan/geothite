"""The dispatch clock's north wall and the two-square placard at the corner house."""

from math import cos, sin, tau
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import ramp
from mathutils import Vector
from northstar_districts import nameboard, outline
from northstar_farmstead import casting
from northstar_townclock import clock
from northstar_navigation import panes
from northstar_pitched import hip
from northstar_residences import Home
from northstar_winona import flue


def checkpoint(m):
    # A cast blue fascia, bars and an alarm line belong to the dispatch
    # office. The taped paper in the other bay belongs to the neighborhood.
    b=m.body
    navy=ramp("Dispatch enamel","101529 172341 213559 2b4773 466798 6886a9 b2c8d6")
    nameboard(b,m,"TEAM ICE",56.,2.286,27.582,.967,navy[2],m.milk[6],m.tin[4])
    for i in range(7):
        x=11.443+3.478*i
        b.bore((x,4.123,6.833),(x,4.123,23.64),.509,m.tin[2],8)
    for z in (7.662,15.726,22.973):
        b.eased((21.877,3.575,z),(24.813,.988,1.163),.172,m.tin[3])
    b.bend([(21.327,4.157,23.286),(21.327,4.157,26.094),
            (40.188,4.157,26.094)],.473,m.red[4],9)
    for side in (-1.,1.):
        x=56.+side*9.225
        b.front((x,5.214,10.779),(2.651,2.932,17.468),.523,m.tin[3])
        b.box(x,3.678,18.361,2.623,1.142,2.129,m.red[4])
        for z in (6.491,11.244):
            b.bore((x-.922,3.618,z-.631),(x+.912,3.597,z+.61),.545,m.c.gold[4],6)
    b.front((79.585,4.748,15.912),(16.134,.622,15.471),.232,m.milk[6])
    for i,(word,ink) in enumerate((("ICE",navy[1]),("OUT",m.red[3]))):
        casting(b,word,lambda u,v:Vector((79.585+u*1.03,4.179,19.018+v*1.117-i*6.473)),ink,.467)
    for i in (-1.,1.):
        for j in (-1.,1.):
            x=79.585+i*7.16
            z=15.912+j*6.438
            b.bore((x-1.133,4.123,z+i*j),(x+1.133,4.134,z-i*j),.763,m.pale[4],5)
    # The hands are set from the current local game time, like the classic dial.
    b.front((56.,9.788,40.516),(23.522,6.012,22.433),2.214,m.lime[4])
    b.front((56.,6.811,40.516),(21.918,1.557,20.691),2.125,m.tin[2])
    clock(b,m,(56.,3.713,40.516),7.917,"StreetDial")
    s=m.s
    s.eased((56.,8.653,51.729),(21.522,7.298,1.562),.728,m.snow[6])


def semaphore(m):
    b,c=m.body,m.c
    # The red stop blade faces the clock. Return arm and signal lenses on the river side.
    b.lathe((51.237,40.842,63.83),[(0.,3.285,m.tin[2]),(6.341,2.01,m.tin[4]),
          (8.326,1.872,m.milk[4]),(26.861,1.022,m.milk[5]),
          (27.527,1.387,m.tin[2]),(28.971,.273,c.gold[3])],12)
    for i in range(7):
        z=70.319+i*2.678
        b.bore((48.634,40.879,z),(53.918,40.879,z),.28,m.tin[3],7)
    for side in (-1.,1.):
        x,y,z=51.237,40.842+side*2.21,86.434
        b.front((x+side*10.661,y,z),(22.376,1.274,5.328),.612,m.red[4])
        b.box(x+side*15.552,y,z,3.397,1.461,5.432,m.milk[6])
        b.bore((x,y-1.233,z),(x,y+1.233,z),3.851,m.tin[1],13)
        for j in (-1,1):
            b.bore((x+1.475*j,y-1.569,z),(x+1.475*j,y+1.569,z),1.144,
                   c.red[5] if j>0 else m.sea,11)


def dispatch():
    m=Home("dispatchhall","Minneapolis | Dispatch at the bridge",
           width=96.,back=91.344,eave=51.923)
    b,s,c=m.body,m.s,m.c
    green=ramp("Bottle glass", "13202a 102d32 123e3f 135754 157967 429783 7cbd9a a5dbb4")
    m.house(m.brick,m.lime,green,seed=193,crown=m.lime,arched=True)
    hip(b,s,m,m.roof,51.799,16.521,22.876,m.tin,m.milk,seed=224)
    flue(b,s,m,79.552,66.355,52.313,71.916,m.brick)
    # A full upper gallery wraps to the canal. The limestone belt runs
    # uninterrupted above the first floor fanlights.
    outline(b,s,(3.287,8.413,92.713,91.833),27.764,2.397,m.lime[5],over=.761)
    for x in (3.276,92.724):
        for j in range(5):
            y=20.637+j*15.479
            b.box(x,y,38.741,1.028,9.247,14.047,m.tin[2])
            b.box(x,y,38.78,1.371,7.882,12.789,m.hot if (j+x>80.) else m.cold)
            b.box(x,y,38.64,1.546,.792,12.866,m.milk[4])
            b.box(x,y,42.679,1.548,8.572,.632,m.milk[4])
            b.eased((x,y,31.282),(2.187,10.882,1.225),.301,m.lime[4],n=2)
    for i in range(6):
        x=11.86+i*14.456
        panes(b,x,11.34,31.556,9.431,12.272,m.milk,i%3!=1,True)
        b.eased((x,10.653,30.892),(11.799,3.437,.891),.268,m.lime[5])
        for side in (-1.,1.):
            b.box(x+5.894*side,11.313,38.691,1.832,2.138,17.101,m.lime[4])
            b.box(x+5.894*side,10.993,46.989,2.415,2.489,1.853,m.lime[5])
    m.entrance(56.,green,m.milk)
    for x,w,n in ((21.936,30.639,4),(79.335,20.34,3)):
        m.bay(x,w,green,lit=True,y=9.657,z=7.801,h=15.255,n=n,bow=2.771)
        m.planter(x,4.817,w-1.525,green)
        for dx in (-1.,1.):
            u=x+dx*(w*.5+.923)
            m.porch_post(u,6.865,27.872,m.milk,m.lime)
    for side in (-1.,1.):
        x=56.+side*10.783
        b.bore((x,7.751,24.662),(x,2.972,27.272),.461,c.gold[4],7)
    b.eased((56.,6.712,27.251),(26.183,10.764,1.622),.427,green[1])
    checkpoint(m)
    semaphore(m)
    m.save()


def frame(b,x,y,z,w,h,ink,r=.417):
    for side in (-1.,1.):
        b.bore((x+w*.5*side,y,z-h*.5),(x+w*.5*side,y,z+h*.5),r,ink,9)
        b.bore((x-w*.5,y,z+h*.5*side),(x+w*.5,y,z+h*.5*side),r,ink,9)


def reels(m):
    b,c=m.body,m.c
    # The two interactive squares west of the door share a panel of
    # miniature reels. Above them the three sevens sit on the parapet.
    b.front((44.276,7.429,15.037),(32.722,6.217,15.277),1.526,c.plum[1])
    for i in range(3):
        x=34.04+i*10.312
        b.front((x,4.2,15.074),(9.966,1.384,13.651),.862,c.ivory[6])
        frame(b,x,3.392,15.074,9.67,13.585,c.gold[4])
        if i!=1:
            b.bore((x+.241,2.985,18.227),(x-1.971,2.987,13.775),.436,c.leaf[2],7)
            b.bore((x+.331,2.971,18.171),(x+1.839,2.992,13.695),.44,c.leaf[2],7)
            b.bore((x,2.879,18.245),(x+3.11,2.868,19.326),1.095,c.leaf[4],9,.362)
            for u in (x-2.,x+2.):
                b.front((u,2.948,13.437),(4.041,2.989,4.293),1.847,c.red[4],n=4)
                b.bore((u-.476,1.622,14.083),(u-.476,1.281,14.083),.507,c.ivory[6],8)
        else:
            points=[]
            for k in range(10):
                a=tau*(.25+.1*k)
                size=4.229 if k%2==0 else 2.584
                points.append((x+size*cos(a),15.28+size*sin(a)))
            b.relief(points,3.744,1.271,c.gold[4])
    b.eased((44.265,6.745,6.369),(34.031,9.617,2.23),.489,m.milk[5])
    b.front((44.234,7.977,3.397),(33.215,7.591,5.691),.721,m.red[3])


def corner():
    m=Home("cornerslate","Minneapolis | Game Corner under the three sevens",
           width=96.,back=59.752,eave=34.248)
    b,s,c=m.body,m.s,m.c
    violet=ramp("Mulberry", "231729 311934 521f40 702944 9b3753 bb5061 db727b f39a8d")
    m.house(m.brick,m.ledge,violet,seed=247,crown=m.milk,arched=False)
    hip(b,s,m,m.roof,34.012,12.443,14.762,m.tin,m.milk,seed=51)
    flue(b,s,m,15.318,39.257,35.113,54.689,m.brick)
    m.entrance(72.,m.red,m.milk)
    m.bay(16.131,17.82,m.sage,lit=True,y=9.561,z=7.469,h=14.363,n=3,bow=2.973)
    m.planter(16.131,4.144,17.61,violet)
    m.bay(87.314,7.051,m.sage,lit=True,y=10.312,z=7.491,h=14.461,n=1)
    reels(m)
    # Stepped canopy and neon bands return around both corners.
    for z,h,color in ((26.171,.881,violet[3]),(27.15,1.062,c.gold[4]),
                        (28.341,2.761,c.plum[1]),(30.941,.655,c.gold[3]),
                        (31.513,1.526,c.plum[2])):
        b.eased((48.,8.221,z),(93.54,12.076,h),.312,color)
    b.front((48.,10.228,41.072),(72.161,8.163,22.175),2.392,c.plum[1])
    b.front((48.,6.585,41.072),(69.521,1.473,20.877),1.934,violet[4])
    for i in range(3):
        x=26.623+i*21.377
        b.front((x,5.704,41.247),(20.273,1.372,19.552),1.042,c.plum[1])
        frame(b,x,4.994,41.247,19.681,18.989,c.gold[4],.466)
        for y,r,ink in ((4.721,1.922,c.red[3]),(3.362,1.156,m.warm)):
            b.bend([(x-4.8,y,44.034),(x-4.8,y,46.578),(x+4.947,y,46.578),
                    (x+.261,y,40.099),(x-2.012,y,35.877)],r,ink,10)
        for u in (x-8.311,x+8.311):
            for j in range(5):
                b.bore((u,5.185,34.097+3.497*j),(u,4.463,34.097+3.497*j),
                       .627,m.warm if j%2==0 else c.gold[3],8)
    for j in range(21):
        x=6.762+j*4.122
        b.bore((x,2.48,28.536),(x,1.961,28.536),.831,
               (m.warm,c.red[5],m.sea)[j%3],10)
    s.eased((48.,10.864,52.474),(70.075,8.492,1.736),1.311,m.snow[6])
    m.save()

dispatch()
corner()
