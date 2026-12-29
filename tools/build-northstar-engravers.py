"""Heavy bench, engraved inscription and clamp held by a cast iron vise."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, room_studio
from northstar_quarry import feet, mallet, quarry, slab, wheel


scene,source,studio=begin("The engravers")
c=HousePaint()
quarry(c)
a,f,i,o,r,s=c.gold,c.factory,c.iron,c.oak,c.red,c.shield


def vice():
    b=Joinery("Vise",c)
    b.lathe((-1.872,0,0),[(0,8.937,i[2]),(.721,9.416,f[2]),(1.286,9.595,f[3]),
                (1.79,8.744,f[4]),(2.643,7.431,f[2]),(3.163,6.192,f[3])],n=18)
    for k in range(6):
        q=k*tau/6
        x,y=-1.872+8.591*cos(q),8.591*sin(q)
        b.bore((x,y,1.277),(x,y,2.236),.682,i[4],6,.586)
    b.eased((-1.613,0,4.173),(23.634,8.866,2.686),.94,f[3])
    b.eased((.671,0,5.313),(19.826,6.481,2.177),.996,i[5])
    for side in (-1,1):
        x=side*7.096-1.951
        b.front((x,0,8.238),(4.746,9.719,7.592),.883,f[3])
        b.eased((x,0,11.582),(5.327,13.823,2.409),.557,f[4])
        b.eased((x-side*2.32,0,11.936),(1.185,13.29,2.786),.239,i[5])
        b.front((x,-4.98,8.234),(2.543,1.183,4.833),.697,f[2])
        b.bore((x,-5.525,9.374),(x,-5.96,9.374),.545,i[5],8)
    b.lathe((5.861,0,6.993),[(0,1.876,f[1]),(2.991,2.256,f[3]),
                (3.531,1.463,i[5]),(5.383,1.231,i[3]),(6.314,1.836,a[4]),
                (7.871,1.619,a[3])],n=11,axis=X)
    h=Vector((12.88,0,6.993))
    v=Vector((0,.77,.638))
    b.bore(h-v*7.162,h+v*7.162,.427,i[5],8)
    for side in (-1,1):
        b.lathe(h+v*6.277*side,[(0,.627,i[4]),(.466,.814,i[3]),(1.143,.887,i[5]),
                       (1.561,.476,i[4])],n=9,axis=v*side)
    slab(b,(-1.951,0,10.612),(8.311,10.36,8.678),1,477)
    for j in range(5):
        x=-3.907+j*.938
        b.box(x,0,14.971-j*.006,.24,5.916,.087,c.granite[1][1])
    b.finish()


def prep():
    b=Joinery("Prep",c)
    feet(b,46.744,28.727,10.274,f)
    b.eased((0,0,10.833),(47.681,28.667,1.31),.746,i[5])
    for j in range(2):
        b.eased((-10.831+21.791*j,1.668,5.289),(21.321,22.686,6.814),.367,i[2])
        for k in range(2):
            b.drawer(-10.803+21.837*j,-9.744,3.761+3.074*k,20.053,2.976,f,2)
    mallet(b,-5.7,-10.329,13.277,.022)
    for j in range(3):
        y=6.328-4.688*j
        b.lathe((9.983,y,12.176),[(0,.662,o[4]),(2.399,.822,o[5]),
                        (4.368,.727,o[3]),(4.831,.767,a[4]),(5.062,.37,i[3]),
                        (9.333,.523,i[5]),(9.81,.067,i[6])],n=8,axis=X)
    b.finish()


def gauge():
    b=Joinery("Banker",c)
    b.eased((0,0,.289),(28.218,22.483,.578),.819,c.juniper[2])
    slab(b,(-5.174,2.213,2.739),(14.544,13.312,4.361),0,591)
    for j in range(8):
        phi=tau*j/8
        b.bore((-5.174+sin(phi)*.931,2.213+cos(phi)*.931,4.951),
               (-5.174+sin(phi)*(2.37 if j%2 else 4.667),2.213+cos(phi)*(2.37 if j%2 else 4.667),4.918),
               .314,i[2],6,.047)
    mallet(b,7.191,-5.723,2.339,pi*.464)
    for j in range(2):
        b.lathe((-11.391,-7.22-2.041*j,1.373),[(0,.773,o[3]),(3.846,.822,o[5]),
                        (4.277,.771,a[4]),(4.392,.387,i[4]),
                        (10.661,.537,i[5]),(11.331,.143,i[6])],n=7,axis=X)
    for j in range(13):
        q=j*2.473
        x=-1.55+3.33*sin(q)
        y=-7.998+1.44*cos(2*q)
        b.lathe((x,y,.591),[(0,.398,i[3]),(.292,.491,i[4]),(.454,.017,i[5])],n=4,smooth=False)
    b.finish()


vice()
prep()
gauge()
export(MODELS/"northstar_furnishings"/"engravers.glb")
pieces=[("Dressed",-42,0,0),("Prep",-10,0,0),("Vise",-17,1.491,11.486),
        ("PressTable",30,0,0),("Banker",30,0,10.255)]
room_studio(scene,source,studio,c,"engravers",pieces,camera=(19,-103,71),
            focus=(-1,-.374,11.477),lens=42,back=17,wall=41,depth=62,width=1512,height=817,
            references={"pressroom":["PressTable"],"granite":["Dressed"]})
