"""The two public landings on opposite sides of the Minneapolis lake."""

from math import cos, pi, sin
from pathlib import Path
import sys
from types import SimpleNamespace

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from mathutils import Vector
from northstar_avenue import sunset
from northstar_canoe import canoe
from northstar_districts import outline
from northstar_docks import flagstaff
from northstar_housewares import Y
from northstar_navigation import panes, rotate
from northstar_pitched import hip
from northstar_residences import Home
from northstar_streetside import ironwork, pennants
from northstar_winona import dormer, flue


def sails(m,x,y,z):
    b,c=m.body,m.c
    # Broad cedar hull, curved gunwale, mast and two bellied canvas sails.
    b.relief([(x-26.,z+.9),(x+26.,z+.9),(x+22.,z-3.669),
              (x+17.332,z-4.478),(x-20.877,z-4.478)],y+4.161,4.66,m.red[3])
    b.bend([(x-26.,y-.481,z+.99),(x-17.451,y-.461,z-.137),
            (x+16.781,y-.462,z-.137),(x+25.943,y-.471,z+1.126)],.876,m.milk[6],8)
    b.bore((x,y+1.437,z+.871),(x,y+1.437,z+21.497),.661,c.ash[2],10,.39)
    b.bore((x-23.327,y+.241,z+1.521),(x+23.327,y+.241,z+1.521),.482,c.gold[4],8)
    for side in (-1.,1.):
        def rig(i,j):
            u=i/9
            v=j/7
            bulge=sin(pi*u)*(1.-v)*2.117
            return Vector((x+side*(1.117+u*(1.-v)*21.474),y+.893-bulge,
                           z+2.147+v*(17.772-1.638*side)))
        for i in range(9):
            for j in range(7):
                p=[rig(i,j),rig(i+1,j),rig(i+1,j+1)]
                if j<6:
                    p.append(rig(i,j+1))
                b.prism(p if side>0 else p[::-1],Y*.533,
                        c.ivory[6] if side>0. else c.paper[4+i%2])
            if i%3==0:
                b.bend([rig(i,j)-Y*.11 for j in range(8)],.159,c.ash[5],5)
        b.bore(rig(9,0),rig(9,7),.419,c.ash[2],6)
    b.relief([(x,z+23.121),(x+9.967,z+21.611),(x,z+19.746)],y+1.823,1.117,c.red[4])


def house():
    m=Home("sailingclub","Minneapolis | The sail loft above the public pier",
           width=128.,back=91.71,eave=50.577)
    b,s,c=m.body,m.s,m.c
    m.house(m.lime,m.ledge,m.blue,seed=419,crown=m.blue,arched=False)
    hip(b,s,m,m.roof,50.521,22.129,27.011,m.blue,m.milk,seed=838)
    flue(b,s,m,101.328,61.12,52.639,77.18,m.brick)
    for x in (21.754,106.246):
        dormer(b,s,m,x,51.103,10.32,m.blue,m.lime,width=19.131)
    # Timber balcony bends around to both slips.
    outline(b,s,(2.614,8.433,125.386,92.377),24.436,1.891,m.sand[3],over=.973)
    for i in range(5):
        x=16.918+i*23.541
        panes(b,x,10.936,28.737,13.757,16.454,m.blue,i%2==1,False)
        for side in (-1.,1.):
            b.eased((x+side*8.693,10.967,36.966),(1.971,3.114,17.817),.319,m.milk[5])
    for x in (3.181,124.819):
        for j in range(5):
            y=21.048+j*15.366
            b.front((x,y,36.814),(1.277,10.,14.553),.31,m.blue[1])
            b.box(x,y,36.814,1.432,9.029,13.133,m.cold if j%2 else m.hot)
            b.box(x,y,36.832,1.558,.771,13.446,m.blue[4])
            b.box(x,y,39.977,1.566,9.541,.813,m.milk[5])
            b.eased((x,y,29.342),(2.773,11.846,1.617),.283,m.lime[4])
    ironwork(m,64.,2.643,26.736,121.146,c.ash,levels=6.213)
    for x in (5.313,51.033,75.172,100.828,122.687):
        m.porch_post(x,6.529,25.612,m.milk,m.ledge)
    m.entrance(88.,m.blue,m.milk)
    for i,x in enumerate((18.811,40.617,63.121,111.787)):
        m.bay(x,18.511,m.blue,lit=i==2,y=9.43,z=7.444,h=14.821,n=2,bow=1.291)
    for x in (14.439,33.762):
        b.eased((x,5.643,1.338),(2.158,8.861,2.654),.412,c.ash[3])
    rotate(b,0,(24.,5.644,2.515))
    canoe(b,m.red)
    rotate(b)
    b.hoop((111.397,4.746,12.105),5.622,1.474,m.red[4],axis=Y,n=32)
    for i in range(4):
        a=i*pi*.5+.026
        b.bend([(111.397+5.622*cos(a+j*.177),4.754,12.105+5.622*sin(a+j*.177))
                for j in (-1,0,1)],1.573,m.milk[6],10)
    sails(m,64.,4.213,54.586)
    flagstaff(SimpleNamespace(b=b,c=c,jet=m.tin,gold=c.gold,milk=m.milk,cream=m.milk[6]),
              12.781,20.483,51.492,27.972,(m.red[3],m.red[5],m.milk[5]),.919)
    m.hanging(74.718,2.942,26.344,8.765)
    m.save()


def sunsets():
    m=Home("sundown","Minneapolis | The west cabin at five every evening",
           width=96.,back=43.603,eave=32.336)
    b,c,s=m.body,m.c,m.s
    m.house(c.ash,m.ledge,c.ash,mode="logs",seed=506,crown=m.tin)
    hip(b,s,m,m.roof,32.232,17.427,15.681,c.sky,m.ledge,seed=713)
    dormer(b,s,m,18.835,32.037,10.253,m.tin,c.ash,width=17.716)
    flue(b,s,m,76.119,32.327,33.02,53.442,m.brick)
    m.entrance(56.,c.oak,c.ash)
    for i,x in enumerate((14.552,34.413,77.157)):
        m.bay(x,16.416,c.walnut,lit=i!=1,y=9.615,z=7.855,h=13.746,n=2,bow=1.834)
    m.sloping_hood(48.,2.783,12.438,24.487,91.431,4.717,m.tin,m.ledge,17)
    for x in (5.417,44.461,67.539,90.583):
        m.porch_post(x,6.736,24.177,c.ash,m.ledge)
    pennants(m,4.749,91.251,2.142,30.562,3.779,16)
    # A sunset on the west side, even on the dark winter days.
    sunset(m,56.,4.111,39.836,9.484)
    # Split logs rest behind the front posts.
    for j in range(3):
        for i in range(4-j):
            x,z=7.128+3.52*i+1.759*j,1.831+j*3.174
            y=1.011+.217*cos(i+2*j)
            b.bore((x,y,z),(x,9.871,z),1.811,c.walnut[2+i%2],10)
            b.bore((x,y+.529,z),(x,y-.242,z),1.463,c.oak[4],10)
            b.hoop((x,y-.243,z),.845,.154,c.oak[2],axis=Y,n=11,sides=4)
    b.bore((86.171,6.783,.092),(86.171,6.783,5.334),3.337,m.brick[3],12,4.916)
    b.bore((86.171,6.783,4.871),(86.171,6.783,6.347),5.168,m.brick[4],12)
    m.save()


house()
sunsets()
