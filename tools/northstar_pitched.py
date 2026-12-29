"""Lay individual cut shingles on hips, gables and valley intersections."""
from math import ceil, floor
from random import Random

from mathutils import Vector

from northstar_housewares import Z


def clip(points,side):
    # One half plane in roof coordinates. Slide the beveled ends up the rake.
    out=[]
    for p,q in zip(points[-1:]+points[:-1],points):
        a,b=side(*p),side(*q)
        if (a<0.)!=(b<0.):
            f=a/(a-b)
            out.append((p[0]+f*(q[0]-p[0]),p[1]+f*(q[1]-p[1])))
        if b>=0.:out.append(q)
    return out


def pitch(b,cap,m,a,r,c,d,roof,trim,*,seed=47,w=4.76,h=3.108,medium=.33,over=.31,cut=.26):
    """Eave left to right, then upper left and right. Collapse the top to form a hip."""
    a,r,c,d=map(Vector,(a,r,c,d))
    u=(r-a).normalized()
    dx=(r-a).length
    left=(c-a).dot(u)
    right=(d-a).dot(u)
    v=c-a-u*left
    depth=v.length
    v.normalize()
    n=u.cross(v).normalized()
    assert n.z>0. and right>=left-1.e-4
    edge=[a,r,d]+([c] if (c-d).length>.01 else [])
    b.prism([p-Z*1.142 for p in edge],Z*1.176,trim[1])
    if dx>.27:
        b.bore(a-Z*.531,r-Z*.531,.551,trim[4],6)
        b.bore(a-Z*.972,r-Z*.972,.142,trim[6],6)
    rng=Random(seed)
    rows=max(1,round(depth/h))
    dy=depth/rows
    def side0(x,y):
        return x-y*left/depth
    def side1(x,y):
        return dx-x+(right-dx)*y/depth
    def place(x,y,z):
        return a+u*x+v*y+n*z
    for j in range(rows):
        y0=j*dy
        y1=min(depth,(j+1)*dy+over)
        x0=min(left*y0/depth,left*y1/depth)
        x1=max(dx+(right-dx)*y0/depth,dx+(right-dx)*y1/depth)
        xbase=.46*(j%2)+rng.uniform(-.063,.063)
        for i in range(floor(x0/w-xbase),ceil(x1/w-xbase)):
            p=(i+xbase)*w+.025
            q=p+w-.05
            lo=y0+rng.uniform(-.09,.024)
            shape=[(p,lo+cut),(p+cut,lo),(q-cut,lo),(q,lo+cut),(q,y1),(p,y1)]
            poly=clip(clip(shape,side0),side1)
            if len(poly)<3:continue
            area=sum(x*s-y*t for (x,y),(t,s) in zip(poly,poly[1:]+poly[:1]))
            if area<.374:continue
            ink=rng.choices([2,3,4,5],[.13,.48,.34,.05])[0]
            under=b.verts(place(x,y,.026) for x,y in poly)
            lift=rng.uniform(.291,.364)
            slide=lambda x,y:lift-.208*(y-lo)/dy+.047
            high=b.verts(place(x,y,slide(x,y)) for x,y in poly)
            b.face(under[::-1],roof[1])
            b.connect(under,high,roof[max(1,ink-1)])
            b.face(high,roof[ink])
            # Wind-scour leaves individual tile lips visible on the lower courses.
            if cap is None:continue
            edge=.581 if j==0 else .126
            scour=rng.random()<medium*edge
            roof_in=.23 if j==0 else .02
            start=.041+(rng.uniform(.0,.777) if j==0 else .0)
            if scour:start+=dy*(.544 if j==0 else .336)
            snow=clip(poly,lambda x,y:y-lo-start+(.21 if scour else .038)*(x-p))
            if len(snow)<3:continue
            if sum(x*s-y*t for (x,y),(t,s) in zip(snow,snow[1:]+snow[:1]))<.37:continue
            base=cap.verts(place(x,y,.077) for x,y in snow)
            level=rng.uniform(.714,.831)
            lip=cap.verts(place(x,y,.61) for x,y in snow)
            top=cap.verts(place(x+(p+q-2*x)*.5*roof_in,y+.022,level) for x,y in snow)
            cap.face(base[::-1],m.snow[1])
            cap.connect(base,lip,m.snow[3])
            cap.connect(lip,top,m.snow[4])
            cap.face(top,m.snow[5+(i+j)%2])


def ridge(b,s,m,a,c,roof,r=.743):
    start,end=map(Vector,(a,c))
    n=(end-start).normalized()
    for node,z,width,ink in [(b,.142,r,roof[2]),(s,.84,r*.67,m.snow[5])]:
        if node is not None:
            node.bore(start-n*.087+Z*z,end+n*.087+Z*z,width,ink,8)
    length=(end-start).length
    count=max(2,round(length/4.782))
    for j in range(count):
        p=start.lerp(end,(j+.5)/count)+Z*.165
        b.bore(p-n*.141,p+n*.141,r+.091,roof[4],8)


def hip(b,s,m,rect,z,rise,inset,roof,trim,*,seed=3,run=None):
    x,y,u,v=rect
    setback=(v-y)*.5 if run is None else run
    a=(x,y,z)
    r=(u,y,z)
    c=(u,v,z)
    d=(x,v,z)
    z1=z+rise
    i=(x+inset,y+setback,z1)
    j=(u-inset,y+setback,z1)
    k=(u-inset,v-setback,z1)
    l=(x+inset,v-setback,z1)
    for key,face in enumerate(((a,r,i,j),(r,c,j,k),(c,d,k,l),(d,a,l,i))):
        pitch(b,s,m,*face,roof,trim,seed=seed+73*key)
    for low,high in ((a,i),(r,j),(c,k),(d,l)):
        ridge(b,s,m,low,high,roof,.575)
    if run is None:
        ridge(b,s,m,i,j,roof,.873)
    else:
        corners=(i,j,k,l)
        b.prism([Vector(p)-Z*.917 for p in corners],Z*1.103,roof[3])
        s.prism([Vector(p)+Z*.11 for p in corners],Z*.658,m.snow[5])
        for p,q in zip(corners,corners[1:]+corners[:1]):
            ridge(b,s,m,p,q,roof,.543)
