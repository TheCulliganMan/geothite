"""Instruments, shutters and survey caches of the five northern chambers.

The sloped faces can be read from a near-vertical map camera. The gold
survey disc is part of the post. It remains there when its flag is set.
"""
from math import cos, pi, sin, tau
from pathlib import Path
import random
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, begin, export, light
from northstar_cavern import point, studio_wall
from northstar_karst import X, Y, Z, crag
from northstar_machinery import Machine, WorksPaint

scene,source,studio = begin("The survey stations")
c = WorksPaint()
s = c.steel
brass = c.gold
rng = random.Random(81050)


def footing(b,stone,base=1.63):
    # Stepped courses, clustered chips and a dry joint around the casting.
    b.bore((0,0,0),(0,0,.264),base,stone[1],10,base*.98)
    b.bore((0,0,.24),(0,0,.46),base*.968,stone[3],10,base*.823)
    for j in range(8):
        a = (j+rng.uniform(-.38,.38))*tau/8
        r = base*rng.uniform(.83,1.)
        crag(b,rng,(r*cos(a),r*sin(a),.012),
             (rng.uniform(.176,.285),.19,rng.uniform(.15,.36)),stone,a+pi/2,5)
    b.bore((0,0,.44),(0,0,.55),base*.758,s[0],10,base*.701)
    b.bore((0,0,.49),(0,0,.65),base*.708,s[3],10,base*.61)


def station(name,body,stone,glow):
    b = Machine(name,c)
    footing(b,stone)
    # A raked instrument pillar. Use the same tangent frame for the raised
    # enamel, numerals, glass lenses, wheel spindle and ring.
    p = Vector((0,-.47,2.062))
    normal = Vector((0,-.756,.655)).normalized()
    vertical = normal.cross(X)
    def pt(u,v,h):
        return p + X*u + vertical*v + normal*h
    def disk(x,y,z,a,d,r,mat,n=24):
        b.bore(pt(x,y,z),pt(x,y,z+d),a,mat,n,r)
    for z0,z1,r0,r1,tone in [
        (.64,.89,.87,.804,body[2]),(.83,1,.914,.889,brass[2]),
        (.968,1.39,.79,.72,body[3]),(1.346,1.54,.76,.68,s[2])]:
        b.bore((0,.075,z0),(0,.075,z1),r0,tone,10,r1)
    for side in (-1,1):
        b.seam((side*.796,.4,.65),(side*.796,.4,1.696),.096,c.copper[3])
        b.tube([(side*.80,.4,1.60),(side*.80,.4,1.96),
                (side*.80,.35,2.153),(side*.80,.21,2.196)],.088,brass[2])
    for z,a,d,r,mat in [
        (-.83,.617,.43,1.16,s[1]),(-.433,1.194,.317,1.252,body[2]),
        (-.149,1.29,.17,1.219,body[4]),(.006,1.18,.066,1.147,brass[3]),
        (.072,1.121,.053,1.044,s[0]),(.112,.99,.053,.91,body[1])]:
        disk(0,0,z,a,d,r,mat)
    for j in range(24):
        a = j*tau/24
        if j%3==0:
            b.bolt(pt(1.044*cos(a),1.044*sin(a),.133),.046,normal)
        else:
            b.bore(pt(.811*cos(a),.811*sin(a),.164),
                   pt(.914*cos(a),.914*sin(a),.164),.024,brass[4],5)
    if name in ("Six","Token"):
        flat = name=="Six"
        disk(0,0,.156,.777,.085,.769,brass[2],24)
        disk(0,0,.239,.713,.055,.689,body[2] if flat else brass[4],24)
        disk(0,0,.284,.647,.053,.631,body[1] if flat else c.copper[3],24)
        if flat:
            # Curved eye and tapered flag of an engraved six.
            path = [(.258,.448),(.06,.484),(-.149,.433),(-.27,.217),
                    (-.283,-.186),(-.201,-.399),(.018,-.459),(.208,-.409),
                    (.295,-.24),(.253,-.054),(.102,.035),(-.098,.026),(-.261,-.063)]
            b.tube([pt(u,v,.372) for u,v in path],.077,glow)
            b.bore(pt(-.186,-.556,.387),pt(.21,-.556,.387),.025,brass[3],5)
        else:
            for j in range(8):
                a = j*tau/8
                reach = .579 if j%2==0 else .4
                x,y = cos(a),sin(a)
                b.prism([pt(x*u-y*v,y*u+x*v,.337) for u,v in
                    [(.108,-.116),(reach,0),(.108,.116)]],normal*.056,glow if j%2==0 else brass[4])
            disk(0,0,.361,.158,.081,.137,c.pearl,8)
    else:
        disk(0,0,.161,.573,.087,.49,body[3],12)
        disk(0,0,.23,.37,.12,.281,s[1],12)
        disk(0,0,.304,.203,.224,.187,brass[2],12)
        b.wheel(pt(0,0,.516),normal,.806,brass[3])
        disk(0,0,.788,.093,.061,.08,glow,8)
        disk(.742,0,.519,.09,.264,.096,c.wood[4],8)
        disk(.742,0,.775,.112,.057,.096,brass[4],8)
    b.finish()


