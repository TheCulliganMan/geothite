"""Enamel and light fittings shared by the recovery rooms."""
from math import cos, pi, sin, tau
from mathutils import Vector

from northstar_housewares import X, Y, Z


def heart(b,origin,r,base,cap,axis=Y):
    # Two convex shoulders flow into the single tapered point.
    x,y,z=origin
    for s,d,dye in [(1.,0.,base),(.858,r*.087,cap)]:
        path=[]
        for i in range(36):
            a=i*tau/36
            u=r*sin(a)**3
            v=r*(13*cos(a)-5*cos(2*a)-2*cos(3*a)-cos(4*a)+2)/16
            path.append((u*s,v*s))
        if axis==Z:
            b.prism([(x+u,y+v,z+d) for u,v in reversed(path)],(0,0,r*.105),dye)
        else:
            b.relief([(x+u,z+v) for u,v in path],y-d,r*.105,dye)


def trace(b,x,y,z,scale,ink):
    pulse=[(-6.,-.18),(-3.51,-.18),(-2.876,.355),(-2.036,-.639),(-1.18,-.04),
           (-.622,-.24),(.051,1.988),(.679,-1.387),(1.452,-.13),(2.718,-.13),
           (3.343,.531),(4.093,-.131),(5.985,-.131)]
    b.bend([(x+scale*u,y,z+scale*v) for u,v in pulse],.154*scale,ink,6)


def console(b,x,y,z,w,h,c,display="pulse"):
    for d,s,tone in [(0,1,c.ivory[2]),(-.537,.952,c.ivory[6]),(-1.016,.846,c.teal[1]),
                     (-1.209,.769,c.teal[2])]:
        b.front((x,y+d,z),(w*s,.831 if d==0 else .426,h*s),.145*h,tone,4)
    scale=w/17.159
    front=y-1.516
    if display=="pulse":
        trace(b,x,front,z+.13,scale,c.cool)
    elif display=="amplitude":
        for i,k in enumerate([.21,.58,.37,.86,.69,.38,.54,.27,.64,.8,.35]):
            level=k*h*.393
            u=x+w*(i-5)*.059
            b.front((u,front,z-h*.178+level*.5),(.599*scale,.167,level),.129,
                    c.cream if i in (3,9) else c.cool,2)
    elif display=="scan":
        b.hoop((x-3.412,front,z),1.765,.137,c.cool,Y,18,6)
        b.bore((x-3.412,front+.09,z),(x-3.412,front-.121,z),.578,c.cream,12)
        for j,width in enumerate([4.626,3.031,5.378]):
            b.front((x+.13+width/2,front,z+.883-j*.88),(width,.174,.411),.148,c.cool,2)
    elif display=="respiration":
        for j in range(2):
            points=[]
            for n in range(26):
                a=n/25
                v=sin(a*4.119*pi+j*1.74)
                points.append((x+(a-.5)*w*.661,front,z+(j-.5)*2.257+v*.793))
            b.bend(points,.144,c.cool if j else c.cream,6)
    elif display=="ports":
        for s in (-1,1):
            for j in range(3):
                u,v=x+s*1.387,z+(j-1)*1.957
                b.hoop((u,front,v),.725,.137,c.cool,Y,10,6)
                b.bore((u,front+.094,v),(u,front-.138,v),.369,c.teal[4],10)
            for j in range(3):
                b.front((x+s*4.043,front,z+.768*(j-1)),(1.119,.162,.349),.139,c.cream,2)
    else:
        raise ValueError(display)
    for i in range(4):
        b.front((x+w*.237+i*scale*.617,y-1.426,z-.261*h),
                (.49*scale,.161,.317*scale),.106*scale,c.cream if i<2 else c.cool,2)
    b.box(x-w*.2,y-1.428,z+h*.282,w*.237,.117,h*.024,c.teal[4])


def keyboard(b,x,y,z,width,c):
    s=width/11.
    b.eased((x,y,z+.41*s),(11*s,4.267*s,.782*s),.509*s,c.ivory[3])
    b.eased((x,y,z+.798*s),(10.39*s,3.831*s,.213*s),.419*s,c.teal[1])
    for j in range(4):
        v=y+(1.5-j)*.821*s
        for i in range(11):
            if j==3 and i in (3,4,6,7):
                continue
            u=x+((i-5)*.884+.106*(j%2))*s
            w=4.269 if (j,i)==(3,5) else .754
            tone=c.plum[4] if (j,i)==(2,10) else c.teal[5] if i==0 else c.ivory[5]
            b.eased((u,v,z+.997*s),(w*s,.705*s,.345*s),.121*s,tone,n=1)


def cabinet(b,dye):
    c=b.c
    pearl=c.ivory
    for z,h,w,d,tone in [(.546,1.083,28.811,25.768,c.iron[2]),(1.241,.493,30.236,27.311,dye[4]),
                         (5.012,7.316,30.423,27.907,pearl[3]),(8.628,.61,30.981,28.739,dye[3]),
                         (9.373,1.137,31.39,29.181,pearl[6])]:
        b.eased((0,0,z),(w,d,h),1.894,tone,n=4)
    for s in (-1,1):
        b.front((s*7.221,-13.874,4.893),(13.893,.791,6.117),.649,pearl[5])
        b.front((s*7.221,-14.294,5.824),(6.172,.298,1.43),.547,dye[3])
        b.front((s*7.221,-14.412,5.797),(5.341,.326,.718),.213,dye[2])
        for y in (-10.193,10.193):
            b.bore((s*14.923,y,7.261),(s*15.416,y,7.261),.398,dye[4],8)
        for i in range(3):
            b.box(s*15.162,-.177,3.816+i*.756,.291,9.951,.339,dye[2])
    b.eased((0,10.828,10.223),(29.886,6.272,1.016),.648,pearl[4])
