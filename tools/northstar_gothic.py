"""Duluth manor • coursed brownstone, lancet lights and hand-cut gray slate."""
from math import atan2, cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_art import bead, blade, paint, ramp, ray
from northstar_farmstead import Farm, brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate


class Stone:
    def __init__(self,c):
        self.c=c
        self.mauve=ramp("Plum brownstone","201931 39263c 56384c 734e5b 865d66 9e726f be9081 eabb95",.876)
        self.trim=ramp("Buff sandstone","292236 4d3a4b 68555f 8a7374 a18980 bea496 d5bba2 ebd6b3",.929)
        self.slate=ramp("Violet slate","121128 1d1d38 322b4f 453962 564773 73608e 9581a4 b8adc0",.681,.113)
        self.green=ramp("Verdigris flashing","111f2e 1a303d 265051 356867 478779 62a287 8cbea1 b2dfc1",.439,.431)
        self.glass=ramp("Leaded glass","161426 201d38 263355 294961 386a7b 489988 7ac09e bbebba",.239,.284)
        self.ivy=ramp("Boston ivy","1a2035 1a3545 21514a 2a614b 417854 699457 9bb55e d1c567",.902)
        self.snow=Farm(c).snow
        self.mist=paint("Seaglass","5bfccc",.34,0,1.18)
        self.faint=paint("Organ light","3fae9c",.383,.062,.49)
        self.violet=paint("Amethyst","cc9fe7",.408,0,.496)


def leaves(b,m,p,n,k):
    start=Vector(p)
    pts=[start]
    for j in range(n):
        v=Vector((.658*sin(j*.891+k),-.061,-1.675))
        q=pts[-1]+v
        pts.append(q)
        s=1 if j%2==0 else -1
        size=1.31+.668*sin(j*2.229)
        mid=q+Vector((s*.669,-.391,-.094))
        b.bore(q,mid,.124,m.ivy[1],5)
        for t in range(-1,2):
            direction=Vector((s*(1.488+t*.519),-.718,-.764+t*.872))
            blade(b,mid,direction*size*.869,Vector((s*.277,0,.783))*size,
                  -Y*.341,[m.ivy[1],m.ivy[2+(j+t)%2],m.ivy[3+(3*j+k)%3]],True)
    b.bend(pts,.259,m.ivy[1],6)


def stonework(b,m,w,h,key,spacing=9.346):
    # A recessed joint remains between consecutive rows. Close off each
    # staggered brick at both quoins, including the shortest half course.
    n=max(1,round(h/4.197))
    span=h/n
    b.box(0,1.842,h*.5,w,3.791,h,m.mauve[2])
    for j in range(n):
        l=-w*.5
        i=0
        while l<w*.5-.314:
            length=spacing*(.424 if i==0 and j%2 else 1.)+.612*cos(key+j*.77+i*2.19)
            if l+length>w*.5-3.91:length=w*.5-l
            z=(j+.5)*span
            ink=m.mauve[(3,4,5,4,4,3,5,4)[(j*5+i*3+key)%8]]
            # Chamfer the exposed upper arris. Leave the bed line dark.
            a=l+.095
            q=l+length-.093
            y=-.591+.137*sin(i+key+j)
            lo,hi=z-span*.5+.079,z+span*.5-.083
            b.prism([(a,0,lo),(a,y,lo+.101),(a,y,hi-.326),(a,y+.34,hi),(a,0,hi)][::-1],
                    (q-a,0,0),ink)
            l+=length
            i+=1


def arch_points(x,z,w,h):
    # A pointed arch with two distinct centers of curvature.
    r=w*.5
    rise=min(r*1.391,h*.434)
    pts=[(x-r,z),(x+r,z)]
    for k in range(11):
        u=1.-k*.2
        v=(max(0.,1.-abs(u)*.4286-abs(u)**2*.5714))**.5
        pts.append((x+r*u,z+h-rise+rise*v))
    return pts


