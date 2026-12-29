"""Pharmacy case, apothecary bottles and tinted vitamin jars for service rooms."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Dispensary • Powder and glass")
c=HousePaint()


def aid():
    b=Joinery("firstAid",c)
    b.front((0,0,4.244),(11.744,5.641,8.488),1.366,c.teal[3])
    b.front((0,-2.379,4.177),(11.138,1.471,7.916),1.147,c.teal[4])
    b.front((0,-3.14,4.108),(10.747,.329,7.486),1.084,c.ivory[6])
    b.front((0,-3.329,4.108),(9.948,.124,6.983),.932,c.teal[3])
    b.bend([(-2.777,0,8.105),(-2.647,0,10.256),(-2.167,0,10.661),
            (2.167,0,10.661),(2.647,0,10.256),(2.777,0,8.105)],.412,c.iron[2])
    for s in [-1,1]:
        b.eased((s*4.241,-.632,8.373),(1.41,2.566,.827),.296,c.gold[4])
        b.box(s*4.241,-1.746,8.674,.794,.527,.832,c.iron[4])
        b.front((s*5.599,.159,4.233),(1.044,6.044,2.926),.341,c.iron[4])
    b.front((0,-3.422,4.036),(1.831,.233,5.316),.271,c.ivory[6])
    b.front((0,-3.451,4.036),(5.343,.264,1.825),.271,c.ivory[6])
    b.finish()


def tinctures():
    b=Joinery("vials",c)
    for i,ink in enumerate([c.teal,c.plum]):
        x,y,h=(i-.5)*5.778,i-.5,.932+.127*i
        b.lathe((x,y,0),[(z*h,r,j) for z,r,j in
                [(0,2.09,ink[1]),(.577,2.589,ink[2]),(1.009,2.65,ink[3]),
                 (3.761,2.616,ink[4]),(5.15,2.246,ink[4]),(5.806,1.307,ink[5]),
                 (7.394,1.195,ink[4]),(7.852,1.471,c.gold[4]),(8.341,1.26,c.ivory[6]),
                 (8.443,1.518,c.iron[2]),(9.074,1.441,c.gold[5]),(9.371,1.03,c.iron[1]),
                 (10.757,.971,c.iron[2]),(11.217,.57,c.iron[3])]],20)
        b.front((x,y-2.441,2.879*h),(3.066,.394,3.299),.592,c.wool[5])
        b.front((x,y-2.711,3.541*h),(2.561,.211,1.042),.383,ink[3])
        for j in range(2):
            b.box(x-.167*j,y-2.663,(2.631-.558*j)*h,2.227-.342*j,.187,.214,c.iron[3])
        b.bend([(x+1.437,y-2.283,5.144*h),(x+1.045,y-1.716,5.531*h),
                (x+.512,y-1.12,6.226*h)],.184,ink[6])
    b.finish()


def remedies():
    b=Joinery("medicine",c)
    for i in range(3):
        ink=[c.juniper,c.teal,c.iris][i]
        x=(i-1)*4.311
        b.eased((x,0,3.619),(4.171,5.332,7.238),.461,c.ivory[5])
        b.eased((x,0,1.112),(4.222,5.426,1.879),.415,ink[4])
        b.eased((x,0,6.973),(4.219,5.437,1.261),.451,ink[3])
        b.eased((x,0,7.692),(3.776,4.925,.268),.417,c.gold[5])
        b.front((x,-2.713,4.727),(2.886,.302,2.313),.514,ink[3])
        b.box(x,-2.904,4.757,1.679,.131,.522,c.ivory[6])
        b.box(x,-2.926,4.757,.522,.151,1.679,c.ivory[6])
        for j in range(2):
            b.box(x-.14*j,-2.713,3.026-.481*j,2.866-.311*j,.149,.252,c.iron[4])
    b.finish()


def vitamins():
    b=Joinery("Vitamins",c)
    for i,(x,y,h) in enumerate([(-3.741,1.012,7.747),(3.68,.871,8.514),(.02,-2.651,5.772)]):
        ink=[c.sun,c.teal,c.plum][i]
        jars(b,x,y,0,h,2.389,ink)
        b.lathe((x,y,h*.939),[(0,2.111,c.ivory[4]),(.724,2.106,c.ivory[6]),(.914,1.937,c.ivory[5])],16)
        for j in range(16):
            a=j*pi/8
            b.box(x+2.106*cos(a),y+2.106*sin(a),h*.942+.339,.156,.226,.615,c.ivory[3],a)
    b.finish()


def powder():
    b=Joinery("Mortar",c)
    j=c.ivory
    b.lathe((0,0,0),[(0,2.971,j[2]),(.721,3.375,j[3]),(1.111,2.863,j[4]),(2.137,3.236,j[4]),
                      (3.412,4.411,j[4]),(4.876,5.263,j[5]),(5.312,5.555,c.teal[4]),
                      (5.788,5.449,j[6]),(6.041,5.101,j[5]),(6.075,4.589,j[6]),
                      (5.736,4.411,j[4]),(4.059,3.771,j[3]),(2.742,1.314,j[4])],20)
    b.bend([(-3.755,-2.419,5.489),(-3.991,-3.957,5.492),(-2.411,-3.753,5.489)],.357,j[4])
    b.hoop((0,0,4.331),4.962,.137,c.teal[4],Z,20)
    p=Vector((-.836,.534,4.422))
    u=Vector((.755,.25,.811)).normalized()
    b.lathe(p,[(-1.431,1.103,j[2]),(-.289,1.567,j[4]),(.842,1.421,j[5]),
               (3.38,.841,j[6]),(6.111,.945,c.teal[3]),(7.482,1.166,c.teal[4]),
               (7.961,1.193,c.gold[5]),(8.612,.756,j[5])],14,u)
    for i in range(10):
        t=i*2.399
        bead(b,Vector((.169,.132,3.824)),ray(t)*(3.174+.237*(i%3))+Z*(.587+.261*(i%4)),
             .799,[c.leaf[2+i%2],c.leaf[4+i%2]],6)
    b.finish()


aid()
tinctures()
remedies()
vitamins()
powder()
export(MODELS/"northstar_furnishings"/"chemist.glb")
pos=[]
for i,name in enumerate(["firstAid","vials","Mortar","Vitamins","medicine"]):
    x=(i-2)*16
    pos.extend([("Commode",x,0,0),(name,x,0,7.677)])
room_studio(scene,source,studio,c,"chemist",pos,camera=(16,-92,55),focus=(0,0,9.017),lens=43,
            depth=61,back=21,references={"shopfloor":["Commode"]})
