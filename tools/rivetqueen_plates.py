"""Final native Rivetqueen plate sculpt, applied to the existing authored family.
The original wing and eye ownership, animation pivots and ground contacts stay exact.
"""
from math import sqrt, copysign

WHITE=(1.,0.,0.)
RED=(0.,1.,0.)
STEEL=(0.,0.,1.)
INK=(0.,0.,0.)

def mix(a,b,t):
    return tuple(x*(1-t)+y*t for x,y in zip(a,b))

def clamp(t):
    return max(0.,min(1.,t))

def normals(pos, indices):
    accum=[[0.,0.,0.] for _ in pos]
    for ia,ib,ic in zip(indices[::3],indices[1::3],indices[2::3]):
        a,b,c=(pos[i] for i in (ia,ib,ic))
        u=[b[k]-a[k] for k in range(3)]
        v=[c[k]-a[k] for k in range(3)]
        n=(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0])
        for i in (ia,ib,ic):
            for k in range(3):
                accum[i][k]+=n[k]
    return [[round(x/sqrt(sum(z*z for z in n)),7) for x in n] for n in accum]

def apply_rivetqueen_plates(parts):
    for part in parts:
        if part['species']!='rivetqueen':
            continue
        name=part['name']
        outer=name.startswith(('queen heavy side armor shell','broad wax shield forelimb','mature cheek armor','rear carapace armor'))
        inset=name.startswith(('queen red side armor insert','orange or red forelimb armor insert','rusty patch wax plate'))
        crown=name.startswith(('queen crown central hardened','queen side crown horn'))
        antenna=name.startswith('gold or red antenna club')
        claw=name.startswith('paired wax repair claw')
        helmet=name=='dark bumblebee cranium'
        visor=name.startswith(('mature plated forehead stripe','articulated brow'))
        wing=name.startswith('veined ')
        if not any((outer,inset,crown,antenna,claw,helmet,visor,wing)):
            continue
        p=part['positions']
        lo=[min(v[k] for v in p) for k in range(3)]
        hi=[max(v[k] for v in p) for k in range(3)]
        center=[(a+b)/2 for a,b in zip(lo,hi)]
        r=[max(.001,(b-a)/2) for a,b in zip(lo,hi)]
        output=[]
        colors=[]
        for v,w in zip(p,part['pigments']):
            x,y,z=[(v[k]-center[k])/r[k] for k in range(3)]
            q=list(v)
            color=tuple(w)
            if outer or inset or helmet:
                # Squared chitin panels, retaining the exact bounding axes,
                # panel seat and optical clearance. Angular shoulders are
                # defined by low frequency bevels, not added spheres.
                exponent=.69 if outer else .82 if inset else .81
                for k,d in enumerate((x,y,z)):
                    if not helmet and abs(d)>1e-9:
                        q[k]=center[k]+r[k]*copysign(abs(d)**exponent,d)
                if outer:
                    # Steel panels have a dark edge rather than a uniformly
                    # red toy shell. Broad upper chamfer catches light.
                    bevel=clamp((max(abs(x),abs(y),abs(z))-.62)*2.0)
                    color=mix(STEEL,INK,.52*bevel)
                    color=mix(color,WHITE,.36*clamp((y-.18)*1.5)*(1-.45*bevel))
                elif inset:
                    bevel=clamp((max(abs(x),abs(y),abs(z))-.64)*2.5)
                    color=mix(RED,INK,.65*bevel)
                    color=mix(color,WHITE,.17*clamp(y)*(1-bevel))
                elif helmet:
                    color=mix(STEEL,INK,.57*clamp((.6-y)*.7))
                    color=mix(color,WHITE,.30*clamp(y))
            elif visor:
                # Separate silver brows over deep dark eyes. No change to
                # articulated brow geometry or optical ownership.
                color=mix(STEEL,WHITE,.35+.54*clamp(y))
                color=mix(color,INK,.36*clamp(-y))
            elif wing:
                # Native white membrane with cool veining instead of the
                # pink, flower-petal look. Do not modify wing geometry.
                color=(w[0],0.,w[2]+w[1]*.54)
            elif crown:
                # The reference crown is pale riveted metal, with dark
                # seams and angular pointed ribs, rather than red bulbs.
                if abs(x)>1e-9:
                    q[0]=center[0]+r[0]*copysign(abs(x)**.75,x)
                if abs(z)>1e-9:
                    q[2]=center[2]+r[2]*copysign(abs(z)**.75,z)
                color=mix(STEEL,WHITE,.22+.52*clamp((y+.5)*.75))
                color=mix(color,INK,.44*clamp(-y))
            elif antenna:
                # Small dark metallic clubs read like actual black antennae.
                q=[center[k]+(v[k]-center[k])*.81 for k in range(3)]
                color=mix(INK,STEEL,.38+.35*clamp(y))
                color=mix(color,WHITE,.33*clamp(y))
            elif claw:
                # Broad sharply separated red pincer fingers, not thin
                # wax nibs. Keep endpoints fixed for jaw/body ownership.
                q[0]=center[0]+r[0]*copysign(abs(x)**.70,x)
                color=mix(RED,INK,.52*clamp(-y))
                color=mix(color,WHITE,.28*clamp(y))
            output.append([round(a,6) for a in q])
            colors.append([round(a,7) for a in color])
        part['positions']=output
        if output!=p:
            part['normals']=normals(output,part['indices'])
        part['pigments']=colors
    return parts
