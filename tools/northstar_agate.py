"""The sawn lake agate exhibited by the ranger and the Lakeside geologist."""

from math import cos, sin, sqrt, tau

from mathutils import Vector

from northstar_housewares import Z


def specimen(b):
    c=b.c
    ring=None
    for k,(y,r,ink) in enumerate([(2.69,.567,c.ash[3]),(2.038,.927,c.ash[3]),
            (.41,1,c.ash[2]),(-.761,.976,c.ash[4]),(-1.131,.891,c.plum[3]),(-1.194,.863,c.paper[5]),
            (-1.259,.751,c.red[3]),(-1.311,.691,c.sun[5]),(-1.384,.653,c.ivory[5]),
            (-1.42,.584,c.walnut[4]),(-1.463,.526,c.red[4]),(-1.552,.473,c.ivory[4]),
            (-1.231,.411,c.iris[5]),(.289,.387,c.iris[2])]):
        loop=[]
        for j in range(21):
            u=tau*j/21
            size=r*(.98+.079*cos(3*u)+.084*sin(5*u)+.054*sin(4.531*j))
            chip=.346*sin(4.491*j+k*1.212) if k<4 else 0
            x=4.962*size*cos(u)+size*.328+(1-r)*.721
            z=5.116+3.872*size*sin(u)+x*.23+chip
            loop.append((x,y+.489*(z-5.117)+chip,z))
        edge=b.verts(loop)
        if ring is None:
            b.face(edge[::-1],ink)
        else:
            grain=[c.ash[1+(j*7+3*k)%4] for j in range(21)] if k<4 else ink
            b.connect(ring,edge,grain)
        ring=edge
    b.face(ring,c.iris[1])
    for j in range(19):
        a=j*2.401
        u=1.424*sqrt(j/18)
        x=.447+cos(a)*u
        z=5.226+sin(a)*u*.839
        p=Vector((x,.364+.489*(z-5.117),z))
        axis=Vector((-.206*cos(a),-1,.35-.19*sin(a))).normalized()
        d=1.432+.714*sin(j*6.721)
        ink=c.iris if j%3 else c.sky
        b.bore(p,p+axis*d,.353,ink[3+j%3],6,.336)
        b.bore(p+axis*d,p+axis*(d+.434),.336,ink[5+j%2],6,.026)
