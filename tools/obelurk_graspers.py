"""Obelurk's two original spread flattened grasping fins."""
from math import sin,cos,pi,sqrt,copysign

def clamp(v):
    return max(0.,min(1.,v))

def smooth(v):
    v=clamp(v);return v*v*(3.-2.*v)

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

def apply_obelurk_graspers(parts):
    for p in parts:
        if p['species']!='obelurk' or p['name']!='broad grasping cephalopod fin':
            continue
        v=p['positions']
        side=-1 if p['joint']=='left' else 1
        sides=32
        rows=(len(v)-2)//sides
        outer=max(abs(q[0])for q in v)
        front=max(q[2]for q in v)
        pnew=[v[0][:]]
        pigments=[p['pigments'][0][:]]
        for row in range(rows):
            t=(row+1)/(rows+1)
            rad=sin(pi*t)
            start=1+row*sides
            ring=v[start:start+sides]
            center=[sum(q[k]for q in ring)/sides for k in range(3)]
            axis=[ring[0][k]-center[k] for k in range(3)]
            thickness=[ring[8][k]-center[k] for k in range(3)]
            # Preserve the real bearing root and tip. The proximal
            # quarters merge into the unchanged organic mantle.
            gate=smooth((t-.10)/.24)*smooth((1.-t)/.18)
            for j,q in enumerate(ring):
                a=2*pi*j/sides;u,f=cos(a),sin(a)
                # A flatter purple hydrofoil, with a broad wedge plane
                # and narrow edge, not another rounded octopus leg.
                y=center[1]+axis[1]*u*(1.+.14*gate)+thickness[1]*f*(1.-.54*gate)
                z=center[2]+axis[2]*u*(1.+.18*gate)+thickness[2]*f*(1.-.54*gate)
                # The long lower right paddle visibly opens beside the
                # body. Keep existing asymmetry and all terminal anchors.
                y+=(4.6 if side>0 else -1.8)*rad**2
                x=q[0]+side*5.3*gate*clamp((outer-abs(q[0]))/7.)
                # Do not expand the authoritative original raw bounds.
                if abs(x)>outer:x=q[0]
                if q[2]==front:z=front
                elif z>front:z=q[2]+.9*(front-q[2])
                edge=smooth((abs(u)-.68)*3.5)
                sheen=smooth((f+.15)*2.1)*gate
                vein=smooth(1.-6.*abs(sin(3.2*pi*t+.8*u)))*gate
                ink=mix((0.,.14,.82),(.03,.39,.51),sheen)
                ink=mix(ink,(.03,.54,.35),edge*.72)
                ink=mix(ink,(0.,.08,.83),.62*vein)
                pnew.append([round(k,6)for k in (x,y,z)])
                pigments.append([round(k,6)for k in ink])
        pnew.append(v[-1][:]);pigments.append(p['pigments'][-1][:])
        p['positions']=pnew
        p['normals']=normal_field(pnew,p['indices'])
        p['pigments']=pigments
    return parts
