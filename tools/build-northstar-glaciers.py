"""Folded ice, hanging curtains and pressure ridges for Minnesota's ice caves.

Cliffs sit at Y=0 facing -Y. The three self-contained ridges are planted
inside a single four-cell roof square. The fluted fronts overhang the wall
by less than the distance to the next walking centre.
"""
from math import cos, pi, sin, tau
from pathlib import Path
import random
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Botanical, begin, export, light, paint, ramp
from northstar_cavern import CavernPaint, point, shard, studio_wall
from northstar_karst import X, Y, Z, crag

scene, source, studio = begin("Pressure ice")
rng = random.Random(60708)
c = CavernPaint()
clear = ramp("Blue runnel","13254a 183d6b 196793 2a96b2 55bdc9 77e1eb c1fbff f2fffb",.17,.115)
violet = ramp("Violet arc","181735 283467 364988 5b70bb 7f8fda a7bfef cdcfff f4eeff",.155,.085)
green = ramp("Cold spring","112645 11445d 066572 139999 46c7b1 77e4d4 c3ffe8 f8fff0",.17,.108)
rime = paint("Cold glint","cfefff",.2,.095,.37)
moon = paint("Moon glint","d1ccff",.23,.13,.51)


def tooth(b,x,y,z,w,h,dx,dy,ink,lit,offset=0.):
    # Lower rings kink around the direction of the drip. A bright line on
    # one face stops at the neck and returns near the tip.
    phase = rng.uniform(.1,1.2)
    count = rng.choice([6,7,8])
    slope = rng.uniform(.21,.66)
    rays = []
    for k in range(count):
        a = phase-k*tau/count
        rays.append(Vector((cos(a),sin(a),0))*rng.uniform(.96,1.088))
    center = Vector((x,y,z))
    drift = Vector((dx,dy,-h))
    front = min(range(count),key=lambda i:rays[i].y+rays[i-1].y)
    for j,(t,fac) in enumerate([(0,.778),(.111,1.),(.225,.837),(.258,.866),
                                 (.424,.638),(.54,.602),(.642,.411),(.91,.12)]):
        root = center + drift*t + Vector((dx*slope,dy*-.28,0))*sin(t*pi)
        rough = .13 if j<6 else .04
        pts = []
        for i,v in enumerate(rays):
            bead = w*rough*sin(i*1.7+offset)
            pts.append(root + v*w*fac + Z*bead)
        ring = b.verts(pts)
        if j:
            values = []
            for i in range(count):
                d = (i-front)%count
                v = (1,4,3,6,2,3,2,1)[d]+(1 if j in (2,3,7) else 0)
                if j==7 and d==1 or j==3 and d==3:
                    values.append(lit)
                else:
                    values.append(ink[v])
            b.connect(last,ring,values)
        else:
            b.face(ring[::-1],ink[2])
        last = ring
    tip = b.verts([center+drift])[0]
    for i in range(count):
        b.face([ring[i],ring[(i+1)%count],tip],lit if i%3==0 else ink[5+i%3])


def fold(b,x,y,h,w,length,sway,ink):
    # The convex edge stands proud of the wall. Striped cross sections
    # create a broken reflected horizon with thinner slivers at the toe.
    count = 12
    phase = rng.random()*tau
    for i,(t,r) in enumerate([(0,.68),(.064,.97),(.22,.91),(.46,.86),(.51,.803),
                                (.71,.658),(.941,.429),(1,.12)]):
        center = Vector((x+sway*(t**2+.23*sin(pi*t)), y-.146*sin(t*pi), h-length*t))
        ring = []
        for j in range(count):
            a = tau*j/count
            p = Vector((w*cos(a),-.259*sin(a),.11*cos(a+phase))) * r
            p.y += .073*cos(a*4+phase)*r
            ring.append(center+p)
        ring = b.verts(ring)
        if i:
            b.connect(last,ring,[ink[(1,2,5,4,3,1,3,2,1,2,2,3)[j]+
                         (2 if i==4 or i==7 else 0)] for j in range(count)])
        else:
            b.face(ring[::-1],ink[6])
        last = ring
    b.face(last,ink[4])


def lip(b,tones,length=3.77):
    for i in range(9):
        x = (i-4)*length/10.73
        z = 5.29+.135*sin(2.43*x)
        crag(b,rng,(x,.172,z),(.422,.703,.671),tones[i%2],
             rng.uniform(-.084,.084),7,(.072,.145),.071)
        crag(b,rng,(x,-.109,z+.41),(.378,.469,.376),c.snow,0,7,(.03,.21),.066)


