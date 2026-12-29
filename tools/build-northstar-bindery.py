"""Minneapolis bindery. A finishing press, sewing frame and linen gatherings."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Binding a book")
c=HousePaint()


wood,brass,bar=c.walnut,c.gold,c.iron


def board(b,x,y,w,d,lift):
    for z,shrink,h,ink in ((.48,.9,.96,wood[2]),(1.16,.8,.44,brass[3]),
                          (1.672,.46,.61,c.oak[3]),(2.068,.07,.211,c.oak[5])):
        b.eased((x,y,z+lift),(w-shrink,d-shrink,h),.491,ink,n=3)


def spindle(b,x,y,z,h,r):
    b.lathe((x,y,z),[(0,1.69*r,brass[2]),(.81,1.69*r,brass[3]),
            (1.17,1.264*r,brass[4]),(1.69,r,bar[3]),(h-1.83,r,bar[4]),
            (h-1.44,1.26*r,brass[4]),(h-.44,1.262*r,brass[2]),
            (h,1.616*r,brass[5])],n=10)


def handle(b,x,y,z,length,ink):
    b.bore((x-length,y,z),(x+length,y,z),.266,brass[4])
    for s in (-1,1):
        b.lathe((x+length*s,y,z),[(-.38,.37,brass[2]),(0,.549,brass[5]),
                    (.35,.611,ink[2]),(1.29,.926,ink[4]),(2.041,.833,ink[3]),
                    (2.493,.506,brass[3]),(2.72,.079,brass[5])],n=9,axis=s*X)


def emboss():
    b=Joinery("Gilder",c)
    board(b,0,0,23.437,19.741,0)
    b.eased((0,0,2.514),(20.861,16.417,.781),1.358,c.teal[1])
    for s in (-1,1):
        x=9.432*s
        spindle(b,x,0,2.809,13.839,.981)
        b.bore((x,0,11.037),(x,0,12.499),1.204,c.teal[4],9)
        b.lathe((x,0,16.438),[(0,.852,brass[4]),(.854,1.017,brass[3]),
                (1.121,.69,brass[4]),(1.558,.758,brass[5]),(2.044,.072,brass[3])],n=10)
        b.bend([(x,0,12.122),(s*8.987,0,13.413),(s*7.883,0,14.399),
                (s*5.164,0,15.162),(s*1.242,0,15.512)],1.024,c.juniper[3],8)
    b.folio((0,-1.267,2.918),14.991,13.992,2.432,c.red,-.019)
    # Foil strip sits between the carved plate and the clothbound book.
    for z,w,d,h,ink in [(5.38,13.237,12.414,.097,brass[5]),
                        (5.741,12.119,10.55,.641,brass[3]),(6.332,12.672,11.328,.621,bar[2]),
                        (7.267,14.55,13.423,1.429,c.teal[2]),(8.199,14.779,13.653,.517,c.teal[4])]:
        b.eased((0,-.278,z),(w,d,h),.51,ink,n=3)
    b.lathe((0,0,8.363),[(0,3.76,c.teal[2]),(.611,3.764,c.teal[4]),
              (1.62,1.787,brass[2]),(2.711,1.668,brass[5]),
              (2.79,1.126,bar[1]),(10.567,1.126,bar[3]),
              (11.222,1.674,brass[4]),(13.474,1.439,bar[2]),(14.182,.927,brass[4])],n=13)
    for k in range(8):
        z=11.297+k
        for j in range(10):
            a=j*tau/10
            b.bore((1.114*cos(a),1.114*sin(a),z+j*.1),
                   (1.114*cos(a+.2*pi),1.114*sin(a+.2*pi),z+j*.1+.105),
                   .207,bar[5],5)
    b.front((0,0,15.763),(22.947,4.87,2.18),.973,c.teal[2])
    b.front((0,-2.354,15.763),(21.996,.549,1.534),.671,c.teal[4])
    b.box(0,-2.623,15.856,19.972,.211,.258,brass[5])
    b.lathe((0,0,13.172),[(0,2.432,brass[4]),(.663,2.557,brass[2]),
                (.816,3.141,c.juniper[3]),(3.932,3.141,c.juniper[2]),
                (4.492,2.756,brass[4]),(5.091,2.455,brass[3])],n=12)
    b.bore((0,-2.9,15.68),(0,-3.389,15.68),1.344,brass[4],8)
    b.bore((0,-3.29,15.68),(0,-3.437,15.68),.908,c.teal[2],8)
    b.front((0,-3.461,15.68),(.729,.233,.731),.104,brass[5])
    handle(b,-1.344,0,20.443,7.971,c.red)
    b.finish()


def spools(b,x,y,z,r,ink):
    b.lathe((x,y,z),[(0,r,wood[2]),(.42,r,c.ash[4]),(.75,r*.75,ink[2]),
                    (4.741,.748*r,ink[4]),(4.92,r,c.ash[3]),(5.471,r,c.ash[5]),
                    (5.535,.432*r,wood[3]),(5.641,.229*r,wood[1])],n=12)
    for k in range(5):
        b.hoop((x,y,z+.861+k*.866),r*.74,.117,ink[3+k%3],n=11,sides=4)


def stitch():
    b=Joinery("Gatherings",c)
    board(b,0,0,28.729,18.329,0)
    for s in (-1,1):
        x=s*12.841
        b.lathe((x,-3.981,2.131),[(0,1.281,wood[2]),(1.612,1.284,wood[3]),
                (2.781,.772,c.oak[4]),(13.522,.726,c.oak[5]),
                (14.248,.689,wood[2]),(15.103,.584,brass[3])],n=9)
        for k in range(5):
            b.hoop((x,-3.981,12.953+k*.859),.746,.142,brass[3],n=9,sides=5)
    b.front((0,-3.981,14.671),(28.301,2.37,1.612),.467,wood[3])
    b.box(0,-5.172,15.002,27.176,.187,.298,c.oak[5])
    for x,ink in zip((-8.431,-2.905,2.972,8.518),(c.teal,c.red,c.plum,c.sun)):
        spools(b,x,5.551,2.169,2.251,ink)
    for j in range(8):
        x=.182*sin(2.117*j)
        z=2.433+j*.493
        b.eased((x,-.929,z),(17.513-.511*sin(j*2.303),9.314,.449),.361,c.paper[4+j%3])
        b.bore((x-8.632,-5.587,z),(x+8.632,-5.587,z),.221,c.paper[4+j%3],7)
    for j in range(5):
        x=-7.531+j*3.775
        b.lathe((x,-3.968,13.641),[(0,.343,brass[5]),(.847,.494,brass[4]),
                (1.771,.511,brass[3]),(2.242,.653,brass[4]),(2.514,.375,brass[5])],n=8)
        b.bend([(x,-4.571,14.717),(x,-5.077,13.601),(x,-5.713,6.379),
                (x,-5.874,2.394),(x,-6.132,2.081)],.139,c.ash[6],sides=6)
        for k in range(3):
            z=2.481+k*1.338
            b.bore((x-.354,-5.812,z),(x+.454,-5.861,z+.592),.088,c.teal[4],5)
    b.bend([(-7.393,-5.756,6.082),(-5.741,-3.941,6.281),(-3.339,-3.243,6.285),
            (-1.922,-2.662,6.274),(-1.519,-1.962,6.347),(-1.232,-.933,6.261),
            (-1.937,-.176,6.352),(-3.03,-.478,6.238),(-3.862,-1.481,6.312),
            (-.912,-2.039,6.471),(2.932,-2.049,6.416)],.09,c.red[4],sides=6)
    b.bore((1.761,-2.066,6.41),(6.773,1.868,6.549),.156,bar[5],6,.026)
    b.finish()


def rebinding():
    b=Joinery("Reback",c)
    board(b,0,0,24.711,12.624,0)
    # A plough press holds the spine up. Embossed gilt lines sit above
    # unfinished oak jaws, leaving the sewing exposed at both ends.
    for s in (-1,1):
        y=2.41*s
        b.front((0,y,5.269),(23.069,2.738,6.07),.779,c.oak[4])
        b.front((0,y+s*1.381,5.373),(21.223,.364,4.916),.749,wood[3])
        for x in (-9.214,9.214):
            b.bore((x,0,5.298),(x,s*4.763,5.298),.74,bar[4])
            b.lathe((x,s*3.718,5.298),[(0,1.288,brass[2]),(.679,1.468,brass[4]),
                    (.859,.973,wood[2]),(1.341,1.226,wood[4]),(2.021,1.223,wood[3]),
                    (2.316,.612,brass[3])],n=7,axis=s*Y)
    b.box(0,0,6.388,13.153,1.778,7.238,c.paper[4])
    for s in (-1,1):
        b.box(0,s*1.04,6.366,13.413,.362,7.323,c.red[3])
    b.bore((-6.725,0,9.732),(6.725,0,9.732),1.239,c.red[4],11)
    for x in (-5.734,-4.993,-1.994,1.994,4.993,5.734):
        b.bore((x-.081,0,9.732),(x+.081,0,9.732),1.31,brass[5],11)
    b.bore((0,0,10.931),(0,0,11.142),.721,brass[4],6)
    b.finish()


emboss()
stitch()
rebinding()
export(MODELS/"northstar_furnishings"/"bindery.glb")
pieces=[]
for name,x in [("Gilder",-32),("Gatherings",0),("Reback",32)]:
    pieces.extend([("PressTable",x,0,0),(name,x,0,10.255)])
pieces.extend([("book",32,-9.391,10.255,-.11,.676),("quill",42.628,8.422,10.255,-.21,.934)])
room_studio(scene,source,studio,c,"bindery",pieces,camera=(17,-109,68),
            focus=(0,0,15.237),back=17,depth=60,lens=45,width=1548,height=862,
            references={"pressroom":["PressTable"],"library":["book"],"stationery":["quill"]})
