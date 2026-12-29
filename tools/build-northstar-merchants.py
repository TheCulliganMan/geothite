"""Minneapolis demonstrations, from a twig balance to the listening department."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Demonstration pieces • Minneapolis")
c=HousePaint()


def pair():
    b=Joinery("mplsBallPair",c)
    b.eased((0,0,.286),(13.452,7.355,.572),1.273,c.iron[2])
    b.eased((0,0,.564),(13.228,7.223,.283),1.227,c.gold[5])
    for s in [-1,1]:
        p=Vector((s*3.314,0,3.866))
        b.lathe(p-Z*3.254,[(0,2.406,c.walnut[2]),(.477,2.32,c.iron[2]),(.813,2.498,c.teal[4]),
                    (.962,2.229,c.ivory[5]),(.746,1.547,c.iron[2])],18)
        n=Vector((-.107*s,-1,.367)).normalized()
        up=n.cross(X).normalized()
        ink=c.red if s==-1 else c.teal
        profile=[]
        for j in range(21):
            a=(j-10)*pi/20
            profile.append((3.038*sin(a),max(.05,3.038*cos(a)),
                            c.ivory[5] if j<10 else c.iron[1] if j<12 else ink[4]))
        b.lathe(p,profile,20,up)
        b.lathe(p+n*2.836+up*.176,[(0,1.314,c.iron[1]),(.31,1.255,c.iron[2]),
                (.44,.993,c.ivory[4]),(.611,.913,c.ivory[6]),(.692,.669,c.cream)],16,n)
        if s==1:
            for k in (-1,1):
                b.bend([p+X*k*1.718+Y*y+Z*z for y,z in [(-2.109,1.411),(-1.502,2.023),(-.781,2.454),
                        (.793,2.453),(2.103,1.413)]],.179,c.red[5])
    b.finish()


def case():
    b=Joinery("mplsCases",c)
    b.eased((0,0,.556),(13.751,6.322,1.112),.438,c.iron[3])
    for i in range(5):
        x=(i-2)*2.336
        ink=[c.sun,c.red,c.teal,c.juniper,c.iris][i]
        z=8.73+i%2*.614
        b.book((x,0,1.124),(2.052,5.649,z),ink)
        b.lathe((x,-2.921,z*.632),[(0,.794,c.ivory[3]),(.19,.736,c.ivory[5]),
                (.292,.317,ink[3])],12,-Y)
        for offset in [0,.515,.977]:
            b.box(x,-2.99,3.016+offset,1.05-offset*.385,.144,.231,c.wool[6])
    for s in [-1,1]:
        b.eased((s*6.259,0,2.764),(.83,6.221,4.7),.273,c.iron[3])
    b.finish()


def mist():
    b=Joinery("mplsMist",c)
    for s,ink in [(-1,c.sky),(1,c.plum)]:
        x=s*2.771
        b.lathe((x,0,0),[(0,1.763,ink[1]),(.492,2.243,ink[2]),(1.076,2.371,ink[3]),
               (2.058,2.312,ink[3]),(4.742,2.287,c.ivory[6]),(5.791,2.388,ink[4]),
               (6.47,2.113,ink[5]),(7.231,1.088,ink[4]),(7.753,1.211,c.gold[4]),
               (8.601,.734,c.ivory[4])],16)
        b.front((x,-2.2,3.319),(2.607,.396,1.997),.426,ink[4])
        b.bore((x,-2.428,3.319),(x,-2.576,3.319),.73,c.cream,12)
        b.eased((x,.624,8.73),(2.4,4.043,1.445),.441,c.ivory[5])
        b.eased((x,-.681,9.573),(2.496,4.443,1.436),.522,ink[3])
        b.eased((x,-1.916,9.523),(1.977,3.044,1.345),.338,c.gold[4])
        b.bore((x,-3.44,9.623),(x,-3.638,9.623),.539,c.iron[2])
        b.bend([(x,-2.289,9.425),(x,-2.047,8.035),(x,-2.868,7.569)],.281,c.iron[3])
    b.finish()


def carbon():
    b=Joinery("mplsCarbon",c)
    b.eased((0,0,.45),(12.627,9.749,.9),1.442,c.walnut[2])
    b.eased((0,0,1.269),(12.342,9.396,1.061),1.414,c.gold[4])
    b.eased((0,0,1.84),(11.837,9.138,.747),1.272,c.teal[2])
    for i,(x,y,z,h) in enumerate([(-2.89,-1.936,1.931,4.495),(.843,-1.957,1.93,3.244),
                                    (3.661,1.564,1.911,4.021),(-3.504,2.07,1.912,6.222),
                                    (.327,1.345,2.054,8.388),(3.364,-1.874,1.937,2.951)]):
        d=Z+X*sin(i*.779)*.262+Y*cos(i)*.127
        b.lathe((x,y,z),[(0,1.725,c.iron[1]),(.66*h,2.062,c.iron[2+i%2]),
                     (.893*h,1.611,c.iron[3]),(h,.233,c.iron[4+i%2])],5,d,False)
        p=Vector((x,y,z))+h*d.normalized()
        b.bend([p-Z*.147,p-Z*(h*.138)-Y*1.469,p-Z*(h*.331)-Y*1.726],.091,c.teal[5],6)
    b.finish()


def balance():
    b=Joinery("Balance",c)
    g=c.gold
    b.eased((0,0,.493),(10.418,6.393,.986),1.527,c.walnut[3])
    b.eased((0,0,1.164),(9.837,5.898,.522),1.407,c.juniper[3])
    b.lathe((0,0,1.243),[(0,2.032,g[3]),(.478,1.964,g[4]),(.928,1.16,g[3]),
            (1.802,.709,g[4]),(2.321,.547,g[5]),(8.618,.426,g[4]),
            (9.364,.825,g[5]),(10.253,.333,g[3]),(10.453,.071,g[5])],14)
    b.bend([(-5.181,0,10.63),(-3.707,0,10.416),(0,0,10.737),
            (3.707,0,9.866),(5.181,0,9.897)],.257,c.walnut[4])
    b.knob((0,-.589,10.603),.684,g)
    for s in [-1,1]:
        x=s*4.829
        top=10.23-s*.359
        b.hoop((x,0,top-.32),.478,.128,g[4],Y,n=12)
        for j in range(3):
            p=ray(j*tau/3+pi/2)
            b.bore((x,0,top-.657),Vector((x,0,top-5.764))+p*2.271,.086,g[5],6)
        b.lathe((x,0,top-6.784),[(0,.977,g[2]),(.377,1.856,g[4]),
                (1.055,2.507,g[5]),(1.156,2.462,g[6]),(.476,1.741,g[3])],14)
        if s>0:
            b.lathe((x,0,top-6.32),[(0,.971,c.iron[1]),(1.337,1.266,c.iron[3]),(1.714,.616,c.iron[4]),
                              (1.875,.528,g[5]),(2.382,.491,g[4])],10)
        else:
            for j in range(6):
                p=Vector((x,0,top-6.271))+ray(j*tau/6)*.844
                bead(b,p,Vector((.221,.029,1.126)),.495,[c.leaf[3],c.leaf[5]])
    b.finish()


pair()
case()
mist()
carbon()
balance()
export(MODELS/"northstar_furnishings"/"merchants.glb")
pos=[]
for i,name in enumerate(["mplsBallPair","mplsMist","mplsCarbon","Balance","mplsCases"]):
    x=(i-2)*16
    pos.extend([("Dresser",x,0,0),(name,x,0,7.677)])
room_studio(scene,source,studio,c,"merchants",pos,camera=(13,-91,51),focus=(0,0,8.994),lens=43,
            depth=61,back=21,references={"shopfloor":["Dresser"]})