def lancet(b,m,x,z,w,h,glow=0,crack=False,simple=False):
    # Back to front: dark reveal, cap, lead, colored panes, mullions.
    rear=-.194
    for grow,y,ink in [(1.341,1.153,m.trim[1]),(.998,1.622,m.trim[4]),
                        (.572,1.998,m.trim[5]),(.112,2.18,m.glass[0])]:
        b.relief(arch_points(x,z-grow,w+grow*2,h+grow*2.136),rear,y,ink)
    face=-2.431
    light=m.mist if glow==2 else m.faint if glow==1 else m.glass[2]
    b.relief(arch_points(x,z+.347,w-.832,h-.891),face+.196,.219,light)
    w0=w*.5-.472
    rise=min(w*.692,h*.433)
    mid=z+h-rise
    b.box(x,face-.118,z+h*.471,.527,.634,h*.911,m.glass[0])
    nt=1 if simple else 2
    for i in range(nt):
        y=z+(mid-z)*(i+1)/(nt+1)
        b.box(x,face-.167,y,w-.536,.588,.473,m.glass[0])
    for s in (-1,1):
        a=x+s*.373
        q=x+s*(w0-.054)
        b.panel([(a,face-.062,mid-.68),(q,face-.062,mid-1.701),(q,face-.062,z+.611),
                 (a,face-.062,z+.629)][::(-s)],m.glass[3] if not glow else m.faint if glow==1 else m.mist)
        if glow:
            b.panel([(a,face-.088,z+.661),(q,face-.088,z+.661),(q,face-.088,z+3.184),
                     (a,face-.088,z+2.891)][::s],m.glass[4])
        b.bend([(x,face-.295,mid-1.996),(a+s*.432,face-.299,mid+.431),
                (x+s*w0*.67,face-.299,mid+rise*.394)],.259,m.green[2],5)
        if not simple:
            b.box(x+s*w0*.49,face-.264,z+(mid-z)*.577,.284,.314,(mid-z)*1.139,m.glass[1])
            b.bend([(x+s*w0*.49,face-.496,mid*.624+z*.376),(a,face-.496,mid-.012),
                    (x+s*w0*.48,face-.496,mid+1.617),(q,face-.496,mid-.011),
                    (x+s*w0*.49,face-.496,mid*.624+z*.376)],.087,m.green[5],5)
    if not simple:
        p=z+h-.481*rise
        b.hoop((x,face-.227,p),w*.154,.283,m.green[3],-Y,n=12,sides=6)
        b.bore((x,face,p),(x,face-.321,p),w*.117,m.mist if glow else m.glass[5],10)
    b.eased((x,-1.868,z-.977),(w+4.47,4.487,1.49),.346,m.trim[5],n=1)
    b.eased((x,-1.294,z-2.019),(w+2.692,3.076,.866),.362,m.trim[2],n=1)
    if crack:
        b.bend([(x-1.771,face-.582,z+1.041),(x-.767,face-.582,z+5.226),
                (x-1.699,face-.582,z+6.487),(x+.38,face-.582,z+9.566),
                (x-.861,face-.582,z+11.281),(x+2.734,face-.582,z+14.615)],
               .219,m.glass[0],5)



