"""The working side of four northern stations. Exact bench runs in pixels."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northern station equipment")
c=HousePaint()


def clasp(b,x,y,z):
    b.front((x,y,z),(2.046,.381,2.076),.39,c.gold[4],2)
    b.front((x,y-.216,z+.031),(1.41,.154,1.262),.237,c.walnut[2],2)
    b.bore((x,y-.303,z+.857),(x,y-.374,z-.354),.163,c.gold[5],6)


def satchel(b,x,y,z,ink,badge=False):
    b.eased((x,y,z+5.39),(13.286,9.818,10.693),2.341,ink[2])
    b.eased((x,y,z+8.867),(13.652,10.239,4.839),1.958,ink[4])
    b.front((x,y-5.017,z+3.673),(10.649,2.222,5.416),1.069,ink[3])
    b.bend([(x-3.361,y,z+11.151),(x-3.247,y,z+12.651),(x-2.679,y,z+13.451),
            (x+2.679,y,z+13.451),(x+3.247,y,z+12.651),(x+3.361,y,z+11.151)],.462,c.ash[2])
    b.bore((x-2.334,y,z+13.421),(x+2.334,y,z+13.421),.627,c.ash[4],9)
    for s in (-1,1):
        d=x+s*4.051
        b.bend([(d,y+4.702,z+8.562),(d,y+4.481,z+10.744),(d,y+3.382,z+11.334),
                (d,y-3.792,z+11.334),(d,y-5.197,z+10.598),(d,y-5.398,z+7.782),
                (d,y-6.252,z+5.568),(d,y-6.251,z+2.32)],.493,c.walnut[3],6)
        clasp(b,d,y-5.839,z+6.993)
    b.front((x,y-6.249,z+3.815),(4.523,.414,3.577),.593,c.ivory[4],2)
    if badge:
        b.box(x,y-6.504,z+3.815,2.972,.177,.862,c.juniper[3])
        b.box(x,y-6.518,z+3.815,.877,.191,2.832,c.juniper[3])
    else:
        for i in range(3):
            b.bore((x,y-6.478,z+4.841-i*.737),(x,y-6.66,z+4.841-i*.737),
                   .501+.201*i,c.juniper[3],3)


def roll(b,x,y,z,r,length,ink):
    p=Vector((x,y,z+r))
    b.bore(p-Y*(length*.5),p+Y*(length*.5),r,ink[4],16)
    b.bend([p-Y*(length*.5+.024)+Vector((cos(t*.328),0,sin(t*.328)))*r*(.032+.0228*t)
            for t in range(42)],.189,ink[2],6)
    for side in (-1,1):
        a=p+Y*(side*length*.263)
        b.bore(a-Y*.678,a+Y*.678,r+.156,c.walnut[3],16)
        b.eased(a+Z*(r+.249),(2.221,1.925,.365),.242,c.gold[4])
        b.box(a.x,a.y,a.z+r+.466,1.513,.831,.112,c.walnut[2])


def packbench():
    b=Joinery("TrailStores",c)
    satchel(b,-24.062,.765,0,c.juniper)
    for x in (-12.161,12.161):
        for side in (-1,1):
            b.bore((x,5.728*side,.451),(x,3.615*side,6.618),.957,c.ash[3],8,1.042)
            b.bore((x,5.879*side,0),(x,5.621*side,.882),1.013,c.iron[2],8)
        b.box(x,0,4.862,2.683,12.227,2.127,c.walnut[3])
    b.box(0,0,3.364,25.937,1.629,1.976,c.ash[4])
    for j in (-1,0,1):
        b.eased((0,j*4.683,6.66),(30.825,4.511,1.659),.614,c.oak[4 if j else 3])
        for x in (-12.149,12.149):
            b.bore((x,j*4.683,7.451),(x,j*4.683,7.561),.331,c.walnut[3],7)
    for j in range(2):
        b.cushion((-6.631,.03,8.347+j*1.256),13.889,9.71,1.993,c.ash[3] if j else c.red[3],c.gold[5],
                  Matrix.Rotation(-.115+j*.188,3,"Z"))
    # Wide ranger hat on a folded overshirt, gloves beside it.
    b.lathe((-6.762,-.008,10.314),[(0,4.944,c.walnut[3]),(.381,5.47,c.oak[3]),
            (.687,5.546,c.oak[4]),(.826,4.816,c.oak[5]),(.83,3.712,c.oak[4]),
            (1.694,3.58,c.juniper[2]),(2.037,3.494,c.juniper[4]),(3.221,3.418,c.oak[4]),
            (4.035,3.033,c.oak[5]),(4.256,2.534,c.oak[4]),(3.791,1.686,c.oak[3])],18)
    b.bore((-6.761,-3.589,11.772),(-6.761,-3.818,11.772),.836,c.gold[5],6)
    for i in (-1,1):
        x=6.467+i*2.638
        b.eased((x,-.497,8.067),(4.042,5.156,1.187),.94,c.ash[4])
        b.eased((x,-2.621,8.112),(4.243,1.817,1.277),.47,c.ash[2])
        for j in range(4):
            r=Vector((x+j*.912-1.397,1.336,8.251))
            b.bore(r,r+Vector(((j-1.5)*.212,3.152-.297*abs(1-j),0)),.426,c.ash[4],7)
        b.bore((x+i,-.49,8.153),(x+3*i,1.736,8.162),.592,c.ash[4],8)
    roll(b,24.04,0,.034,5.473,13.26,c.red)
    b.finish()


def aid_station():
    b=Joinery("Infirmary",c)
    g=c.iron
    for y in (-6.591,6.591):
        b.bore((-31.344,y,6.127),(-.776,y,6.127),.588,g[4],9)
        for x in (-26.338,-5.917):
            for side in (-1,1):
                b.bore((x-2.534*side,y,.432),(x+2.778*side,y,5.988),.489,g[4],8)
                b.bore((x-2.892*side,y,.484),(x-2.176*side,y,.484),.498,g[1],9)
            b.bore((x,y,3.431),(x,y*1.112,3.431),.679,c.gold[4])
    b.eased((-16.029,0,6.418),(29.211,12.916,1.131),.843,c.juniper[2])
    b.eased((-16.029,0,7.617),(29.343,12.722,1.921),1.016,c.ivory[5])
    b.cushion((-25.947,0,9.577),8.021,12.631,2.922,c.wool[6],c.juniper[4])
    b.eased((-11.84,0,8.639),(20.181,13.311,1.477),.963,c.teal[4])
    for x in (-20.521,-18.673,-4.736):
        b.eased((x,0,8.672),(.768,13.482,1.649),.302,c.ivory[5],n=2)
    b.eased((-19.976,0,9.635),(2.644,13.441,.637),.574,c.teal[6])
    b.eased((-11.828,0,9.488),(6.431,6.431,.336),.786,c.ivory[6])
    b.box(-11.819,0,9.712,4.426,1.514,.173,c.juniper[3])
    b.box(-11.819,0,9.712,1.582,4.372,.177,c.juniper[3])
    # Compact two-drawer supply cupboard. Pouch and labelled field kit
    # sit beside a tray of clean dressings and a coiled listening tube.
    b.eased((15.958,.346,3.576),(29.915,12.377,7.091),.832,c.juniper[2])
    b.eased((15.958,.346,7.234),(31.045,14.289,1.059),.489,c.ivory[4])
    for x in (8.788,23.096):
        b.drawer(x,-5.958,3.918,13.781,5.827,c.juniper,2)
    satchel(b,8.806,.751,7.774,c.plum,True)
    b.eased((23.02,.118,8.254),(12.879,12.793,.954),.805,c.sky[4])
    b.eased((23.02,.118,8.776),(11.78,11.895,.316),.472,c.ivory[6])
    for i in range(3):
        x=19.653+3.428*i
        b.lathe((x,3.54,8.911),[(0,1.386,g[4]),(2.227,1.472,c.teal[4]),
                (3.289,1.471,c.ivory[4]),(3.996,1.423,c.teal[5]),(4.682,.94,c.sky[3]),
                (5.484,1.048,(c.red,c.sun,c.juniper)[i][4])],11)
    b.bend([(23.2+3.865*cos(t*.232),-2.097+2.476*sin(t*.232),9.27+.014*t)
            for t in range(25)],.311,c.juniper[2])
    b.bend([(25.658,-3.931,9.556),(24.432,-3.748,9.983),(23.613,-2.836,10.116)],.247,g[6])
    b.bend([(26.831,-2.996,9.667),(26.323,-3.236,9.722),(25.658,-3.931,9.773)],.25,g[4])
    b.lathe((23.457,-2.775,8.97),[(0,1.334,g[2]),(.564,1.389,g[5]),(1.223,.562,g[4])],10)
    b.finish()


def cabinet(b,wood):
    b.eased((0,0,.521),(30.177,29.977,1.042),.686,c.walnut[2])
    b.eased((0,0,3.681),(30.676,29.019,5.659),.616,wood[2])
    for x in (-7.299,7.299):
        b.drawer(x,-14.022,3.737,14.437,4.752,wood,2)
    b.eased((0,0,6.934),(31.642,31.363,1.131),.584,c.ash[3])
    b.eased((0,0,7.591),(31.392,31.026,.272),.494,c.oak[4])


def dial(b,x,y,z,r,a,ink):
    g=c.iron
    b.lathe((x,y,z),[(0,r,g[1]),(.627,r,ink[3]),(.977,r*.957,ink[5]),
                     (1.099,r*.83,g[2]),(.842,r*.798,c.paper[5])],21,-Y)
    for j in range(12):
        v=X*cos(j*pi/6)+Z*sin(j*pi/6)
        p=Vector((x,y-1.011,z))
        b.bore(p+v*r*.583,p+v*r*.721,.107,g[2],5)
    p=Vector((x,y-1.16,z))
    b.bore(p,p+(X*cos(a)+Z*sin(a))*r*.684,.163,c.red[4],6,.084)
    b.bore(p,p+(X*cos(a+2.177)+Z*sin(a+2.177))*r*.431,.222,g[2],6,.122)
    b.bore(p+Y*.363,p-Y*.145,.347,c.gold[5],9)


def logbook(b,x,y,z,harbor=False):
    # Two curved page blocks with ruled columns follow the valley of
    # the binding. Date tabs stand proud of the right hand fore-edge.
    b.eased((x,y,z+.451),(15.844,10.779,.917),.502,c.juniper[2])
    for sign in (-1,1):
        b.eased((x+sign*3.8,y,z+1.152),(7.291,10.19,.711),.346,c.paper[3])
        def pt(u,v):
            return Vector((x+u*sign*7.463,y+v,z+1.551+.692*sin(pi*u*.938)))
        rows=[b.verts([pt(i/10,-5.125),pt(i/10,5.125)]) for i in range(11)]
        for i in range(10):
            a,d=rows[i],rows[i+1]
            f=(a[0],d[0],d[1],a[1])
            b.face(f if sign==1 else f[::-1],c.paper[5])
        if harbor and sign==1:
            for i in range(8):
                b.bend([pt(.491,0)+Z*.112,
                        pt(.491+.343*cos(i*pi/4),3.077*sin(i*pi/4))+Z*.172],
                       .156,c.teal[4] if i%2 else c.plum[3],5)
            b.bore(pt(.491,0),pt(.491,0)+Z*.283,.545,c.gold[4],9)
            continue
        for j in range(6):
            v=3.39-1.28*j
            stop=9 if j%3 else 7
            b.bend([pt(i/10,v)+Z*.063 for i in range(1,stop+1)],.078,c.teal[3] if j else c.plum[3],4)
    for i in range(3):
        b.box(x+7.682,y+3.11-i*1.997,z+1.094,1.22,1.411,.372,(c.red,c.teal,c.sun)[i][4])
    v=Vector((x-4.378,y-4.063,z+2.48))
    d=ray(1.328 if harbor else .374)
    b.bore(v,v+d*8.161,.269,c.walnut[3],6)
    b.bore(v+d*8.161,v+d*9.326,.284,c.gold[4],6,.061)


def weather():
    b=Joinery("Weather",c)
    cabinet(b,c.teal)
    g=c.iron
    b.eased((0,7.333,8.361),(28.811,13.261,1.273),.771,c.teal[1])
    b.front((0,8.651,14.83),(27.969,9.271,12.864),1.455,c.teal[3])
    b.front((0,3.573,14.739),(27.654,1.747,12.415),1.364,c.sky[1])
    b.front((-6.791,2.371,14.965),(11.717,1.344,9.954),1.064,c.iron[3])
    b.front((-6.791,1.522,14.965),(10.411,.664,8.603),1.287,c.juniper[1])
    for j in range(5):
        b.box(-6.766,1.134,12.323+j*1.326,9.387,.087,.088,c.juniper[4])
    for j in range(2):
        b.bend([(-11.238+i*.446,1.062,14.897-1.184*j+1.481*sin(i*.384+j*.816))
                for i in range(21)],.117,c.cool if not j else c.sun[5],6)
    for j in range(2):
        dial(b,3.133+j*6.612,2.711,16.258,3.051,.991+j*1.473,c.gold)
    for j in range(5):
        x=1.268+j*2.277
        b.bore((x,2.782,11.274),(x,2.333,11.274),.664,g[3])
        b.bore((x,2.329,11.274),(x,2.186,11.274),.517,c.lit if j<3 else c.red[3])
    b.bend([(-10.611,9.376,20.391),(-10.611,9.376,21.792),
            (-13.833,10.377,29.87)],.233,g[5])
    b.bore((-13.672,10.376,29.429),(-13.955,10.416,30.215),.417,c.plum[4])
    # Ship's clock in a timber cradle, port log open to today's page.
    b.eased((8.221,-6.697,8.458),(12.033,8.716,1.442),.946,c.walnut[4])
    b.lathe((8.224,-3.988,13.68),[(0,4.826,c.walnut[2]),(3.291,5.221,c.ash[4]),
            (5.095,5.136,c.walnut[4]),(5.668,4.914,c.gold[4])],22,-Y)
    dial(b,8.218,-9.581,13.696,4.616,2.588,c.gold)
    logbook(b,-7.071,-7.163,7.73,True)
    b.finish()


def archive():
    b=Joinery("Archive",c)
    cabinet(b,c.ash)
    b.eased((0,9.161,8.187),(29.246,11.622,.923),.496,c.walnut[3])
    b.eased((0,14.03,14.39),(28.981,1.349,12.941),.667,c.ash[3])
    for x in (-13.989,1.967,13.989):
        b.eased((x,9.161,14.377),(1.172,11.428,13.29),.428,c.ash[4])
    for i in range(6):
        b.book((-12.161+2.431*i,8.727,8.651),(2.171,8.702,10.812-(i*7)%4),
               (c.plum,c.juniper,c.ash,c.sky,c.iris,c.red)[i])
    for i in range(4):
        b.folio((7.898,8.877,8.647+i*1.422),8.72,9.744,1.395,(c.sky,c.red,c.ash,c.teal)[i],.03*i)
    # Survey tubes with brass ferrules set in the cubby.
    for i in range(2):
        for j in range(2-i):
            p=Vector((6.197+j*3.341+i*1.617,11.874,16.063+i*2.891))
            b.lathe(p,[(0,1.673,c.ash[4]),(.639,1.63,c.gold[4]),(6.964,1.627,c.paper[4]),
                    (7.673,1.71,c.gold[4]),(7.937,1.731,c.gold[5]),(7.939,1.233,c.ash[2]),
                    (7.706,1.131,c.walnut[2])],12,-Y)
    logbook(b,1.196,-6.691,7.731)
    b.folio((-10.477,-5.663,7.736),7.673,11.743,1.583,c.red,.123)
    b.folio((-10.714,-5.527,9.324),7.244,10.744,1.911,c.teal,-.087)
    jars(b,12.256,-2.794,7.729,4.441,2.377,c.juniper)
    # Brass rubber stamp, felt pad and block of carbon paper.
    b.eased((12.244,-9.788,8.292),(5.226,6.686,1.126),.452,c.iron[1])
    b.eased((12.244,-9.788,8.92),(4.697,6.004,.347),.248,c.plum[2])
    b.eased((12.222,-9.122,9.538),(4.339,3.315,.889),.231,c.oak[4])
    b.lathe((12.222,-9.122,9.947),[(0,.812,c.gold[3]),(1.471,.677,c.walnut[3]),
            (2.539,1.499,c.walnut[4]),(3.298,1.436,c.ash[4]),(3.732,1.017,c.oak[5])],12)
    b.finish()


packbench()
aid_station()
weather()
archive()
export(MODELS/"northstar_furnishings"/"worktops.glb")
room_studio(scene,source,studio,c,"worktops",
            [("Archive",-27,0,0),("Weather",10,0,0),("Infirmary",3,-30,0),
             ("TrailStores",-7,-51,0)],camera=(22,-158,125),focus=(-4,-19,8.8),
            lens=57,depth=103,wall=63,back=18,width=1336,height=1090)
