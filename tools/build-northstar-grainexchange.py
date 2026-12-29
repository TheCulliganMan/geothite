"""Moorhead • the riverside weighing office and the grain dock."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Moorhead • the Grain Exchange")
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

from northstar_marine import dial
from northstar_shipyard import rail

red=m.red
zinc=m.zinc
b=Joinery("Exchange",c)
cap=Joinery("ExchangeSnow",c)
needle=Joinery("ScaleHand",c)
plate=Joinery("ScalePlate",c)
rect=(3.421,12.436,156.579,92.51)
front=rect[1]


def dock():
    # Closed slats and a short loading platform on the same side as the dock worker.
    y=front-1.22
    b.front((27,y+1.,14.531),(35.461,1.494,23.471),.516,tin[1])
    for j in range(12):
        z=4.671+j*1.742
        b.box(27,y-.21,z,32.239,.937,1.591,zinc[3+j%2])
        b.box(27,y-.693,z-.549,32.338,.267,.298,zinc[2])
        if j==7:
            for k in (-1,0,1):
                b.front((27+k*8.997,y-.921,z),(7.2,.48,2.675),.643,tin[1])
                b.front((27+k*8.997,y-1.203,z),(6.1,.222,1.799),.412,m.pane[3])
    for s in (-1,1):
        x=27+s*17.356
        b.box(x,y-.524,14.334,1.984,2.434,23.827,tin[2])
        b.box(x,y-1.471,14.334,.913,.831,23.837,zinc[5])
        for j in range(3):
            b.front((27+s*14.811,y-1.063,6.235+j*6.197),(2.111,.494,1.773),.371,tin[3],1)
        b.bend([(x,1.589,1.49),(x,1.589,8.472),(x,2.176,9.057),(x,2.977,9.057),
                (x,4.754,7.913),(x,4.754,2.928)],.659,m.wheat[5])
    b.eased((27,6.351,1.658),(41.734,11.57,3.297),.973,m.ledge[2])
    for j in range(7):
        b.box(27,1.572+j*1.617,3.568,41.429,1.461,.548,c.ash[3+(j*3%5<2)])
    for u in (-1,1):
        b.front((27+u*10.72,.618,1.825),(6.435,1.023,2.322),.491,tin[1],2)
        b.box(27+u*10.72,.109,1.811,5.264,.147,.416,m.wheat[6])
    # Cast iron brackets support a raked drip roof.
    for x in (9.727,44.273):
        b.bore((x,11.75,20.863),(x,3.258,25.935),.538,tin[3],6)
        b.bore((x,11.621,29.887),(x,2.084,26.114),.333,tin[4],6)
    turn=Matrix.Rotation(.176,3,"X")
    b.eased((27,7.104,26.855),(42.146,10.746,1.31),.45,tin[2],turn=turn)
    for j in range(9):
        b.eased((7.136+j*4.966,7.178,27.447),(.396,10.451,.597),.126,zinc[4],n=1,turn=turn)
    cap.eased((27,7.018,28.052),(42.086,10.606,1.469),.795,snow[6],turn=turn)
    nameboard(b,m,"DOCK",27,10.672,31.574,.797,red[2],milk[6],milk[4])


def scale():
    # Curved scale dial, a short trolley bed and a stop to catch the little wheels.
    x=137.772
    y=front-1.37
    for s in (-1,1):
        px=x+s*8.512
        b.eased((px,8.442,11.622),(1.29,1.453,22.34),.229,tin[3],n=2)
        b.bore((px,8.422,5.879),(x+s*3.226,8.422,11.321),.421,zinc[3],6)
        plate.box(x+s*6.327,5.997,2.137,1.266,10.223,.685,m.wheat[4])
    b.eased((x,6.164,1.119),(20.291,10.8,1.767),.569,tin[2],n=2)
    for j in range(7):
        plate.box(x,1.909+j*1.412,2.221,17.496,1.296,.565,zinc[4])
    b.front((x,y,20.327),(21.857,3.86,4.04),.793,tin[3],2)
    b.box(x,y-.131,13.344,3.751,3.967,19.694,m.blue[3])
    b.lathe((x,y-1.349,17.692),[(0,7.876,tin[2]),(2.493,7.989,m.blue[4]),
                                 (2.827,7.826,tin[2])],36,-Y)
    dial(b,(x,y-4.185,17.692),7.321,2.319,c.gold,hand=needle)
    lamp(b,m,149.268,11.277,23.381,tin)
    nameboard(b,m,"SCALE",x,10.515,29.826,.821,m.blue[2],milk[6],milk[4])


def weighhouse():
    outline(b,cap,rect,.017,3.837,m.ledge[3],.583)
    outline(b,cap,rect,3.71,.879,lime[4],1.014)
    courses(b,m,rect,4.524,35.243,step=8.261,row=2.694)
    for x in (5.62,48.987,71.057,104.927,126.743,154.381):
        b.box(x,front-.693,19.232,4.331,1.632,31.637,m.brick[3])
        for j in range(9):
            b.box(x,front-1.372,5.962+j*3.326,4.083,.641,3.159,m.brick[4+j%2])
        b.eased((x,front-1.011,4.636),(5.312,2.71,2.034),.282,lime[4],n=1)
        b.eased((x,front-1.033,33.193),(5.167,2.763,1.709),.246,lime[4],n=1)
    for x in (60,116):
        panes(b,x,front-.314,8.416,12.676,12.119,lime,x==116,True)
        cap.eased((x,front-1.023,8.553),(14.932,1.927,.847),.39,snow[6])
    for a,p,width in faces(rect)[1:]:
        rotate(b,a,p)
        rotate(cap,a,p)
        bays=7 if width>101 else 4
        for i in range(bays):
            x=(i+.5)*width/bays
            panes(b,x,-.412,8.421,11.755,13.395,lime,i%3==0,True)
            cap.eased((x,-1.141,8.513),(13.831,1.789,1.065),.5,snow[6],n=2)
        rotate(cap)
        rotate(b)
    outline(b,cap,rect,34.148,1.473,lime[5],1.378)
    outline(b,cap,rect,35.571,1.332,tin[2],1.833,snow=snow[6])
    for j in range(34):
        b.box(5.826+j*4.491,10.931,33.809,2.067,1.713,1.229,lime[4])
    rail(b,m,[(5.116,39.636,36.853),(5.116,16.66,36.853),(65.,16.66,36.853)],4.841,11.559,m.blue[3])
    rail(b,m,[(107.,16.66,36.853),(154.884,16.66,36.853),(154.884,39.636,36.853)],
         4.841,11.559,m.blue[3])
    shopdoor(b,m,88.,front-.346,m.blue,milk,double=True)
    for x in (75.199,100.801):
        lamp(b,m,x,front-.776,21.493)
    nameboard(b,m,"GRAIN EXCHANGE",88.,9.379,30.044,.964,m.blue[2],c.gold[6])
    for s in (-1,1):
        for x in (64,112):
            b.box(x+6*s,10.57,30.044,.847,3.641,2.251,tin[1])
    dock()
    scale()


weighhouse()
b.finish()
cap.finish()
needle.finish()
plate.finish()
export(MODELS/"northstar_furnishings"/"grainexchange.glb")
parts={"elevator":[("Elevator",0,0,0),("ElevatorSnow",0,0,0)],
       "parcels":[("Sacks",19.849,6.048,3.886,-.06,.558)]}
exhibit(scene,source,studio,c,"grainexchange",camera=(-24.,-227.,123.),focus=(80.,48.,40.83),
        snow_camera=(182,-195,177.),references=parts,width=1454,height=974,samples=19,lens=44)
