"""Final adult Driftless cave-ledge shape, on existing authored rig only."""
from math import sqrt

def clamp(a):
    return max(0.,min(1.,a))

def unit_normals(pos,indices):
    out=[[0.,0.,0.] for _ in pos]
    for ia,ib,ic in zip(indices[::3],indices[1::3],indices[2::3]):
        a,b,c=(pos[i] for i in (ia,ib,ic))
        u=[b[k]-a[k] for k in range(3)]
        v=[c[k]-a[k] for k in range(3)]
        n=(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0])
        for i in (ia,ib,ic):
            for k in range(3):
                out[i][k]+=n[k]
    return [[round(x/sqrt(sum(z*z for z in n)),6) for x in n] for n in out]

def mix(a,b,t):
    return tuple(x*(1-t)+y*t for x,y in zip(a,b))

def apply_karstalker_ledge(parts):
    for p in parts:
        if p['species']!='karstalker':
            continue
        name=p['name']
        roof=name in ('continuous overhanging upper limestone shelf','fractured crown bedding plane','recessed dark underside of the shelf')
        floor=name in ('massive independent lower limestone slab','dark inset lower jaw bed')
        upper=name=='upper pendant cave-column tooth'
        lower=name=='lower rising cave-column tooth'
        cavity=name=='deep rear shadowed face cavity'
        if not any((roof,floor,upper,lower,cavity)):
            continue
        v=p['positions']
        xs,ys,zs=zip(*v)
        cx=(min(xs)+max(xs))/2
        zroot=(min(zs)+max(zs))/2
        ymin,ymax=min(ys),max(ys)
        pos=[];pig=[]
        for (x,y,z),w in zip(v,p['pigments']):
            old_x,old_y,old_z=x,y,z
            if upper or lower:
                # Long sharp mineral spears, with a broad attached root
                # and narrower exposed tips; the tooth owners stay exact.
                t=clamp((ymax-y)/(ymax-ymin) if upper else (y-ymin)/(ymax-ymin))
                f=1-.50*t**1.2
                x=cx+(x-cx)*f
                z=zroot+(z-zroot)*f
                # Hard fractured light edge rather than uniform rounded ivory.
                w=mix(w,(0.,0.,.95),.30*clamp((old_x-cx)/9.)*clamp(t+.25))
            if cavity:
                # The native eyes sit on the existing forward optic rig,
                # but the actual cave behind them must stay a dark void.
                w=mix(w,(0.,0.,.16),.90)
            elif roof or upper:
                # Rise of the real front overhang, taper into the original
                # back hinge and untouched roof apex. Same deformation on
                # stone underside and pendant roots preserves attachment.
                open_front=clamp((old_z-9.)/61.)
                y+=12.*open_front*clamp((96.-old_y)/25.)
                if roof:
                    rim=clamp((old_z-28.)/34.)
                    shadow=clamp((77.-old_y)/17.) if name!='fractured crown bedding plane' else .25
                    w=mix(w,(0.,0.,.95),.48*rim*shadow)
            else:
                # Lower shelf projects downward diagonally like the packed
                # side profile. Preserve actual lowest support and hinges.
                front=clamp((old_z-23.)/46.)
                y-=5.4*front*clamp((old_y-7.)/14.)
                if floor:
                    w=mix(w,(0.,0.,.95),.33*front*clamp((old_y-17.)/10.))
            pos.append([round(q,6) for q in (x,y,z)])
            pig.append([round(q,6) for q in w])
        p['positions']=pos
        if pos!=v:
            p['normals']=unit_normals(pos,p['indices'])
        p['pigments']=pig
    return parts
