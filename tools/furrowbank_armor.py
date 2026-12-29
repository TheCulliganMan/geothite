"""Furrowbank's broad stratified digging armor, same original shell/rig."""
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

def ring(i,n,sides):
    if i==0:return 0.,0.
    if i==n-1:return 1.,0.
    return (1+(i-1)//sides)/(1+(n-2)//sides),2*pi*((i-1)%sides)/sides

def soft(x,p):
    return copysign(abs(x)**p,x)

def apply_furrowbank_armor(parts):
    band=0
    for p in parts:
        if p['species']!='furrowbank':continue
        name=p['name']
        shell=name=='broad curved overlapping armor band'
        shoulder=name=='articulated digging forequarter'
        if not(shell or shoulder):continue
        sides=32 if shell else 24
        v=p['positions']
        side=-1 if sum(q[0]for q in v)<0 else 1
        pos=[];pig=[]
        for i,((x,y,z),w) in enumerate(zip(v,p['pigments'])):
            t,a=ring(i,len(v),sides);u,f=cos(a),sin(a)
            rad=max(0.,sin(pi*t))
            if shell:
                cross=rad**.34
                # Segments should read as thick armored courses, not
                # three smooth ribbed sweater sleeves. Cut broad chamfers
                # and two real stepped mineral seams in each closed plate.
                outside=smooth((f+.74)*3)
                edge=max(smooth((.28-t)*8),smooth((t-.72)*8))
                fault=smooth(1-3.0*abs(sin(2.2*pi*t+.94*u+.42*band)))*outside*rad
                bevel=abs(sin(3*a+.6*band))**1.3*rad
                x=soft(u,.72)*cross*(36+band*1.4)
                y=48+32*cross*soft(f,.78)
                x*=1.-.05*bevel-.075*fault
                y-=3.8*fault+1.8*bevel*outside
                z-=1.9*fault*soft(u,.8)
                pale=outside*(1.-edge)*(.77+.23*smooth((.97-abs(u))*4.))
                w=mix((0.,.03,.93),(.19,.76,.02),pale)
                w=mix(w,(0.,0.,.94),clamp(.92*fault+.32*bevel*outside))
                w=mix(w,(.33,.62,0.),.42*outside*edge)
            else:
                # Substantial rounded-angular digging shoulder, rather
                # than a pet squirrel's narrow foreleg. Exact roots,
                # palms, claw mesh and ground are all kept.
                cx=side*(29+4*t);cz=30+8*t
                gain=1.+.16*rad*smooth((.82-t)*3)
                dx=x-cx
                candidate=cx+dx*gain
                if abs(candidate)>46.8:
                    candidate=cx+dx*min(gain,(46.8-abs(cx))/max(abs(dx),.001))
                x=candidate
                z=cz+(z-cz)*(1.+.10*rad)
                light=smooth((f-.02)*2.3)*rad
                seam=smooth(1.-3.7*abs(sin(2.6*pi*t+1.55*u)))*light
                w=mix((0.,.06,.89),(.08,.82,.05),light)
                w=mix(w,(0.,0.,.89),.75*seam)
            pos.append([round(q,6)for q in (x,y,z)])
            pig.append([round(q,6)for q in w])
        pos[0]=v[0][:]
        pos[-1]=v[-1][:]
        p['positions']=pos
        p['normals']=normal_field(pos,p['indices'])
        p['pigments']=pig
        if shell:band+=1
    return parts
