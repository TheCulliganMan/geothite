"""The clerk's brass, correspondence, terminal and station ledger."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Post six before the last crossing")
c=HousePaint()



def log():
    b=Joinery("log",c)
    b.eased((0,0,.213),(11.819,8.831,.426),.304,c.juniper[2])
    b.bore((0,-4.405,.496),(0,4.398,.496),.492,c.juniper[4],12)
    for s in (-1,1):
        for layer in range(3):
            h=.421+layer*.363
            margin=5.656-layer*.135
            curve=[(.083,h+.433),(.577,h+.806),(1.332,h+.952),(2.686,h+.939),
                   (4.247,h+.826),(margin,h+.562)]
            path=[(s*x,z) for x,z in curve]+[(s*margin,h+.038),(s*.113,h-.021)]
            b.relief(path,4.211-layer*.037,8.382-layer*.058,c.paper[layer+2])
        for i in range(9):
            y=3.295-.748*i
            col=c.red[3] if i==0 else c.sky[3 if i%3 else 4]
            line=curve[1:-1 if (i+int(s))%4 else -2]
            b.bend([(s*x,y,z+.01) for x,z in line],.089 if i==0 else .043,col,5)
            b.box(s*4.781,y,h+.738,.435,.123,.067,col)
    for x,z in [(.057,1.592),(.048,1.827)]:
        b.box(x,-2.944,z,.274,2.767,.079,c.walnut[3])
    b.bend([(.215,1.953,1.71),(.399,-2.859,1.837),(.632,-4.051,2.003),
            (.715,-4.452,1.851),(.762,-4.769,.612)],.179,c.red[4],6)
    b.box(.762,-4.821,.648,.685,.233,.396,c.gold[4])
    b.finish()


def stamped(b,x,y,z,r):
    for s in (-1,1):
        b.box(x+s*.319*r,y-1.059*r,z+.045,.484*r,1.541*r,.093,c.red[2],s*.193)
    b.lathe((x,y,z+.088),[(0,.912*r,c.plum[2]),(.128,r,c.plum[3]),(.243,.861*r,c.plum[4]),
                          (.244,.649*r,c.plum[2]),(.173,.566*r,c.plum[3])],12)
    for i in range(4):
        a=i*pi/2
        b.bore((x,y,z+.296),(x+.531*r*cos(a),y+.531*r*sin(a),z+.296),.173*r,c.gold[4],4,.024)


def permit():
    b=Joinery("permit",c)
    b.folio((0,0,0),8.232,10.161,.942,c.walnut)
    for p in range(3):
        b.box(0,.055,1.043+p*.168,7.848,9.682,.195,c.paper[p+3],(2-p)*-.054)
    for s in (-1,1):
        b.box(3.556*s,0,1.49,.115,8.967,.083,c.gold[3])
        b.box(0,4.372*s,1.493,7.093,.142,.086,c.gold[3])
    b.box(0,3.173,1.502,4.702,.532,.132,c.juniper[2])
    for i in range(6):
        w=[5.744,4.947,5.682,5.416,2.287,2.989][i]
        b.box(w*.5-2.865,2.093-i*.692,1.516,w,.15,.096,c.sky[3])
    b.bend([(-2.864,-3.25,1.57),(-1.968,-2.481,1.57),(-2.207,-3.367,1.57),
            (-1.246,-2.875,1.57),(-.718,-3.179,1.57),(.071,-2.901,1.57)],.078,c.teal[3])
    stamped(b,1.94,-2.713,1.537,1.164)
    b.finish()


def stamp():
    b=Joinery("stamp",c)
    b.eased((0,0,.394),(9.875,7.562,.788),.689,c.iron[2])
    b.eased((0,0,.792),(9.394,7.153,.298),.416,c.gold[3])
    b.eased((0,0,.997),(8.74,6.69,.267),.334,c.red[2])
    b.eased((0,.901,1.386),(7.323,3.822,.563),.267,c.walnut[1])
    b.eased((0,.901,1.837),(7.634,4.031,.466),.33,c.walnut[3])
    b.eased((0,.901,2.242),(7.251,3.891,.436),.354,c.walnut[5])
    b.front((0,-1.093,2.024),(4.65,.228,.63),.119,c.paper[4])
    b.box(0,-1.243,2.051,3.544,.097,.191,c.red[2])
    b.lathe((0,.901,2.45),[(0,1.67,c.gold[1]),(.19,1.689,c.gold[4]),(.342,1.39,c.gold[5]),
                           (.541,1.309,c.walnut[3]),(.82,1.383,c.walnut[5]),(1.25,.924,c.walnut[3]),
                           (1.893,.802,c.walnut[4]),(2.562,1.038,c.walnut[4]),(3.637,1.777,c.walnut[5]),
                           (4.373,1.831,c.walnut[4]),(4.971,1.491,c.walnut[5]),(5.296,.795,c.walnut[6]),
                           (5.306,.725,c.gold[3]),(5.471,.626,c.red[3])],18)
    b.finish()


def ticket():
    b=Joinery("ticket",c)
    b.eased((0,0,.359),(11.257,7.048,.718),.334,c.walnut[3])
    for i in range(5):
        a=(i-4)*.037
        z=.907+.349*i
        for sign in (-1,1):
            p=ray(a+pi/2)*2.14*sign
            b.box(p.x,p.y,z,10.432,1.365,.347,c.sun[4] if i%2==0 else c.red[4],a)
        b.box(0,0,z,10.433,2.934,.346,c.paper[i%3+3],a)
    for j in range(8):
        b.box(2.322,.688*(j-3.5),z+.186,.118,.394,.064,c.walnut[2])
    for j in range(4):
        b.box(3.719,-.886+j*.592,z+.194,1.443,.141,.069,c.ash[3])
    for j in range(7):
        b.box(-4.681+j,2.206,z+.19,.596,.511,.052,c.red[2])
    b.box(-2.79,-.524,z+.19,3.375,.186,.083,c.iron[3])
    b.box(-2.474,.487,z+.19,4.106,.416,.082,c.iron[3])
    for j in range(5):
        p=ray(tau*j/5+pi/2)
        b.bore((1,0,z+.231),Vector((1,0,z+.231))+p,.348,c.red[3],4,.014)
    b.finish()



def writing():
    b=Joinery("quill",c)
    b.eased((0,0,.331),(10.208,6.589,.662),.778,c.walnut[2])
    b.eased((0,0,.746),(9.711,6.162,.27),.63,c.gold[3])
    b.eased((0,0,.886),(9.27,5.684,.212),.55,c.walnut[4])
    b.lathe((-1.197,0,.973),[(0,2.118,c.teal[1]),(.492,2.383,c.teal[2]),(1.348,2.422,c.teal[3]),
                             (2.573,2.104,c.teal[2]),(3.217,1.407,c.teal[3]),(3.417,1.407,c.iron[1]),
                             (3.573,1.599,c.gold[2]),(3.963,1.613,c.gold[4]),(4.084,1.339,c.gold[5]),
                             (4.086,1.092,c.gold[4]),(3.84,1.016,c.teal[0])],12)
    for i in range(4):
        angle=pi*i/2
        b.bore((-1.197,-2.478,2.726),(-1.197+.922*cos(angle),-2.457,2.726+.922*sin(angle)),
               .347,c.gold[5],4,.013)
    v=Vector((.61,.17,1)).normalized()
    b.lathe((-1.536,-.094,4.423),[(0,.142,c.gold[4]),(1.491,.533,c.gold[4]),(1.922,.543,c.iron[2]),
                                (2.159,.614,c.gold[5]),(3.607,.561,c.juniper[2]),(3.782,.624,c.gold[5]),
                                (7.656,.402,c.juniper[3]),(8.303,.267,c.juniper[2]),(8.621,.093,c.gold[5])],12,v)
    b.lathe((2.772,-.727,.99),[(0,1.274,c.iron[1]),(.613,1.342,c.iron[3]),(.772,1.149,c.gold[4]),
                               (.88,.68,c.iron[2]),(1.121,.774,c.iron[3]),(1.267,.491,c.gold[3])],12)
    b.finish()


def bell():
    b=Joinery("bell",c)
    b.eased((0,0,.251),(8.488,8.482,.502),.72,c.red[2])
    b.eased((0,0,.522),(8.301,8.307,.287),.638,c.plum[4])
    g=c.gold
    b.lathe((0,0,.646),[(0,3.686,g[1]),(.231,3.754,g[5]),(.614,3.684,g[4]),(1.038,3.115,g[3]),
                        (1.708,2.688,g[4]),(2.55,2.376,g[3]),(3.858,2.187,g[4]),(4.526,1.987,g[4]),
                        (5.067,1.56,g[5]),(5.343,.881,g[4]),(5.647,1.067,g[2]),(5.891,.967,g[4]),
                        (6.249,.722,c.walnut[3]),(7.036,.511,c.walnut[4]),(8.198,.777,c.walnut[5]),
                        (8.78,.793,c.walnut[3]),(9.036,.541,g[4]),(9.309,.521,g[4])],20)
    for z,r in ((1.419,3.475),(4.163,2.24),(4.518,2.191)):
        b.hoop((0,0,z),r,.084,g[2])
    b.hoop((0,0,10.474),.762,.193,g[5],-Y)
    b.finish()


def lantern():
    b=Joinery("lanternShelf",c)
    b.lathe((0,0,0),[(0,3.082,c.juniper[1]),(.378,3.264,c.juniper[2]),(.701,3.216,c.juniper[3]),
                      (1.491,2.896,c.juniper[3]),(1.746,2.728,c.juniper[2]),(1.903,1.847,c.juniper[4]),
                      (2.334,2.462,c.iron[2]),(2.53,2.311,c.gold[4]),(3.606,2.297,c.lit),
                      (5.947,1.971,c.cream),(6.649,1.784,c.lit),(6.66,2.777,c.iron[1]),
                      (6.999,2.852,c.juniper[3]),(7.312,2.287,c.juniper[4]),(7.968,1.712,c.juniper[3]),
                      (8.616,1.687,c.juniper[2]),(8.821,2.021,c.juniper[4]),(9.091,1.797,c.juniper[3]),
                      (9.541,.781,c.juniper[4]),(9.78,.491,c.iron[2])],16)
    for s in (-1,1):
        b.bend([(s*2,0,1.363),(s*3.327,0,2.176),(s*3.347,0,6.922),
                (s*3.081,0,7.64),(s*1.131,0,8.358)],.381,c.juniper[3])
        b.bore((s*3.244,0,7.063),(s*3.244,-.646,7.063),.441,c.gold[4])
        for j in (-1,1):
            b.bend([(s*1.951,j*1.329,2.291),(s*1.271,j*2.114,3.591),
                    (s*1.703,j*1.536,6.759)],.106,c.iron[3],5)
    b.bend([(-3.279,-.407,7.039)]+[(3.681*cos(j*pi/10),-.407,8.228+2.813*sin(j*pi/10))
                                  for j in range(10,-1,-1)]+[(3.279,-.407,7.039)],.147,c.iron[3])
    b.finish()



def terminal():
    b=Joinery("keyboard",c)
    b.eased((0,2.077,.494),(8.622,6.548,.988),.638,c.ivory[2])
    b.lathe((0,2.17,.968),[(0,3.031,c.iron[4]),(.726,2.868,c.iron[3]),(1.079,2.647,c.ivory[2])],12)
    b.front((0,2.712,6.184),(9.702,5.731,8.101),.716,c.ivory[3])
    b.front((0,.216,6.254),(10.99,3.784,8.667),.736,c.ivory[4])
    b.front((0,-1.577,6.688),(9.679,.612,6.814),.771,c.ivory[2])
    b.front((0,-1.819,6.688),(9.082,.423,6.282),.807,c.iron[2])
    b.front((0,-1.969,6.688),(8.438,.327,5.742),.851,c.teal[2])
    for j,w in enumerate([3.021,5.756,4.315,6.348,2.906]):
        b.box(-3.006+w*.5,-2.16,8.532-j*.912,w,.099,.277,c.cool if j<2 else c.teal[5])
    b.box(-2.014,-2.185,4.979,2.022,.091,.283,c.cream)
    for x in (-3.382,3.382):
        for j in range(4):
            b.box(x,2.762+j*.576,10.256,2.011,.273,.097,c.ivory[1])
    b.box(-2.905,-1.754,2.651,2.173,.207,.347,c.teal[2])
    b.bore((4.093,-1.661,2.635),(4.093,-1.812,2.635),.341,c.iron[3])
    b.bore((3.246,-1.647,2.595),(3.246,-1.799,2.595),.187,c.cool)
    b.eased((0,-4.011,.347),(10.833,3.283,.694),.249,c.ivory[3])
    b.eased((0,-4.022,.693),(10.301,2.793,.127),.176,c.ivory[0])
    for j in range(3):
        for i in range(12):
            if j==0 and 3<i<9:
                continue
            wide=j==0 and i==3
            x=(i-5.5)*.823+(2.049 if wide else .086*(j%2))
            b.box(x,-4.866+j*.852,.898,4.819 if wide else .713,.723,.341,
                  c.teal[4] if i==11 else c.ivory[2 if i==0 else 5])
    b.bend([(-5.247,-3.18,.318),(-5.953,-2.104,.191),(-5.891,1.373,.194),
            (-5.347,2.206,.167),(-3.151,2.394,.389)],.129,c.iron[3])
    b.finish()


log()
permit()
stamp()
ticket()
writing()
bell()
lantern()
terminal()
export(MODELS/"northstar_furnishings"/"stationery.glb")
items=[]
for i,label in enumerate(["lanternShelf","keyboard","quill","bell","ticket","log","permit","stamp"]):
    x=(i%4-1.5)*16
    y=7.25-16*(i//4)
    items.extend([("sideboard",x,y,0),(label,x,y,10.024)])
room_studio(scene,source,studio,c,"stationery",items,camera=(12,-89,101),focus=(0,-1.417,10.56),
            lens=56,wall=44,depth=56,back=17,width=1500,height=874,
            references={"cabinetry":["sideboard"]})
