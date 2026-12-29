"""Root curtains, shelf fungi and mineral springs of the northern passages."""
from math import cos, pi, sin, tau
from pathlib import Path
import random
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Botanical, bead, begin, blade, export, paint, ramp, ray, stalk
from northstar_cavern import CavernPaint, point, studio_wall
from northstar_karst import X, Y, Z, crag

scene,source,studio = begin("Deep greens")
c = CavernPaint()
rng = random.Random(431)
pick = rng.uniform
fern = ramp("Cedar shade","15252b 183e3b 295e46 4c8846 7bad4d b0d854")
root = ramp("Cedar heart","261823 362125 492831 754132 945a37 b57743 d49b5d")
mint = ramp("Verdigris rings","142731 17424e 1d5962 308785 56b79a 89e2ab bcffc9",.43)
lime = ramp("Sulfur rings","283039 375039 458242 72a832 99ce60 c9e983 e7ffbf",.42)
iris = ramp("Deep violet rings","29193d 421e58 692985 8e3ea4 be70d8 db97fc ffc4ff",.43)
gold = ramp("Oxide rings","3c2235 663138 913e2e c05633 ea8a45 f8c978 ffdd90",.47)
wet = paint("Falling water","bccbff",.145,.36,.41)
fire = paint("Lantern edges","afffcb",.26,0,1.38)
mauve = paint("Purple tissue","fed2ff",.35,0,1.06)
resin = paint("Under the cedar","dfff9b",.35,0,1.12)


def seat(b,x,y,z,w,h):
    for i in range(3):
        crag(b,rng,(x+pick(-.15,.15),y,z+h*i*.239),(w*pick(.66,1.),.42,h*.47),
             c.shale,tilt=(pick(-.19,.17),.12),sides=7,rough=.112)


