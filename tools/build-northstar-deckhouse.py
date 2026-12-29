"""North Bell • raked funnel, cowls and glazed bridge with brass signal telegraphs."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("North Bell • deckhouses")
c=HousePaint()

from northstar_farmstead import brace, star
from northstar_navigation import rotate
from northstar_shipyard import (CTR, DECK, STATIONS, Laker, bollard, cable, deck, half, letter_band,
                                life_ring, plate_frame, plate_point, porthole, rail)
from northstar_yard import exhibit


m=Laker(c)
red=m.paint
cream=m.enamel
blue=m.iron
ice=m.snow
brass=c.gold
spar=m.spar



def skylight(b,x,z,w,h,j,pilot):
    # Angled reflected panes, enamel rebates, exterior brows and wiper arms.
    b.front((x,-.34,z),(w+.621,1.291,h+.547),.768,cream[3],n=2)
    b.front((x,-.898,z),(w,.614,h),.591,blue[1],n=2)
    glow=(j%5==3 and not pilot)
    pane=c.cream if glow else m.glass[2 if j%4 else 1]
    b.front((x,-1.249,z),(w-1.076,.287,h-1.078),.558,pane,n=2)
    if not glow:
        l,r=x-w*.5+.755,x+w*.5-.686
        t=z+h*.5-.713
        b.panel([(l,-1.425,z+.137),(r,-1.425,z-.961),(r,-1.425,t),(l,-1.425,t)],
                m.glass[3+j%2])
        b.panel([(l,-1.438,z+.136),(l+w*.288,-1.438,z+.011),
                 (l+w*.511,-1.438,t),(l+w*.323,-1.438,t)],m.glass[5])
    if pilot:
        b.bore((x,-1.578,z-h*.5+.483),(x-.174*w,-1.578,z+1.772),.129,blue[1],5)
        b.bore((x-.077*w,-1.572,z-.637),(x-.223*w,-1.572,z+h*.5-.721),.201,blue[1],5)
    else:
        b.box(x,-1.512,z,w*.123,.431,h-.489,cream[2])
        b.eased((x,-1.102,z-h*.5),(w+.986,1.761,.651),.212,cream[6],n=1)


def hatch(b,x,z):
    b.front((x,-.599,z+6.314),(8.857,1.721,12.71),1.376,cream[3],n=2)
    b.front((x,-1.424,z+6.331),(7.413,.839,11.962),.995,red[4],n=2)
    b.front((x,-1.86,z+6.342),(6.477,.563,10.884),.935,red[3],n=2)
    porthole(b,m,x,-2.113,z+8.579,2.437)
    b.bore((x+2.419,-2.019,z+4.736),(x+2.419,-2.994,z+4.736),.311,brass[4],6)
    b.bore((x+2.419,-2.877,z+4.736),(x+.176,-2.871,z+4.736),.328,brass[5],7)
    for h in (2.426,10.05):
        b.box(x-3.14,-2.083,z+h,1.027,.668,1.912,cream[4])


def wall(b,m,x,y,z,w,d,h,n,j,pilot=False):
    for s in (-1,1):
        rotate(b,pi if s>0 else 0,(x,y+s*d*.5,z))
        gap=(w-7.711)/n
        for k in range(n):
            ax=(k-(n-1)*.5)*gap
            if not pilot and w>71. and k==n//2:
                b.front((ax,-.436,h*.381),(8.118,1.293,h*.711),.519,cream[4],n=2)
                b.box(ax,-1.497,h*.431,.984,1.951,7.921,blue[3])
            elif not pilot and k==(n-2 if j%2 else 1):
                hatch(b,ax,0)
            else:
                skylight(b,ax,h*.553,gap-(1.184 if pilot else 3.157),
                         h*(.719 if pilot else .486),k+4*j,pilot)
        if not pilot and w>71.:
            life_ring(b,m,(gap*(.5 if n%2==0 else 0),-2.469,h*.38),3.648)
        rotate(b,pi*.5*s,(x+s*w*.5,y,z))
        side_count=max(2,int(d/11.9))
        gap=(d-9.11)/side_count
        for k in range(side_count):
            ax=(k-(side_count-1)*.5)*gap
            if pilot:
                skylight(b,ax,h*.548,gap-1.483,h*.719,k+j,True)
            elif s==1 and j==0:
                b.front((ax,-.422,h*.557),(gap-2.177,1.191,h*.569),.381,blue[2],n=1)
                for i in range(4):
                    b.box(ax,-1.281,h*.401+1.473*i,gap-3.016,1.492,.637,cream[3])
            else:
                porthole(b,m,ax,-.236,h*.562,2.968,(k+j)%4==1)
        rotate(b)


def storey(b,snow,x,y,z,w,d,h,n,j,pilot=False):
    b.eased((x,y,z+h*.5),(w,d,h+.587),3.771,cream[5+j%2],edge=.417,n=3)
    b.eased((x,y,z+.486),(w+1.281,d+1.293,1.466),3.612,blue[2],n=3)
    wall(b,m,x,y,z,w,d,h,n,j,pilot)
    for k,(u,v,ink) in enumerate([(0.,4.117,cream[3]),(.714,5.481,blue[1]),(1.728,5.547,blue[3]),
                                   (2.206,4.279,m.deck[3])]):
        b.eased((x,y,z+h+u),(w+v,d+v,1.291),4.54,ink,edge=.16)
    snow.eased((x,y,z+h+3.362),(w+5.117,d+5.119,1.582),4.976,ice[6])
    for side in (-1,1):
        side_y=y+side*(d*.5+1.243)
        if not pilot:
            rail(b,m,[(x-w*.5+2.411,side_y,z+h+2.641),(x+w*.5-2.411,side_y,z+h+2.641)],
                 h=4.014,pitch=9.672)
        else:
            b.eased((x,side_y,z+h*.114),(w-3.138,1.654,2.343),.453,red[5])


def stack(b,x,y,z):
    # A raked oval funnel with a rolled black cap and inset uptake.
    rings=[(0.,15.271,blue[1]),(3.16,15.297,blue[2]),(4.21,13.819,brass[3]),
           (5.12,12.617,red[2]),(13.718,12.443,red[4]),(22.142,12.397,cream[5]),
           (27.632,12.297,red[5]),(33.128,12.311,blue[1]),(33.778,13.31,blue[3]),
           (35.122,13.553,blue[2]),(35.379,11.19,blue[3]),(31.469,10.723,blue[0]),
           (29.417,10.036,blue[0])]
    prev=None
    for dz,r,ink in rings:
        loop=b.verts((x+cos(i*tau/24)*r*1.153-dz*.161,y+sin(i*tau/24)*r,z+dz) for i in range(24))
        if prev:b.connect(prev,loop,ink)
        prev=loop
    b.face(prev,blue[0])
    for s in (-1,1):
        rotate(b,0 if s<0 else pi,(x-2.911,y+s*12.459,z+17.98))
        b.bore((0,.478,0),(0,-.793,0),5.939,blue[1],16)
        star(b,(0,-.836,0),5.461,brass)
        rotate(b)
    for i in range(-1,2):
        b.bore((x-4.426+i*4.733,y-9.747,z+32.941),
               (x-4.426+i*4.733,y+9.747,z+32.941),.338,blue[1],6)


def cowl(b,x,y,z,angle,k=1.):
    rotate(b,angle,(x,y,z))
    b.lathe((0,0,0),[(0,3.81*k,blue[2]),(1.776*k,3.761*k,blue[3]),(2.517*k,2.693*k,cream[4]),
            (14.489*k,2.693*k,cream[6]),(15.017*k,2.824*k,red[3])],12)
    b.lathe((0,2.627*k,15.204*k),[(0,1.436*k,red[3]),(1.93*k,2.823*k,red[3]),
            (4.791*k,3.121*k,red[5]),(6.781*k,4.123*k,red[5]),(7.443*k,4.173*k,cream[6]),
            (7.442*k,3.404*k,cream[6]),(6.662*k,3.197*k,red[1]),(5.417*k,2.331*k,blue[0])],12,-Y)
    rotate(b)



def tender(b,snow,x,y,z):
    # The lifeboat has its own keel, coaming, two steel falls and a
    # laced canvas hood. It is suspended outside, clear of both walkways.
    last=None
    for h,r,ink in [(0,.53,red[2]),(1.767,.841,red[3]),(3.533,1.,red[5]),
                    (4.509,1.041,cream[6]),(4.972,1.043,blue[2]),(5.041,.932,cream[4]),
                    (6.041,.673,cream[5]),(6.831,.171,cream[6])]:
        line=b.verts((x+17.14*r*cos(a),y+r*4.97*sin(a),z+h+.817*cos(2*a)*r)
                     for a in (i*tau/20 for i in range(20)))
        if last:b.connect(last,line,ink)
        else:b.face(line[::-1],ink)
        last=line
    b.face(last,cream[6])
    side=1 if y>CTR else -1
    for s in (-1,1):
        u=x+10.383*s
        b.bend([(u,y-10.631*side,z-3.817),(u,y-10.631*side,z+11.462),
                (u,y-8.314*side,z+14.761),(u,y-6.661*side,z+15.541),
                (u,y+.06*side,z+15.541)],.883,cream[4],7)
        b.bore((u,y-10.633*side,z+5.081),(u,y-5.311*side,z+15.541),.471,blue[3],6)
        b.bore((u,y-1.051*side,z+15.267),(u,y+.821*side,z+15.267),1.156,blue[2],8)
        for t in (-1,1):
            b.bore((u,y+3.123*t,z+4.58),(u,y+.221*t,z+14.935),.229,blue[1],5)
        for j in (-1,1):
            dx=s*(6.312+j*2.069)
            b.bend([(x+dx,y-4.647,z+3.675),(x+dx,y-3.94,z+5.362),
                    (x+dx,y,z+6.791),(x+dx,y+3.94,z+5.362),
                    (x+dx,y+4.647,z+3.675)],.213,red[4],5)
    snow.eased((x,y,z+6.359),(23.153,6.148,1.313),2.381,ice[6])


def companion(b,x,y,z,h):
    for s in (-1,1):
        u=x+s*2.677
        b.bore((u,y,z),(u,y,z+h),.347,cream[4],6)
        b.bend([(u,y,z+h),(u,y,z+h+2.998),(u+.224*s,y+1.621,z+h+3.983),
                (u+.213*s,y+3.517,z+h+2.941),(u,y+3.712,z+h-.473)],.351,cream[5])
    for i in range(1,int(h/2.371)+1):
        b.bore((x-2.66,y,z+i*2.371),(x+2.66,y,z+i*2.371),.231,m.cold[4],6)


def works(b,snow):
    b.eased((61.171,CTR,30.514),(102.481,71.638,5.433),4.337,blue[2],n=4)
    b.eased((61.17,CTR,32.697),(103.412,73.112,1.422),4.887,red[4],n=4)
    storey(b,snow,61.293,CTR,33.,98.889,66.7,15.738,8,0)
    storey(b,snow,60.627,CTR,51.542,79.931,51.348,14.164,6,1)
    stack(b,52.631,CTR,68.111)
    companion(b,92.811,34.843,51.814,16.234)
    companion(b,107.314,26.437,29.534,21.916)
    for x,y,t,k in [(24.967,53.133,-.742,.791),(24.967,74.877,-2.474,.791),
                    (78.612,51.172,-.742,1.),(78.612,76.818,-2.474,1.)]:
        cowl(b,x,y,68.312,t,k)
    for s in (-1,1):
        tender(b,snow,68.647,CTR+s*44.182,34.087)
    b.eased((88.313,CTR,70.144),(13.484,19.218,4.827),.886,m.deck[4])
    for i in range(6):
        b.eased((88.313,CTR+(i-2.5)*2.753,72.497),(11.742,1.777,1.069),.228,m.deck[2],n=1)


def bridge(b,snow):
    b.eased((411.136,CTR,31.246),(77.747,59.476,5.857),4.113,red[3])
    b.eased((411.136,CTR,33.874),(79.741,60.983,1.691),4.753,cream[3])
    storey(b,snow,409.535,CTR,34.31,73.47,55.856,14.693,6,0)
    storey(b,snow,409.532,CTR,51.812,62.763,46.793,13.682,5,1)
    storey(b,snow,409.532,CTR,68.318,65.786,56.346,13.118,7,2,True)
    for s in (-1,1):
        rotation=0 if s<0 else pi
        rotate(b,rotation,(409.532,CTR+s*28.918,67.787))
        b.front((0,-1.578,0),(57.771,2.734,6.116),1.098,blue[2])
        b.front((0,-2.846,0),(56.849,.811,5.472),.73,blue[0])
        letter_band(b,m,0,-3.412,0,.981,brass[6])
        for j in (-1,1):
            star(b,(j*24.267,-3.423,0),2.301,brass)
        b.eased((30.175,-.691,6.918),(5.128,4.671,3.513),1.383,blue[2])
        b.lathe((30.174,-.693,8.162),[(0,1.667,blue[1]),(1.003,1.661,brass[5]),
                (3.611,1.433,c.berry if s>0 else c.cool),(3.968,1.837,blue[3])],10)
        rotate(b)
        companion(b,380.684,CTR+s*27.294,51.744,15.28)
    for i in range(3):
        x=405.142+7.723*i
        b.lathe((x,CTR,84.169),[(0,2.683,blue[2]),(3.188,2.683,blue[3]),
                (3.371,1.532,brass[3]),(6.19,1.48,cream[4])],10)
        b.lathe((x-2.581,CTR,91.041),[(0,1.264,brass[2]),(4.634,1.146,brass[4]),
                (7.192,2.382,brass[4]),(7.924,2.579,brass[6]),
                (7.826,2.079,brass[2]),(6.413,1.347,blue[1])],12,X)
    # A bell is visible through an open brass frame behind the wheelhouse.
    b.bend([(385.117,43.327,83.477),(385.117,43.327,92.726),
            (391.417,43.327,92.726),(391.417,43.327,83.477)],.429,blue[2])
    b.lathe((388.283,43.327,87.213),[(0,2.332,brass[3]),(.857,2.451,brass[5]),
            (1.632,1.683,brass[4]),(3.714,1.442,brass[4]),
            (4.492,.741,brass[6]),(5.71,.353,brass[3])],16)
    b.bore((388.319,43.291,86.424),(388.319,43.291,87.294),.479,brass[2],8)



def rig(b,banner):
    x=394.812
    y=CTR
    b.lathe((x,y,83.21),[(0,3.689,blue[2]),(2.873,3.746,blue[4]),(3.615,2.573,cream[5]),
             (9.991,2.279,cream[5]),(31.437,1.112,cream[6]),(31.887,1.249,red[4]),
             (32.192,2.218,blue[2]),(33.336,1.939,brass[4]),(36.072,1.567,c.lit),
             (36.763,1.763,blue[3])],12)
    for z,reach in [(97.881,15.692),(104.187,12.531),(110.788,8.814)]:
        b.bore((x,y-reach,z),(x,y+reach,z),.754,cream[6],7)
        for s in (-1,1):
            b.bore((x,y,z+4.479),(x,y+s*reach*.841,z),.177,blue[2],5)
            b.bore((x,y+s*reach,z),(x,y+s*reach,z+2.819),.403,blue[2],7)
    b.bore((433.,64.,84.446),(433.,64.,107.398),.572,blue[2],9)
    b.lathe((433.,64.,106.387),[(0,1.121,brass[2]),(1.116,1.541,brass[5]),
                               (1.887,.473,brass[4])],9)
    for side in (-1,1):
        a=(x,y,112.89)
        q=(384.231,y+side*24.774,83.783)
        cable(b,a,q,.552,.198,blue[1])
    # Stiff at the luff, curled at the fly. A second strip supplies the
    # reverse face with its own normals when seen from the aft steps.
    def flag(u,t):
        return Vector((433.+20.811*u,64.+1.92*sin(u*8.887)+2.918*u+.398*t*u,
                       105.69-u*1.519-t*10.711))
    for i in range(18):
        u=i/18
        v=(i+1)/18
        for side in (-1,1):
            def corner(j):
                return flag(j,.5+.5*side)
            # A swallowtail in ore red and navy with a compass star.
            def tip(j):
                return flag(j,.5+max(0.,(j-.711)/.578)*side)
            panel=[corner(u),tip(u),tip(v),corner(v)]
            for sign in (-1,1):
                banner.panel(panel[::sign],red[5] if i<2 or i>=13 else blue[2])
    for k in range(8):
        center=Vector((.382,.5))
        def point(j):
            phi=j*tau/8
            r=1. if j%2==0 else .287
            return center+Vector((cos(phi)*.184*r,sin(phi)*.421*r))
        a,q=point(k),point(k+1)
        for s in (-1,1):
            def facet(p):
                return flag(p.x,p.y)+Y*s*.157
            for i in range(4):
                t=(i+1)*.25
                path=[center.lerp(a,t),center.lerp(q,t),center.lerp(q,t-.25)]
                if i:path.append(center.lerp(a,t-.25))
                banner.panel([facet(p) for p in path][::s],brass[6 if k%2 else 4])


b=Joinery("Houses",c)
snow=Joinery("HousesSnow",c)
banner=Joinery("Pennant",c)
works(b,snow)
bridge(b,snow)
rig(b,banner)
b.finish()
snow.finish()
banner.finish()
export(MODELS/"northstar_furnishings"/"deckhouse.glb")
exhibit(scene,source,studio,c,"deckhouse",camera=(630,-212,144),focus=(409,57,56),
        references={"oreboat":[("Shell",0,0,0)]},width=1366,height=913,
        water=(-1.958,m.lake[2]),lens=60,samples=15)
