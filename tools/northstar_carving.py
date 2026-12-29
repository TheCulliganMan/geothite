"""Profile and grain tools for the painted timber carver's figures."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_art import ramp, stalk
from northstar_housewares import X, Y, Z


class Carving:
    def __init__(self):
        self.skin=ramp("Honey maple","622a22 903b25 aa512c c87444 de9259 f5af72 f8c991 fdddab",.795)
        self.hair=ramp("Raw umber","1b1118 2e1920 462629 5e3227 844128 a6582e d7844d f6b779",.765)
        self.check=ramp("Checked red wool","2d151f 4d1722 731824 931923 b52626 da3d30 e65538 f78c4a",.887)
        self.jean=ramp("Indigo work denim","102135 152945 20385b 285079 3b6e97 5688a6 7facc0 b5d1d2",.861)
        self.boot=ramp("Oiled work boots","1a1017 28191b 472724 6f3826 8a492a b56636 d2854c efb271",.574)
        self.hide=ramp("Buckskin","522622 75351a 9d521c b66b24 d68f32 eeb247 ffce75 ffe19d",.815)
        self.granite=ramp("Split granite","272532 453e45 565057 716869 8c8581 a39f93 c3bda5 eae5d1",.87)


def eased(x,power):
    return abs(x)**power if x>=0 else -abs(x)**power


def form(b,sections,ink,n=20,power=.863,smooth=True,about=None):
    # Each cross section supplies its own center and two radii. Smooth
    # the cut between rings, leaving the ends square for a clean joint.
    last=None
    for j,(x,y,z,rx,ry) in enumerate(sections):
        def point(i):
            a=tau*i/n
            q=Vector((x+rx*eased(cos(a),power),y+ry*eased(sin(a),power),z))
            return q if not about else about[0]+about[1]@q
        line=b.verts(point(i) for i in range(n))
        if not last:
            b.face(line[::-1],ink(0,0) if callable(ink) else ink)
        else:
            start=len(b.polys)
            colors=[ink(i,j-1) for i in range(n)] if callable(ink) else ink
            b.connect(last,line,colors)
            if smooth:b.polished.extend(range(start,len(b.polys)))
        last=line
    b.face(last,ink(0,len(sections)-2) if callable(ink) else ink)


def oval(b,p,radii,ink,angle=0,n=14,rows=8,axis=Y,power=1.,smooth=True):
    rx,ry,rz=radii
    profile=[]
    for i in range(rows+1):
        a=(i/rows-.5)*pi*.983
        radius=cos(a)**power
        profile.append((0,0,rz*eased(sin(a),power),rx*radius,ry*radius))
    form(b,profile,ink,n,power,smooth,(Vector(p),Matrix.Rotation(angle,3,axis)))


def curl(b,points,ink,n=8):
    stalk(b,[Vector(p[:3]) for p in points],[p[-1] for p in points],ink,n)


def cuff(b,start,end,rings,ink,n=16):
    a=Vector(start)
    delta=Vector(end)-a
    profile=[(0,0,t*delta.length,r,r) for t,r in rings]
    form(b,profile,ink,n,.928,True,(a,Z.rotation_difference(delta.normalized()).to_matrix()))


def laces(b,boot,c):
    for i in range(4):
        y=-5.046+.622*i
        z=3.623+i*1.159
        for j in (-1,1):
            x=1.703*j
            b.bore((x,y+.323,z),(x,y-.147,z+.132),.345,c.gold[3],7,.303)
            b.bore((x,y-.158,z+.134),(x,y-.229,z+.152),.151,boot[0],6)
            if i<3:
                b.bend([(x,y-.191,z+.22),(.14*j,y-.018+.027*j,z+.845),
                        (-x,y+.466,z+1.372)],.142,c.gold[5],5)
    for j in (-1,1):
        b.bend([(0,-3.526,7.346),(j*1.379,-3.746,7.738),(j*2.067,-3.343,7.251),
                (j*1.775,-3.841,6.793),(.0,-3.526,7.346),(j*.889,-4.667,5.951)],.16,c.gold[4],6)


def hobnail(b,f,c):
    boot=f.boot
    b.eased((0,-1.867,.566),(8.612,13.846,1.074),2.949,boot[0])
    b.eased((0,-1.846,1.186),(8.684,13.746,.639),2.954,boot[3])
    b.eased((0,-1.837,1.527),(8.619,13.621,.315),2.976,boot[6])
    for j in range(5):
        b.box(0,-6.825+j*2.42,.35,8.639,.654,.654,boot[0])
    form(b,[(0,-1.897,1.493,4.19,6.516),(0,-1.878,2.628,4.138,6.394),
            (0,-1.769,3.646,3.927,5.819),(0,-1.309,4.464,3.574,4.648),
            (0,-.44,5.784,3.539,3.911),(0,0,6.944,3.636,3.626),(0,0,8.423,3.697,3.78)],
         lambda i,j:boot[4 if j<3 else 3],20,.743)
    b.eased((0,0,8.164),(7.929,7.636,1.712),2.961,boot[2])
    b.eased((0,0,8.802),(8.149,7.891,.814),3.153,boot[4])
    oval(b,(0,-5.818,2.856),(3.627,2.374,1.528),boot[4],n=16,power=.842)
    for s in (-1,1):
        curl(b,[(3.818*s,-4.767,2.213,.132),(3.588*s,-3.618,4.061,.139),
                (3.501*s,-1.627,5.816,.126),(3.579*s,-.783,7.527,.073)],boot[5])
    laces(b,boot,c)
