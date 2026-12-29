"""Authentic mature Tapacitor crown and grounded root hands."""
from math import sin,cos,pi,sqrt,copysign

def clamp(x):
    return max(0.,min(1.,x))

def mix(a,b,t):
    return tuple(x*(1-t)+y*t for x,y in zip(a,b))

def normal_field(pos,indices):
    out=[[0.,0.,0.] for _ in pos]
    for ia,ib,ic in zip(indices[::3],indices[1::3],indices[2::3]):
        a,b,c=(pos[i] for i in (ia,ib,ic))
        u=[b[k]-a[k] for k in range(3)]
        v=[c[k]-a[k] for k in range(3)]
        n=(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0])
        for j in (ia,ib,ic):
            for k in range(3):
                out[j][k]+=n[k]
    return [[round(x/sqrt(sum(z*z for z in n)),7) for x in n] for n in out]

def ring(vertex,count,sides):
    if vertex==0:
        return 0.,0.
    if vertex==count-1:
        return 1.,0.
    return (1+(vertex-1)//sides)/(1+(count-2)//sides), 2*pi*((vertex-1)%sides)/sides

def shape_leaf(part,max_y):
    old=part['positions'];name=part['name'];outer=name.endswith('0')
    side=-1 if 'left' in name else 1
    p=[];colors=[]
    for i in range(len(old)):
        t,a=ring(i,len(old),28)
        swell=sin(pi*t)**.65 if 0<t<1 else 0.
        u,v=cos(a),sin(a)
        lobe=1.+.18*sin(6*pi*t)
        # The outboard fans are broad curled leaves; the second blade
        # of each original crest owner forms the upright shared center
        # crown. Keep their distinct roots and existing animation owners.
        if outer:
            x=side*(3+51*t)
            y=64-10*t+16*swell-side*u*16*swell*lobe
            z=-7-6*sin(pi*t)**2+swell*(3.2*v+side*u*8.0)
        else:
            x=side*(3+14*t)+7*u*swell
            y=51+38*t+15*swell-side*u*13*swell*lobe
            z=2-11*t+swell*(3.0*v-side*u*9.0)
        p.append([x,y,z])
        # Dark leaf edges and raised lighter midrib, not yellow chevrons
        # covering the entire leaf like a row of roof shingles.
        vein=clamp(1-6*abs(u))
        fork=clamp(1-5*abs(sin(pi*(4*t-abs(u)))))
        c=mix((0.,0.,1.),(0.,0.,0.),.26*abs(u)**4)
        c=mix(c,(0.,1.,0.),.42*vein+.22*fork*swell)
        colors.append([round(w,7) for w in c])
    if not outer:
        # Actual prior crown height, not a global model scale change.
        # Scale growth around the root only. Exact source outer bounds.
        h=max(q[1] for q in p)
        for q in p:
            q[1]=51+(q[1]-51)*(max_y-51)/(h-51)
    p=[[round(x,6) for x in q] for q in p]
    # Keep the outer tip/root exactly (same source width and physical
    # anchor), and the original inner root shared with the beet hull.
    p[0]=old[0][:]
    if outer:
        p[-1]=old[-1][:]
    part['positions']=p
    part['normals']=normal_field(p,part['indices'])
    part['pigments']=colors
    # Return the real bearing ring center for the associated stalk.
    j=14;start=1+(j-1)*28
    return [sum(q[k]for q in p[start:start+28])/28 for k in range(3)]

def apply_tapacitor_crown(parts):
    target=[p for p in parts if p['species']=='tapacitor']
    allv=[v for p in target for v in p['positions']]
    lo=[min(v[k]for v in allv)for k in range(3)]
    hi=[max(v[k]for v in allv)for k in range(3)]
    seats={}
    for p in target:
        if p['name'].startswith('ribbed scalloped beet leaf '):
            seats[p['name'].split('leaf ')[1]]=shape_leaf(p,hi[1])
    for p in target:
        name=p['name'];v=p['positions']
        if name.startswith('curved beet leaf stalk '):
            seat=seats[name.split('stalk ')[1]]
            root,tip=v[0],v[-1]
            delta=[b-a for a,b in zip(tip,seat)]
            # Same physical root on the actual crown hinge. Move the
            # distal stalk inside its newly shaped bearing leaf ring.
            pos=[]
            for i,q in enumerate(v):
                t,_=ring(i,len(v),14)
                pos.append([round(q[k]+delta[k]*t,6) for k in range(3)])
        elif name.startswith(('thick grown root limb ','distinct tapered soil contact root ')):
            sides=24 if name.startswith('thick grown') else 18
            pos=[v[0][:]]
            rows=(len(v)-2)//sides
            for j in range(rows):
                start=1+j*sides
                vertices=v[start:start+sides]
                c=[sum(q[k] for q in vertices)/sides for k in range(3)]
                r=[max(abs(q[k]-c[k])for q in vertices)for k in range(3)]
                for q in vertices:
                    p2=[]
                    for k in range(3):
                        d=q[k]-c[k]
                        bevel=d if r[k]<1e-8 else copysign((abs(d)/r[k])**.78,d)*r[k]
                        if k in (0,2):
                            # More substantial angular taproot fingers.
                            # Near exact source envelope, do not inflate.
                            room=hi[k]-q[k] if d>0 else q[k]-lo[k]
                            gain=.20*clamp(room/8.)
                            bevel*=1.+gain
                        candidate=c[k]+bevel
                        if candidate<lo[k] or candidate>hi[k]:
                            candidate=q[k]
                        p2.append(round(candidate,6))
                    pos.append(p2)
            pos.append(v[-1][:])
        elif name=='ribbed sugar-storing taproot hull':
            # More angular upper root crown only, never move the former
            # cheek/eye support or lower root. Preserve all original
            # native skin pivots and raw fore/rear extrema.
            pos=[]
            for i,(x,y,z) in enumerate(v):
                t,a=ring(i,len(v),40)
                taper=clamp((y-53.)/18.)
                radius=1.-.10*taper+.055*taper*cos(4*a)
                pos.append([round(x*radius,6),y,round(2.+(z-2.)*radius,6)])
        else:
            continue
        p['positions']=pos
        p['normals']=normal_field(pos,p['indices'])
    return parts