def ledge(b,base,xscale,depth,ink,rim):
    # Lobes share a single undulating shell. A pale pore surface rolls
    # back under the rim and a radial seam converges on the attachment.
    n = 24
    phase = pick(0,tau)
    tilt = pick(-.14,.14)
    def reach(j):
        t = tau*j/n
        d = 1. + sin(5*t+phase)*.071 + cos(7*t+.4)*.028
        return Vector((xscale*d*cos(t),depth*d*sin(t),
                       xscale*(tilt*cos(t)+.087*sin(t*3+phase)+.028*sin(t*6))))
    lip = [reach(j) for j in range(n)]
    for i,(r,h,tone) in enumerate([(.19,-.21,ink[0]),(.58,-.146,ink[2]),
             (.91,-.082,ink[4]),(.98,-.04,rim),(1.,.017,rim),(.93,.066,ink[6]),
             (.81,.11,ink[3]),(.745,.145,ink[5]),(.57,.167,ink[2]),
             (.49,.193,ink[4]),(.32,.239,ink[1]),(.12,.252,ink[2])]):
        ring = b.verts(base+p*r+Z*xscale*h for p in lip)
        if i:
            b.connect(last,ring,tone)
        else:
            b.face(ring[::-1],tone)
        last = ring
    b.face(last,ink[1])
    for j in range(n//2,n):
        p = lip[j]
        a = base+p*.32-Z*xscale*.204
        d = base+p*.94-Z*xscale*.071
        b.bore(a,d,xscale*.021,ink[4],3,xscale*.008)


def torch(b,p,h,r,ink,rim):
    top = p + Z*h + ray(2.2*h)*(.185*r)
    stalk(b,[p,(p+top)*.5+X*(.19*r),top],[.185*r,.145*r,.189*r],ink[3],6)
    for i,(size,level,color) in enumerate([(.28,-.13,ink[2]),(.82,-.19,ink[5]),
            (1.,-.06,rim),(.98,.128,rim),(.79,.40,ink[5]),(.43,.71,ink[4]),(.22,.77,ink[6])]):
        ring = b.verts(top+(ray(tau*j/10)*size+Z*(level-.113*cos(tau*j/10)*size))*r
                       for j in range(10))
        if i:
            b.connect(last,ring,color)
        else:
            b.face(ring[::-1],color)
        last = ring
    b.face(last,rim)


def moss(b,p,spread,leaf_count):
    for i in range(leaf_count):
        t = tau*i/leaf_count
        v = ray(t)
        reach = spread*pick(.63,1.17)
        socket = p + v*pick(.02,.086)
        end = v*(reach*.62)+Z*reach*pick(.42,.98)
        blade(b,socket,end,ray(t+pi/2)*reach*.235,Z*reach*.16,fern[1+i%2:4+i%2],True)


def colony(name,ink,rim,flip):
    b = Botanical(name)
    seat(b,-.86*flip,.047,.022,.93,.86)
    seat(b,.66*flip,.047,.024,.84,.53)
    fans = {
        "Kingdom": [(-.94,1.18,.52),(-.21,1.6,.81),(.59,2.48,1.05),(-.824,2.86,.73),
                    (-.51,3.64,.42),(.89,3.43,.39),(1.26,1.45,.41)],
        "GhostGills": [(-.94,1.33,.65),(.19,1.51,.48),(-.52,2.03,.93),(-1.12,2.72,.49),
                       (.28,3.07,1.04),(1.21,2.49,.46),(.81,3.67,.51),(.92,.79,.37)],
        "Chartreuse": [(-1.12,1.87,.54),(.65,1.41,.57),(-.47,2.18,1.12),
                       (.27,2.89,.63),(.96,3.44,.84),(1.28,2.28,.36)],
        "RustClump": [(-1.17,1.38,.49),(-.91,1.92,.64),(.63,2.33,.88),(-.47,2.68,.41),
                      (.91,1.21,.43),(.21,3.12,.57),(-.35,3.62,.37)],
    }
    for x,h,w in fans[name]:
        x *= flip
        p = Vector((x,-.104,h+pick(-.21,.21)))
        crag(b,rng,p+Y*.218-Z*.48,(.81*w,.46,.57),c.shale,sides=7,tilt=(.11,.21))
        ledge(b,p,w,min(.809,w*.836),ink,rim)
        if h>1.7 and w>.55:
            moss(b,p+Z*(w*.171),.293,6)
            for j in range(3):
                q = p+Vector((pick(-.41,.41)*w,-.29,-.16*w))
                tip = q-Z*pick(.28,.78)
                stalk(b,[q,(q+tip)*.5+X*.048,tip],[.024,.018,.005],fern[3],4)
                blade(b,q-Z*.18,(tip-q)*.84+X*.088,Y*.077,-Y*.094,fern[1:4])
        if w>.53:
            ledge(b,p-X*.24-Z*.30,w*.62,.48*w,ink,rim)
    for x,z in [(-.9,.78),(.72,.47)]:
        p = Vector((x*flip,-.327,z))
        for i in range(5):
            torch(b,p+X*(.151*(i-2))+Y*pick(-.175,.014),pick(.25,.61),pick(.084,.175),ink,rim)
        moss(b,p,.42,7)
    for i in range(7):
        p = Vector((pick(-1.57,1.56),-.29,.084))
        bead(b,p-Z*.104,Z*.21,pick(.139,.31),fern[1:3])
    b.finish()


def cedar(name,seep):
    b = Botanical(name)
    # Two anchor roots split repeatedly around the damp rock. Each offshoot
    # leaves its parent on a shared socket and retains its own taper.
    for m in range(4):
        seat(b,-1.24+.8*m,.11,3.68+pick(-.13,.16),.70,.931)
    for j in range(6):
        x = -1.22+j*.495
        length = pick(2.11,3.86)
        phase = j*3.77
        path = []
        for i in range(14):
            t = i/13.
            p = Vector((x+.272*sin(5.7*t+phase)+.1*cos(11*t+phase),
                        -.254-.093*cos(9*t+.71*j),4.49-length*t))
            path.append(p)
        wide = pick(.084,.206)
        stalk(b,path,[wide*(1.-i*.071) for i in range(14)],root[2+j%3],7)
        for n in (3,6,9):
            branch = [path[n]]
            d = (-1)**(n+j)
            for k in range(1,7):
                t = k/6
                start = branch[0]
                u = (start.x+d*(.407*t+.044*sin(8*t)))
                branch.append(Vector((max(-1.76,min(1.75,u)),start.y-.232*sin(2.5*t),start.z-.896*t)))
            stalk(b,branch,[wide*.47*(1.-i*.149) for i in range(7)],root[3+n%3],5)
            if (j+n)%3==0:
                moss(b,branch[2],.38,7)
            elif seep:
                end = branch[-1]
                bead(b,end,-Z*.143,.046,[c.glass[4],wet],7)
        if seep:
            bead(b,path[-1],-Z*.21,.068,[c.glass[3],c.aqua],8)
    for i in range(6):
        p = Vector((-.91+.4*i,-.34,4.17+pick(-.14,.12)))
        moss(b,p,.487,10)
    for i in range(8):
        x = -1.4+i*.39
        q = crag(b,rng,(x,-.135,.064),(.367,.391,pick(.139,.44)),c.shale,sides=8)
        if i%3:
            moss(b,q,.41,7)
        if seep and i in (2,4,5):
            torch(b,q,.35,.117,mint,fire)
    if seep:
        for i in range(4):
            x = -.734+.463*i
            z = pick(1.19,2.32)
            b.bore((x,-.178,3.64),(x,-.198,z),.025,c.glass[3],5,.009)
            bead(b,Vector((x,-.198,z)),-Z*.20,.052,[c.glass[4],c.aqua],6)
    b.finish()


colony("Kingdom",mint,fire,1)
colony("GhostGills",iris,mauve,-1)
colony("Chartreuse",lime,resin,1)
colony("RustClump",gold,c.pearl,-1)
cedar("Taproots",False)
cedar("Spring",True)
export(MODELS/"northstar_geology"/"seeps.glb")

point("Underwater",(-5.31,-1.05,1.78),(.11,.82,.84),94)
point("Root cellar",(-1.67,-1.62,1.43),(.12,.71,.88),88)
point("Luminous",(1.77,-.94,1.72),(.58,.94,.23),77)
point("Cold air",(5.19,-1.22,2.25),(.73,.21,.94),93)
studio_wall(scene,source,studio,c,"seeps",[
    ("Kingdom",-5.34,0,0),("Spring",-1.78,0,0),
    ("Chartreuse",1.78,0,0),("GhostGills",5.34,0,0)],
    inks=c.shale,camera=(1.78,-18.51,6.93),target=(0,-.54,2.21),lens=44,
    fill=(.35,.76,.65),width=1504,height=726,samples=18)
