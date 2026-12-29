"""Coiled dock lines, split birch, survey rolls, rain gear and repair tools."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Portage • Outfitters' supply")
c=HousePaint()


def dock_lines():
    b=Joinery("cord",c)
    b.eased((0,0,.316),(12.584,5.654,.632),.244,c.walnut[3])
    for x,y,z,ink in [(-3.138,.738,4.591,c.sun),(3.023,-.412,4.303,c.teal)]:
        b.box(x,y+1.193,3.739,.716,.654,6.948,c.walnut[4])
        b.bore((x,y+1.036,7.079),(x,y-1.607,7.079),.274,c.gold[4])
        for i in range(6):
            dep=y+1.057-i*.424
            path=[]
            for p in range(25):
                a=p*tau/24
                path.append((x+(2.291+.091*i)*cos(a),dep+.169*sin(a*2+.741*i),
                             z+(3.05+.096*i)*sin(a)))
            b.bend(path,.343,ink[4+i%2],6)
        for s in [-1,1]:
            b.front((x+s*2.565,y-.11,z),(.946,3.174,1.331),.335,c.wool[4])
            b.box(x+s*2.565,y-1.678,z,.753,.142,.417,ink[2])
        b.bend([(x-1.794,y-1.283,z+2.928),(x+.277,y-1.983,z+3.262),
                (x+1.056,y-2.081,z+1.058),(x+.389,y-2.117,z-.817)],.306,ink[3],7)
    b.finish()


def birch():
    b=Joinery("firewood",c)
    b.eased((0,0,.537),(12.659,8.263,1.074),.368,c.juniper[2])
    for s in [-1,1]:
        for y in [-3.143,3.143]:
            b.bend([(5.816*s,y,.511),(6.349*s,y,4.636),(6.609*s,y,5.716)],.213,c.gold[3])
        b.bore((6.61*s,-3.21,5.704),(6.61*s,3.21,5.704),.299,c.walnut[3])
    for i,(x,z) in enumerate([(-3.883,2.816),(-.353,2.733),(3.481,2.981),
                               (-2.047,5.831),(1.687,6.043),(.117,9.103)]):
        r=1.768+i%3*.05
        y=-4.057+sin(4*i)*.43
        base=Vector((x,y,z))
        b.bore(base,base+Y*(8+.332*cos(i)),r,c.ash[6] if i%3 else c.walnut[4],10)
        b.bore(base-Y*.095,base+Y*.13,r*.884,c.oak[5],10)
        for k in [1,2]:
            b.hoop((x-.193,y-.137,z+.164),k*.546,.058,c.oak[3],Y,10,5)
        # Black lenticels break up the smooth white papery bark.
        for j in range(6):
            a=j*2.42
            p=base+Y*(.681+1.206*j)+Vector((cos(a),0,sin(a)))*r
            d=Vector((-sin(a),0,cos(a)))*(.373+.133*(j%3))
            b.bore(p-d,p+d,.111,c.walnut[1],5)
        b.bend([(x,y-.17,z-1.552),(x+.18,y-.177,z-.778),(x-.166,y-.17,z-.427)],
               .083,c.walnut[3],5)
    b.finish()


def charts():
    b=Joinery("rolledMap",c)
    j=c.sky
    b.eased((0,.91,.364),(12.309,7.13,.728),.524,j[2])
    b.eased((0,1.49,2.293),(11.995,5.606,4.447),.355,j[3])
    for i in range(4):
        x=(i-1.5)*2.706
        u=(Z+X*(i-1.5)*.113+Y*(.261-.166*i)).normalized()
        h=[5.442,7.123,5.522,6.219][i]
        p=Vector((x,1.968,4.291))
        b.lathe(p,[(0,1.167,c.paper[2]),(h*.444,1.213,c.paper[3]),(h*.47,1.286,j[3]),
                   (h*.55,1.284,j[4]),(h*.588,1.222,c.paper[4]),(h,1.218,c.paper[5]),
                   (h+.09,.807,c.paper[6]),(h-.147,.578,c.paper[3]),(h-1,.56,c.paper[0])],11,u)
    b.front((0,-1.421,3.186),(10.766,.323,5.462),.264,c.paper[5])
    b.box(-3.94,-1.61,3.138,1.797,.12,5.14,j[5])
    for i in range(3):
        b.relief([(-3.259+i*2.224,2.887),(-1.391+i*2.224,4.171+i%2),
                  (.424+i*2.224,2.887)],-1.607-.053*i,.256,c.leaf[2+i])
    b.bend([(-4.811,-1.912,2.014),(-2.017,-1.995,2.484),(.746,-1.998,1.911),
            (3.141,-1.975,2.548),(4.567,-1.995,2.018)],.173,c.teal[4])
    b.bore((4.233,-2.054,4.712),(4.233,-2.24,4.712),.597,c.sun[5],12)
    b.finish()


def drybag():
    b=Joinery("waterproof",c)
    j,g,w=c.sun,c.gold,c.juniper
    b.eased((0,0,.744),(9.321,7.346,1.488),2.316,w[2])
    b.eased((0,0,4.418),(9.698,7.659,7.009),2.459,j[4])
    b.eased((0,0,5.237),(9.872,7.748,1.534),2.493,j[3])
    b.eased((0,0,4.567),(9.879,7.752,.251),2.574,c.wool[5])
    b.eased((0,0,8.217),(10.212,6.187,1.742),2.554,j[5])
    b.eased((0,0,9.416),(11.316,4.175,1.361),1.074,w[3])
    b.bend([(-5.158,0,9.615),(-5.919,0,10.258),(-4.177,0,11.413),
            (4.181,0,11.413),(5.902,0,10.248),(5.117,0,9.607)],.439,w[1])
    b.eased((0,0,11.436),(3.428,1.475,1.336),.468,c.iron[2])
    for s in [-1,1]:
        b.front((s*2.694,-3.824,6.102),(.946,.333,4.234),.341,w[1])
        b.bend([(s*2.694,-3.728,7.875),(s*2.694,-3.215,8.996),(s*2.694,-1.893,9.616)],.385,w[2])
        b.front((s*2.694,-4.119,6.226),(1.614,.418,1.413),.256,c.iron[3])
        b.box(s*2.694,-4.436,6.249,.865,.273,.64,c.ivory[4])
    b.front((0,-3.826,2.698),(2.033,.263,1.807),.419,w[3])
    b.relief([(-.903,2.422),(-.196,3.336),(.851,2.422)],-3.971,.161,c.paper[6])
    b.finish()


def tools():
    b=Joinery("toolbox",c)
    j=c.red
    b.eased((0,0,1.316),(12.265,7.694,2.542),.619,j[2])
    b.eased((0,0,2.699),(12.388,7.819,.779),.433,c.iron[2])
    b.eased((0,0,3.779),(12.161,7.781,2.212),.628,j[4])
    b.eased((0,0,4.999),(11.577,7.31,.884),.59,j[5])
    b.bend([(-3.797,.496,5.358),(-3.692,.496,7.474),(-3.127,.496,7.972),
            (3.127,.496,7.972),(3.692,.496,7.474),(3.797,.496,5.358)],.344,c.iron[3])
    b.bore((-2.742,.496,7.969),(2.742,.496,7.969),.696,c.iron[1],10)
    for s in [-1,1]:
        b.front((s*3.781,-4.054,2.656),(1.548,.429,2.535),.342,c.iron[5])
        b.front((s*3.781,-4.334,2.543),(1.206,.265,1.638),.22,c.gold[4])
        b.box(s*3.781,-4.489,2.253,.643,.198,.652,j[1])
    b.front((0,-3.982,3.994),(4.069,.228,1.188),.344,c.wool[5])
    for i in range(4):
        b.box(i*.726-1.129,-4.146,4.003,.457,.096,.627,c.teal[2+i%2])
    b.finish()


def linen():
    b=Joinery("linen",c)
    for i in range(5):
        ink=[c.iris,c.teal,c.sky,c.juniper,c.wool][i]
        x=.327*cos(i*4.197)
        y=.19*sin(i*3.968)
        z=.855+1.638*i
        b.eased((x,y,z),(11.892,7.754,1.747),.673,ink[4])
        b.front((x,y-2.871,z),(11.874,2.252,1.693),.668,ink[5])
        b.box(x+.192,y-4.015,z,11.166,.093,.219,ink[3])
    for s in [-1,1]:
        b.front((s*3.493,-4.275,4.116),(1.622,.392,8.127),.193,c.sun[4])
        b.box(s*3.493,0,8.358,1.622,8.805,.301,c.sun[5])
        b.box(s*3.493,-4.489,4.113,.465,.069,7.768,c.red[3])
        b.box(s*3.493,0,8.519,.46,8.725,.111,c.red[3])
    b.finish()


dock_lines()
birch()
charts()
drybag()
tools()
linen()
export(MODELS/"northstar_furnishings"/"portage.glb")
pos=[]
for i,name in enumerate(["cord","firewood","waterproof","rolledMap","toolbox","linen"]):
    x,y=(i%3-1)*16,9-22*(i//3)
    pos.extend([("Dresser" if i<3 else "Bin",x,y,0),(name,x,y,7.677 if i<3 else 4.36)])
room_studio(scene,source,studio,c,"portage",pos,camera=(14,-73,52),focus=(0,-2,8.982),lens=46,
            depth=61,back=22,references={"shopfloor":["Dresser","Bin"]})
