"""Flowstone, spar and a cast of the original Minnesota Lens Fossil.

blender -b --factory-startup --python tools/build-northstar-karst-walls.py
"""
from math import cos, sin, tau
from pathlib import Path
import random
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Work, begin, export, paint, ramp, ray
from northstar_karst import X, Y, Z, crag
from northstar_cavern import CavernPaint, point, shard, studio_wall

scene, source, studio = begin("Percolation")
c = CavernPaint()
rng = random.Random(1870)
val = rng.uniform
ivory = ramp("Lens calcification", "5d361e 925733 b77b46 dba765 e9c588 ffdfa1 fff1d3")
lens = ramp("Oxidised lens", "14242a 213d42 31565a 497267 69887d 96b295 d0d8af")
quartz = ramp("Clouded quartz", "37283e 614658 987364 cea07e e5af7f f5d8a5 fde2ad fff6dc",.26,.11)


def flutes(name,shift):
    # Wavy ridges flare towards the roof and taper into a single curtain.
    b = Work(name)
    for i in range(3):
        crag(b,rng,(-1.09+i*1.08,.052,3.72+val(-.17,.19)),
             (.715,.505,.75),c.bluff,tilt=(-.12,0),rough=.104)
    for i in range(11):
        x = (i-5)*.311
        length = 3.66-abs(x)**1.35*1.09+val(-.33,.31)+.21*sin(4*x+shift)
        if i in ((4,8,2) if shift else (1,3,7)):
            length *= .57
        wide = val(.179,.269)
        front = val(-.404,-.136)
        count = 9
        for j,(t,r) in enumerate([(0.,.072),(.08,.26),(.32,.47),(.48,.64),(.65,.7),
                                  (.76,1.02),(.86,.91),(.947,1.14),(1.,.996)]):
            rise = (1.-t)*length
            base = Vector((x+.082*cos(t*6+x),front*(1.12-.56*t),
                           4.58-rise+.22*sin(x*3.7)*t))
            def pt(k):
                a = tau*k/count+t*.57
                return base+ray(a)*wide*r*(1.+.138*sin(3*a+x)) + Z*(.096*r*sin(2*a))
            ring = b.verts(pt(k) for k in range(count))
            if j:
                tones = [c.honey[(3 if j>6 else 4)+(i+k)%3-1] for k in range(count)]
                if j==1:
                    tones = [c.pearl if i%4==0 else c.honey[6]]*count
                b.connect(last,ring,tones)
            else:
                b.face(ring[::-1],c.honey[7])
            last = ring
        b.face(last,c.honey[4])
        if i%2==0:
            # A hairline neighbouring straw drawn into the same crest.
            b.bore((x+.084,-.15,4.03),(x+.17,-.257,3.34-length*.39),
                   .114,c.honey[5],7,.017)
    for i in range(6):
        crag(b,rng,(-1.26+i*.521,.057,4.17+val(-.17,.07)),(.492,.59,.54),c.bluff,
             sides=7,tilt=(.087,-.175),rough=.093)
    for i in range(10):
        x = val(-1.4,1.4)
        crag(b,rng,(x,-.2,.035),(val(.24,.4),.29,val(.082,.223)),c.drift,sides=7)
    b.finish()


def fan(name,ink,light,slope):
    b = Work(name)
    # One overlapping fan of fine needles and one opaque basal seam.
    for i in range(12):
        x = (i-5.5)*.245
        crag(b,rng,(x,val(-.34,.06),-.04),(.38,.284,val(.28,.74)),c.shadow,
             sides=6,tilt=(x*.152,0))
    for j in range(19):
        t = j/18.
        x = 2*t-1.
        h = (1.-.58*abs(x))*(3.43 if j%4==2 else val(1.03,2.63))
        lean = .987*x+slope*(1.-abs(x))
        root = Vector((x*.65,val(-.29,.031),.225))
        r = (.117 if j%4!=2 else .248)*val(.85,1.18)
        if j%2:
            h *= .65
            root.y = -.51
            r *= .91
        shard(b,rng,root,(lean,-.21,h),r,ink,light,6,rise=val(.73,.867))
    for j in range(11):
        p = Vector((val(-1.56,1.56),-.61,.07))
        shard(b,rng,p,(val(-.27,.27),-.19,val(.32,.839)),val(.06,.124),ink,light,5,.71)
    b.finish()