def gate(name,body,bar,signal):
    """A sliding counterweight door with a sealed threshold and two faces."""
    b = Machine(name,c)
    b.box(0,0,.121,3.971,1.362,.237,s[0])
    for side in (-1,1):
        x = side*1.685
        b.box(x,0,1.96,.486,.998,3.863,s[1])
        for z,r,h,tone in [(.389,.621,.459,s[3]),(1.932,.409,2.606,body[2]),
                           (3.37,.596,.384,s[3]),(3.673,.462,.23,brass[2])]:
            b.box(x,0,z,r,1.121,h,tone)
        b.box(0,side*.491,1.896,3.894,.102,.175,s[0])
        b.box(0,side*.44,3.861,3.875,.427,.477,body[2])
        b.box(0,side*.481,4.085,3.936,.459,.079,bar[4])
        for xx in (-1.685,1.685):
            b.box(xx,side*.584,1.975,.21,.087,2.469,bar[4])
            for z in (.52,.788,1.78,3.18,3.518,3.795):
                b.bolt((xx,side*.63,z),.078,Y*side)
        for z in (.531,2.734):
            b.box(0,side*.224,z,2.968,.174,.168,s[3])
            for xx in (-1.201,-.437,.437,1.201):
                b.bolt((xx,side*.314,z),.062,Y*side)
        b.box(0,side*.547,1.89,.851,.176,.463,brass[2])
        b.box(0,side*.657,1.89,.75,.072,.318,s[0])
        for k in range(-1,2):
            b.box(k*.201,side*.704,1.89,.102,.072,.193,signal)
    for i in range(7):
        b.box((i-3)*.403,0,1.91,.386,.305,3.497,bar[2+i%3])
    for x in (-.851,.851):
        b.bore((x,-.386,3.625),(x,.386,3.625),.471,s[2],12)
        b.bore((x,-.319,3.625),(x,.319,3.625),.513,brass[2],12)
        b.bore((x,-.13,3.625),(x,.13,3.625),.534,s[1],12)
    for x in (-1.657,1.657):
        b.box(x,0,3.945,.513,.513,.542,s[2])
        b.box(x,0,4.236,.492,.487,.065,signal)
    b.finish()


def cache(name,stone,body,glaze):
    # A permanently mounted registry case. Reinforced bands pass over the
    # curved lid onto the back. The latch is a survey star, never an item.
    b = Machine(name,c)
    footing(b,stone,1.681)
    b.box(0,0,.759,2.661,1.728,.262,s[1])
    for j in range(4):
        b.box(0,0,.969+j*.231,2.466,1.646,.212,body[2+j%2])
    b.bore((-1.244,.021,1.789),(1.244,.021,1.789),.803,body[1],12)
    for j in range(12):
        a = (j+.5)*pi/12
        b.prism([(-1.214,r*cos(t),1.78+r*sin(t)) for r,t in
                 [(.87,a-.122),(.87,a+.122),(.753,a+.122),(.753,a-.122)]],
                (2.428,0,0),body[3+j%2])
    for x in (-.886,.886):
        b.bore((x-.127,0,1.78),(x+.127,0,1.78),.894,s[4],16)
        b.bore((x-.076,0,1.78),(x+.076,0,1.78),.913,s[1],16)
        b.box(x,0,1.254,.248,1.725,1.16,s[3])
        for side in (-1,1):
            for z in (.947,1.378,1.731):
                b.bolt((x,side*.863,z),.066,Y*side)
    for side in (-1,1):
        b.box(0,side*.86,1.666,2.603,.117,.161,s[1])
        b.box(0,side*.93,1.676,.531,.082,.622,brass[3])
        b.box(0,side*.992,1.667,.328,.082,.381,s[1])
        b.box(0,side*1.049,1.68,.127,.069,.236,glaze)
    for j in range(4):
        b.box(0,0,2.668,.716 if j%2==0 else .456,.086,.051,glaze,j*pi/4)
    b.finish()


station("Six",c.blue,c.granite,c.pearl)
station("Token",c.red,c.iron,c.citrine)
station("Signal",c.red,c.iron,c.citrine)
station("Sluice",c.green,c.shale,c.aqua)
station("Latch",c.blue,c.granite,c.haze)
gate("Lift",c.red,c.wood,c.flame)
gate("Spillway",c.green,c.blue,c.aqua)
gate("Vault",c.blue,c.granite,c.haze)
cache("Registry",c.granite,c.wood,c.pearl)
cache("Frostbox",c.ice,c.green,c.aqua)
export(MODELS/"northstar_geology"/"survey.glb")
light("Lantern",(-5,-11.63,5.44),(-3,-7,1.58),(1,.713,.496),548,4.2)
light("Ice return",(6.32,-10.481,6),(3,-6,1.76),(.459,.817,1),592,5.8)
light("Dial rims",(.42,-7.8,7.153),(0,-7,1.82),(.8,.75,1),264,4.)
for x,ink in [(-5,(1,.27,.064)),(.3,(.36,.56,1)),(5.1,(.05,1,.82))]:
    point("Signal",(x,-2.58,3.76),ink,72,1.25)
studio_wall(scene,source,studio,c,"survey",[
    ("Lift",-4.81,-.63,0),("Vault",0,-.63,0),("Spillway",4.81,-.63,0),
    ("Token",-6.109,-4.716,0),("Signal",-2.178,-4.588,0),
    ("Six",1.797,-4.592,0),("Sluice",5.88,-4.341,0),
    ("Registry",-4.41,-8.02,0),("Latch",-.164,-8.449,0),("Frostbox",3.97,-8.02,0)],
    inks=c.shadow,camera=(1.55,-23.2,15.33),target=(0,-4.78,1.522),lens=41,
    width=1550,height=990,samples=18)
