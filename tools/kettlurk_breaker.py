"""Kettlurk: two continuous rooted sheets and a breaking high crest, not a loop.

All existing anatomy records, optical geometry and articulated side/foot
roots survive. The actual body curtain and its small attached flow ribbons
are generated together so they cannot drift apart.
"""
from math import sin,cos,pi,sqrt,copysign,exp,fsum

def clamp(x):
    return max(0.,min(1.,x))

def unit(v):
    l=sqrt(sum(q*q for q in v))
    return tuple(q/l for q in v)

def cross(a,b):
    return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])

def dot(a,b):
    return sum(x*y for x,y in zip(a,b))

def cubic(points,t):
    q=clamp(t)*(len(points)-1);j=min(len(points)-2,int(q));u=q-j
    a=points[max(0,j-1)];b=points[j];c=points[j+1];d=points[min(len(points)-1,j+2)]
    return tuple(.5*((2*bb)+(-aa+cc)*u+(2*aa-5*bb+4*cc-dd)*u*u+(-aa+3*bb-3*cc+dd)*u*u*u)
                 for aa,bb,cc,dd in zip(a,b,c,d))

def soft(x,n):
    return copysign(abs(x)**n,x)

def taper(t):
    if t in (0.,1.):return 0.
    return sin(pi*.5*min(1.,t/.18,(1.-t)/.16))**.80

# Main descending breaker. It is tall but already broadly slanted forward
# toward its actual low wash, not a circular pipe crossing the shoulder.
MAIN=[(-26,108,17),(-11,98,-5),(4,86,-16),(15,71,-21),(22,54,-20),(16,38,-14),(7,22,0),(-4,8,14),(-10,.6,18)]
# The front falling sheet continues diagonally across the central water,
# connecting to the same ground support instead of tracing the far edge.
INNER=[(-21,91,9),(-18,78,3),(-9,65,8),(-4,51,8),(0,38,10),(3,26,14),(8,12,16),(18,.6,14)]
LIP=[(-42,93,20),(-31,100,16),(-14,103,8),(1,103,-2),(17,99,-11),(31,91,-17),(43,82,-18)]

def body(which,t,a):
    c=cubic(MAIN if which==0 else INNER,t)
    r=taper(t);u,f=cos(a),sin(a)
    # A continuous widening sheet, with thinner returning face; keep
    # substantial deep water at the crest contact and broad low spray.
    if which==0:
        w=(16.+22*sin(pi*t*.82))*r
        d=(10.+7*sin(pi*t*.93))*r
    else:
        w=(12.+25*sin(pi*t*.82))*r
        d=(5.4+4.2*sin(pi*t)+6.6*exp(-((t-.16)/.19)**2))*r
    # An authored root-to-root depth reduction, not uniform shrinkage:
    # preserve the broad travelling sheet width and exact attachment /
    # wash end rings; the shared foam sampler follows this very surface.
    thinning=sin(pi*clamp((t-.19)/.63))**2
    if which==1:
        # The inner positive-normal face at the real left side-current
        # attachment must remain a broad seated water join. Relieve the
        # thinning locally across its actual bearing patch, not just one
        # test sample or the whole cross-section. The exposed face is still
        # thin; the seam shares the same parametric surface and UV course.
        bearing=exp(-((t-.42)/.11)**2)*clamp((f-.55)/.42)**2
        thinning*=1.-.70*bearing
    d*=1.-.30*thinning
    x=c[0]+w*soft(u,.70)
    y=(108.-107.4*t if which==0 else 91.-90.4*t)+r*(2.8*u+1.4*f)*sin(pi*t)
    z=c[2]+d*soft(f,.74)+(.22 if which==0 else -.30)*w*u
    # Small downstream folds, no symmetric torus cross section or thick
    # limb. The root itself is a sloping continuous low tidal wash.
    z+=r*1.3*sin(pi*t*5+2.2*u)*(1.-abs(f))
    return x,y,z

def lip(t,a):
    c=cubic(LIP,t);r=taper(t);u,f=cos(a),sin(a)
    # Crest travels across the top and breaks forward in a shallow blade,
    # not around the lower side of a ring.
    tangent=unit(tuple(x-y for x,y in zip(cubic(LIP,min(1,t+.003)),cubic(LIP,max(0,t-.003)))))
    side=unit(cross(tangent,(0.,0.,1.)))
    thick=unit(cross(side,tangent))
    w=(6.8+2.5*sin(pi*t))*r
    d=(2.7+1.7*sin(pi*t))*r
    return tuple(c[k]+side[k]*soft(u,.68)*w+thick[k]*(f*d+1.5*r*u*u) for k in range(3))

def rows(n,sides,fn):
    count=1+(n-2)//sides
    out=[]
    for j in range(count+1):
        t=j/count
        for k in range(1 if j in (0,count) else sides):
            out.append([round(x,6) for x in fn(t,2*pi*k/sides)])
    assert len(out)==n
    return out

def normals(pos,indices):
    out=[[0.,0.,0.]for _ in pos];volume=0.
    for ia,ib,ic in zip(indices[::3],indices[1::3],indices[2::3]):
        a,b,c=(pos[i]for i in (ia,ib,ic))
        u=[b[k]-a[k]for k in range(3)];v=[c[k]-a[k]for k in range(3)]
        n=cross(u,v)
        for i in (ia,ib,ic):
            for k in range(3):out[i][k]+=n[k]
        volume+=dot(a,n)/6.
    return [[round(q,6)for q in unit(n)]for n in out],volume

