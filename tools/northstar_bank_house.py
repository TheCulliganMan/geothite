"""Short cabins. Keep the southwest sill in front of the warm room."""
from math import cos, pi, sin, tau
from mathutils import Vector

from northstar_districts import lamp, outline, shopdoor
from northstar_farmstead import brace
from northstar_housewares import X, Y, Z


def bank_house(m,wall,trim,door,seed,*,logs=True,eave=30.867):
    m.rect=(4.291,14.897,59.709,43.349)
    m.eave=eave
    m.house(wall,m.ledge,trim,mode="logs" if logs else "wood",seed=seed,arched=False,cornice=False)
    b,c=m.body,m.c
    outline(b,m.s,(3.128,3.286,60.872,44.683),eave-2.089,2.093,trim[2],over=.767)
    outline(b,m.s,(2.526,2.843,61.474,45.211),eave-.867,1.218,trim[4],over=.629)
    for j in range(10):
        u=4.779+6.048*j
        b.eased((u,8.513,eave-2.762),(1.571,11.648,1.893),.231,trim[3])
        b.bore((u,2.872,eave-2.744),(u,2.552,eave-2.744),.313,c.oak[5],7)
    shopdoor(b,m,24.,9.277,door,trim,z=1.756,glass=m.hot)
    b.box(24.,12.668,13.479,17.77,6.278,25.317,trim[1])
    m.bay(9.246,8.178,trim,z=7.248,h=13.831,y=11.872,bow=.632)
    for u in (14.667,33.333):
        b.eased((u,6.531,13.712),(2.318,3.411,27.443),.413,trim[3])
        b.eased((u,6.416,2.212),(3.314,4.161,4.451),.377,m.ledge[3])
        b.eased((u,6.418,4.673),(3.618,4.421,.716),.461,m.ledge[5])
        b.eased((u,6.428,eave-6.873),(2.921,4.376,1.046),.282,trim[4])
        for sign in (-1,1):
            brace(b,(u,6.323,eave-9.521),(u+sign*5.822,6.323,eave-3.028),
                  1.311,1.772,trim[3])
        for v in (5.928,eave-9.471):
            b.knob((u,4.711,v),.309,c.gold)
    lamp(b,m,33.312,4.921,15.697)
    b.eased((24.,6.733,24.721),(21.517,3.726,1.543),.432,trim[3])
    for j in range(4):
        b.eased((24.,4.152+j*1.157,1.792),(16.813,1.093,.131),.097,c.ash[4+j%2])


def split_logs(m,x,y,width,*,z=.069,n=5):
    b,c=m.body,m.c
    span=width/n
    r=span*.485
    for sign in (-1,1):
        u=x+(width*.5+.312)*sign
        b.eased((u,y,z+2.517*r),(.854,5.533,r*5.423),.231,m.tin[2])
        b.eased((u,y,z+5.237*r),(1.261,6.127,.596),.271,c.gold[3])
    for j in range(3):
        for i in range(n-j%2):
            u=x+(i-(n-1-j%2)*.5)*span
            v=y-3.137+.541*sin(i*4.4+j)
            t=z+r*(1.+1.773*j)
            p=Vector((u,v,t))
            b.bore(p,p+Y*6.437,r,c.walnut[2+(i+j)%2],8)
            for k in range(3):
                b.bore(p-Y*(.052*k),p-Y*(.052*k+.058),r*(.868-.243*k),c.ash[5+k%2],8)
            b.bore(p-X*r*.134-Y*.193,p+X*r*.147-Y*.193,r*.115,c.oak[2],7)
