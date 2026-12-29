"""North wall for the Minnesota clinics, with a porcelain heart and a local picture recess."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The pulse room")
c=HousePaint()

from northstar_care import heart


def wall(b,width):
    ash=c.ash
    pearl=c.ivory
    b.box(0,2.667,15.517,width-.009,10.588,31.011,c.teal[2])
    for z,h,d,ink in [(1.027,2.04,12.189,c.iron[2]),(2.394,.918,12.261,c.plum[4]),
                      (3.177,.739,12.442,c.ash[5]),(11.308,.461,12.551,pearl[3]),
                      (11.677,.414,12.948,c.ash[4]),(12.054,.498,13.605,c.oak[5]),
                      (27.926,.446,12.391,c.ash[6]),(28.583,1.112,12.852,c.ash[4]),
                      (29.444,.582,13.418,c.teal[3]),(30.591,1.824,14.376,pearl[4]),
                      (31.553,.633,14.504,pearl[6])]:
        b.box(0,7.953-d*.5,z,width-.006,d,h,ink)
    for i in range(width//8):
        x=8*i-width/2+4
        b.front((x,-2.832,7.344),(7.962,.916,7.912),.473,pearl[4],n=2)
        b.front((x,-3.314,7.422),(7.347,.327,7.333),.536,pearl[5],n=2)
        b.front((x,-3.549,7.451),(6.491,.189,6.181),.491,pearl[4],n=2)
        b.front((x,-3.681,7.477),(5.974,.136,5.858),.376,c.teal[5],n=2)
        b.front((x,-3.766,7.427),(5.759,.133,5.171),.27,c.teal[4],n=2)
    for s in (-1,1):
        x=s*(width*.5-1.032)
        b.front((x,-3.291,20.052),(1.931,1.731,15.613),.432,ash[4],n=2)
        b.box(x,-4.205,20.068,.686,.292,15.668,c.oak[5])
        for z in (12.949,27.069):
            b.bore((x,-4.089,z),(x,-4.495,z),.369,c.gold[4],9,.247)


def pulse():
    b=Joinery("Heart",c)
    wall(b,64)
    b.front((0,-2.941,20.297),(59.694,.871,14.968),2.326,c.teal[1],n=5)
    b.front((0,-3.462,20.265),(59.186,.416,14.386),2.267,c.teal[3],n=5)
    for i in range(-14,15):
        x=i*1.961
        b.box(x,-3.686,20.344,.056,.068,12.657,c.teal[2])
    for j in range(-3,4):
        b.box(0,-3.729,20.279+1.758*j,57.748,.069,.053,c.teal[2])
    for s in (-1,1):
        seq=[(7.313,.047),(9.574,.047),(10.891,-1.639),(12.373,4.323),
             (13.911,-3.474),(15.266,.451),(16.876,.372),(18.094,-.439),
             (19.386,.159),(20.285,.213),(21.523,1.29),(22.916,.172),(27.091,.113)]
        for r,y,ink in [(.451,-3.872,c.teal[1]),(.244,-4.263,c.cool)]:
            b.bend([Vector((s*u,y,19.537+v)) for u,v in seq],r,ink,8)
        b.bore((s*27.295,-3.658,19.681),(s*27.295,-4.754,19.681),.717,c.cool,14)
        for i in range(5):
            b.front((s*(25.818-i*1.062),-3.785,25.93),(.879,.231,.39),.175,
                    c.teal[5] if i>1 else c.cream,n=2)
    b.bore((0,-3.474,20.037),(0,-4.371,20.037),7.628,c.ash[3],40)
    b.hoop((0,-4.364,20.037),7.113,.505,c.oak[5],Y,36,8)
    b.bore((0,-4.228,20.037),(0,-4.869,20.037),6.941,c.ivory[6],36)
    b.hoop((0,-4.82,20.037),6.322,.137,c.gold[4],Y,36,6)
    heart(b,(0,-4.738,19.977),5.703,c.plum[3],c.plum[5])
    heart(b,(0,-5.753,19.989),4.354,c.plum[4],c.red[5])
    b.front((-2.65,-6.611,21.911),(1.491,.326,.919),.418,c.plum[6],3)
    b.finish()


def gallery():
    b=Joinery("Gallery",c)
    wall(b,48)
    b.front((0,-3.138,20.017),(43.923,1.762,15.281),.75,c.walnut[4])
    b.front((0,-4.063,20.017),(42.931,.408,14.487),.442,c.oak[6])
    b.front((0,-4.319,20.017),(42.165,.343,13.849),.397,c.ivory[6])
    b.front((0,-4.501,20.017),(40.994,.348,12.795),.363,c.walnut[3])
    for s in (-1,1):
        for x in (-20.942,20.942):
            b.bore((x,-4.135,20.014+6.765*s),(x,-4.714,20.014+6.765*s),.16,c.gold[3],8)
    for x in (-14.1,0,14.1):
        b.eased((x,-4.664,28.343),(9.841,4.928,.913),.468,c.ash[4])
        b.eased((x,-5.813,27.816),(8.831,1.493,.257),.592,c.cream)
    b.finish()


def panel():
    b=Joinery("TerminalBay",c)
    wall(b,16)
    b.front((0,-3.698,21.451),(10.957,2.032,9.974),1.711,c.ivory[3])
    b.front((0,-4.756,21.451),(10.432,.392,9.446),1.511,c.ivory[5])
    b.front((0,-5.009,23.979),(6.939,.194,1.836),.92,c.teal[2])
    for i in range(4):
        x=(i-1.5)*1.502
        b.front((x,-5.118,23.946),(.724,.141,.813),.359,c.cool if i%2 else c.cream)
    for i in range(3):
        b.box(0,-5.026,21.354-i*1.24,7.019,.326,.33,c.teal[4])
    b.finish()


def dais():
    b=Joinery("Return",c)
    for z,h,w,d,ink in [(.768,1.51,12.806,12.809,c.iron[2]),(1.779,.628,13.665,13.546,c.ash[5]),
                        (5.376,7.184,13.894,13.462,c.ivory[4]),(8.642,.424,14.162,14.351,c.teal[3]),
                        (9.121,.804,14.629,14.376,c.oak[4]),(9.603,.543,15.166,15.146,c.oak[5])]:
        b.eased((0,0,z),(w,d,h),1.312,ink,n=4)
    for z in (4.084,7.051):
        b.front((0,-6.617,z),(11.827,.894,2.644),.558,c.ivory[6])
        b.front((0,-7.09,z),(4.688,.497,.841),.374,c.teal[3])
    b.finish()


pulse()
gallery()
panel()
dais()
export(MODELS/"northstar_furnishings"/"vitreous.glb")
room_studio(scene,source,studio,c,"vitreous",[
    ("Heart",-32,0,0),("Gallery",24,0,0),("TerminalBay",56,0,0),
    ("Console",-56,-16,0),("Return",-8,-16,0),("mitten",-8,-16,9.89)],
    camera=(-15,-181,69),focus=(0,-4,14.817),lens=45,depth=61,back=10,wall=27,
    width=1584,height=628,references={"treatment":["Console"],"sewing":["mitten"]})
