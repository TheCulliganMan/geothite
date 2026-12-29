"""Juvenile Castorock fossil surfaces on the exact original beaver rig."""
from math import sin,cos,pi,sqrt,copysign

def clamp(v):
    return max(0.,min(1.,v))

def mix(a,b,t):
    return tuple(x*(1-t)+y*t for x,y in zip(a,b))

def normal_field(pos,indices):
    out=[[0.,0.,0.]for _ in pos]
    for ia,ib,ic in zip(indices[::3],indices[1::3],indices[2::3]):
        a,b,c=(pos[i]for i in (ia,ib,ic))
        u=[b[k]-a[k]for k in range(3)]
        v=[c[k]-a[k]for k in range(3)]
        n=(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0])
        for i in (ia,ib,ic):
            for k in range(3):
                out[i][k]+=n[k]
    return [[round(x/sqrt(sum(z*z for z in nn)),6)for x in nn]for nn in out]

def ring(i,n,sides):
    if i==0:return 0.,0.
    if i==n-1:return 1.,0.
    return (1+(i-1)//sides)/(1+(n-2)//sides),2*pi*((i-1)%sides)/sides

def soft(x,power):
    return copysign(abs(x)**power,x)

def apply_castorock_fossil(parts):
    shield=0;ridge=0
    for p in parts:
        if p['species']!='castorock':continue
        name=p['name']
        sides={
            'overlapping fractured dorsal shield':26,
            'weathered dorsal ridge block':20,
            'low broad grounded palm':20,
            'separate webbed fossil digit':12,
            'separate ivory chisel incisor':22,
            'weight-bearing forelimb':20,
            'rounded rear haunch':20,
        }.get(name)
        if sides is None:continue
        v=p['positions']
        side=-1 if sum(q[0]for q in v)<0 else 1
        k=shield%3 if name=='overlapping fractured dorsal shield' else ridge
        pos=[];pig=[]
        for i,((x,y,z),w) in enumerate(zip(v,p['pigments'])):
            t,a=ring(i,len(v),sides)
            u,f=cos(a),sin(a)
            rad=max(0.,sin(pi*t))
            if name=='overlapping fractured dorsal shield':
                # Coarse geological faults cut the exposed pale course.
                # The real plate root and flank tip remain exact.
                exposed=clamp((f+.20)*3.)*rad
                fault=clamp(1.-3.2*abs(sin(3.8*pi*t+2.1*u+k*.8)))*exposed
                facet=abs(sin(3*a+1.7*t+k*.5))**1.2
                cz=(22,3,-17)[k]-12*t
                z=cz+(z-cz)*(1.-.20*facet*rad)
                x-=side*(2.2*fault+1.1*facet*rad)
                y-=2.8*fault+1.6*facet*exposed
                pale=clamp((f+.05)*2.7)*(1.-.80*fault)
                edge=clamp((abs(u)-.73)*3.)*exposed
                w=mix((0.,.16,.79),(.11,.78,.05),pale)
                w=mix(w,(0.,0.,.75),clamp(.85*fault+.35*edge))
            elif name=='weathered dorsal ridge block':
                z0=(22,0,-21)[k]
                zc=z0-7*t
                bevel=abs(sin(3*a+k))**1.1
                z=zc+(z-zc)*(1.-.15*rad*bevel)
                x*=1.-.14*rad*bevel
                fracture=clamp(1.-3.7*abs(sin(3.3*pi*t+1.7*u+k)))
                pale=clamp((f+.38)*2.)*clamp(t*3.0)*(1.-.84*fracture)
                w=mix((0.,.20,.77),(.15,.76,.04),pale)
            elif name=='low broad grounded palm':
                # A mineral block palm, not fur or a rubber paw. The
                # actual sole and bounding cross-section stay unchanged.
                r=rad**.58
                x=side*28.+13*r*soft(u,.53)
                y=7.+7*r*soft(f,.56)
                fault=clamp(1.-4.0*abs(sin(2.8*pi*t+1.9*u)))
                light=clamp((f+.17)*2.3)*(1.-.85*fault)
                w=mix((0.,.09,.88),(.08,.72,.13),light)
            elif name=='separate webbed fossil digit':
                cx=v[0][0]
                # Squared pale fossil knuckles and darker discrete toes.
                r=rad**.48
                x=cx+4.6*r*soft(u,.53)*(1.-.20*clamp((t-.42)*2.))
                y=5.3+4.1*r*soft(f,.68)
                light=clamp((f+.14)*2.2)*clamp((.82-t)*4.)
                w=mix((0.,.08,.86),(.13,.68,.11),light)
            elif name=='separate ivory chisel incisor':
                cx=side*(7.4+2.5*t)
                x=cx+(x-cx)*(1.-.21*clamp((t-.37)*2.1))
                # Shorter outward blade impression, retaining the exact
                # tooth ends and maximum forward projection. Natural
                # pale mineral face and dark rooted side, not tusk plastic.
                edge=clamp((abs(u)-.30)*1.9)
                root=clamp((.36-t)*3.)
                weather=clamp(.36*edge+.55*root+.24*clamp((t-.72)*4.))
                w=mix((.86,.09,.02),(.12,.66,.16),weather)
            else:
                # Broad cut-stone lower fore/hind side planes.
                bevel=abs(sin(3*a+.5))**1.3
                cx=side*(24+3*t)
                z0=21. if name=='weight-bearing forelimb' else -21.
                x=cx+(x-cx)*(1.-.12*bevel*rad)
                z=z0+(z-z0)*(1.-.10*bevel*rad)
                fault=clamp(1.-4.*abs(sin(3*pi*t+1.6*f)))
                light=clamp((side*u+.27)*2.)*rad*(1.-.75*fault)
                w=mix((0.,.13,.82),(.08,.74,.12),light)
            pos.append([round(q,6)for q in (x,y,z)])
            pig.append([round(q,6)for q in w])
        # Protected exact attachment caps and tooth termini.
        pos[0]=v[0][:]
        pos[-1]=v[-1][:]
        p['positions']=pos
        p['normals']=normal_field(pos,p['indices'])
        p['pigments']=pig
        if name=='overlapping fractured dorsal shield':shield+=1
        if name=='weathered dorsal ridge block':ridge+=1
    return parts
