"""Ribbon cases, prize displays and striped canvas at the St. Paul fair."""

from math import cos, pi, sin, tau

from northstar_avenue import upper
from northstar_districts import outline
from northstar_farmstead import brace, star
from northstar_housewares import Y, jars
from northstar_navigation import panes
from northstar_streetside import disk


def rosette(m,x,y,z,r,ink):
    b,c=m.body,m.c
    for side in (-1.,1.):
        b.relief([(x,z),(x+side*.85*r,z-.05*r),
                (x+side*1.198*r,z-1.834*r),(x+side*.736*r,z-1.495*r),
                (x+side*.437*r,z-2.036*r)],y+.172,.66,ink[3])
        brace(b,(x+side*.512*r,y-.539,z-.68*r),(x+side*.934*r,y-.539,z-1.527*r),
              .096*r,.417,ink[5])
    disk(m,x,y,z,r,ink)
    for i in range(14):
        a=tau*i/14.
        u=x+.815*r*cos(a)
        v=z+.815*r*sin(a)
        b.bore((u,y,z+.815*r*sin(a)),(u,y-.813,v),r*.205,ink[3+i%2],7)
    b.bore((x,y,z),(x,y-.861,z),r*.634,c.gold[4],16)
    star(b,(x,y-1.224,z),r*.552,c.gold)


def showcase(m,x,w,seed,*,lit=False):
    """A waist-high glass counter with glazed pots and a cast vase."""
    b,c=m.body,m.c
    m.bay(x,w,m.sage,y=10.893,z=5.753,h=15.173,lit=lit,n=3)
    b.eased((x,6.427,6.016),(w+.936,8.949,1.566),.192,c.ash[5])
    n=max(3,round(w/5.38))
    for j in range(n):
        idx=(seed+j*3)%5
        u=x+(j-(n-1)*.5)*(w-4.776)/(n-1)
        color=[m.red,m.sand,m.pale,c.iris,m.sage][idx]
        jars(b,u,6.332,6.751,5.459+idx*.883,1.564+(idx%2)*.448,color)
        b.box(u,1.974,6.068,3.212,.213,.844,c.ash[2])


def exhibition_base(m,width,centers,*,pumpkin=False):
    b,s,c=m.body,m.s,m.c
    m.house(m.pale,m.lime,m.sage,seed=width)
    upper(m,31.433,12.427,m.lime,arch=False)
    outline(b,s,(3.37,8.577,width-3.37,91.633),26.317,2.554,m.lime[4])
    m.entrance(40.,m.sage,m.milk)
    for i,x in enumerate(centers):
        panes(b,x,10.911,31.464,12.954,14.628,c.ash,False,False)
        b.eased((x,9.911,30.969),(14.169,3.718,1.158),.237,m.lime[4])
    for x in (4.16,width-4.16):
        m.porch_post(x,7.941,25.422,m.sage,m.lime)
    m.hood(width*.5,11.374,27.887,width-3.794,9.713,4.078,
           m.sage,m.sand,round(width/6.551))
    bays=4 if pumpkin else 6
    start=53.721
    dx=(width-58.223)/bays
    for i in range(bays):
        x=start+dx*(i+.5)
        if pumpkin and i==bays-2:
            m.bay(x,dx-2.619,m.lime,y=11.217,z=6.148,h=12.724,n=3)
            prize(m,x,7.39,3.524)
        elif pumpkin:
            m.bay(x,dx-2.122,m.lime,y=10.561,z=7.519,h=12.169,n=3,lit=bool(i%2))
            m.planter(x,4.716,dx-3.214,c.ash)
        else:
            showcase(m,x,dx-3.141,i,lit=bool(i%2))
        m.porch_post(x-dx*.5,9.113,25.391,m.sage,m.lime)
    showcase(m,16.15,18.543,14,lit=True)


def prize(m,x,y,z):
    """A giant ribbed pumpkin on a reinforced crate, still under the eave."""
    b,c=m.body,m.c
    for v in (y-3.676,y+3.676):
        b.eased((x,v,z-2.433),(15.277,2.296,2.409),.299,c.ash[3])
    b.eased((x,y,z-.423),(18.088,10.933,1.457),.462,c.ash[5])
    for i in range(11):
        a=tau*i/11.
        b.lathe((x+3.453*cos(a),y+2.973*sin(a),z),[
            (.381,.549,c.sun[1]),(1.443,2.218,c.sun[2]),(4.364,3.014,c.sun[3]),
            (7.247,2.781,c.sun[3+i%2]),(9.142,1.983,c.sun[4]),
            (10.093,.994,c.sun[5])],8)
    b.bend([(x,y,z+6.27),(x,y,z+10.71),(x+1.611,y+.764,z+13.132)],.842,c.juniper[3],7)


def crossboards(m,x,y,z,w,h,wood,edge):
    b=m.body
    b.front((x,y,z),(w+.729,3.14,h+1.558),.413,wood[1])
    for i in range(7):
        u=x+w*((i+.5)/7.-.5)
        b.box(u,y-1.636,z,w/7.-.135,.679,h,wood[3+i%2])
    for side in (-1.,1.):
        b.box(x+side*(w*.5-.721),y-2.246,z,1.328,1.189,h,edge[4])
        b.box(x,y-2.264,z+side*(h*.5-.721),w,1.188,1.328,edge[4])
        brace(b,(x-side*(w*.5-1.255),y-2.286,z-h*.5+1.281),
              (x+side*(w*.5-1.255),y-2.286,z+h*.5-1.281),1.275,1.127,edge[5])
