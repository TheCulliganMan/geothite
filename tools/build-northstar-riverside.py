"""The quiet hour • Grand Rapids river cabin, tackle, reel and an empty lakeside chair."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("River cabin • Grand Rapids")
c=HousePaint()

from northstar_districts import District, courses, faces, lamp, nameboard, outline, seamed_roof, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_navigation import panes, rotate
from northstar_yard import exhibit

m=District(c)
tin=m.tin
snow=m.snow
lime=m.lime
milk=m.milk

from northstar_districts import lake_chair, log_walls, shingled_pitch
from northstar_outpost import flask

b=Joinery("RiverRest",c)
cap=Joinery("RiverRestSnow",c)
wood=c.walnut
pine=c.ash
honey=m.sand
red=m.red
green=m.sage
brass=c.gold


def shelter():
    rect=(6.214,21.487,57.368,58.988)
    outline(b,cap,(4.675,6.089,59.123,60.437),.018,2.434,m.ledge[3],.479)
    for j in range(7):
        b.eased((31.942,7.41+2.246*j,2.576),(57.864,2.142,.438),.158,
                pine[4+j%2],n=1)
        for x in (8.967,54.645):
            b.bore((x,7.41+2.246*j,2.727),(x,7.41+2.246*j,2.817),.122,tin[3],6)
    for j in range(3):
        b.eased((24.,5.718-j*1.821,1.863-j*.687),(20.279+j*.984,3.871,.962),.381,
                pine[4+j%2],n=2)
    log_walls(b,m,rect,2.343,27.608,honey,seed=12)
    shingled_pitch(b,cap,m,(1.211,4.682,62.48,62.359),30.286,18.447,pine,red,milk,seed=19,thaw=.629)
    for f,(a,p,w) in enumerate(faces(rect)[1:]):
        rotate(b,a,p)
        for j in range(2):
            x=w*(.286+.429*j)
            panes(b,x,-1.543,10.838,10.371,11.757,milk,j!=f,False)
            for z in (10.311,23.464):
                b.eased((x,-1.822,z),(13.124,2.716,1.536),.217,wood[3],n=1)
            for i in (-1,1):
                b.eased((x+6.245*i,-1.962,16.647),(1.263,1.963,12.797),.271,wood[4],n=2)
        rotate(b)
    # A small stone flue with a metal spark guard.
    r=(42.314,45.115,51.683,55.721)
    courses(b,m,r,29.862,48.271,m.ledge,4.664,2.241,seed=34)
    outline(b,cap,r,47.217,2.135,lime[4],.67)
    for x in (43.318,50.617):
        for y in (46.113,54.579):
            b.bore((x,y,49.341),(x,y,52.),.432,tin[2],7)
    b.eased((46.971,50.356,51.99),(11.887,12.736,1.101),.691,tin[3])
    cap.eased((46.971,50.356,52.917),(11.879,12.713,1.529),.824,snow[6])
    for y in (47.263,48.914,50.565,52.216,53.867):
        b.box(46.917,y,49.441,7.254,.571,.327,tin[2])


def porch():
    shopdoor(b,m,24.,19.412,green,wood,z=3.335,glass=m.warm)
    panes(b,45.115,19.36,10.823,12.661,11.341,milk,True,False)
    for x in (36.461,53.723):
        for j in range(3):
            b.box(x+(j-1)*1.023,18.548,16.415,.969,1.884,12.582,green[3+j%2])
        for z in (11.513,21.438):
            b.eased((x,17.367,z),(3.143,.786,1.256),.128,green[2],n=1)
    for x in (6.341,57.492):
        p=Vector((x,9.448,2.621))
        b.lathe(p,[(0.,2.016,m.ledge[2]),(3.673,1.963,m.ledge[3]),(4.258,2.073,wood[2]),
                  (4.518,1.39,pine[3]),(20.896,1.213,pine[4]),(21.59,1.593,wood[2]),
                  (22.243,1.601,pine[4]),(26.311,1.655,pine[3])],10,smooth=False)
        sign=1 if x<30 else -1
        brace(b,(x,9.448,21.884),(x+sign*7.782,9.448,28.778),1.838,1.885,wood[3])
        for z in (8.642,13.261):
            b.bore((x,9.448,z),(x,20.464,z),.642,pine[4],8)
        for j in range(4):
            u=10.532+j*2.369
            b.bore((x,u,8.177),(x,u,13.426),.442,wood[3],7)
        lamp(b,m,x,8.113,18.779,green)
    b.eased((31.982,9.502,28.746),(55.371,4.288,3.396),.738,wood[2])
    b.eased((31.982,8.529,29.47),(56.389,2.676,.721),.257,pine[4],n=2)
    # An old transom board and bobber, salvaged on the way up from the pier.
    nameboard(b,m,"RIVER",31.895,7.749,32.743,.936,wood[2],milk[5],honey[3])
    x=31.941
    b.lathe((x,8.172,37.891),[(0,3.421,green[2]),(.471,3.581,green[3]),
                     (1.23,3.101,brass[4]),(1.42,2.763,green[2])],18,-Y)
    b.lathe((x,5.531,35.822),[(0.,.186,brass[4]),(1.971,.261,tin[2]),(2.229,1.247,milk[5]),
                        (3.271,1.621,milk[5]),(3.512,1.632,red[3]),(4.493,1.237,red[5]),
                        (4.909,.319,red[4]),(6.716,.267,brass[4])],14)
    lake_chair(b,46.512,10.379,2.824,-.172,green,.938)
    b.origin=Vector((37.019,9.017,2.817))
    b.rotation=Matrix.Scale(.538,3)
    flask(b,(0.,0.,0.),red)
    rotate(b)


def old_rod():
    # Tip rests against the door post. A real line runs from reel to guides.
    origin=Vector((13.551,12.764,2.819))
    aim=Vector((-5.227,5.889,24.41)).normalized()
    side=aim.cross(-Y).normalized()
    front=aim.cross(side)
    b.lathe(origin,[(0,.56,tin[1]),(.687,.657,brass[3]),(.953,.563,wood[2]),
              (3.477,.661,pine[4]),(4.062,.651,brass[4]),(6.743,.471,green[2]),
              (7.242,.565,tin[3]),(10.041,.572,pine[5]),(10.367,.587,brass[4]),
              (13.312,.324,wood[3]),(19.006,.228,green[4]),(25.277,.132,red[3]),
              (25.566,.243,brass[4])],12,aim)
    r=origin+aim*5.552+side*1.326
    b.bore(r-side*1.42,r,.378,brass[3],8)
    b.lathe(r,[(0,1.582,tin[1]),(.513,1.773,brass[4]),(.749,1.161,c.wool[5]),
               (1.097,1.429,tin[3]),(1.489,1.216,green[3]),(1.613,.61,brass[4])],14,-front)
    b.bend([r-front*1.784,r-front*1.91+side*1.177,r-front*2.491+side*1.193],.163,
           brass[4],6)
    lead=[r-front*.882+side]
    for j,d in enumerate((8.221,12.519,18.217,23.672,25.234)):
        h=.96-.141*j
        p=origin+d*aim+side*h
        b.hoop(p,h*.634,.108,brass[4],axis=aim,n=9,sides=5)
        lead.append(p)
    lead.extend([lead[-1]+X*1.674-Z*5.123,origin+15.283*aim+side*1.884])
    b.bend(lead,.069,milk[5],5)
    b.lathe(lead[-1],[(0,.192,brass[4]),(.642,.842,milk[5]),(1.341,.893,red[4]),
                       (2.141,.311,red[5]),(3.113,.147,tin[3])],11)


shelter()
porch()
old_rod()
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"riverside.glb")
exhibit(scene,source,studio,c,"riverside",camera=(-24.,-119.,67.),focus=(32.,30.,21.3),
        snow_camera=(96.,-114.,95.),references={"outfitter":[("bait",11.886,9.912,2.826,.086,.638)]},
        width=1364,height=960,lens=56,samples=17)