def shingles(b,cap,m,lo,hi,edge,seed,rows,count,broken=(),thaw=0.):
    # Start at the eave. Each row of handcut shingles overhangs the top
    # of the course below it. The upper half of a slate may be missing.
    lo=Vector(lo)
    hi=Vector(hi)
    edge=Vector(edge)
    span=(hi-lo)
    N=edge.cross(span).normalized()
    if N.z<0:
        lo+=edge
        hi+=edge
        edge=-edge
        N=-N
    b.prism([lo-N*2.,lo+edge-N*2.,hi+edge-N*2.,hi-N*2.],N*2.,m.slate[1])
    def at(x,y,h=0.):
        return lo+edge*x/count+span*y/rows+N*h
    for row in range(rows):
        half=.5 if row%2 else 0.
        for j in range(int(count+half+.5)):
            l=max(0.,j-half)+.011
            r=min(j+1.-half,count)-.011
            dy=.047*sin(j*1.266+row*.728+seed)
            if (j,row) in broken:
                for h in (.137,.514):
                    b.prism([at(l,row+h,.033),at(r,row+h,.033),
                             at(r,row+h+.267,.033),at(l,row+h+.267,.033)],N*.347,m.c.ash[2])
                continue
            h=.591+.17*sin(row*2.096+seed+j*3.442)
            key=(row*31+j*11+seed)%9
            tone=m.slate[(3,3,4,3,2,4,3,3,2)[key]]
            plate=[at(l,row+.076+dy,h),at(l+.077,row-.067+dy,h),
                   at(r-.077,row-.067+dy,h),at(r,row+.076+dy,h),
                   at(r,row+1.041,.346),at(l,row+1.041,.346)]
            b.prism([q-N*.524 for q in plate],N*.524,tone)
    def top(x,y):
        depth=1.653+.287*sin(x*1.183+.291*y)
        return at(x,y,depth)
    # One connected skin with a wind-scoured lower edge. Filter the
    # discontinuities from the exposed lower courses to avoid thin spikes.
    curves=[]
    for i in range(2*count+1):
        x=i*.5
        start=.366+thaw+.493*sin(x*1.361+seed)+.18*cos(x*3.177)
        if i%11==3:start+=.401
        curves.append((x,max(.024,start)))
    for i in range(len(curves)-1):
        x,r=curves[i]
        y,t=curves[i+1]
        cap.panel([at(x,r,-.162),at(y,t,-.162),top(y,t),top(x,r)],m.snow[4])
        cap.panel([top(x,r),top(y,t),top(y,rows+.067),top(x,rows+.067)],m.snow[6])
    for s,(x,r) in enumerate((curves[0],curves[-1])):
        face=[at(x,r),top(x,r),top(x,rows+.067),at(x,rows+.067)]
        cap.panel(face if s==0 else face[::-1],m.snow[5])


def gable(b,cap,m,x,y,w,d,z,rise,seed):
    l=x-w*.5
    r=x+w*.5
    top=z+rise
    b.relief([(l,z),(x,top),(r,z)],y+d,d,m.mauve[3])
    for j in range(-4,5):
        a=x+j*w*.091
        h=rise*(1.-abs(j)*.182)-1.636
        b.eased((a,y-.283,z+h*.5),(1.143,1.096,h),.317,m.mauve[2],n=1)
    for s in (-1,1):
        p=x+s*(w*.5+2.283)
        shingles(b,cap,m,(p,y-3.776,z-1.714),(x,y-3.776,top+2.728),(0,d+6.331,0),
                 seed+int(s),9 if w>60 else 7,round(d/6.317),[(3,1)] if seed%2==0 else [],.814)
        brace(b,(x,y-3.33,top+2.26),(p,y-3.33,z-2.155),4.751,3.341,m.slate[1])
        brace(b,(x,y-4.977,top+2.556),(p,y-4.977,z-2.261),2.662,1.18,m.green[4])
        brace(b,(x,y-4.315,top-1.526),(p-s*2.31,y-4.315,z-4.267),1.561,1.637,m.trim[5])
        b.bend([(x,y-5.417,top+2.691),(p,y-5.417,z-2.174),(p+1.841*s,y-5.417,z-2.031),
                (p+2.314*s,y-5.417,z+.451)],.412,m.green[5],6)
        cap.bore((x,y-4.163,top+5.101),(p+1.388*s,y-4.163,z-.063),1.318,m.snow[6],7)
        b.bore((p,y-4.556,z-1.266),(p,y+d+1.622,z-1.266),1.164,m.green[3],7)
    b.bore((x,y-4.612,top+1.993),(x,y+d+1.684,top+1.993),1.836,m.green[3],10)
    cap.bore((x,y-4.158,top+3.527),(x,y+d+1.887,top+3.527),1.791,m.snow[6],8)
