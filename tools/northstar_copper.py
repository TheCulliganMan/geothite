"""Folded sheet metal, standing seams and caps on hipped or stepped roofs."""
from math import cos, sin, tau
from mathutils import Matrix, Vector

from northstar_care import heart, trace
from northstar_housewares import X, Y, Z


def folded(b,s,m,ends,paint,n,*,seed=1,skip=None,apron=.54):
    """A planar fold from two eave corners to a corresponding higher pair."""
    a,q,p,t=map(Vector,ends)
    v=(q-a).normalized()
    across=(q-a).length
    slope=p-a-v.dot(p-a)*v
    up=v.cross(slope).normalized()
    assert up.z>0.
    skin=[a,q,t,p]
    b.prism([r-Z*1.09 for r in skin],Z*1.15,paint[1])
    # A folded lip traps the edge of the sheet under the eave.
    b.bore(a-Z*.385,q-Z*.385,apron,paint[3],8)
    b.bore(a-Z*.881,q-Z*.881,.193,paint[5],6)
    def rail(f):
        return a.lerp(q,f),p.lerp(t,f)
    for j in range(n):
        u=j/n
        w=(j+1)/n
        left,top=rail(u)
        right,end=rail(w)
        points=[left,right,end,top]
        ink=paint[3+int((seed+j*7)%9 in (0,1,5))]
        b.prism([r+up*.046 for r in points],up*.146,ink)
        if j and (not skip or not skip[0]<u<skip[1]):
            b.bore(left+up*.276,top+up*.276,.224,paint[2],6)
            b.bore(left+up*.508,top+up*.508,.144,paint[5],7)
        if s is None:continue
        # A deeper shoulder rests just behind the leading drip edge.
        edge=.46+.273*sin(j*.74+seed)
        tail=.46+.273*sin((j+1)*.74+seed)
        z0=.76+.121*sin((j*3+seed)*1.32)
        z1=.76+.121*sin(((j+1)*3+seed)*1.32)
        foot=slope.normalized()
        snow=[left+foot*edge,right+foot*tail,end,top]
        lo=s.verts(v+up*.139 for v in snow)
        hi=s.verts(v+up*h for v,h in zip(snow,(z0,z1,.897,.897)))
        s.face(lo[::-1],m.snow[2])
        s.connect(lo,hi,m.snow[4])
        s.face(hi,m.snow[5])
    return up


def metal_hip(b,s,m,rect,eave,inset,run,rise,paint,*,badge=False,bays=10,seed=1):
    x,y,u,v=rect
    apex=eave+rise
    a,q,r,d=[Vector(p) for p in [(x,y,eave),(u,y,eave),(u,v,eave),(x,v,eave)]]
    f,g,h,i=[Vector(p) for p in [(x+inset,y+run,apex),(u-inset,y+run,apex),
                                   (u-inset,v-run,apex),(x+inset,v-run,apex)]]
    for k,edge in enumerate(((a,q,f,g),(q,r,g,h),(r,d,h,i),(d,a,i,f))):
        normal=folded(b,s,m,edge,paint,bays,seed=seed+k*41,
                      skip=(.227,.773) if badge and not k else None)
        if badge and not k:
            center=(a+q).lerp(f+g,.46)*.5
            badge(b,m,center,normal)
    b.prism([p-Z*.744 for p in (f,g,h,i)],Z*.88,paint[3])
    s.prism([p+Z*.113 for p in (f,g,h,i)],Z*.792,m.snow[5])
    for p,q in ((a,f),(q,g),(r,h),(d,i),(f,g),(g,h),(h,i),(i,f)):
        b.bore(p+Z*.351,q+Z*.351,.431,paint[4],8)
        s.bore(p+Z*.869,q+Z*.869,.401,m.snow[5],8)