def curtain(name,tones,lit,pockets,teeth):
    b = Botanical(name)
    for i,(x,h,w,lean) in enumerate(pockets):
        fold(b,x,.015,5.893,w,h,lean,tones[i%2])
    for i,(x,d,h,w,lean) in enumerate(teeth):
        z = 5.79+.11*sin(2.81*x)
        tooth(b,x,-d,z,w,h,lean,-.058,tones[i%2],lit,x)
        for k in range(3):
            a = rng.uniform(.015,pi-.015)
            neck = w*.85
            tooth(b,x+cos(a)*neck,-d-sin(a)*neck,z-.129,
                  w*rng.uniform(.211,.463),h*rng.uniform(.29,.763),
                  lean*.513,.06,tones[k%2],lit,x+1.)
    lip(b,tones)
    b.finish()

def pool(b,x,strip,tones):
    for i in range(12):
        a = i*tau/12
        p = (x+cos(a)*strip*.81,-.15+.379*sin(a),.04)
        crag(b,rng,p,(strip*.38,.298,rng.uniform(.15,.33)),tones[i%2],sides=6,cut=.32)


def fountain(name,tones,lit,sign):
    b = Botanical(name)
    x = -.466*sign
    pool(b,x,.928,tones)
    # A crooked bouquet of hollow blades. Cold lamellae turn in toward
    # the spine; highlights move from one edge to the other as they turn.
    for j,(base,h,a,r) in enumerate([(-.51,1.44,-.591,.244),(-.21,2.56,-.715,.276),
            (0,3.623,-.28,.336),(.096,3.147,.63,.281),(.42,2.49,1.172,.253),
            (.58,1.601,1.437,.199),(-.11,1.776,.311,.236)]):
        root = (x+base*sign,-.164 if j<6 else -.56,.179)
        shard(b,rng,root,(a*sign,-.112,h),r,tones[j%2],lit,7,.72)
        for i in range(2):
            r2 = r*rng.uniform(.29,.59)
            p = Vector(root)-Y*.19+X*(i-.5)*.375
            shaft = (a*rng.uniform(.36,.96)*sign,-.04,h*rng.uniform(.35,.62))
            shard(b,rng,p,shaft,r2,tones[(i+j)%2],lit,5,.72)
    for i in range(3):
        fold(b,(1.07+.293*i)*sign,.077,5.61,.46,2.67-.526*i,-.18*sign,tones[i%2])
    for j in range(13):
        k = .644+1.136*j/12.
        tooth(b,k*sign,-.33,5.711,rng.uniform(.068,.184),1.04+1.645*(1-j/12)+
              rng.uniform(-.4,.67),rng.uniform(-.063,.055),-.045,tones[j%2],lit,k)
    lip(b,tones)
    b.finish()


