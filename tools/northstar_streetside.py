"""Balconies, glazed porches and signs shared by the two river cities."""

from math import cos, pi, sin

from mathutils import Vector

from northstar_farmstead import brace
from northstar_housewares import Y, Z
from northstar_navigation import panes
from northstar_pitched import pitch, ridge


def gable(m,x,z,half,h,roof,wood,edge,*,front=4.15,back=23.31):
    """A full return, so the verge and the ridge meet from either side."""
    b,s=m.body,m.s
    b.relief([(x-half,z-.82),(x+half,z-.82),(x,z+h)],back,back-front,wood[3])
    for i in range(1,14):
        u=(i-7)*half/7
        top=z+h*(1-abs(u/half))
        b.box(x+u,front-.17,(z+top)*.5,1.116,.763,top-z,wood[4+i%2])
    tip=(x,front-1.241,z+h+1.29)
    end=(x,back,tip[2])
    for side in (-1.,1.):
        toe=(x+side*(half+1.327),tip[1],z-.136)
        rear=(toe[0],back,toe[2])
        face=(rear,toe,end,tip) if side<0. else (toe,rear,tip,end)
        pitch(b,s,m,*face,roof,edge,w=4.072,h=2.81,seed=round(x*side))
        brace(b,Vector(toe)-Z*1.053,Vector(tip)-Z*1.053,1.821,1.855,edge[5])
        brace(b,Vector(toe)-Z*2.23+Y*.234,Vector(tip)-Z*2.23+Y*.234,.736,1.715,wood[1])
    ridge(b,s,m,tip,end,roof,.736)
    b.eased((x,front-1.183,z),(half*2+2.847,2.124,1.982),.242,edge[4])


def disk(m,x,y,z,r,paint):
    b=m.body
    b.bore((x,y+2.973,z),(x,y,z),r,m.tin[2],24)
    b.bore((x,y+.078,z),(x,y-.268,z),r*.944,paint[2],24)
    b.hoop((x,y-.246,z),r*.903,r*.084,m.c.gold[4],axis=Y,n=28,sides=6)


def ironwork(m,x,front,z,w,paint,*,levels=7.4):
    b,s=m.body,m.s
    b.eased((x,(front+12.731)*.5,z),(w,13.481-front,1.053),.293,m.pale[4],n=2)
    b.eased((x,front,z-.112),(w+.812,1.661,.917),.247,paint[3],n=2)
    n=round(w/2.31)
    for i in range(n+1):
        u=x+(i/n-.5)*(w-1.21)
        b.bore((u,front,z+.353),(u,front,z+levels),.274 if i%3 else .431,paint[2],6)
        if i%3==0:
            b.bore((u,front,z+levels*.5-.967),(u,front,z+levels*.5+.967),
                   .576,m.c.gold[3],6,.396)
    for h in (1.237,levels):
        b.bore((x-w*.5,front,z+h),(x+w*.5,front,z+h),.517,paint[4],8)
        for side in (-1.,1.):
            u=x+side*(w*.5-.636)
            b.bore((u,front,z+h),(u,12.744,z+h),.456,paint[3],7)
    s.eased((x,front,z+levels+.408),(w,1.136,.692),.322,m.snow[5],n=2)


def gallery(m,x,z,w,paint,trim,*,base=7.832,levels=1,light=0):
    """Two tall sashes with an inset stone sill behind a wrought rail."""
    b=m.body
    for i in range(levels):
        floor=z+i*13.747
        for j in (-1.,1.):
            panes(b,x+j*w*.224,10.89,floor+1.391,w*.343,10.671,trim,
                  (light+i+int(j))%3==1,False)
        ironwork(m,x,base,floor,w,paint,levels=4.912)
        for side in (-1.,1.):
            u=x+side*w*.411
            b.bore((u,11.614,floor-3.487),(u,base,floor-.467),.672,trim[3],6)


