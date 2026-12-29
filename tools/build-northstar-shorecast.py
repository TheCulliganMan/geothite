"""Three Minnesota field rods, from a split cane pole to a wide arbor reel."""
from math import cos, pi, sin
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, begin, export
from northstar_housewares import HousePaint, Joinery, X, Y, Z, room_studio


scene,source,studio=begin("Minnesota • A quiet morning on the bank")
c=HousePaint()


# One unit here is 1/100 of a character unit. The grip and crank pivots
# are separate, as is the sprung blank from the forward brass ferrule up.
def butt(label,rim,sock,rank):
    b=Joinery(label,c)
    b.lathe((0,0,0),[
        (-17.83,1.65,c.iron[1]),(-17.4,2.426,c.iron[2]),(-16.117,2.41,c.iron[3]),
        (-15.75,2.23,c.gold[4]),(-14.6,2.12,sock[3]),(-12.31,2.04,c.oak[4]),
        (-8.82,1.87,c.ash[5]),(-8.57,1.938,c.iron[1]),(-7.972,1.944,c.gold[3]),
        (-7.412,1.802,c.iron[2]),(-3.25,1.718,rim[2]),(-2.517,1.832,c.gold[5]),
        (-1.782,2.053,c.iron[1]),(-.854,2.194,c.ash[4]),(3.3,2.113,c.ash[5]),
        (4.516,1.834,c.oak[4]),(4.79,1.781,c.gold[5]),(5.725,1.574,rim[3]),
        (12.288,1.387,sock[4]),(13.84,1.495,rim[3]),(14.634,1.529,c.gold[5]),
        (15.018,1.368,c.iron[2])],14)
    for z,r in ((-13.32,2.06),(-10.78,1.994),(.584,2.174),(2.916,2.14)):
        b.hoop((0,0,z),r,.109,c.walnut[4],n=14,sides=5)
    for n in range(rank+1):
        z=6.27+n*1.396
        b.bore((0,0,z),(0,0,z+.674),1.642,c.gold[4],12)
    if rank==0:
        for n in range(6):
            b.hoop((0,0,-6.718+n*.578),1.914,.343,c.wool[4+n%2],n=12,sides=5)
        b.bend([(0,-2.237,-4.015),(0,-3.273,12.557),(0,-3.273,14.6)],.221,c.sky[7],5)
    else:
        p=Vector((0.,-5.42,-4.3))
        b.bore((0,-.886,-4.943),p,1.338,c.iron[2],9)
        b.lathe(p,[(-4.63,.897,c.iron[2]),(-4.12,2.551,c.gold[5]),
                   (-3.436,4.213,rim[3]),(-2.956,4.327,c.gold[4]),(-2.44,2.883,c.iron[1]),
                   (2.46,2.798,c.sky[6]),(2.769,4.286,c.iron[1]),(3.313,4.338,c.gold[5]),
                   (3.983,3.418,rim[3]),(4.093,1.173,rim[2]),(4.832,1.008,c.gold[4])],
                   18,axis=X)
        for i in range(8):
            b.hoop(p+X*(i-3.5)*.576,2.924,.317,c.ivory[4+i%3],axis=X,n=14,sides=5)
        for a in range(6):
            v=Y*cos(a*pi/3)+Z*sin(a*pi/3)
            a0=p+v*2.542+X*3.639
            b.bore(a0,a0+X*.529,.612,c.iron[1],8)
            if rank==2:
                q=p+v*3.076-X*4.187
                b.bore(q,q+X*.642,.463,c.gold[5],7)
        b.bend([(0,-8.331,-4.33),(0,-6.285,5.677),(0,-3.273,14.6)],.209,c.sky[7],6)
        b.hoop((0,-6.285,5.677),.92,.214,c.gold[5],n=12,sides=5)
        b.bend([(-.88,-1.01,4.817),(0,-5.397,5.677),(.88,-1.01,4.817)],.312,c.iron[3])
    b.finish()


def tip(label,rim,sock):
    b=Joinery(label,c)
    # Longitudinal rings let the tip load progressively on a strike.
    profile=[(0.,1.311,sock[3])]
    for i in range(1,25):
        t=i/24.
        profile.append((74.5*t,1.314-.826*t,sock[3 if i%6 else 4]))
    b.lathe((0.,0.,0.),profile,9)
    line=[(0,-3.273,0)]
    for z in (5.118,27.28,46.84,62.26,74.5):
        r=1.31-.826*z/74.5
        b.lathe((0,0,z),[(-2.21,r+.08,c.iron[1]),(-1.792,r+.224,c.gold[4]),
                         (-.358,r+.253,rim[4]),(.158,r+.124,c.gold[5])],9)
        center=Vector((0.,-1.23-1.63*r,z))
        line.append(center)
        b.hoop(center,r*.444+.327,.223,c.gold[5],n=9,sides=5)
        b.bore(center+Y*.5,(0,0,z-1.412),.211,c.iron[3],6)
    b.bend(line,.197,c.sky[7],5)
    b.finish()


for i,(tag,ring,wood) in enumerate((("Cane",c.iron,c.oak),("Glass",c.juniper,c.teal),
                                    ("Lacquer",c.plum,c.iris))):
    butt(tag,ring,wood,i)
    tip(tag+"Tip",ring,wood)

b=Joinery("Crank",c)
b.lathe((0,0,0),[(-1.612,.862,c.gold[2]),(-1.428,1.154,c.gold[5]),
        (-.113,1.154,c.iron[2]),(.693,.714,c.gold[3])],11,axis=X)
b.bore((-1.042,0,-1.78),(-1.042,0,3.184),.726,c.gold[4],8)
b.bore((-1.79,0,-1.78),(-.36,0,-1.78),.969,c.iron[2],8)
b.lathe((0,0,3.18),[(-8.39,.791,c.gold[3]),(-8.1,1.403,c.iron[3]),
        (-7.564,1.381,c.walnut[4]),(-6.193,1.086,c.walnut[3]),(-3.294,1.04,c.walnut[4]),
        (-2.593,1.31,c.gold[4]),(-2.03,1.184,c.iron[2]),(-1.873,.719,c.iron[1]),
        (-.74,.623,c.gold[4])],10,axis=X)
b.finish()

b=Joinery("Float",c)
b.lathe((0,0,0),[(-7.41,.478,c.iron[2]),(-4.38,.683,c.gold[3]),(-3.72,1.794,c.iron[2]),
        (-2.3,3.411,c.ivory[3]),(-.863,3.912,c.ivory[5]),(.746,4.236,c.ivory[6]),
        (1.14,4.311,c.iron[1]),(1.64,4.254,c.gold[5]),(3.461,3.776,c.plum[3]),
        (4.516,2.618,c.plum[4]),(5.258,1.28,c.plum[5]),(6.66,.724,c.gold[4]),
        (9.17,.643,c.ivory[6]),(9.55,.786,c.berry)],14)
b.hoop((0,0,10.23),.765,.212,c.gold[5],axis=Y,n=10,sides=5)
b.finish()

export(MODELS/"northstar_furnishings"/"shorecast.glb")
parts=[]
for i,tag in enumerate(("Cane","Glass","Lacquer")):
    x=26*(i-1)
    parts.extend([(tag,x,0.,17.86),(tag+"Tip",x,0.,32.46),("Float",x+8.1,-1.64,7.41)])
    if i:
        parts.append(("Crank",x-4.63,-5.42,13.56))
room_studio(scene,source,studio,c,"shorecast",parts,camera=(-67,-113,64),focus=(0,0,24),
            depth=86,wall=121,back=8,width=1140,height=828,lens=51)
