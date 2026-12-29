"""Framed charts, a geared alarm and the desk lamps and receivers."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, panel, room_studio
from northstar_rail import clock_face, enamel


scene,source,studio=begin("First light at the writing desk")
c=HousePaint()
enamel(c)




def charts():
    for label in ("calendar","chart"):
        b=Joinery(label,c)
        panel(b,c.walnut,c.oak)
        b.front((0,.66,20.976),(11.841,1.339,13.448),.341,c.walnut[2])
        b.front((0,-.019,20.976),(11.658,.287,13.192),.31,c.oak[4])
        b.front((0,-.239,20.976),(10.811,.327,12.469),.231,c.paper[4])
        if label=="chart":
            for i in range(3):
                b.box(-2.682,-.437,26.265-.437*i,3.994-.572*i,.123,.201,c.ash[2])
            for j in range(4):
                b.box(-3+j*2,-.414,20.822,.052,.053,11.411,c.paper[2])
                b.box(0,-.408,17+j*2.4,20*.514,.041,.076,c.paper[2])
            b.bend([(-3.347,-.48,15.241),(-2.765,-.48,16.843),(-1.38,-.48,17.76),
                    (-1.381,-.48,19.846),(-.15,-.48,20.588),(-.43,-.48,22.451),
                    (1.722,-.48,24.072),(1.919,-.48,26.849)],.236,c.teal[4],7)
            for x,z,r in [(-1.849,22.564,1.217),(3.376,25.748,1.189),(1.721,17.072,.833)]:
                b.front((x,-.496,z),(2.457*r,.226,1.084*r),.434*r,c.leaf[3])
                b.front((x-.716*r,-.657,z+.441*r),(1.479*r,.242,1.117*r),.429*r,c.leaf[4])
            for x,z in [(-2.767,16.862),(-1.379,19.866),(-.436,22.477),(1.718,24.083)]:
                b.bore((x,-.641,z),(x,-.941,z),.458,c.plum[3],8)
                b.bore((x,-.926,z),(x,-1.036,z),.207,c.ivory[6],8)
            for i in range(4):
                a=i*pi/2
                b.bore((3.326,-.555,20.675),(3.326+1.318*cos(a),-.555,20.675+1.318*sin(a)),
                       .318,c.walnut[2] if i!=1 else c.plum[3],4,.041)
        else:
            b.box(0,-.441,25.931,10.745,.181,2.091,c.red[3])
            for x in (-3.171,3.171):
                b.bend([(x,.707,27.464),(x,.004,27.973),(x,-.684,27.734),
                        (x,-.849,26.778),(x,-.259,26.336)],.191,c.iron[4])
            b.box(0,-.567,25.898,3.607,.134,.581,c.ivory[5])
            for i in range(7):
                b.box(1.387*(i-3),-.468,23.858,1.041,.155,.662,c.sky[3])
                for j in range(5):
                    if (j*7+i) in (0,1,33,34):
                        continue
                    ink=c.plum[3] if i in (0,6) else c.ash[3]
                    b.box(1.387*(i-3),-.456,22.764-j*1.627,.612,.182,.871,ink)
            b.arch(-1.387,-.611,19.51,1.051,.231,.118,c.plum[4],0,tau,14)
        b.finish()


def lamps():
    b=Joinery("lamp",c)
    b.lathe((0,0,0),[(0,2.863,c.iron[1]),(.431,2.917,c.juniper[2]),
            (.756,2.681,c.juniper[4]),(.953,1.603,c.juniper[3]),
            (1.216,1.021,c.gold[4]),(1.661,.783,c.gold[3]),
            (3.448,1.491,c.juniper[3]),(4.073,1.433,c.juniper[4]),(4.91,.723,c.juniper[5]),
            (5.486,.73,c.gold[4]),(5.928,.434,c.gold[3]),(6.991,.419,c.gold[4]),
            (7.197,1.268,c.ivory[4]),(7.976,1.341,c.cream)],16)
    for i in range(16):
        a,t=tau*i/16,tau*(i+1)/16
        low=4.134 if i%2 else 3.987
        high=3.996 if i%2 else 4.141
        b.panel([ray(a)*low+Z*6.689,ray(t)*high+Z*6.689,
                 ray(t)*2.473+Z*11.368,ray(a)*2.473+Z*11.368],
                c.sun[5] if i%2 else c.lit)
    for z,r in [(6.681,4.083),(11.389,2.481)]:
        b.lathe((0,0,z),[(0,r,c.cream),(.147,r+.127,c.sun[2]),(.362,r+.029,c.gold[4]),
                (.366,r-.246,c.gold[5])],16)
    b.knob((0,-2.733,.619),.41,c.gold)
    b.bore((1.943,-.212,6.981),(1.943,-.212,4.434),.099,c.gold[4],6)
    bead(b,Vector((1.943,-.212,3.744)),Z*1.099,.327,[c.gold[3],c.gold[5]],8)
    b.finish()
    b=Joinery("lantern",c)
    panel(b,c.walnut,c.juniper)
    b.front((0,.796,23.746),(3.276,1.594,6.441),.559,c.iron[3])
    b.bend([(0,.142,22.963),(0,-2.713,25.314),(0,-4.309,25.328),
            (0,-4.471,24.353)],.398,c.iron[2],9)
    b.arch(0,-4.231,23.881,.947,.309,.407,c.gold[4],0,tau,14)
    b.lathe((0,-4.372,14.193),[(0,1.687,c.gold[3]),(.531,2.239,c.iron[3]),
            (1.243,2.331,c.iron[2]),(1.591,2.698,c.gold[4]),(1.853,2.634,c.gold[3]),
            (2.163,2.249,c.cream),(3.282,2.563,c.lit),(4.226,2.518,c.cream),
            (6.274,1.971,c.lit),(6.478,2.871,c.gold[4]),(6.986,2.944,c.iron[2]),
            (7.556,2.378,c.iron[3]),(8.141,1.611,c.iron[2]),(8.338,.836,c.gold[4]),
            (8.935,.387,c.iron[2])],14)
    for j in range(5):
        r=ray(tau*j/5)
        b.bend([r*2.417+Vector((0,-4.372,15.341)),r*2.643+Vector((0,-4.372,17.631)),
                r*2.263+Vector((0,-4.372,20.843))],.152,c.iron[3],6)
    b.finish()


def clock():
    b=Joinery("clock",c)
    b.lathe((0,1.917,4.855),[(0,3.614,c.plum[2]),(.334,4.029,c.plum[3]),
        (1.737,4.343,c.plum[4]),(3.693,4.215,c.plum[3]),(4.188,3.973,c.gold[4]),
        (4.432,3.631,c.gold[5]),(4.451,3.352,c.iron[2]),(4.456,3.155,c.ivory[5])],22,-Y)
    for i in range(12):
        a=i*pi/6
        s=Vector((cos(a),0,sin(a)))
        p=Vector((0,-2.641,4.855))
        b.bore(p+s*(2.314 if i%3==0 else 2.557),p+s*2.978,.159,c.walnut[2],6)
    b.knob((0,-2.706,4.855),.376)
    for s in (-1,1):
        b.bore((s*2.68,0,.186),(s*1.896,0,1.677),.436,c.iron[2],9)
        b.eased((s*2.684,0,.239),(1.665,2.541,.476),.174,c.gold[4])
        d=Vector((s*.565,0,.855))
        b.lathe((s*2.211,0,7.723),[(0,.307,c.gold[2]),(.826,.274,c.gold[3]),
            (.879,1.984,c.iron[2]),(1.218,2.07,c.gold[4]),(1.863,1.918,c.plum[3]),
            (2.446,1.254,c.plum[4]),(2.583,.477,c.plum[5]),(3.052,.379,c.gold[3])],14,d)
    b.bore((0,0,8.818),(0,0,10.812),.231,c.gold[3],8)
    b.bore((-.817,0,10.826),(.817,0,10.826),.459,c.iron[3],9)
    b.finish()


def radio():
    b=Joinery("receiver",c)
    for s in (-1,1):
        b.eased((s*4.976,0,.549),(2.118,6.183,1.091),.354,c.iron[1])
    b.eased((0,0,5.991),(14.696,8.938,10.618),1.437,c.walnut[3],.728,n=5)
    b.front((0,-4.329,6.032),(13.426,.811,9.366),1.061,c.gold[4])
    b.front((0,-4.652,6.032),(13.096,.634,8.894),.891,c.walnut[2])
    b.front((0,-5.029,8.783),(11.981,.308,2.036),.319,c.iron[2])
    b.front((0,-5.247,8.763),(10.868,.178,1.432),.241,c.teal[4])
    for i in range(24):
        h=.719 if i%4==0 else .32
        b.box(i*.422-4.908,-5.374,9.337-h*.5,.119,.089,h,c.cream if i%4==0 else c.teal[7])
    b.box(-1.583,-5.426,8.633,.277,.116,1.032,c.berry)
    b.front((2.486,-4.992,4.841),(6.894,.423,5.126),.633,c.walnut[1])
    for j in range(9):
        b.front((-.435+j*.724,-5.326,4.847),(.339,.256,4.565),.149,c.oak[4])
    b.lathe((-3.58,-4.811,4.967),[(0,2.55,c.iron[0]),(.827,2.414,c.gold[3]),
            (1.016,2.117,c.gold[5]),(1.107,1.911,c.iron[2]),(1.482,1.497,c.juniper[3]),
            (1.532,1.277,c.juniper[4])],18,-Y)
    b.box(-3.597,-6.412,5.941,.287,.159,.744,c.ivory[5])
    b.bore((-2.913,1.741,11.314),(.985,1.741,17.722),.153,c.iron[5],8)
    b.bore((-.064,1.741,15.991),(3.059,1.741,20.562),.111,c.iron[6],8)
    bead(b,Vector((2.823,1.741,20.239)),Vector((.516,0,.768)),.394,[c.gold[4],c.gold[6]],8)
    b.bend([(-4.832,-.852,11.207),(-4.441,-.852,12.864),(-3.843,-.852,13.546),
            (3.843,-.852,13.546),(4.441,-.852,12.864),(4.832,-.852,11.207)],
           .466,c.walnut[2],8)
    b.finish()


def monitor():
    b=Joinery("screen",c)
    for s in (-1,1):
        b.eased((s*4.197,0,.493),(2.134,6.636,.968),.387,c.iron[2])
    b.eased((0,.13,6.312),(14.942,10.604,11.637),1.321,c.sky[1],.698,n=6)
    b.front((0,-5.049,6.299),(14.326,.781,10.918),1.042,c.sky[4])
    b.front((0,-5.451,6.968),(13.196,.547,8.597),1.056,c.iron[1],6)
    # Crown glass. Several rounded rectangular sections taper toward
    # the reflected lake.
    from northstar_housewares import outline
    last=None
    for w,h,d,mat in [(12.526,8.121,5.599,c.teal[1]),(12.361,8.022,5.964,c.teal[2]),
                       (11.196,7.142,6.28,c.teal[3]),(10.202,6.852,6.487,c.teal[4]),
                       (7.421,5.217,6.721,c.sky[5])]:
        ring=b.verts((p.x,-d,p.y+6.987) for p in outline(w,h,1.363,5))
        if last:
            b.connect(last,ring,mat)
        last=ring
    b.face(last,c.teal[5])
    # A little sunrise test picture sits inside the rounded centre.
    b.bore((.176,-6.716,7.152),(.176,-6.788,7.152),1.748,c.cream,18)
    b.front((0,-6.796,5.928),(7.379,.172,1.711),.418,c.teal[3])
    for j in range(3):
        b.box(.293*j,-6.946,6.46-.471*j,2.869-j*.483,.093,.181,c.ivory[5])
    b.front((-3.751,-6.748,9.114),(2.402,.174,.416),.188,c.sky[7])
    for k in range(7):
        b.box(-5.673+k*.532,-5.438,1.994,.232,.182,.874,c.iron[2])
    for j in range(3):
        b.bore((2.524+j*1.271,-5.348,2.023),(2.524+j*1.271,-5.892,2.023),
               .478,[c.iron[2],c.iron[3],c.red[3]][j],10)
    b.bore((1.011,-5.399,1.984),(1.011,-5.582,1.984),.243,c.cool,10)
    for k in range(9):
        b.box(-4.267+k*1.059,1.037,12.142,.342,3.78,.084,c.iron[1])
    b.finish()


charts()
lamps()
clock()
radio()
monitor()
clock_face(c,"AlarmDial",4.855,2.572,3.151)
export(MODELS/"northstar_furnishings"/"study.glb")
clock_face(c,"AlarmHands",4.855,2.572,3.151,studio=True)
items=[("chart",-24,7,0),("lantern",-8,7,0),("calendar",8,7,0),("chart",24,7,0),
       ("receiver",-24,-8,10.024),("lamp",-10.914,-10,10.024),("clock",8,-8,10.024),
       ("AlarmDial",8,-8,10.024),("AlarmHands",8,-8,10.024),("screen",24,-8,10.024)]
for j,label in enumerate(["walnutDrawers","Counter","sideboard","walnutDrawers"]):
    items.append((label,-24+16*j,-8,0))
room_studio(scene,source,studio,c,"study",items,camera=(22,-94,53),
            focus=(0,-3.74,14.828),lens=45,wall=46,back=17,depth=57,
            references={"cabinetry":["Counter","sideboard","walnutDrawers"]},width=1410,height=840)