def seal(b,m,center,normal,*,radius=9.28,pulse=False):
    """Raised ceramic disk. The mounting ring stays sunk in the roof under snow."""
    c=m.c
    prev=b.rotation,b.origin
    b.origin=Vector(center)
    b.rotation=Z.rotation_difference(normal).to_matrix()
    last=None
    r=radius
    profile=((-0.08,.937,m.tin[1]),(.041,1.,m.tin[2]),(.126,1.,c.gold[3]),
             (.174,.969,c.gold[5]),(.176,.934,c.gold[5]),(.133,.906,m.tin[2]),
             (.155,.871,c.ivory[4]),(.168,.826,m.milk[6]))
    for lift,dye,ink in profile:
        ring=b.verts((1.201*r*dye*cos(i*tau/40),r*dye*sin(i*tau/40),r*lift)
                     for i in range(40))
        if last is not None:b.connect(last,ring,ink)
        else:b.face(ring[::-1],ink)
        last=ring
    b.face(last,m.milk[6])
    heart(b,(0,0,.167*r),.611*r,c.red[2],c.red[4],axis=Z)
    if pulse:
        b.rotation=b.rotation @ Matrix.Rotation(-1.570796327,3,"X")
        trace(b,0,-.292*r,0.,r*.081,m.milk[6])
    else:
        for j in range(3):
            a=.722+j*.213
            p=Vector((-.29-.18*cos(a),.129+.201*sin(a),.2875))*r
            q=Vector((-.29-.18*cos(a+.242),.129+.201*sin(a+.242),.2875))*r
            b.bore(p,q,.029*r,c.ivory[6],7)
    b.rotation,b.origin=prev


def rolled(m,x,r,h,run,rise,rect,sheet,*,n=16,bays=8,front=5.863,relief=.864,wood=None):
    """A barrel roof with a shallow vertical drum and recessed end walls."""
    b,s=m.body,m.s
    near,far=rect
    wood=wood or sheet
    def point(t,y):
        return Vector((x-r*cos(t),y,h+run+rise*sin(t)))
    for i in range(n):
        a=i*tau/(2*n)
        d=(i+1)*tau/(2*n)
        low,top=(a,d) if i<n//2 else (d,a)
        u,v=(far,near) if i<n//2 else (near,far)
        folded(b,None,m,(point(low,u),point(low,v),point(top,u),point(top,v)),
               sheet,bays,seed=i+7,apron=.247)
        # Shared radial offsets join adjacent sheets. Snow thins toward
        # the drip line and slips off the nearly vertical edge altogether.
        if 0<i<n-1:
            def snow(t,y):
                normal=Vector((-rise*cos(t),0.,r*sin(t))).normalized()
                amount=.231+.816*min(1.,1.3*sin(t))+.071*cos(y*.441+t*3.)
                return point(t,y)+normal*amount
            for j in range(bays):
                y0=near+.38+(far-near-.76)*j/bays
                y1=near+.38+(far-near-.76)*(j+1)/bays
                quad=[(a,y0),(d,y0),(d,y1),(a,y1)]
                lo=s.verts(point(t,y) for t,y in quad)
                hi=s.verts(snow(t,y) for t,y in quad)
                s.face(lo[::-1],m.snow[2])
                if not j:s.face([lo[0],lo[1],hi[1],hi[0]],m.snow[4])
                if j==bays-1:s.face([lo[2],lo[3],hi[3],hi[2]],m.snow[4])
                if i==1:s.face([lo[3],lo[0],hi[0],hi[3]],m.snow[4])
                if i==n-2:s.face([lo[1],lo[2],hi[2],hi[1]],m.snow[4])
                s.face(hi,m.snow[6])
        l,q=point(a,0.),point(d,0.)
        face=[(l.x,h-.633),(q.x,h-.633),(q.x,q.z-.596),(l.x,l.z-.596)]
        for y in (front,far-.898):
            b.relief(face,y+1.215,2.436,wood[3+i%2])
        for y in (near,far):
            a1,a2=point(a,y),point(d,y)
            b.bore(a1,a2,relief,m.tin[2],9)
            b.bore(a1-Z*.338-Y*.528,a2-Z*.338-Y*.528,.379,m.c.gold[4],8)
    for p in (x-r+.618,x+r-.618):
        b.box(p,(near+far)*.5,h+(run-1.076)*.5,1.652,far-near-2.301,run+.583,m.tin[2])