def rimstone():
    b = Work("Rimstone")
    # Scalloped travertine lips seen from above the water. The colored
    # layers share all the joints, including the terminating shelf.
    for level in range(5):
        x = .38*sin(level*1.7)
        center = Vector((x,.057,level*.45+.05))
        rx = 1.49-.097*level
        ry = .896-.083*level
        for j,(h,k) in enumerate([(0,.87),(.224,.966),(.343,.99),(.392,1.),
                                   (.42,.95),(.41,.91),(.659,.78)]):
            def p(i):
                t = i*tau/27
                w = 1.+.042*sin(t*9+level)+.026*sin(t*6)
                return center+Vector((cos(t)*rx*k*w,sin(t)*ry*k*w,h+.036*cos(6*t)))
            ring = b.verts(p(i) for i in range(27))
            if j:
                tone = [0,1,3,4,6,5,2][j]
                b.connect(last,ring,c.glass[tone] if j!=4 else c.aqua)
            else:
                b.face(ring[::-1],c.shale[0])
            last = ring
        b.face(last,c.glass[2])
    for i in range(6):
        p = Vector((val(-.6,.6),-.14,2.19))
        shard(b,rng,p,(val(-.61,.45),-.24,val(.62,1.68)),val(.093,.215),c.glass,c.aqua)
    b.finish()


def geode():
    b = Work("Geode")
    center = Vector((0,0,2.45))
    rim = []
    for i in range(27):
        t = i*tau/27
        w = val(.91,1.04)
        rim.append(Vector((1.52*cos(t)*w,0,1.89*sin(t)*w)))
    for k,(size,offset,ink) in enumerate([(1.06,.29,c.slate[1]),(1.08,-.24,c.shadow[3]),
            (.967,-.48,c.shadow[5]),(.872,-.41,c.honey[6]),(.76,-.53,c.lilac[3]),
            (.73,-.49,c.lilac[6]),(.678,-.445,c.lilac[2]),(.56,-.242,c.lilac[5]),
            (.46,-.205,c.lilac[1])]):
        ring = b.verts(center+v*size+Y*(offset+val(-.024,.024)) for v in rim)
        if k:
            b.connect(last,ring,ink)
        else:
            b.face(ring[::-1],ink)
        last = ring
    b.face(last,c.shadow[0])
    for j in range(33):
        v = rim[j%len(rim)]
        base = center+v*val(.44,.61)-Y*.238
        shard(b,rng,base,-v*val(.11,.36)-Y*val(.24,.52),val(.066,.163),c.lilac,c.haze,5,.63)
    b.finish()


def fossil():
    # Authored from Trilume's paired ochre side lobes, broad dark visor and
    # narrow raised keel. Inlaid limestone is duller than a living subject.
    b = Work("LensCast")
    def relief(points,depth,ink):
        def v(x,z,y):
            return Vector((.979*x-.201*z, y, 2.35+.201*x+.979*z))
        for j,(w,y) in enumerate([(1.,depth+.12),(1.,depth+.047),(.89,depth)]):
            cx = sum(x for x,z in points)/len(points)
            cz = sum(z for x,z in points)/len(points)
            ring = b.verts(v(cx+(x-cx)*w,cz+(z-cz)*w,y) for x,z in points)
            if j:
                b.connect(last,ring,ink[j])
            else:
                b.face(ring[::-1],ink[0])
            last = ring
        peak = b.verts([v(cx,cz,depth-.058)])[0]
        for i in range(len(points)):
            b.face([ring[i],ring[(i+1)%len(points)],peak],ink[3+i%2])
    # Points in the X/Z plane run anticlockwise as seen from the floor.
    outline = [(-1.56,-.53),(-.87,-1.26),(.48,-1.46),(1.46,-1.07),
               (1.69,.33),(.89,1.29),(-.42,1.48),(-1.29,.94)]
    for j,(w,y) in enumerate([(1.055,.28),(1.04,-.214),(.975,-.36),(.88,-.325)]):
        band = b.verts((w*x+val(-.088,.088),y+val(-.037,.037),2.35+w*z) for x,z in outline)
        if j:
            b.connect(last,band,[c.shadow[1+j+i%2] for i in range(8)])
        else:
            b.face(band[::-1],c.shadow[1])
        last = band
    b.face(band,c.shadow[2])
    relief([(-1.18,-.41),(-.73,-.811),(0,-.92),(.77,-.79),(1.19,-.37),
            (1.02,.296),(.22,.57),(-.82,.43)],-.45,lens)
    for d in [1,-1]:
        def wing(points,y,m):
            relief([(x*d,z) for x,z in (points if d>0 else points[::-1])],y,m)
        wing([(.22,.29),(.71,.122),(1.39,-.36),(1.32,.099),(.89,.62),(.36,.931)],-.589,ivory)
        wing([(.17,-.26),(.678,-.371),(.924,-.21),(.761,.13),(.361,.072)],-.562,lens[:3]+lens[1:3])
        wing([(.34,-.229),(.674,-.232),(.721,-.079),(.387,-.053)],-.68,ivory)
        wing([(.836,-.791),(1.21,-.981),(1.28,-.885),(1.038,-.575)],-.542,ivory)
    relief([(0,-.157),(.377,.254),(.287,.867),(0,1.158),(-.291,.823),(-.35,.23)],
           -.696,ivory[1:])
    for row in range(2):
        for i in range(8):
            x = -1.46+i*.42+val(-.093,.092)
            z = (3.50 if row else .62)+.147*x+val(-.18,.09)
            crag(b,rng,(x,-.052,z),(.377,.545,val(.24,.57)),c.shadow,
                 tilt=(.142,-.2),sides=7,rough=.091)
    for i in range(18):
        side = (-1)**i
        x = side*val(1.31,1.60)
        z = .86+val(.0,2.63)+x*.1
        crag(b,rng,(x,-.14,z),(.23,val(.28,.52),val(.16,.43)),c.shadow,tilt=(.12,0),sides=6)
    # Papery calcium flakes partly obscuring the cast on one side.
    for i in range(16):
        x = val(-1.48,.64)
        z = val(.831,1.23)+.08*x
        crag(b,rng,(x,-.364,z),(.136,.184,.094),c.bluff,sides=6,tilt=(.12,.27))
    b.finish()


