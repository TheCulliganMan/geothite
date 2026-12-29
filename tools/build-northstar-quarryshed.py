"""North-lit engraving room. Steel transoms, lockers and the compact turning lathe."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, room_studio
from northstar_quarry import feet, mallet, quarry, slab, wheel


scene,source,studio=begin("Stone Works")
c=HousePaint()
quarry(c)
a,f,i,o,r,s=c.gold,c.factory,c.iron,c.oak,c.red,c.shield


def wall():
    # The sash and central arch each fit one rear movement row. The
    # engraved ridge mark repeats in the vise and the tall safety gates.
    for name,arch in [("Sash",False),("Arch",True),("Rail",False)]:
        b=Joinery(name,c)
        b.box(0,1.997,17.567,31.961,5.812,35.061,i[2])
        for x in (-15.018,15.018):
            b.eased((x,0,18.648),(1.919,9.012,37.296),.339,f[2])
            b.box(x,-4.598,18.847,.681,.633,34.224,f[4])
            for z in (4.717,29.491):
                b.bore((x,-4.616,z),(x,-5.111,z),.424,i[5],7)
        for h,w,d,dz,m in [(1.796,31.848,10.343,3.591,i[3]),
                           (9.377,30.537,7.493,12.928,f[2]),
                           (15.47,31.611,10.347,1.126,o[4]),
                           (34.653,31.938,8.277,1.621,i[4]),
                           (36.764,31.814,9.466,2.599,i[3])]:
            b.eased((0,0,h),(w,d,dz),.407,m)
        for j in range(9):
            b.box(-12.792+j*3.194,-3.818,9.017,2.923,.586,10.876,f[3+j%2])
        if name=="Rail":
            for z in (19.31,30.531):
                b.bore((-14.323,-2.031,z),(14.323,-2.031,z),.689,i[5])
            for j in range(6):
                x=-11.487+4.677*j
                h=5.388+2.81*cos(j*.913)**2
                b.hoop((x,-2.013,30.63),.879,.273,a[4],axis=X,n=10,sides=5)
                b.bore((x,-2.613,30.224),(x,-2.613,30.211-h),.678,o[4],9)
                if j%3==0:
                    b.bore((x-1.931,-2.613,30.211-h),(x+1.93,-2.613,30.211-h),1.191,i[5],7)
                else:
                    b.bore((x,-2.613,30.213-h),(x,-2.613,26.603-h),.836,i[4],8,.183)
            b.finish()
            continue
        x0=13.361
        def top(v):
            return 25.421+7.424*max(0,1-(v/x0)**2)**.5 if arch else 32.414
        for u in [-1,1]:
            for j in range(6):
                x=u*x0*j/6
                end=u*x0*(j+1)/6
                b.relief([(x,16.617),(end,16.617),(end,top(end)),(x,top(x))],-.623,.517,c.sky[6])
        # The two arches read as a pair of windows on a stone yard.
        if arch:
            for k in range(8):
                x=-11.594+k*3.297
                h=3.622+2.546*cos(.223+k*1.133)**2
                b.box(x,-1.271,16.611+h*.5,3.692,.273,h,c.sky[4+k%2])
                b.box(x,-1.498,16.651+h,3.746,.211,.353,c.sky[4])
            b.relief([(-13.32,16.471),(13.32,16.471),(13.32,20.771),
                      (7.381,19.321),(1.561,21.47),(-5.919,18.608),(-13.32,21.331)],
                     -1.514,.154,c.juniper[3])
            for x in (3.661,6.841):
                b.bore((x,-1.511,21.419),(x,-1.511,27.177),.267,c.sky[3],6)
            b.front((5.218,-1.484,27.351),(5.061,.316,3.533),.587,c.sky[3])
            b.relief([(2.532,28.872),(5.27,30.374),(7.961,28.872)],-1.399,.261,c.plum[3])
        b.bend([(x0*j/14,-1.623,top(x0*j/14)) for j in range(-14,15)],.651,c.ivory[4],sides=7)
        for j in (-1,0,1):
            x=j*x0*.5
            b.box(x,-1.874,16.484+(top(x)-16.484)*.5,.734,.753,top(x)-16.484,i[2])
        b.box(0,-1.862,24.364,27.473,.833,.853,i[2])
        b.box(0,-1.714,16.303,28.415,.894,.723,c.ivory[4])
        if not arch:
            for sgn in (-1,1):
                b.bore((sgn*13.621,-2.774,16.416),(-sgn*13.621,-2.774,32.512),.593,i[3],7)
        b.finish()


def tools():
    b=Joinery("Locker",c)
    for z,w,d,h,k in [(1.121,14.473,13.213,2.241,1),(14.748,14.998,12.73,25.719,2),
                      (27.851,15.196,13.714,1.711,3)]:
        b.eased((0,0,z),(w,d,h),.677,f[k])
    b.front((0,-6.462,14.393),(13.573,1.184,24.644),.837,f[3])
    b.front((0,-7.082,14.331),(12.845,.452,23.728),.687,f[4])
    for j in range(4):
        b.front((0,-7.463,19.872+j*1.422),(8.708,.457,.753),.227,i[2])
    b.bend([(4.196,-7.211,11.463),(4.196,-8.069,11.751),
            (4.196,-8.069,15.432),(4.196,-7.211,15.778)],.391,i[5])
    b.front((-1.611,-7.435,14.626),(6.316,.632,3.651),.358,a[3])
    b.box(-1.611,-7.753,14.671,5.487,.357,2.596,c.ivory[6])
    b.box(-1.611,-8.014,14.671,3.317,.211,.734,i[2])
    b.finish()


def lathe():
    b=Joinery("Lathe",c)
    feet(b,30.719,24.379,8.247,f)
    b.eased((0,0,4.524),(25.981,19.611,4.212),.881,f[1])
    for z in (3.617,5.884):
        b.drawer(0,-9.617,z,24.976,2.137,f,2)
    for sgn in (-1,1):
        b.bore((-14.,sgn*3.824,9.081),(14.,sgn*3.824,9.081),.718,i[5])
        b.front((sgn*10.676,0,13.433),(6.631,11.271,12.539),1.141,f[3])
        b.front((sgn*10.676,-5.82,15.411),(5.491,1.236,4.716),1.742,i[2])
        b.lathe((sgn*7.491,0,15.487),[(0,3.316,i[2]),(.533,3.363,i[3]),
                  (1.749,3.197,i[5]),(2.112,1.988,i[4]),(2.331,1.012,a[4])],n=12,axis=-sgn*X)
    b.lathe((-5.473,0,15.497),[(0,2.113,c.granite[1][2]),(.87,2.211,c.granite[1][3]),
                 (1.11,2.718,c.granite[1][4]),(2.48,2.811,c.granite[1][4]),
                 (3.69,1.517,c.granite[1][3]),(5.977,1.476,c.granite[1][4]),
                 (7.103,2.121,c.granite[1][5]),(10.934,2.921,c.granite[1][4])],n=17,axis=X)
    b.eased((0,-4.906,10.622),(9.883,7.714,2.467),.632,f[2])
    b.eased((0,-3.436,12.674),(4.611,5.623,1.668),.288,i[4])
    b.box(1.362,-3.047,13.86,1.476,4.239,.811,a[3])
    wheel(b,0,-8.433,10.893,3.041,-Y)
    b.bore((-10.753,-6.109,15.417),(-10.753,-7.341,15.417),1.093,c.berry,9)
    b.finish()


wall()
tools()
lathe()
export(MODELS/"northstar_furnishings"/"quarryshed.glb")
pieces=[("Sash",-32,8,0),("Arch",0,8,0),("Rail",32,8,0),("Lathe",-32,-13,0),
        ("Locker",-56,-7,0),("Counter",24,-7,0),("sideboard",40,-7,0),
        ("gear",24,-7,10.024),("mallet",40,-7,10.024)]
room_studio(scene,source,studio,c,"quarryshed",pieces,camera=(23,-136,75),
            focus=(-6,-6.34,17.86),lens=43,back=15,wall=51,depth=72,width=1456,height=875,
            references={"cabinetry":["Counter","sideboard"],"benchtools":["gear","mallet"]})
