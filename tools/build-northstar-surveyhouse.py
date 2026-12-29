"""Mille Lacs • limestone survey hall, enamelled relief and lake gauge."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Mille Lacs • Lake Observatory")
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

from northstar_shipyard import rail

b=Joinery("Sounding",c)
cap=Joinery("SoundingSnow",c)
blue=m.blue
brass=c.gold
glass=m.pane
green=m.sage


def glass_bay(x,y,r,n):
    # Each glass bay opens into the limestone hall. The half cylinders
    # have actual mullions, lintels and bevelled stone feet.
    profile=[(0,r+.714,tin[1]),(1.719,r+.667,lime[3]),(2.361,r+.385,lime[5]),
             (5.167,r,lime[4]),(5.922,r+.385,green[4]),(6.673,r+.385,milk[5]),
             (7.022,r-.649,blue[2]),(24.94,r-.649,glass[1]),(25.117,r+.64,brass[3]),
             (25.431,r+.667,brass[5]),(27.877,r+.666,green[3]),(28.11,r+.889,milk[5]),
             (29.621,r+1.218,milk[5]),(30.736,r+1.017,tin[2]),(33.963,1.051,green[4])]
    b.lathe((x,y,0),profile,n*4)
    cap.lathe((x,y,0),[(30.211,r+1.084,snow[4]),(30.846,r+1.197,snow[5]),
                            (31.89,r+.811,snow[6]),(34.906,1.275,snow[6])],n*4)
    for i in range(n+1):
        a=-pi/2+pi*i/n
        v=ray(a-pi/2)
        rotate(b,a,(x,y,0))
        b.box(0,-r+.321,15.858,.951,1.367,18.657,green[2])
        b.box(0,-r-.329,15.875,.397,.254,18.361,milk[5])
        b.bore((0,-r-1.2,30.877),(0,0,34.12),.26,green[5],6)
        if i==n:continue
        rotate(b,a+.5*pi/n,(x,y,0))
        w=2*r*sin(.5*pi/n)
        d=-r*cos(.5*pi/n)
        for j,(z,h) in enumerate(((10.013,5.92),(16.936,7.748),(22.716,3.639))):
            pigment=glass[3+j] if j<2 else m.sea if i%3==1 else glass[5]
            b.box(0,d+.141,z,w-.411,.371,h-.371,pigment)
        b.box(0,d-.176,12.99,w+.226,.579,.462,green[3])
        b.box(0,d-.222,20.876,w+.282,.659,.634,milk[4])
        b.box(0,d-.121,26.808,1.715,.769,.329,brass[4])
    rotate(b)


def contours():
    # The same irregular rim and two islands as the cross section upstairs.
    # Enamel follows its stepped layers instead of a rectangular atlas panel.
    edge=[(1.8,2.),(4.4,1.8),(6.7,2.1),(9.5,1.8),(13.6,2.35),(14.1,6.),
          (13.6,10.1),(11.7,13.9),(7.,14.1),(4.1,13.),(1.9,11.8),(1.8,6.)]
    x=109.432
    y=15.143
    h=15.73
    b.front((x,y,h),(23.629,2.498,24.377),2.878,blue[2],4)
    b.front((x,y-1.207,h),(22.711,1.417,23.377),2.498,brass[4],4)
    b.front((x,y-1.91,h),(21.674,.651,22.324),2.13,lime[6],4)
    for j,f in enumerate((1.,.83,.66,.47,.32)):
        face=[(x+(u-8)*1.455*f,h+(8-v)*1.451*f) for u,v in edge]
        b.relief(face,y-2.166-j*.224,.317,glass[6-j])
    for u,v in ((6.,5.2),(10.8,8.9)):
        b.bore((x+(u-8)*1.455,y-2.264,h+(8-v)*1.451),
               (x+(u-8)*1.455,y-3.62,h+(8-v)*1.451),.611,brass[4],9)
    star(b,(x-7.696,y-2.613,h-7.438),2.417,brass)
    cap.eased((x,y-.525,h+11.977),(21.813,3.411,1.455),.632,snow[6])


def portico():
    x=56.
    rect=(34.632,9.841,77.368,22.)
    b.box(x,15.976,16.94,40.586,12.263,33.811,lime[5])
    outline(b,cap,rect,0.,1.41,lime[4],.442)
    outline(b,cap,rect,1.29,1.008,lime[5],.12)
    b.front((x,9.887,14.128),(28.471,.817,24.811),.788,blue[3])
    shopdoor(b,m,x,9.627,green,milk,z=2.252,double=True,glass=m.sea)
    for sign in (-1,1):
        px=x+sign*17.454
        lamp(b,m,x+sign*12.173,9.264,19.387,tin)
        b.lathe((px,8.665,0),[(.114,3.451,tin[2]),(2.18,3.442,lime[3]),(2.432,3.052,milk[5]),
                 (3.625,3.033,lime[6]),(4.536,2.461,lime[4]),(4.681,2.414,brass[3]),
                 (5.315,2.415,brass[4]),(5.529,2.181,lime[3]),(24.374,1.946,milk[5]),
                 (24.86,2.218,brass[4]),(25.348,2.287,brass[4]),(26.518,3.19,lime[5]),
                 (27.068,3.274,lime[4])],12,smooth=False)
        for k in range(7):
            v=ray((k+1)*pi/8+pi)
            p=Vector((px,8.665,0))
            b.bore(p+v*2.161+Z*5.445,p+v*1.923+Z*24.376,.134,lime[4],5)
        b.eased((px,8.665,26.839),(6.327,6.327,.779),.517,lime[6])
    outline(b,cap,(32.725,4.142,79.275,21.),26.877,6.84,green[3],.123)
    outline(b,cap,(32.725,4.142,79.275,21.),33.317,1.881,lime[5],.775,snow=snow[6])
    nameboard(b,m,"LAKE SURVEY",56.,3.812,30.448,.856,blue[2],milk[6])
    # Two goldwave figures wind toward the door under the name frieze.
    for sign in (-1,1):
        pts=[(x+sign*(j*.693),8.852,25.602+.381*sin(j*.617)) for j in range(21)]
        b.bend(pts,.186,brass[5],6)


def wings():
    rect=(4.831,17.859,123.169,91.967)
    outline(b,cap,rect,.021,3.178,lime[3],.614)
    outline(b,cap,rect,3.072,1.321,blue[3],.935)
    courses(b,m,rect,4.188,31.627,material=lime,row=3.844,step=12.398,seed=4)
    outline(b,cap,rect,28.711,1.067,milk[5],.438)
    outline(b,cap,rect,30.649,2.274,green[3],1.012)
    outline(b,cap,rect,32.751,1.248,brass[4],1.438)
    outline(b,cap,rect,33.924,1.149,tin[3],1.614,snow=snow[6])
    glass_bay(18.928,17.267,12.556,7)
    glass_bay(87.425,17.917,8.173,5)
    for a,p,w in faces(rect)[1:]:
        rotate(b,a,p)
        depth=4 if w<93 else 6
        for i in range(depth):
            u=(i+.5)*w/depth
            panes(b,u,-.443,8.012,11.768,13.236,blue,i%4==0)
            for side in (-1,1):
                b.box(u+side*7.054,-.866,16.467,.937,1.55,23.385,milk[5])
            b.box(u,-.845,5.933,15.37,1.989,1.025,green[3])
        rotate(b)
    rail(b,m,[(6.,56.,35.),(6.,20.,35.),(29.,20.,35.)],4.487,7.284,green[3])
    rail(b,m,[(99.,20.,35.),(122.,20.,35.),(122.,56.,35.)],4.487,7.284,green[3])


wings()
contours()
portico()
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"surveyhouse.glb")
parts={"meridian":[(node,0,0,0) for node in ("Meridian","MeridianSnow","Azimuth","AzimuthSnow")]}
exhibit(scene,source,studio,c,"surveyhouse",camera=(-39.,-171.,105.),focus=(64,48,31),
        snow_camera=(138.,-180.,166.),references=parts,width=1440,height=1036,samples=19,lens=51)