def line_sample(parent,lo,hi,angle,radius,t,a):
    def path(q):
        lo_ring=round(lo*38)/38;hi_ring=round(hi*38)/38
        angle_ring=round(angle/(2*pi)*20)*2*pi/20
        s=lo_ring+(hi_ring-lo_ring)*clamp(q)
        p=body(parent,s,angle_ring)
        # At the physical surface, not disconnected ribbons projecting
        # from unrelated parts of the creature.
        return p
    p=path(t)
    tangent=unit(tuple(x-y for x,y in zip(path(min(1,t+.004)),path(max(0,t-.004)))))
    u=unit(cross(tangent,(0.,0.,1.)))
    v=unit(cross(u,tangent))
    r=radius*sin(pi*t)**.48
    return tuple(p[k]+r*(u[k]*cos(a)+v[k]*sin(a))for k in range(3))

def replace(p,sides,fn):
    q=rows(len(p['positions']),sides,fn)
    n,volume=normals(q,p['indices'])
    if volume<0:
        q=rows(len(p['positions']),sides,lambda t,a:fn(t,-a))
        n,volume=normals(q,p['indices'])
    assert volume>0
    p['positions']=q;p['normals']=n

def apply_kettlurk_breaker(parts):
    # Existing ordinal mapping is the authored surface/foam relationship.
    replace(parts[0],20,lambda t,a:body(0,t,a))
    replace(parts[3],20,lambda t,a:body(1,t,a))
    replace(parts[6],20,lip)
    # Re-author the pigment direction for these actual longitudinal
    # surfaces: cyan running water, isolated fine white crests and
    # deep-water shadow, not copied horizontal banding from the old ring.
    for index in (0,3):
        p=parts[index];count=1+(len(p['positions'])-2)//20
        pigments=[]
        for j in range(count+1):
            t=j/count
            for k in range(1 if j in (0,count) else 20):
                a=2*pi*k/20
                u,f=cos(a),sin(a)
                thread=(.5+.5*cos(4*a+.55*sin(4*pi*t)))**5
                knots=.42+.58*(.5+.5*sin(7*pi*t+2.0*u))**2
                foam=(.68 if index==0 else .54)*thread*knots
                white=.07+.90*foam+.15*clamp((.16-t)*5.)
                # Only the high pocket has dark concentrated depth. The
                # lower falling water is a clean continuous cyan sheet,
                # not two dark rim stripes drawing the old donut again.
                dark=.12+(.57 if index==0 else .38)*clamp(-f)*clamp((.58-t)/.23)*(1.-foam)
                if f<-.95 and t<.12:dark=max(dark,.83)
                if white+dark>1.:white=1.-dark
                pigments.append([round(white,6),
                                 round(max(0.,.99-white-dark),6) if white+dark<=.99 else 0.,
                                 round(dark,6)])
        # Vertex order can be mirrored to retain the original winding;
        # both analytic sides still carry directional continuous threads.
        p['pigments']=pigments
    for i,parent,lo,hi,a,r in [
        (1,0,.15,.91,1.25,.78),(2,0,.24,.86,4.40,.65),
        (4,1,.10,.91,1.88,.70),(5,1,.19,.85,5.02,.62),
        (45,1,.20,.80,4.10,.65),(46,0,.10,.44,4.13,.58),
    ]:
        replace(parts[i],10 if i<6 else 16,
            lambda t,b,p=parent,l=lo,h=hi,a=a,r=r:line_sample(p,l,h,a,r,t,b))
    # The old low apron carried a vast indigo underside, which still
    # read as a black hole end-on even when the geometric ring was gone.
    # Keep the actual same triangular geometry, but give both sides the
    # same continuous clear descent with localized low aerated wash.
    apron=parts[7]
    weights=[]
    for j in range(31):
        t=j/30.
        for k in range(1 if j in (0,30) else 18):
            a=2*pi*k/18
            u,f=cos(a),sin(a)
            thread=(.5+.5*cos(4*a+.6*sin(5*pi*t)))**4
            white=.06+.68*(1.-t)**3*(.40+.60*thread)
            dark=.08+.24*t*clamp(-f)*(.60+.40*abs(u))
            weights.append([round(white,6),round(.98-white-dark,6),round(dark,6)])
    assert len(weights)==len(apron['pigments'])
    apron['pigments']=weights
    # The rear of the spectral face is part of the moving water crest.
    # The actual front eye-bearing rings (>0.53) retain exact dark ink.
    face=parts[9];weights=[]
    for i,w in enumerate(face['pigments']):
        t=0. if i==0 else 1. if i==len(face['pigments'])-1 else (1+(i-1)//20)/26.
        rear=clamp((.47-t)/.32)
        d=w[2]*.64*rear
        weights.append([w[0],round(w[1]+d,6),round(w[2]-d,6)])
    face['pigments']=weights
    # Larger clear swept horns at real game scale. Same exact root,
    # animation owner, tip and height, broader water blade through crest.
    for i in (16,17,28,29):
        p=parts[i];v=p['positions'];sides=18 if i in (16,28) else 16
        assert (len(v)-2)%sides==0
        count=(len(v)-2)//sides
        out=[v[0][:]]
        for j in range(count):
            t=(j+1)/(count+1);start=1+j*sides
            ring=v[start:start+sides]
            # Canonical six-decimal crown export must agree across Blender
            # Python and desktop Python, whose built-in sum differs.
            center=[fsum(q[k]for q in ring)/sides for k in range(3)]
            gain=1.+.40*sin(pi*t)**2
            for q in ring:
                out.append([round(center[0]+(q[0]-center[0])*gain,6),q[1],
                            round(center[2]+(q[2]-center[2])*gain,6)])
        out.append(v[-1][:])
        p['positions']=out;p['normals'],volume=normals(out,p['indices'])
        assert volume>0
    return parts
