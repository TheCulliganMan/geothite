"""The tool shed, machine shop and farm stores."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Tool shed and carriage works")
c=HousePaint()


def woodblock(b):
    b.eased((0,0,.578),(11.779,7.774,1.143),.549,c.walnut[3])
    b.eased((0,0,1.174),(11.387,7.213,.268),.131,c.oak[5])
    for j in range(3):
        b.box(-3.757+3.757*j,0,1.298,3.706,6.911,.097,c.ash[3+j%2])


def gear():
    b=Joinery("gear",c)
    b.eased((0,.219,.641),(10.836,5.836,1.282),.514,c.sky[2])
    b.eased((0,.219,1.256),(10.417,5.438,.248),.102,c.gold[4])
    z=6.058
    for s in [-1,1]:
        b.front((s*2.367,.447,2.108),(.786,3.076,1.611),.215,c.iron[3])
    for i in range(12):
        a=tau*i/12+.124
        axis=Vector((cos(a),0,sin(a)))
        u=Vector((0,0,z))+axis*4.751
        b.eased(u,(1.436,2.728,1.481),.181,c.gold[3+i%2],n=1,turn=Matrix.Rotation(-a,3,"Y"))
        if i%2==1:
            b.bore((0,0,z),axis*3.926+Z*z,.387,c.gold[4],8,.602)
            p=axis*3.638+Z*z
            b.bore(p-Y*.874,p-Y*1.439,.241,c.iron[2],7)
    for i in range(3):
        b.hoop((0,.632*i-.621,z),3.946,.641,c.gold[3+i%2],-Y,24,8)
    for s in (-1,1):
        b.hoop((0,1.121*s,z),3.898,.158,c.gold[5],Y,26,6)
    b.lathe((0,1.344,z),[(0,1.384,c.iron[3]),(.228,1.66,c.iron[4]),(2.84,1.612,c.gold[3]),
            (3.027,1.356,c.gold[5]),(3.231,1.069,c.iron[3]),(3.331,.724,c.iron[5]),
            (3.191,.613,c.iron[1])],14,-Y)
    b.finish()


def parcel():
    b=Joinery("box",c)
    b.eased((0,0,3.164),(10.732,8.933,6.314),.45,c.ash[2])
    for j in (-1,0,1):
        b.eased((0,0,3.13+j*1.921),(10.876,9.018,1.873),.211,c.oak[3+j%2])
    b.eased((0,0,6.473),(11.389,9.542,1.041),.367,c.oak[5])
    for s in (-1,1):
        for t in (-1,1):
            b.box(4.926*s,4.199*t,3.413,.919,.889,5.981,c.walnut[4])
        b.box(3.316*s,0,3.551,.687,9.684,7.094,c.teal[3])
        b.box(3.316*s,0,7.119,.371,9.684,.118,c.teal[4])
        for z in [1.144,5.637]:
            b.bore((3.316*s,-4.814,z),(3.316*s,-5.043,z),.197,c.gold[4],8)
    b.front((0,-4.522,3.364),(4.833,.211,2.953),.183,c.wool[5])
    b.front((0,-4.704,3.386),(4.343,.166,2.459),.146,c.red[3])
    for x in (-.879,.879):
        b.box(x,-4.819,3.056,.336,.114,1.087,c.paper[5])
        b.relief([(x-.58,3.504),(x,4.274),(x+.58,3.504)],-4.716,.145,c.paper[5])
    b.finish()


def mallet():
    b=Joinery("mallet",c)
    woodblock(b)
    root=Vector((2.064,.392,3.796))
    axis=Vector((.863,.419,.159)).normalized()
    across=Vector((-axis.y,axis.x,0)).normalized()
    b.lathe(root-axis*7.774,[(0,.776,c.walnut[2]),(.326,.811,c.oak[3]),(.923,.613,c.ash[4]),
        (3.971,.549,c.ash[3]),(4.115,.589,c.gold[4]),(6.773,.633,c.oak[5]),
        (7.874,.648,c.oak[4])],12,axis)
    for k in range(5):
        b.hoop(root-axis*(4.418+k*.633),.641,.082,c.walnut[2],axis,11,5)
    b.lathe(root-across*3.334,[(0,1.83,c.oak[4]),(.271,2.184,c.oak[5]),(.817,2.273,c.oak[4]),
        (1.423,2.274,c.iron[3]),(1.53,2.327,c.gold[3]),(5.063,2.324,c.walnut[4]),
        (5.212,2.296,c.gold[4]),(5.915,2.291,c.iron[3]),(6.283,2.26,c.oak[4]),
        (6.693,1.831,c.oak[5])],15,across)
    b.bore(root+Z*2.317,root+Z*2.406,.628,c.ash[2],12)
    b.bore(root+Z*2.399,root+Z*2.526,.358,c.gold[3],7)
    b.eased((-3.432,-2.188,1.834),(1.316,2.534,1.102),.167,c.ash[3])
    for s in [-1,1]:
        b.eased((2.074+s*1.623,.357,1.767),(1.313,2.258,.967),.17,c.ash[3])
    b.finish()


def spade():
    b=Joinery("spade",c)
    woodblock(b)
    for j in range(3):
        b.eased((2.951-j*.421,1.481-j*.757,1.678+j*.511),
                (4.369,2.867,.531),.222,c.leaf[2+j])
    # Blade points down and slightly toward the aisle.
    root=Vector((-1.321,-1.44,1.401))
    turn=Matrix.Rotation(-.211,3,"X")@Matrix.Rotation(.262,3,"Y")
    def pt(x,z,r=0):
        return root+turn@Vector((x,-r,z))
    b.eased((-1.309,-1.448,1.567),(2.938,1.712,.487),.166,c.gold[4])
    b.bend([(-1.712,1.976,1.311),(-1.022,1.611,3.411),pt(0,5.176,-.162)],
           .315,c.walnut[3],8)
    b.hoop(pt(0,5.144,.371),.564,.156,c.gold[4],turn@Z,14,6)
    for s in (-1,1):
        cut=[pt(0,0),pt(s*1.711,1.317),pt(s*2.118,3.174),
             pt(s*1.967,4.759),pt(s*.732,4.747),pt(0,4.249)]
        b.prism(cut[::s],turn@(-Y*.498),c.iron[4 if s==-1 else 5])
        b.bore(pt(s*1.736,4.629,.444),pt(s*.539,4.612,.43),.184,c.iron[2],7)
    b.bore(pt(0,.579,.373),pt(0,5.757,.413),.194,c.iron[3],7,.47)
    b.bore(pt(0,5.738,.41),pt(0,9.211,.41),.435,c.oak[4],10)
    b.bend([pt(x,z,.416) for x,z in [(0,8.629),(-1.291,9.426),(-1.449,10.677),
            (1.449,10.677),(1.291,9.426),(0,8.629)]],.328,c.red[3],8)
    b.bore(pt(-1.614,10.682,.416),pt(1.614,10.682,.416),.486,c.red[4],10)
    b.finish()


def grille():
    b=Joinery("grille",c)
    b.box(0,3.139,12.536,15.999,8.624,25.062,c.ash[2])
    for j in range(10):
        x=-7.945
        for i in range(4):
            w=min(7.952-x,2.407 if i==0 and j%2 else 5.436)
            if w<=.014:
                break
            b.front((x+w*.5,-1.179,j*2.428+1.292),(w-.095,.708,2.324),.236,c.ash[3+(i+j)%2],1)
            x+=w
    b.eased((0,2.672,24.941),(15.974,10.116,1.487),.312,c.ash[4])
    b.front((0,-2.235,12.644),(14.277,3.224,19.124),.682,c.iron[3])
    b.front((0,-3.676,12.644),(12.629,.971,16.828),.771,c.iron[1])
    for j in range(6):
        x=(j-2.5)*1.928
        b.front((x,-4.493,12.636),(1.024,2.077,17.241),.477,c.iron[4],n=2)
        b.front((x-.13,-5.546,12.621),(.271,.187,16.512),.086,c.iron[5],n=1)
        for z in [5.128,20.161]:
            b.bore((x,-4.372,z),(x,-5.918,z),.287,c.gold[4],7)
    for z in [3.261,22.091]:
        b.bore((-7.564,-4.104,z),(7.564,-4.104,z),.738,c.iron[3],12)
        for s in [-1,1]:
            b.bore((s*6.039,-4.107,z),(s*6.642,-4.107,z),.873,c.gold[3],10)
    b.bend([(-6.941,-4.019,3.339),(-7.002,-4.052,1.618),(-6.682,-4.021,.517),
            (-5.919,-3.945,.464),(-5.343,-2.006,.46)],.431,c.gold[3],9)
    b.knob((6.031,-4.292,3.359),1.076,c.red)
    b.finish()


def hay():
    b=Joinery("hay",c)
    for s in [-1,1]:
        for t in [-1,1]:
            b.eased((6.976*s,6.329*t,5.347),(1.718,1.816,10.71),.294,c.ash[4],n=2)
            b.box(6.984*s,6.274*t,10.665,1.47,1.492,.11,c.oak[5])
            b.bore((6.973*s,6.329*t,10.673),(6.973*s,6.329*t,10.913),.209,c.iron[2],7)
        for j in range(3):
            b.eased((0,6.166*s,j*2.635+1.487),(14.732,1.004,2.292),.176,c.oak[4-j%2],n=2)
            b.eased((6.696*s,0,j*2.635+1.487),(.979,11.497,2.292),.161,c.ash[3+j%2],n=2)
    b.eased((0,0,6.167),(12.989,11.481,7.845),1.566,c.sun[4])
    for i in range(27):
        y=(i-13)*.386
        h=10.052+.146*sin(i*2.481)
        pts=[(-5.82,y,h-.462),(-3.973,y+.091,h+.068),(-.963,y-.108,h+.264),
             (1.611,y-.142,h+.222),(4.621,y-.045,h+.065),(5.992,y+.137,h-.357)]
        b.bend(pts,.211,c.sun[4+i%3],5)
    for j in range(76):
        x=5.67*sin(j*3.713)
        y=5.216*cos(j*2.295)
        p=Vector((x,y,9.813+.174*sin(j*2.715)))
        v=Vector((1.136*sin(j*4.261),1.171*cos(j*3.136),.786+.529*cos(j*5.711)))
        b.bore(p,p+v,.144,c.sun[5+j%2],5,.071)
        if j%3==0:
            bead(b,p+v*.372,v*.728,.319,[c.sun[4+j%2],c.sun[6]],5)
    for s in [-1,1]:
        b.bend([(s*3.517,6.892,.714),(s*3.517,6.924,8.44),(s*3.517,4.868,10.539),
                (s*3.517,0,10.869),(s*3.517,-4.874,10.539),(s*3.517,-6.923,8.424),
                (s*3.517,-6.914,.621)],.238,c.juniper[2],7)
    b.finish()


def bench():
    b=Joinery("toolsTable",c)
    for s in [-1,1]:
        for t in [-1,1]:
            b.eased((5.99*s,5.276*t,4.692),(1.988,2.276,9.389),.167,c.ash[4])
            b.box(s*6.008,t*5.253,1.36,2.209,2.478,.626,c.iron[3])
        b.box(5.918*s,0,6.711,1.612,11.887,2.941,c.walnut[4])
        b.box(0,5.047*s,7.699,12.01,1.331,1.397,c.walnut[3])
    b.eased((0,0,2.886),(13.127,11.623,1.011),.261,c.ash[3])
    for j in range(3):
        b.eased(((j-1)*3.316,-.611,4.598),(3.124,8.846,2.493),.382,c.teal[2+j%2])
        b.box((j-1)*3.316,-5.026,4.641,1.919,.202,.973,c.ivory[4])
    for j in range(4):
        b.eased((0,(j-1.5)*3.818,9.396),(15.943,3.787,1.834),.237,c.oak[3+j%2])
    # Jaws and the lead screw are offset from the timber face.
    b.eased((3.94,-3.419,10.779),(5.869,6.721,.922),.312,c.iron[3])
    for y in (-5.438,-1.203):
        b.front((3.923,y,12.967),(4.334,1.57,4.118),.538,c.teal[2])
        b.eased((3.923,y,14.671),(5.173,2.196,1.337),.271,c.teal[4])
        b.eased((3.923,y,15.438),(5.318,2.384,.337),.176,c.iron[5],n=2)
    b.bore((3.931,-6.781,12.386),(3.931,.317,12.386),.719,c.iron[4],12)
    b.bore((3.914,-6.746,12.386),(3.914,-7.135,12.386),1.119,c.gold[4],8)
    b.bore((3.062,-7.296,10.024),(5.713,-7.296,16.646),.191,c.iron[5],9)
    for x,z in [(3.089,10.052),(5.717,16.646)]:
        b.bore((x,-6.942,z),(x,-7.667,z),.418,c.red[3],9)
    for i in range(5):
        x=-5.642+i*1.281
        b.bore((x,3.671,10.311),(x,4.482,10.311),.268,c.iron[3],7)
        b.bore((x,3.911,10.309),(x,3.911,12.113+i*.566),.156,c.iron[5],6)
        b.bore((x,3.911,12.014+i*.566),(x,3.911,12.721+i*.566),.386,c.gold[4],7)
    b.box(-3.797,-3.674,10.462,5.371,1.276,.291,c.iron[3])
    b.box(-5.947,-.733,10.482,1.061,6.621,.324,c.iron[5])
    for j in range(8):
        b.box(-5.914,-3.394+j*.664,10.687,.529-.216*(j%2),.088,.087,c.iron[1])
    b.finish()


gear()
parcel()
mallet()
spade()
grille()
hay()
bench()
export(MODELS/"northstar_furnishings"/"benchtools.glb")
items=[("grille",-24,6,0),("toolsTable",8,6,0),("hay",24,6,0),("bricks",-8,6,0)]
for i,label in enumerate(["spade","gear","mallet","box"]):
    x=(i-1.5)*16
    items.extend([("sideboard",x,-11,0),(label,x,-11,10.024)])
room_studio(scene,source,studio,c,"benchtools",items,camera=(12,-101,84),focus=(0,-2,12.1),
            lens=52,wall=44,depth=52,back=16,width=1500,height=895,
            references={"cabinetry":["sideboard"],"kiln":["bricks"]})
