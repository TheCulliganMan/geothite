"""Record stand, pocket horseshoe magnet, glazed bowls and folding paint kit."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The Minneapolitan • Specials")
c=HousePaint()


def disc():
    b=Joinery("discs",c)
    b.eased((0,0,.529),(12.218,5.336,1.058),.286,c.iron[2])
    b.eased((0,.14,1.139),(11.61,4.81,.393),.427,c.iron[3])
    b.box(0,1.106,3.798,2.643,.639,5.467,c.iron[2])
    axis=Vector((0,-1,.161)).normalized()
    p=Vector((0,.022,6.406))
    v=X.cross(axis)
    u=-X
    b.lathe(p,[(0,4.912,c.iron[2]),(.353,5.244,c.iron[4]),(.606,4.977,c.ivory[6]),
           (.622,1.786,c.teal[4]),(.679,1.419,c.ivory[5]),(.713,.851,c.iron[3])],36,axis)
    for i in range(32):
        a=tau*i/32
        def point(a,r):
            return p+axis*.639+(u*cos(a)+v*sin(a))*r
        b.panel([point(a,1.791),point(a,4.931),point(a+tau/32,4.931),point(a+tau/32,1.791)],
               [c.sky,c.teal,c.teal,c.ivory,c.wool,c.iris,c.iris,c.sky][i//2%8][4+(i%8 in [2,3])])
    for r in (1.897,3.981,4.292,4.687):
        b.hoop(p+axis*.689,r,.047,c.ivory[6],axis,32,5)
    b.knob((0,-.576,6.485),.667,c.gold)
    for x in [-2.906,2.906]:
        b.front((x,-1.132,1.663),(1.024,1.467,2.107),.34,c.iron[3])
    b.finish()


def horseshoe():
    b=Joinery("magnets",c)
    b.eased((0,0,.447),(11.664,6.551,.894),.638,c.walnut[3])
    b.eased((0,0,.991),(11.453,6.232,.487),.591,c.oak[4])
    b.eased((0,.242,1.497),(6.628,4.726,1.143),.302,c.iron[1])
    for i in range(16):
        a=i*pi/16
        t=a+pi/16
        def pt(a,r):
            return (cos(a)*r,5.981-sin(a)*r)
        b.relief([pt(a,2.455),pt(a,5.098),pt(t,5.098),pt(t,2.455)],1.677,3.349,
                 c.red[4] if i>7 else c.teal[4])
    for s,j in [(-1,c.red),(1,c.teal)]:
        x=s*3.784
        b.box(x,0,7.937,2.643,3.347,4.046,j[4])
        b.eased((x,0,9.231),(2.748,3.499,.677),.168,c.ivory[6])
        b.eased((x,0,10.329),(2.783,3.534,1.846),.206,c.iron[5])
        b.box(x,-1.774,7.672,1.798,.24,.402,c.wool[6])
        if s<0:
            b.box(x,-1.798,7.672,.416,.244,1.798,c.wool[6])
    b.finish()


def bowls():
    b=Joinery("bowls",c)
    for i,ink in enumerate([c.teal,c.red,c.iris,c.juniper]):
        z=i*1.337
        b.lathe((0,0,z),[(0,2.343,c.ivory[2]),(.498,2.443,ink[2]),(.74,2.166,c.ivory[5]),
            (1.103,3.217,c.ivory[5]),(1.769,4.324,ink[3]),(3.045,5.048,c.ivory[5]),
            (4.232,5.459,ink[4]),(4.526,5.521,c.ivory[6]),(4.525,5.017,c.ivory[4]),
            (3.227,4.58,ink[4]),(2.016,3.299,ink[3]),(1.467,2.489,c.ivory[6])],20)
        b.hoop((0,0,z+4.433),5.421,.119,c.gold[5],n=20)
    for i in range(8):
        a=i*pi/4
        bead(b,Z*5.538,ray(a)*2.409,.457,[c.teal[2],c.teal[4]])
    b.finish()


def pigments():
    b=Joinery("paintbox",c)
    w=c.walnut
    b.eased((0,0,.921),(12.476,8.227,1.842),.389,w[3])
    b.eased((0,0,1.891),(11.846,7.669,.342),.384,c.paper[5])
    b.front((0,3.816,5.646),(12.358,.914,7.862),.418,w[4])
    b.front((0,3.351,5.64),(11.362,.359,6.909),.416,c.wool[5])
    colors=[c.plum,c.sun,c.wool,c.juniper,c.iris,c.sky,c.teal,c.walnut]
    for i,ink in enumerate(colors):
        x,y=(i%4-1.5)*2.693,-2.021+3.346*(i//4)
        b.eased((x,y,2.175),(2.492,2.761,.327),.364,c.iron[3])
        b.eased((x,y,2.484),(2.226,2.541,.47),.465,ink[4])
        b.bore((x,3.266,4.683+i//4*2.687),(x,3.066,4.683+i//4*2.687),1.154,c.ivory[3],12)
    b.front((0,-4.126,1.677),(2.486,.379,1.382),.225,c.gold[5])
    b.bore((-4.335,-.678,2.846),(2.777,.034,3.004),.197,c.red[4],9)
    b.bore((2.777,.034,3.004),(3.629,.127,3.043),.241,c.gold[4],9)
    b.bore((3.629,.127,3.043),(5.112,.261,3.121),.34,c.walnut[2],9,.029)
    b.finish()


horseshoe()
disc()
pigments()
bowls()
export(MODELS/"northstar_furnishings"/"specials.glb")
pos=[]
for i,name in enumerate(["paintbox","discs","magnets","bowls"]):
    x=(i-1.5)*16
    pos.extend([("Table",x,0,0),(name,x,0,4.36)])
room_studio(scene,source,studio,c,"specials",pos,camera=(9,-76,44),focus=(0,0,6.748),lens=44,
            depth=52,back=19,references={"shopfloor":["Table"]})
