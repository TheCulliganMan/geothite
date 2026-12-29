"""International Falls • a steep-roofed warming house with two lengths of winter wool."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Warming house • International Falls")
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

from northstar_carving import oval
from northstar_districts import lake_chair, log_walls
from northstar_gothic import shingles
from northstar_wintercraft import mitten, scarf

b=Joinery("WarmRoom",c)
cap=Joinery("WarmRoomSnow",c)
wood=c.walnut
cedar=c.ash
brass=c.gold
red=m.red
berry=c.plum
m.slate=red


def bonnet():
    # Slope breaks near each eave, where the lower course opens out
    # to shield stacked wood and shed meltwater clear of the walls.
    front=5.089
    back=62.817
    ridge=Vector((31.986,front,57.186))
    b.relief([(8.052,30.453),(8.052,33.284),(32.,56.248),
              (55.923,33.284),(55.923,30.453)],60.213,50.912,wood[2])
    for j in range(15):
        x=10.147+3.117*j
        h=22.884-abs(32.-x)*.995
        b.box(x,9.391,31.191+h*.5,3.016,.872,h,cedar[3+j%2])
    for sign in (-1,1):
        knee=Vector((31.986+sign*22.761,front,34.267))
        gutter=Vector((31.986+sign*30.64,front,31.027))
        for j,(low,high) in enumerate(((gutter,knee),(knee,ridge))):
            n=(2,8)[j]
            eave,peak=low+Y*.698,high+Y*.698
            shingles(b,cap,m,eave,peak,(0,back-front-.964,0),33+j*11+sign,n,11,thaw=.238)
            for y in (front,back):
                a=Vector((low.x,y,low.z-1.128))
                q=Vector((high.x,y,high.z-1.128))
                brace(b,a,q,2.511,2.823,wood[2])
                brace(b,a-Y*1.315,q-Y*1.315,1.474,1.014,milk[4])
            brace(b,low+Y*1.216-Z*2.565,high+Y*1.216-Z*2.565,1.437,1.766,red[2])
        # Round carved corner pegs.
        for p in (gutter,knee):
            u=p-Z*1.073-Y*1.357
            b.lathe(u,[(0,1.551,wood[2]),(.528,1.633,red[4]),
                        (.773,1.238,brass[4]),(1.071,.846,brass[5])],11,-Y)
    b.bore(ridge-Y*.212,ridge+Y*(back-front),1.461,red[4],12)
    cap.bore(ridge+Z*1.643,ridge+Y*(back-front)+Z*1.643,1.333,snow[6],12)
    b.lathe(ridge-Z*1.223,[(0,1.574,wood[2]),(1.469,2.191,red[4]),
              (2.221,1.727,brass[4]),(2.526,1.111,milk[5])],12,-Y)


def flue():
    # The stone mass of the stove is visible at the side facing the café.
    rect=(50.875,31.187,61.562,43.663)
    courses(b,m,rect,.014,52.843,m.ledge,5.132,2.583,seed=62)
    for z,h,k in ((3.153,1.988,3),(25.186,1.352,4),(48.73,1.391,3),(52.127,1.983,5)):
        outline(b,cap,rect,z,h,lime[k],.702)
    for y in (34.374,40.47):
        b.lathe((56.175,y,53.683),[(0.,2.647,red[2]),(2.871,2.169,red[4]),
                  (3.262,2.567,red[5]),(4.317,2.471,red[3]),(4.388,1.74,tin[1])],12)
        cap.hoop((56.175,y,58.292),2.119,.431,snow[6],n=14,sides=6)
    cap.eased((56.175,37.395,54.473),(11.771,13.571,1.067),.637,snow[6])
    # The chamber vents between two small cast stars.
    rotate(b,pi/2,(61.578,32.314,0))
    for z in (9.381,23.977):
        star(b,(5.,-.283,z),1.617,brass)
    b.front((5.,0.,16.993),(7.769,1.076,8.964),1.156,tin[2])
    for j in range(4):
        b.front((5.,-.565,14.559+j*1.692),(5.551,.448,.576),.287,m.warm)
        b.eased((5.,-.631,15.092+j*1.692),(6.282,1.07,.469),.175,tin[4],n=2)
    rotate(b)


def porch():
    rect=(8.028,19.031,55.653,57.978)
    outline(b,cap,(5.424,6.113,58.473,60.028),.021,2.546,m.ledge[4],.644)
    for i in range(6):
        b.eased((31.943,7.038+2.125*i,2.619),(54.327,2.072,.76),.176,cedar[4+i%2],n=2)
    log_walls(b,m,rect,2.431,29.22,cedar,2.423,seed=9)
    for a,p,w in faces(rect)[1:]:
        rotate(b,a,p)
        for j in range(2):
            panes(b,w*(.251+.498*j),-1.267,9.825,9.83,12.615,milk,True,False)
        rotate(b)
    for i in range(4):
        b.eased((24.,6.422-i*1.433,2.421-i*.662),
                (20.128+i*.673,2.967,.964),.344,m.ledge[5-i%2],n=2)
    shopdoor(b,m,24.,17.036,red,milk,z=3.155,glass=m.warm)
    panes(b,43.697,17.693,12.247,13.247,8.246,milk,True,False)
    for x in (8.18,55.746):
        b.eased((x,10.788,16.942),(3.336,3.358,28.471),.433,wood[3])
        for z in (5.36,26.839):
            b.eased((x,10.784,z),(3.977,3.852,2.129),.591,milk[4])
            b.eased((x,10.784,z+.146),(4.038,3.858,.578),.132,red[4])
        lamp(b,m,x,8.932,20.741)
    b.box(32.,10.474,30.438,53.212,3.997,3.949,wood[3])
    b.box(32.,9.942,31.941,54.196,4.273,1.462,cedar[5])
    nameboard(b,m,"WARMING",31.912,7.782,33.365,1.077,red[2],milk[6],brass[4])
    b.lathe((32.,9.869,43.291),[(0,7.513,wood[2]),(.635,7.921,cedar[5]),
            (1.614,7.623,brass[4]),(2.363,7.278,milk[4]),(2.762,6.369,berry[1])],24,-Y)
    b.bend([(28.715,5.346,40.611),(30.091,5.368,39.312),(32.271,5.427,39.517),
            (34.473,5.55,40.876)],.237,brass[4],7)
    for s in (-1,1):
        mitten(b,(32.+s*3.772,5.852,40.186),red,.958,-s*.211,-s)
    # Two lengths of knit hang beside the door. A visitor has put down a
    # third mitten where the ranger can pick it up in the morning.
    b.eased((43.583,15.735,23.147),(17.542,3.776,1.938),.421,wood[3])
    for x in (37.473,50.294):
        b.bore((x,15.438,23.221),(x,11.665,23.221),.944,cedar[5],10)
        b.bore((x,12.192,23.221),(x,11.241,23.221),1.214,brass[4],10)
    scarf(b,(37.473,13.435,23.221),11.147,berry,milk,width=3.66,lean=.117)
    scarf(b,(50.294,13.434,23.221),17.827,red,c.sun,width=3.42,lean=.886,seed=3)
    lake_chair(b,43.671,10.315,3.033,.074,m.sage,.738)
    mitten(b,(43.546,7.247,8.147),red,.638,.114,flat=True)
    # Birch billets tucked behind the post on the west side.
    for j in range(6):
        p=Vector((9.633+(j%2)*3.108,10.012,4.381+(j//2)*2.536))
        b.bore(p,p+Y*6.416,1.364,wood[3+j%2],9)
        b.bore(p,p-Y*.186,1.166,cedar[5],10)
        b.bore(p-Y*.187,p-Y*.261,.612,cedar[4],10)


porch()
bonnet()
flue()
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"warming.glb")
exhibit(scene,source,studio,c,"warming",camera=(97.,-113.,76.),focus=(32.,27.,25.142),
        snow_camera=(-26.,-121.,92.),width=1342,height=1014,lens=56,samples=17)
