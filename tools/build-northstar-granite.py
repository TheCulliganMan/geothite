"""St Cloud. Rough, cut and polished granite at the works."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, room_studio
from northstar_quarry import feet, mallet, quarry, slab, wheel


scene,source,studio=begin("A cut of stone")
c=HousePaint()
quarry(c)
a,f,i,o,r,s=c.gold,c.factory,c.iron,c.oak,c.red,c.shield


def frame(name,width,colors):
    b=Joinery(name,c)
    feet(b,width-1.1,27.691,4.916,r)
    b.eased((0,0,5.274),(width-.353,28.453,1.013),.849,r[2])
    b.eased((0,0,5.891),(width-.114,28.644,.454),.688,a[4])
    b.eased((0,0,6.517),(width-.701,28.213,.894),.533,r[3])
    w=(width-1.216)/len(colors)
    for j,k in enumerate(colors):
        x=(j-(len(colors)-1)*.5)*w
        h=19.543-1.374*k
        ln=w-3.121
        b.eased((x,0,7.486),(w-.483,26.66,1.074),.41,i[2])
        b.eased((x,9.881,15.313),(ln-.98,2.441,15.643),.554,r[2])
        for v in (-1,1):
            b.bend([(x+v*(ln*.5-.714),-1.72,7.894),(x+v*(ln*.5-.714),7.941,23.713),
                    (x+v*(ln*.5-.714),11.831,23.713),(x+v*(ln*.5-.714),11.831,7.426)],
                   .563,i[3],sides=6)
        turn=Matrix.Rotation(-.287,3,"X")
        slab(b,(x,3.417,8.914+h*.473),(ln,5.071,h),k,17+j*143,turn=turn)
        b.eased((x,-3.747,8.817),(ln,.883,1.813),.251,r[4])
        # A small matching polished cut sits below the quarry face.
        slab(b,(x,-8.718,8.667),(ln*.841,6.932,1.452),k,181+j,polished=True)
        b.front((x,-13.611,6.631),(ln*.717,1.091,3.141),.277,a[3])
        b.front((x,-14.243,6.631),(ln*.717-1.107,.351,2.026),.191,c.ivory[4])
        b.box(x,-14.536,6.632,ln*.422,.317,.469,i[2])
    b.finish()


def tray():
    b=Joinery("Polished",c)
    feet(b,62.22,26.411,9.893,r)
    b.eased((0,0,5.656),(57.313,24.014,7.019),.916,c.walnut[2])
    for j in range(3):
        b.drawer((j-1)*18.614,-12.379,5.271,17.331,5.468,c.walnut,2)
    b.eased((0,0,10.179),(63.612,27.746,.946),.743,a[4])
    b.eased((0,0,10.922),(63.332,27.482,.984),.679,r[3])
    for j,k in enumerate((1,0,2)):
        x=(j-1)*20.551
        b.eased((x,0,11.857),(19.764,25.632,.897),.317,i[1])
        for l in (-1,1):
            y=l*6.31
            slab(b,(x,y,13.447),(17.241,10.827,2.314),k,j*57+417+l,polished=True)
            b.eased((x,-5.647+y,12.594),(18.283,.673,1.382),.166,a[3])
            for side in (-1,1):
                b.eased((x+8.989*side,y,12.951),(.741,10.532,1.937),.241,r[3])
    b.finish()


def half():
    b=Joinery("Dressed",c)
    feet(b,15.535,28.014,3.417,i)
    for j in range(2):
        y=6.671-j*13.662
        slab(b,(0,y,7.116-j*.727),(13.743,12.589,7.411-j*1.458),j,6+j)
    b.finish()


def samples():
    b=Joinery("Case",c)
    b.eased((0,0,.727),(29.433,20.074,1.454),.812,c.walnut[2])
    b.eased((0,0,1.376),(29.622,19.99,.469),.522,a[4])
    b.eased((0,0,1.925),(28.642,19.139,.727),.532,c.juniper[1])
    for j,k in enumerate((1,2,0)):
        x=(j-1)*9.034
        for l in range(2):
            y=-4.24+l*8.598
            slab(b,(x,y,3.289),(7.664,7.485,2.003),k,j*443+67+l,polished=True)
    for sgn in (-1,1):
        for k in (-1,1):
            b.bore((13.916*sgn,9.006*k,1.741),(13.916*sgn,9.006*k,6.661),.471,a[4])
        b.bore((-13.916,9.006*sgn,6.526),(13.916,9.006*sgn,6.526),.411,a[3])
        b.bore((13.916*sgn,-9.006,6.526),(13.916*sgn,9.006,6.526),.411,a[3])
    b.finish()


frame("Cut",64,(0,1,2))
frame("Dyad",32,(0,1))
tray()
half()
samples()
export(MODELS/"northstar_furnishings"/"granite.glb")
parts=[("Cut",-16,15,0),("Dyad",32,15,0),("Polished",-16,-19,0),
       ("PressTable",32,-19,0),("Case",32,-19,10.255),("Dressed",-58,0,0)]
room_studio(scene,source,studio,c,"granite",parts,camera=(25,-135,113),
            focus=(-7,-1.714,12.727),lens=44,back=33,depth=103,wall=47,width=1600,height=1026,
            references={"pressroom":["PressTable"]})
