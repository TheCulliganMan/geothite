"""St Cloud stoneworks. One set of consistent rock cuts and tools."""
from math import cos, pi, sin, tau
from random import Random

from mathutils import Matrix, Vector

from northstar_art import paint, ramp
from northstar_housewares import X, Y, Z


def quarry(c):
    c.granite=(
        ramp("Pearl","141927 313445 555669 858597 a5a5b5 cacacb fffcec",.274,.14),
        ramp("Rose","30171e 562b31 773c42 a35a59 ce867c e6a48f ffe6c2",.231,.11),
        ramp("Plaza","1e2025 353330 665851 918172 c2af97 e1d1bf fff6ea",.241,.13)
    )
    c.raw=(
        ramp("Pearl raw","141927 313445 56586b 898995 a5a5b5 cacacb fffcec",.813),
        ramp("Rose raw","30171e 562b31 773c42 9c5759 ce867c e6a48f ffe6c2",.917),
        ramp("Plaza raw","1e2025 353330 665851 918172 c2af97 e1d1bf fff6ea",.823)
    )
    c.factory=ramp("Machine blue","081526 152e4d 1a4263 215584 387eb0 5ba4c8 a3d7e9",.276,.151)
    c.shield=ramp("Safety paint","6d1c1c a62e1d d2421e e95714 fd851f fdc244 fff7bf",.279,.181)
    c.rubber=paint("Vulcanized","121622",.732)


def slab(b,p,size,kind,seed,turn=None,polished=False):
    # Flecks sit a fraction above their host face. A stone turned on end
    # carries its mica, including across the visible sides of a cut.
    rot=turn if turn is not None else Matrix.Identity(3)
    w,d,h=size
    ink=(b.c.granite if polished else b.c.raw)[kind]
    if polished or h < 3.:
        b.eased(p,size,min(.681,h*.27),ink[4],turn=rot)
    else:
        cut=Random(seed+446)
        # Short, offset vertical flats on the quarry stock. Leave a broad
        # continuous plane between them for the clean sawn face.
        last=None
        for z,edge in [(-.5,.468),(-.418,0.),(.229,0.),(.43,0.),(.5,.467)]:
            dx,dy=w*.5-edge,d*.5-edge
            ring=[]
            for sx,sy in ((1,-1),(1,1),(-1,1),(-1,-1)):
                a=cut.uniform(.427,1.41)
                d0=cut.uniform(.337,1.156)
                pair=[(dx-a,dy),(dx,dy-d0)]
                if sx==sy:
                    pair.reverse()
                ring.extend(Vector(p)+rot@Vector((sx*x,sy*y,z*h)) for x,y in pair)
            ids=b.verts(ring)
            if last:
                b.connect(last,ids,[ink[cut.choice((2,3,4)) if k%2==0 else 3] for k in range(8)])
            else:
                b.face(ids[::-1],ink[2])
            last=ids
        b.face(last,ink[4])
    rand=Random(seed)
    for u,v,normal,width,height,level in [(X,Y,Z,w,d,h),(X,Z,-Y,w,h,d),
                                          (Y,Z,X,d,h,w),(-Y,Z,-X,d,h,w)]:
        at=Vector(p)+rot@normal*(level*.5+.014)
        def point(a,q):
            return at+rot@(u*a+v*q)
        for j in range(min(117,int(width*height*.26))):
            x=(width-1.718)*(rand.random()-.5)
            y=(height-1.913)*(rand.random()-.5)
            if not polished and (abs(y)>height*.406 or abs(x)>width*.5-1.597):
                continue
            radius=rand.uniform(.103,.497)
            phase=rand.uniform(0,pi)
            r=rand.uniform(.351,1.01)
            color=rand.choice((1,2,2,3,5,5,6))
            b.panel([point(x+radius*cos(phase+k*tau/5),y+radius*r*sin(phase+k*tau/5))
                     for k in range(5)],ink[color])
        if polished and width>8 and height>6 and seed%2:
            b.panel([point(x*width,t*height)+rot@normal*.026
                     for x,t in [(-.371,-.19),(.198,.418),(.014,.418),(-.371,.011)]],ink[5])
            b.panel([point(x*width,t*height)+rot@normal*.026
                     for x,t in [(-.371,-.34),(.331,.418),(.273,.418),(-.371,-.276)]],ink[6])


def wheel(b,x,y,z,r,orientation):
    c=b.c
    q=Vector(orientation)
    at=Vector((x,y,z))
    b.lathe(at,[(0,r*.231,c.iron[1]),(1.117,r*.231,c.gold[4]),(1.269,r*.145,c.iron[3])],
            n=9,axis=q)
    b.hoop(at+q*.578,r,.316,c.red[3],axis=q,n=17,sides=6)
    m=Z.rotation_difference(q)
    for j in range(4):
        v=m@Vector((cos(j*tau/4+.739),sin(j*tau/4+.739),0))
        b.bore(at+q*.579,at+q*.578+v*r,.212,c.iron[3],7)
        if j==0:
            b.bore(at+v*r+q*.578,at+v*r+q*2.118,.279,c.iron[1],8,.41)


def feet(b,w,d,h,ink):
    c=b.c
    for s in (-1,1):
        for l in (-1,1):
            x=s*(w*.5-2.234)
            y=l*(d*.5-2.23)
            b.lathe((x,y,0),[(0,1.853,c.rubber),(.764,1.918,c.rubber),(1.05,1.064,c.iron[5]),
                       (2.381,1.084,c.iron[3])],n=8)
            b.eased((x,y,h*.5+1.138),(3.364,3.394,h-2.157),.376,ink[3],n=2)
        b.box(s*(w*.5-2.234),0,h*.404,2.871,d-2.726,1.896,ink[2])
    b.eased((0,0,h-.731),(w,d,1.461),.613,ink[3])
    b.eased((0,0,h-.959),(w+.311,d+.317,.516),.352,ink[4])


def mallet(b,x,y,z,a):
    c=b.c
    v=Vector((cos(a),sin(a),0))
    at=Vector((x,y,z))
    normal=Vector((-sin(a),cos(a),0))
    b.lathe(at,[(0,.846,c.ash[2]),(.413,.897,c.ash[4]),(1.211,.771,c.red[3]),
                  (4.721,.712,c.red[4]),(4.928,.713,c.ash[3]),(11.551,.619,c.oak[5]),
                  (14.91,.754,c.walnut[3])],n=9,axis=v)
    b.lathe(at+v*13.128-normal*3.386,[(0,1.629,c.iron[3]),(.421,1.814,c.iron[5]),
             (1.364,1.816,c.iron[4]),(1.773,1.379,c.iron[3]),(4.171,1.453,c.iron[3]),
             (5.349,1.796,c.iron[2]),(6.214,1.796,c.iron[4]),(6.546,1.612,c.iron[5])],n=8,axis=normal)
