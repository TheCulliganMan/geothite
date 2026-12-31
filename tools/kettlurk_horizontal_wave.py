from math import sin,cos,pi,sqrt
from kettlurk_breaker import normals,clamp,replace,unit,dot,cross
from kettlurk_crest_whitewater import foam_ribbon

F=(-.852,0.,.524)
L=(.524,0.,.852)

def sub(a,b):return [x-y for x,y in zip(a,b)]
def add(a,b):return [x+y for x,y in zip(a,b)]
def scale(a,n):return [x*n for x in a]
def rotate(a,b,v):
    k=cross(a,b);s=dot(k,k);c=dot(a,b)
    if s<1e-14:return v[:]
    return add(add(v,cross(k,v)),scale(cross(k,cross(k,v)),(1.-c)/s))

def horizontal_vertex(p):
    x,y,z=p
    # The high breaker, actual optical envelope and shallow ground wash
    # remain in their original authored coordinates. The intermediate deep
    # body bends back into a horizontally travelling open trough.
    t=sin(pi*clamp((y-20.)/54.))**2
    f=x*F[0]+z*F[2];l=x*L[0]+z*L[2]
    f2=-7.+(f+7.)*(1.-.33*t)-24.*t
    l2=l*(1.-.08*t)
    return [round(x+F[0]*(f2-f)+L[0]*(l2-l),6),y,round(z+F[2]*(f2-f)+L[2]*(l2-l),6)]

def transport_side_current(parts,part_index,seams,shift):
    # Transport intact shallow cross sections along a smooth water arc.
    # The original upper attachment and distal bearing rings remain exact;
    # no new wrist hinge or independent physical arm is introduced.
    p=parts[part_index];sides=20;rows=1+(len(p['positions'])-2)//sides
    rings=[[p['positions'][0]]]+[p['positions'][1+(j-1)*sides:1+j*sides]for j in range(1,rows)]+[[p['positions'][-1]]]
    centers=[tuple(sum(v[k]for v in r)/len(r)for k in range(3))for r in rings]
    new=[]
    for j,c in enumerate(centers):
        t=j/rows;offset=-shift*sin(pi*clamp((t-.14)/.68))**2
        new.append(add(c,scale(F,offset)))
    frames=[]
    for j,r in enumerate(rings):
        a=unit(sub(centers[min(rows,j+1)],centers[max(0,j-1)]))
        b=unit(sub(new[min(rows,j+1)],new[max(0,j-1)]))
        frames.append((a,b))
    def move(j,v,n):
        a,b=frames[j];c=centers[j];d=new[j]
        return add(d,rotate(a,b,sub(v,c))),rotate(a,b,n)
    pos=[];norm=[]
    for j,r in enumerate(rings):
        start=0 if j==0 else 1+(j-1)*sides if j<rows else len(p['positions'])-1
        for v,n in zip(r,p['normals'][start:start+len(r)]):
            q,m=move(j,v,n)
            pos.append([round(x,6)for x in q]);norm.append([round(x,6)for x in unit(m)])
    p['positions']=pos;p['normals']=norm
    # Existing attached whitewater uses the same smoothly interpolated
    # frames, found on the actual original bearing centerline. No independent
    # foam card or position-dependent detached shader.
    for i in seams:
        q=parts[i];verts=[]
        for v,n in zip(q['positions'],q['normals']):
            best=None
            for j in range(rows):
                a,b=centers[j:j+2];d=sub(b,a);u=clamp(dot(sub(v,a),d)/dot(d,d))
                dist=sub(v,add(a,scale(d,u)));d2=dot(dist,dist)
                if best is None or d2<best[0]:best=(d2,j,u)
            _,j,u=best
            a,_=move(j,v,n);b,_=move(j+1,v,n)
            verts.append([round(x*(1.-u)+y*u,6)for x,y in zip(a,b)])
        q['positions']=verts;q['normals'],volume=normals(verts,q['indices']);assert volume>0

def apply_horizontal_wave(parts):
    for i,parent,lo,hi,a,r in [(1,0,.15,.91,1.25,5.16),(2,0,.24,.86,4.40,5.64),(4,1,.10,.91,1.88,5.28),(5,1,.19,.85,5.02,4.32)]:
        replace(parts[i],10,lambda t,b,p=parent,l=lo,h=hi,a=a,r=r:foam_ribbon(p,l,h,a,r,t,b))
    for i in (0,1,2,3,4,5,7,45,46):
        p=parts[i];pos=[horizontal_vertex(v)for v in p['positions']]
        n,volume=normals(pos,p['indices']);assert volume>0
        p['positions']=pos;p['normals']=n
    transport_side_current(parts,18,(19,20),44.)
    transport_side_current(parts,30,(31,32),8.)
    return parts