def bed(name,ink,blocky):
    # Narrow attached ledges, interleaving two outcrops on a 4-unit wall.
    b = Work(name)
    for j in range(2 if blocky else 3):
        w = val(.83,1.24)
        x = val(-1.66+w,1.66-w)
        z = j*(1.62 if blocky else 1.23)+val(.22,.88)
        pitch = val(-.164,.159)
        h = val(.56,1.01) if blocky else val(.21,.46)
        for n in range(3):
            r = w*val(.49,.63)
            crag(b,rng,(x+w*(n-1)*.51,.06,z+pitch*(n-1)*w*.52+val(-.092,.15)),
                 (r,val(.41,.73),h),ink,sides=7,tilt=(pitch,.136),rough=.142)
        crag(b,rng,(x,.08,z+h*.84),(w,.411,h*.37),ink,sides=8,tilt=(pitch,.11))
    for i in range(9):
        d = val(.09,.375)
        crag(b,rng,(val(-1.35,1.35),val(-.396,.01),-.035),(d,d*.89,d*1.02),ink,
             tilt=(.09,.12),sides=6)
    b.finish()


flutes("Curtain",0)
flutes("PipeOrgan",2)
fan("Dogtooth",quartz,c.citrine,-.384)
fan("SatinSpar",c.honey,c.pearl,.31)
fan("ColdSpar",c.glass,c.aqua,.473)
fan("VioletSpar",c.lilac,c.haze,-.2)
rimstone()
geode()
fossil()
bed("Dolomite",c.shadow,False)
bed("Mudstone",c.shale,False)
bed("Gneiss",c.slate,True)
bed("Taconite",c.iron,True)
bed("Granite",c.granite,True)
export(MODELS/"northstar_geology"/"karst.glb")

point("Hollow",(-5.12,-1.71,1.85),(1,.42,.12),148,.89)
point("Rimstone",(6.74,-1.07,1.97),(.21,.88,.91),122)
point("Spar",(3.39,-1,2.03),(.68,.31,.97),120)
point("Lens",(0,-1.94,3.76),(1,.74,.35),86)
studio_wall(scene,source,studio,c,"karst",[
    ("Dogtooth",-6.96,0,0),("Curtain",-3.48,0,0),("LensCast",0,0,0),
    ("Geode",3.48,0,0),("Rimstone",6.96,0,0),
    ("Dolomite",-8.76,.04,0),("Mudstone",8.93,.06,0)],
    camera=(.36,-21.75,6.89),target=(0,-.53,2.07),lens=44,width=1584,height=644,samples=20)
