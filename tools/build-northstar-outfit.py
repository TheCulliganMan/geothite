"""Freestanding portage, tackle and day-stock displays."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("On the way to the landing")
c=HousePaint()


def kick(b,ink):
    w=c.walnut
    b.eased((0,0,.465),(27.918,24.061,.917),1.439,w[1])
    b.eased((0,0,1.024),(29.578,26.477,.487),1.264,w[4])
    b.eased((0,0,2.921),(28.928,26.476,3.564),1.453,ink[1])
    for s in (-1,1):
        b.front((s*6.859,-13.147,2.961),(13.249,.613,2.983),.545,ink[3])
        b.front((s*6.859,-13.527,2.961),(11.784,.214,2.385),.427,ink[2])
        b.front((s*6.859,-13.649,2.961),(4.611,.193,1.123),.257,c.gold[3])
        b.box(s*6.859,-13.788,2.961,3.663,.192,.466,c.gold[1])
        for y in [-7.413,.0,7.413]:
            b.box(s*14.398,y,3.129,.278,6.963,2.847,ink[2])
            b.box(s*14.547,y,3.091,.163,5.878,2.162,ink[3])
            b.box(s*14.651,y,3.101,.128,5.132,1.677,ink[2])
    b.eased((0,0,4.854),(30.055,27.754,.667),1.131,c.gold[4])
    b.eased((0,0,5.432),(30.619,28.271,.825),1.263,c.oak[4])
    for j in range(-3,4):
        b.box(0,j*3.716,5.849,29.982,.082,.016,c.oak[2])


def standard(b,ink):
    kick(b,ink)
    for s in (-1,1):
        x=s*13.641
        b.eased((x,6.49,13.475),(1.39,4.116,15.267),.441,c.walnut[4])
        b.eased((x,6.49,8.167),(1.737,4.419,4.641),.343,c.walnut[3])
        b.eased((x,6.49,10.446),(1.913,4.687,.432),.319,c.gold[4])
        for h in (9.336,19.189):
            b.bore((x,4.037,h),(x,4.463,h),.373,c.gold[5],9,.291)
        b.front((x,4.362,15.114),(.425,.225,6.048),.186,c.oak[4])
    b.box(0,8.514,9.319,26.519,.714,5.869,ink[1])
    b.bore((-14.32,6.189,20.732),(14.32,6.189,20.732),.408,c.gold[3],10)
    for s in (-1,1):
        b.bore((14.28*s,6.189,20.732),(14.979*s,6.189,20.732),.699,c.gold[4],10,.536)


def jacket(b,x):
    g=c.gold
    wax=c.sun
    b.hoop((x,6.187,20.727),.82,.136,g[4],X,14,6)
    b.bore((x,5.623,20.578),(x,5.162,19.209),.166,g[4],7)
    for s in (-1,1):
        b.bore((x,5.202,19.584),(x+4.371*s,5.202,18.11),.284,c.oak[5],8)
    b.cushion((x,5.901,17.928),7.683,4.936,4.298,wax[3],wax[5])
    b.lathe((x,5.019,18.861),[(-1.291,2.116,wax[3]),(.718,2.248,wax[4]),
            (1.056,2.059,wax[6]),(1.141,1.698,wax[5]),(.441,1.436,c.walnut[3])],16)
    b.front((x,4.69,13.345),(9.449,3.036,10.392),1.279,wax[4],4)
    b.front((x,4.613,9.248),(9.711,3.135,3.259),.665,wax[3])
    b.front((x,4.581,8.461),(9.736,3.138,.577),.276,wax[5])
    for s in (-1,1):
        def pt(u,y,h):
            return Vector((x+u*s,y,h))
        a=pt(3.385,4.667,17.066)
        d=pt(6.163,3.735,10.776)
        b.bore(a,d-(d-a).normalized()*1.83,1.829,wax[4],13,1.361)
        b.lathe(a,[(0,1.849,wax[4]),(.746,1.693,wax[4]),(1.346,1.087,wax[5]),
                    (1.455,.614,wax[5])],14,a-d)
        b.lathe(d,[(-1.925,1.443,wax[5]),(-1.221,1.389,c.wool[6]),(-.31,1.29,wax[4]),
                   (0.,1.351,wax[3]),(.381,1.31,c.juniper[2]),(.415,.987,c.juniper[4])],12,d-a)
        b.relief([(x+s*u,h) for u,h in [(.67,15.817),(.143,17.929),
                  (2.71,19.135),(3.241,18.318),(2.567,16.389),(1.765,16.906)]],
                 3.26,.541,wax[2])
        b.relief([(x+s*u,h) for u,h in [(.584,16.368),(.194,18.053),
                  (2.619,19.181),(2.98,18.535),(2.417,16.984),(1.748,17.198)]],
                 2.817,.246,wax[5])
        b.front((x+s*2.512,2.938,11.635),(3.014,.552,2.71),.582,wax[3])
        b.front((x+s*2.522,2.637,12.661),(3.337,.437,.742),.244,wax[5])
        b.bore(pt(2.511,2.67,12.554),pt(2.511,2.269,12.554),.184,g[3],8)
        b.bend([pt(1.177,2.519,17.75),pt(.968,2.344,16.614),pt(1.248,2.291,15.221)],.076,c.wool[6],6)
        b.bore(pt(1.247,2.276,15.49),pt(1.274,2.271,14.943),.108,c.juniper[3],7)
    b.box(x,2.993,12.68,.707,.389,9.675,wax[3])
    for i in range(5):
        b.bore((x,2.83,9.112+i*1.826),(x,2.516,9.112+i*1.826),.216,c.walnut[3],8,.181)


def portage():
    b=Joinery("Coatrack",c)
    standard(b,c.juniper)
    jacket(b,5.159)
    for s in (-1,1):
        b.hoop((-7.215+s*2.014,6.187,20.728),.731,.155,c.ash[3],X,10,6)
        b.bend([(-7.215+s*2.024,5.602,20.936),(-7.215+s*2.024,4.441,19.141),
                (-7.215+s*2.108,4.482,16.046)],.282,c.ash[3],7)
    # Wool cap on a stack of folded plaid.
    for j,ink in enumerate([c.iris,c.juniper,c.red]):
        z=6.583+j*1.361
        b.eased((6.94,-6.995,z),(11.219-j*.242,8.571,1.384),.771,ink[3],edge=.293)
        b.eased((6.94,-6.995,z),(11.278-j*.242,8.617,.142),.799,ink[5])
        for s in (-1,1):
            for i in range(2):
                x=6.94+s*(3.274+.427*i)
                b.box(x,-6.995,z+.692,.162,7.991,.034,c.wool[5-i])
                b.bend([(x,-10.918,z+.68),(x,-11.282,z+.39),(x,-11.282,z-.369),
                        (x,-10.918,z-.668)],.084,c.wool[5-i],5)
                b.box(6.94,-6.995+s*(2.478+.437*i),z+.702,9.817,.161,.041,c.wool[5-i])
    b.lathe((7.25,-6.773,9.939),[(0,3.325,c.red[2]),(.324,3.816,c.red[3]),
            (1.545,3.754,c.red[4]),(1.831,3.279,c.red[5]),(2.573,3.186,c.juniper[2]),
            (3.492,2.765,c.juniper[4]),(4.483,1.648,c.juniper[3]),
            (4.741,.246,c.juniper[2])],18)
    for i in range(20):
        d=ray(i*tau/20)
        o=Vector((7.25,-6.773,9.939))
        b.bore(o+d*3.782+Z*.39,o+d*3.727+Z*1.494,.101,c.red[5],5)
    b.cushion((7.294,-6.916,15.013),1.637,1.811,1.586,c.wool[6],c.wool[4])
    b.finish()


def rods():
    b=Joinery("Rods",c)
    standard(b,c.sky)
    for z in (7.49,14.485):
        b.eased((0,3.552,z),(27.678,3.094,.754),.341,c.oak[4])
        for i in range(4):
            x=(i-1.5)*6.61
            b.hoop((x,2.041,z+.247),.794,.158,c.gold[4],Z,12,5)
    for i,dye in enumerate([c.juniper,c.plum,c.sky,c.sun]):
        x=(i-1.5)*6.61
        b.lathe((x,2.045,5.85),[(0,.707,c.iron[1]),(.34,.851,dye[2]),(.754,.648,dye[4]),
                (2.381,.657,c.oak[5]),(2.694,.691,c.gold[3]),(4.198,.516,c.iron[3]),
                (4.547,.721,dye[3]),(7.859,.579,c.oak[5]),(8.014,.598,c.gold[3]),
                (9.938,.404,dye[3]),(14.033,.247,dye[4]),(18.711,.137,dye[3]),
                (19.114,.181,c.gold[5])],12)
        for j,z in enumerate([12.592,13.019,13.436]):
            b.hoop((x,2.043,z),.618,.051,c.ash[4],Z,10,4)
        for z,j in [(16.017,.607),(19.981,.449),(23.849,.262)]:
            b.hoop((x,1.392,z),j,.105,c.iron[5],X,10,5)
        b.bore((x,1.409,9.621),(x,1.392,24.153),.034,c.wool[4],5)
        b.bore((x,2.03,9.482),(x,.121,9.482),.383,c.iron[3],7)
        b.lathe((x,.533,9.487),[(0,1.477,c.iron[2]),(.293,1.816,dye[2]),(.732,1.903,dye[4]),
                (.858,1.642,c.gold[4]),(1.474,1.59,c.wool[4]),(1.605,1.835,c.gold[5]),
                (1.823,1.803,c.iron[1]),(1.929,1.593,c.iron[3]),(2.046,1.297,dye[4]),
                (2.131,.58,dye[5]),(2.359,.506,c.gold[4])],14,-Y)
        for j in range(6):
            b.bore((x+.898*cos(tau*j/6),-1.377,9.491+.895*sin(tau*j/6)),
                   (x+.898*cos(tau*j/6),-1.632,9.491+.895*sin(tau*j/6)),.176,c.iron[2],7)
        b.bore((x,-1.958,9.49),(x+1.445,-2.287,10.769),.13,c.gold[4],7)
        b.bore((x+1.446,-2.247,10.769),(x+1.446,-2.943,10.769),.257,c.walnut[3],8)
    b.finish()


def display(name,dye):
    b=Joinery(name,c)
    kick(b,dye)
    w=c.walnut
    b.eased((0,.082,6.122),(26.979,23.074,.528),1.395,w[3])
    b.eased((0,.083,6.809),(25.67,21.571,1.448),1.264,dye[2])
    b.eased((0,.083,7.644),(27.467,22.964,.737),1.244,c.gold[3])
    b.eased((0,.083,8.336),(29.263,24.547,1.219),1.831,w[4])
    b.eased((0,.083,9.044),(28.916,24.149,.571),1.64,c.oak[5])
    b.eased((0,.083,9.38),(26.991,21.924,.394),1.38,dye[2])
    for x in (-7.011,7.011):
        for y in (-9.412,9.543):
            b.eased((x,y,9.753),(7.211,2.284,.304),.323,c.gold[4],n=2)
            b.eased((x,y,9.936),(6.773,1.971,.152),.216,c.paper[5],n=2)
            b.box(x-2.24,y,10.036,1.201,1.187,.064,dye[4])
            for j in (-1,1):
                b.box(x+.864,y+.293*j,10.036,3.53,.213,.064,c.walnut[3])
    b.finish()


portage()
rods()
display("Display",c.juniper)
display("Produce",c.red)
export(MODELS/"northstar_furnishings"/"outfit.glb")
room_studio(scene,source,studio,c,"outfit",[
    ("Coatrack",-35,0,0),("storePack",-42.215,4.427,8.839,0,.839),
    ("boots",-41.243,-7.91,5.859,0,.835),
    ("Display",0,0,0),("storePack",-6.734,.084,9.607,-.163,.91),
    ("storeLantern",6.728,.084,9.607,.163,.844),
    ("Rods",35,0,0),("float",28.71,-8.085,5.854,.036,.921),("bait",41.873,-8.141,5.863,-.093,.716)],
    camera=(14,-134,71),focus=(0,0,10.6),lens=47,depth=56,back=18,wall=28,
    width=1572,height=841,references={"drygoods":["storePack","storeLantern"],
                                    "outfitter":["boots","float","bait"]})
