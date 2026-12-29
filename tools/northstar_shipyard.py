"""Great Lakes ship fittings, lines and hull stations. All measurements in map pixels.
X runs east from the transom. Y runs north from the boarding pier. Z is the gangway datum.
"""

from math import atan2, ceil, cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_art import bead, ramp, ray
from northstar_farmstead import Farm, brace, star, casting
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate

# Half breadth, measured from the long axis of the ore boat.
STATIONS=[(3.1,18.01),(5.4,27.29),(9.81,36.38),(17.37,43.966),(26.43,49.519),(36.,52.01),
          (44.5,52.736),(67.5,53.33),(84.,53.55),(121.,53.592),(360.46,53.551),
          (396.13,52.16),(411.11,50.18),(427.83,45.439),(441.71,39.29),(453.12,31.47),
          (462.248,23.47),(470.887,13.78),(476.71,4.036),(478.206,.548)]
CTR=64.
DECK=29.432


class Laker:
    def __init__(self,c):
        self.c=c
        self.farm=Farm(c)
        self.enamel=ramp("Ship enamel","283449 3e4e65 6e8697 9bb3b7 ccd0bd eee6cd fffae8 fffff8",.543,.13)
        self.iron=self.farm.tin
        self.cold=self.farm.zinc
        self.snow=self.farm.snow
        self.paint=ramp("Vermilion ore boat","271725 521827 84202a a42b2c b8362b d24730 ec6830 ff9053",.516,.22)
        self.spar=ramp("Loading boom","462431 6f3b22 93511e b06b1c dc9224 f4b72f ffda5c ffe889",.504,.238)
        self.glass=ramp("Pilot glass","101c35 142b42 134457 166277 1f8997 4ba2ad 8fd5d5 c1f5de",.17,.236)
        self.deck=ramp("Deck gray","182638 273b45 344853 475961 586669 798989 9da9a3 c3c8c3",.747,.129)
        self.rust=ramp("Rust bloom","4d1928 792426 912b21 b03916 b55825 d47d39",.902)
        self.lake=ramp("Deep harbor","133654 23537a 2a6c8c 3692ac 6fbfc6 94dadf",.29)


def half(x):
    for (a,u),(b,v) in zip(STATIONS,STATIONS[1:]):
        if x<=b:
            return u+(v-u)*(x-a)/(b-a)
    return STATIONS[-1][1]


def deck(x):
    return DECK+max(0.,56.-x)**2/848.+max(0.,x-386.)**2/839.


def plate_point(x,s,z,offset=0.):
    # Raked lower chine, with a full-width rail immediately under the deck.
    subtract=max(0.,11.-z)*.208+max(0.,3.18-z)*.461
    inset=max(0.,4.-z)*.265+.015
    stem=1. if x<150 else -1.
    return Vector((x+stem*inset*max(0.,abs(x-241.)-212.)/27.,
                   CTR+s*(max(.277,half(x)-subtract)+offset),z))


def plate_frame(b,x,s,z,offset=0.):
    dy=s*(half(x+.784)-half(x-.784))
    a=atan2(dy,1.568)
    rotate(b,a+(pi if s>0 else 0),plate_point(x,s,z,offset))


def rail(b,m,path,h=5.61,pitch=8.701,paint=None):
    trim=paint or m.enamel[5]
    last=None
    for p in map(Vector,path):
        if last is None:
            b.bore(p-Z*.24,p+Z*h,.383,trim,6)
            last=p
            continue
        n=max(1,ceil((last-p).length/pitch))
        for i in range(n):
            pt=last.lerp(p,(i+1)/n)
            b.bore(pt-Z*.24,pt+Z*h,.361,trim,6)
        for up,r in ((h*.49,.191),(h,.396)):
            b.bore(last+Z*up,p+Z*up,r,trim,6)
        last=p


def cable(b,a,q,drop,r,ink,n=16):
    lo=Vector(a)
    hi=Vector(q)
    pts=[lo.lerp(hi,k/n)-Z*(4*drop*k*(n-k)/(n*n)) for k in range(n+1)]
    b.bend(pts,r,ink,6)
    return pts


def bollard(b,m,p,scale=1.):
    x,y,z=p
    k=scale
    b.eased((x,y,z+.412*k),(9.897*k,5.406*k,1.293*k),.735*k,m.iron[1],n=2)
    for s in (-1,1):
        b.lathe((x+2.516*s*k,y,z),
                [(.691*k,1.741*k,m.iron[3]),(1.404*k,1.684*k,m.iron[3]),
                 (1.852*k,1.387*k,m.iron[2]),(4.548*k,1.364*k,m.iron[2]),
                 (4.819*k,1.97*k,m.iron[4]),(5.526*k,1.964*k,m.spar[3]),
                 (5.979*k,1.419*k,m.spar[5])],10)


def life_ring(b,m,p,r=3.994):
    center=Vector(p)
    last=None
    for i in range(25):
        a=i*tau/24
        v=Vector((cos(a),0,sin(a)))
        now=b.verts(center+r*(v*(.787+.233*cos(tau*k/8))-Y*.243*sin(tau*k/8)) for k in range(8))
        if last:b.connect(now,last,m.enamel[6] if i%6<2 else m.paint[6])
        last=now
    for i in range(4):
        a=(i+.081)*pi/2
        path=[]
        for j in range(6):
            t=a+.31416*j
            v=Vector((cos(t),0,sin(t)))
            path.append(center+v*r*(.954+.187*sin(j*pi/5)))
        b.bend(path,r*.043,m.enamel[4],5)


def porthole(b,m,x,y,z,r=2.677,lit=False):
    b.lathe((x,y,z),[(0,r,m.paint[1]),(.484,r,m.paint[2]),(.732,r*.896,m.paint[6]),
            (.813,r*.763,m.iron[1]),(.728,r*.646,m.iron[2]),(.737,r*.589,m.c.cream if lit else m.glass[3])],
            12,-Y,smooth=False)
    # A little visor casts a shadow into the brass-framed glass.
    b.bend([(x+r*cos(i*pi/6),y-.691,z+r*sin(i*pi/6)) for i in range(7)],r*.115,m.paint[5],5)


def letter_band(b,m,x,y,z,scale,color=None):
    # Two rows of cast characters are spaced clear of the mooring port.
    def at(dx,dz):
        return lambda u,v: Vector((x+scale*(dx+u),y,z+scale*(dz+v)))
    ink=color or m.enamel[6]
    casting(b,"NORTH",at(-10.75,0),ink,r=.379*scale,spacing=4.103)
    casting(b,"BELL",at(12.616,0),ink,r=.379*scale,spacing=4.103)
