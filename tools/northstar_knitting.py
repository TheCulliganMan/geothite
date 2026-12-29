"""Winding and stocking stitch for the pine country wool workers."""
from math import cos, pi, sin, sqrt, tau
from mathutils import Matrix, Vector

from northstar_housewares import X, Y, Z


def ball(b,p,r,wool,*,needles=False):
    """Approach a skein by winding across successive displaced great circles."""
    center=Vector(p)
    c=b.c
    n=24 if needles else 14
    b.lathe(center,[(r*.898*sin(i*pi/12),r*.916*cos(i*pi/12),wool[2])
                    for i in range(-5,6)],n)
    for j,(angle,slant,start,stop) in enumerate((
            (.91,-.21,-3,4),(-.492,.531,-4,2),(-.916,-.67,0,4),(.721,.32,-1,3))):
        rot=Matrix.Rotation(angle,3,"Y")@Matrix.Rotation(slant,3,"X")
        for k in range(start,stop):
            inner=j*.031+.909
            offset=.189*k
            rad=sqrt(inner**2-offset**2)
            a=rot@X*(rad*r)
            d=rot@Y*(rad*r)
            pt=center+rot@Z*(offset*r)
            b.bend([pt+a*cos(i*tau/n)+d*sin(i*tau/n) for i in range(n+1)],
                   .107*r,wool[3+(j+k)%3],sides=6 if needles else 5)
    if needles:
        for sign in (-1,1):
            start=center-Y*(sign*.18*r)
            axis=Vector((sign*.669,.089,.738)).normalized()
            p=start-axis*(1.949*r)
            b.lathe(p,[(r*h,r*w,ink) for h,w,ink in (
                (0.,.017,c.paper[5]),(.482,.073,c.oak[5]),(3.728,.073,c.oak[4]),
                (3.777,.118,c.gold[4]),(3.912,.118,c.gold[5]),
                (3.944,.179,c.gold[2]),(4.081,.249,c.gold[4]),
                (4.217,.181,c.gold[5]),(4.254,.082,c.gold[6]))],10,axis)


def sleeve(b,top,width,length,wool,thread,*,stitches=7):
    """A single cuff in progress. The bottom is the bound end of the sleeve."""
    x,y,z=top
    c=b.c
    step=width/stitches
    b.front((x,y,z-length*.485),(width,.714,length),.411,wool[3])
    for row in range(4):
        v=z-(.22+.156*row)*length
        for i in range(stitches):
            a=x+(i-(stitches-1)*.5)*step
            ink=thread[5] if (i+row)%2==1 and row in (1,2) else wool[4]
            b.bend([(a+u*step,y-.411,v+t*step)
                    for u,t in ((-.311,.551),(0.,-.182),(.311,.551))],step*.122,ink,5)
    b.front((x,y-.081,z-.878*length),(width+.196,1.054,.224*length),.411,thread[4])
    for i in range(stitches):
        a=x+(i-(stitches-1)*.5)*step
        b.bore((a,y-.617,z-.794*length),(a,y-.617,z-.972*length),.146*step,thread[5],7)
    b.bore((x-width*.782,y,z),(x+width*.746,y,z),.252,c.oak[5],8)
    b.knob((x-width*.751,y,z),.571,c.gold)
    for i in range(stitches):
        a=x+(i-(stitches-1)*.5)*step
        b.hoop((a,y,z),.411,.168,wool[5],axis=X,n=8,sides=5)
