"""Three limestone cuts beside Winona’s channel and the high railway."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Winona • stone by the water")
c=HousePaint()

from northstar_limestone import Ledge
from northstar_yard import exhibit

from northstar_limestone import bank
from northstar_art import blade

m=Ledge(c,23821)
palette=m.gilt
cuts=((0.,.978,1),(.135,.99,1),(.265,.953,3),(.289,.928,1),
      (.349,.92,2),(.691,.981,4),(.759,.989,5),(.795,.935,2),
      (.835,.971,3),(.893,1.,4),(1.,.858,6))


def side(b,s,v,x,y,w,d,peak,k,wear=.069):
    seat=m.bed(b,s,(x,y),(w,d),.029,peak,n=12,band=(k+2)%3,cleft=(0,3,6,9),
               power=.43,wear=wear,tilt=(-.041,.032),drift=.529,rings=cuts)
    m.patches(b,seat,min(w,d)*.73,4)
    if k%4==0:
        m.saxifrage(v,seat[0],1.38,.13*k,True)
    return seat


def sumac(b,point,j):
    for i in range(3):
        a=i*2.371+j*.928
        axis=(ray(a)*.821+Z*(.7+.32*i))*2.
        p=point+axis
        b.bore(point,p,.091,c.walnut[2],5,.057)
        for k in range(5):
            d=ray(a+k*2.19)
            blade(b,p-Z*.115*k,d*(1.49-.12*k)+Z*.845,Z.cross(d)*.356,Z*.329,
                  c.leaf[1+k%2:4+k%2],True)
        if i:
            for k in range(8):
                bead(b,p+ray(k*2.4)*(.341-.04*k)+Z*.108*k,Z*.436,.212,
                     c.red[1+k%2:3+k%2],5)


def wall(name,levels):
    b,s,v=[Joinery(name+suffix,c) for suffix in ("","Snow","Sumac")]
    for i,z in enumerate(levels):
        y=9.62+i*15.17
        shoulder=1 if i%2 else -1
        seat=side(b,s,v,12.13,y,11.43,9.381,z,i+3)
        for j in range(3):
            a=.673+2.87*j+i
            w=4.21 if j==2 else 5.18
            x=12.+shoulder*(5.83 if j==1 else -6.33)
            side(b,s,v,x,y+sin(a)*3.14,w,6.225,z-.599-.419*j,
                 5+i*3+j,.164)
        if (i in (1,3) and name=="Pool") or (i in (0,4) and name=="Cut"):
            sumac(v,seat[0]-Z*.391,i)
        if i==2:
            m.cascade(v,(1.62,y,z+.64),(-1.,.03),4.831,3.366)
    bank((b,s,v),24.,80.,10.71)


wall("Pool",(5.182,7.141,8.878,6.371,5.346))
wall("Cut",(6.93,8.629,7.976,5.319,6.05))
b,s,v=[Joinery("Rail"+suffix,c) for suffix in ("","Snow","Sumac")]
for j in range(4):
    seat=side(b,s,v,8.44+j*15.713,12.,8.162,11.613,6.55+1.017*sin(j*2.07),3+j)
    if j==2:sumac(v,seat[0]-Z*.32,j)
for j in range(7):
    x=5.35+j*8.676
    side(b,s,v,x,4.77 if j%3!=1 else 19.,4.875,4.38,4.757+.77*sin(j*3.24),j+9)
bank((b,s,v),64.,24.,10.71)

# One 8px bite is missing in the southwest corner where the route curves away.
b,s,v=[Joinery("Elbow"+suffix,c) for suffix in ("","Snow","Sumac")]
for i,group in enumerate(((8.03,16.,7.621,7.216,7.38),(18.18,16.417,9.,7.02,8.11),
                          (25.04,11.46,6.47,10.852,5.612),(15.91,6.44,7.39,6.06,6.424),
                          (28.4,5.45,2.934,4.421,4.53))):
    side(b,s,v,*group,i)
bank((b,s,v),32.,24.,10.71)
for i,key in enumerate(("Chip","Flake")):
    b,s,v=[Joinery(key+suffix,c) for suffix in ("","Snow","Sumac")]
    tip=side(b,s,v,4.,4.,3.826,3.776,7.957+.372*i,i+1)
    m.saxifrage(v,tip[0],.757,1.73*i,False)
    bank((b,s,v),8.,8.,10.71)

export(MODELS/"northstar_geology"/"rivercut.glb")
for obj in source.objects:
    for key,x,y,a in (("Pool",0.,0.,0.),("Cut",-8.,83.,0.),("Rail",30.,103.,-.27),
                      ("Elbow",64.,44.,0.),("Chip",78.,29.,0.),("Flake",86.,29.,0.)):
        if obj.name.startswith(key):
            obj.location=(x,y,0.)
            obj.rotation_euler.z=a
exhibit(scene,source,studio,c,"rivercut",camera=(-133.,-56.,151.),focus=(30.,77.,3.1),
        width=1432,height=888,lens=52,samples=15,water=(-.32,c.teal[3]))
