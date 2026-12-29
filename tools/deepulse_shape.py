"""Compact adult-juvenile Deepulse ear and wing outline, on authored rig."""
from math import sin,cos,pi,sqrt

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
    return [[round(x/sqrt(sum(z*z for z in n)),6)for x in n]for n in out]

def ring(i,n,sides):
    if i==0:return 0.,0.
    if i==n-1:return 1.,0.
    return (1+(i-1)//sides)/(1+(n-2)//sides),2*pi*((i-1)%sides)/sides

def apply_deepulse_shape(parts):
    for p in parts:
        if p['species']!='deepulse':
            continue
        ear=p['name'].startswith('cupped tall pinna ')
        wing=p['name'].startswith('continuous scalloped flight patagium ')
        head=p['name']=='sculpted masked face'
        if not (ear or wing or head):continue
        v=p['positions']
        pos=[];pig=[]
        side=-1 if p['name'].endswith('-1') else 1
        for i,((x,y,z),w) in enumerate(zip(v,p['pigments'])):
            if ear:
                t,a=ring(i,len(v),32)
                u,f=sin(a),cos(a)
                r=sqrt(max(0.,1.-(2*t-1)**2))
                # Rounded small ear cup against the pink crown instead
                # of a long rabbit-like spike. Retain exact original base;
                # the overall model keeps the former maximum height.
                x=side*(14+10*t+14.0*r*u)
                y=72+28*t
                hollow=clamp((f-.10)*2.2)*clamp((.76-abs(u))*3.)*r
                z=10-6*t+6.1*r*f-4.2*hollow
                w=mix((0.,.91,.06),(0.,.12,.82),clamp(.72*hollow+.21*abs(u)**4))
                if i==0:
                    x,y,z=v[0]
            elif head:
                # Restore the compact ears nested against a broad pink
                # crown. Transfer former ear-only height to the rounded
                # skull while retaining the old computed HEAD neck:
                # 43+.4*(82-43) == (109/3)+.4*(92-109/3) == 58.6.
                # The deep bottom cap remains inside the unchanged ruff;
                # the brow, cheeks, eye and jaw region stays exact.
                if y>75.:
                    upper=(y-75.)/7.
                    x*=1.+.48*smooth(upper)
                    z=8.+(z-8.)*(1.+.12*smooth(upper))
                    y=75.+17.*upper
                elif y<46.:
                    y=(109./3.)+(y-43.)*(29./9.)
            else:
                # True broad low wing bays. Leave the shoulder-wrist
                # region and its exact source wing roots and terminal caps
                # unchanged. The adjustment is only distal to the wrist.
                span=abs(x)
                gate=smooth((span-41.)/12.)*(1.-smooth((span-68.)/9.))
                high=clamp((y-54.)/31.)
                low=clamp((53.-y)/35.)
                y-=9.0*gate*high + 3.7*gate*low
                z+=3.0*gate*(1.-.5*high)
            pos.append([round(q,6)for q in (x,y,z)])
            pig.append([round(q,6)for q in w])
        p['positions']=pos
        p['normals']=normal_field(pos,p['indices'])
        p['pigments']=pig
    return parts