def climber(m,x,y,z,width,top,*,autumn=False):
    b,v,c=m.body,m.v,m.c
    # The vine leaves the wire lattice visible in the winter.
    for j in range(3):
        u=x+(j-1)*width*.407
        b.bore((u,y,z),(u,y,top),.388,c.walnut[3],6)
    for i in range(6):
        h=z+(top-z)*(.061+i*.179)
        b.bore((x-.49*width,y,h),(x+.49*width,y,h),.281,c.ash[3],6)
    for j in range(2):
        pts=[Vector((x+width*(.161*sin(i*.844+j*1.17)+.337*j-.169),y-.577,
                    z+(top-z)*(i/14))) for i in range(15)]
        b.bend(pts,.179,c.walnut[2],5)
        for i,p in enumerate(pts[1:]):
            for k in range(3):
                a=i*2.41+j*1.78+k*2.09
                stem=Vector((cos(a),-.431,sin(a)))
                leaf=Vector((-stem.z,0,stem.x))
                mid=p+stem*1.686
                t=mid+stem*(1.214+.398*cos(a*4))
                colors=c.red if autumn and i%3 else c.sun if autumn else c.leaf
                for side in (-1.,1.):
                    q=mid+leaf*(1.352*side)
                    loop=[p,q,t,mid-Y*.491]
                    v.panel(loop if side<0. else loop[::-1],colors[2+(i+k+int(side))%3])
            if not autumn and i%4==0:
                v.bore(p,p-Y*1.129,.556,c.iris[4],6,.733)
                v.bore(p-Y*1.115,p-Y*1.346,.378,c.sun[5],6)


def pennants(m,left,right,y,top,drop,n):
    b,c=m.body,m.c
    def point(t):
        return Vector((left+(right-left)*t,y-.758*sin(pi*t),top-4.*t*(1.-t)*drop))
    b.bend([point(i/24) for i in range(25)],.171,c.ash[1],6)
    for i in range(n):
        a=point((i+.099)/n)
        q=point((i+.854)/n)
        tip=(a+q)*.5-Vector((.89*sin(i*1.62),.818,4.647+.349*cos(i)))
        color=(c.sun[4],c.red[4],m.milk[6],m.blue[4])[i%4]
        b.prism([a,q,tip],-Y*.197,color)
        b.bore(a,q,.255,m.milk[5],6)


def conservatory(m,x,front,back,z,r,ribs):
    """A curved glasshouse with iron glazing bars and a boarded end sill."""
    b,s=m.body,m.s
    def point(k,y):
        angle=pi*k/12.
        return Vector((x-r*cos(angle),y,z+r*.944*sin(angle)))
    for k in range(12):
        p=point(k,front)
        q=point(k+1,front)
        b.panel([p,q,point(k+1,back),point(k,back)],m.pane[3+(k*5)%3])
        if k%2==0:
            b.bore(p,point(k,back),.548,m.sage[2],8)
        if 1<=k<=9:
            u=x-r*cos(pi*(k+.5)/12.)
            b.panel([q,p,Vector((x,front,z))],m.pane[4+(k%2)])
            b.bore((u,front-.418,z),(u,front-.418,(p.z+q.z)*.5),.411,m.sage[2],6)
        else:
            b.panel([q,p,Vector((x,front,z))],m.pane[3])
        if 2<=k<=9:
            s.prism([p,q,point(k+1,back),point(k,back)],Z*1.227,m.snow[5+(k%2)])
    for i in range(ribs+1):
        y=front+(back-front)*i/ribs
        b.bend([point(k,y) for k in range(13)],.634,m.sage[2 if i%2 else 4],7)
    for height in (0.,r*.346):
        b.eased((x,front-.404,z+height),(2.*r-.597,1.277,1.147),.197,m.sage[2])
    for sign in (-1.,1.):
        u=x+sign*r
        b.eased((u,(front+back)*.5,z),(1.611,back-front+.926,1.922),.187,m.milk[5])
    b.bore((x,front,z+r*.944),(x,back,z+r*.944),.887,m.c.gold[3],8)