def ridge(name,tones,lit,axes):
    b = Botanical(name)
    # A compressed, fractured wedge with a steep back and a fan of steep,
    # uneven-edged facets. Keep the root buried under the six-unit cap.
    for j,(x,y,dx,dy,h,w,d) in enumerate(axes):
        ink = tones[j%2]
        angle = rng.uniform(-.381,.361)
        u = X*cos(angle)+Y*sin(angle)
        v = Z.cross(u)
        base = Vector((x,y,0.))
        axis = Vector((dx,dy,h))
        ring = [(-.99,-.14),(-.79,-.69),(-.21,-.98),(.33,-.91),
                (.93,-.536),(1,.08),(.58,.81),(-.43,.88)]
        tip = rng.uniform(-.357,.413)
        for k,(t,r,sheen) in enumerate([(0,.78,0),(.276,.974,1),(.408,1.,2),
                (.581,.91,3),(.609,.895,4),(.79,.88,3),(.963,.744,4),(1,.62,6)]):
            pts = []
            for a,m in ring:
                offset = (tip*a+.246*m)*t
                p = base+axis*t+Z*offset+(u*a*w+v*m*d)*r
                pts.append(p)
            ids = b.verts(pts)
            if k:
                b.connect(last,ids,[lit if k==7 and i in (1,4) else
                    ink[min(7,sheen+(-1,2,0,1,-1,1,0,-1)[i])] for i in range(8)])
            else:
                b.face(ids[::-1],ink[1])
            last = ids
        b.face(last,ink[6])
    for j in range(19):
        a = j*tau/19
        x = 1.26*cos(a)
        y = 1.06*sin(a)
        crag(b,rng,(x,y,.892),(.445,.427,rng.uniform(.69,1.233)),tones[j%2],
             sides=6,tilt=(.11,-.21),rough=.068)
        if j%3==2:
            shard(b,rng,(x,y,1.21),(.359*cos(a),.339*sin(a),rng.uniform(.8,1.5)),
                  rng.uniform(.119,.208),tones[j%2],lit,5,.716)
        if j%4==1:
            shard(b,rng,(x*.858,y*.77,1.083),
                  (.536*cos(a),.512*sin(a),rng.uniform(1.311,1.848)),
                  .258,tones[(j//4)%2],lit,6,.716)
        crag(b,rng,(x*.979,y*.96,.033),(.436,.462,1.174),tones[j%2],
             sides=6,tilt=(.03,-.04),rough=.071)
    b.finish()

curtain("IcicleFalls",(clear,c.ice),rime,[
    (-1.38,2.4,.56,-.099),(-.73,4.03,.68,.042),(.06,3.863,.437,-.244),
    (.762,2.6,.711,-.14),(1.37,1.653,.543,.08)],[
    (-1.526,.295,2.23,.236,-.16),(-1.142,.364,3.67,.271,.176),
    (-.686,.42,4.763,.339,.08),(-.023,.442,2.326,.229,-.033),
    (.429,.391,3.186,.224,.16),(.817,.372,1.47,.26,.28),(1.429,.21,2.4,.254,.09)])
curtain("RainyVeil",(violet,clear),moon,[
    (-1.21,3.29,.743,.18),(-.62,2.21,.58,.109),(.14,2.832,.546,.28),
    (.782,3.639,.593,.354),(1.404,4.22,.506,.054)],[
    (-1.415,.421,2.283,.281,.134),(-.78,.394,3.445,.204,.197),
    (-.16,.241,1.79,.26,.193),(.428,.4,2.009,.246,.12),
    (.953,.439,4.631,.317,.127),(1.385,.402,3.061,.244,.092)])
curtain("GreenFall",(green,clear),c.aqua,[
    (-1.351,2.16,.462,-.33),(-.67,1.94,.621,-.19),(.153,4.58,.642,-.64),
    (.915,4.13,.66,-.54),(1.369,2.94,.487,-.46)],[
    (-1.44,.356,1.373,.219,.1),(-.78,.38,2.131,.276,.166),
    (-.329,.378,3.283,.193,-.167),(.181,.365,5.269,.339,-.34),
    (.739,.443,3.783,.286,-.222),(1.332,.431,2.81,.19,-.129)])
fountain("SpringFan",(green,clear),rime,1)
fountain("MoonFan",(violet,c.ice),moon,-1)
fountain("RimeFan",(clear,c.ice),rime,-1)
ridge("Serac",(clear,c.ice),rime,[
    (-.993,.26,-.199,.157,3.286,.543,.774),(-.174,.32,.046,.278,4.423,.686,1.0),
    (.897,.17,.28,-.175,3.639,.57,.887),(-.052,-.73,.258,-.439,2.814,.71,.523)])
ridge("VioletBow",(violet,clear),moon,[
    (-.418,.27,-.612,.34,4.103,.819,.824),(.651,.186,-.497,.39,3.717,.824,.701),
    (1.199,-.257,-.33,.28,2.98,.628,.723),(-.62,-.617,-.347,-.119,2.663,.51,.612)])
ridge("JadeRift",(green,c.ice),rime,[
    (-.784,.43,-.407,-.122,3.148,.665,.73),(.018,.353,.429,.368,4.394,.841,.728),
    (.943,-.26,.474,-.278,3.866,.518,.683),(-.26,-.654,.239,-.284,3.228,.638,.371)])
export(MODELS/"northstar_geology"/"glaciers.glb")
light("Reflected snow",(0,-7.56,7.48),(0,-3,1.5),(.476,.734,1.),396,6.39)
for x,tint in [(-6.266,(.43,.279,1)),(.367,(.12,.774,1)),(6.213,(.076,1,.649))]:
    point("Skylight",(x,-1.37,2.12),tint,73,.88)
studio_wall(scene,source,studio,c,"glaciers",[
    ("RainyVeil",-7.81,0,0),("MoonFan",-3.931,0,0),("IcicleFalls",0,0,0),
    ("SpringFan",3.889,0,0),("GreenFall",7.809,0,0),
    ("VioletBow",-5.93,-5.076,0),("Serac",-.03,-5.169,0),("JadeRift",5.93,-5.246,0)],
    inks=c.ice,camera=(1.1,-21.1,11.72),target=(0,-1.973,2.859),
    fill=(.4,.58,.93),lens=33,width=1656,height=872,samples=18)
