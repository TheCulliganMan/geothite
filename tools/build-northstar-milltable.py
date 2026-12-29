"""A working sluice for Grand Rapids. Center the four stations on their own cabinets."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, begin, export, ray
from northstar_farmstead import brace
from northstar_housewares import HousePaint, Joinery, X, Y, Z, room_studio


scene,source,studio=begin("Grand Rapids • The millwright’s demonstration")
c=HousePaint()


def trestle(label,width,high):
    b=Joinery(label,c)
    w=width*.5
    for sign in (-1,1):
        x=sign*(w-2.742)
        for v in (-1,1):
            y=v*11.226
            b.eased((x,y,(high-1.223)*.5),(2.88,2.813,high-1.247),.332,c.ash[3])
            b.eased((x,y,1.046),(3.321,3.279,2.042),.36,c.iron[3])
            b.eased((x,y,2.075),(3.163,3.151,.354),.169,c.gold[3])
        b.eased((x,0.,high-2.521),(2.655,22.79,2.714),.274,c.ash[3])
        b.eased((0.,sign*11.964,high-2.714),(width-3.89,1.575,2.571),.209,c.ash[2])
        b.knob((x,-12.971,high-2.687),.474,c.gold)
    for j in range(6):
        b.eased((0.,(j-2.5)*4.786,high-.849),(width,4.703,1.698),
                .318,c.oak[3+(j+1)%2])
    for x in (-w+1.742,w-1.742):
        b.eased((x,0.,high-.483),(1.178,29.077,1.462),.191,c.iron[2])
        for y in (-12.816,-4.217,4.217,12.816):
            b.bore((x,y,high),(x,y,high+.372),.387,c.gold[4],7)
    return b


def wheel():
    # Twelve scoops bridge two separate rims. Their curved lips dip
    # just through the surface as the water reaches the underside.
    b=Joinery("ModelWheel",c)
    p=Vector((-13.231,0.,16.852))
    for side in (-1,1):
        q=p+Y*side*5.879
        for r,w,tone in ((7.11,.793,c.ash[3]),(7.845,.277,c.gold[3]),(6.321,.248,c.oak[5])):
            b.hoop(q,r,w,tone,axis=Y,n=36,sides=8)
        for j in range(8):
            t=tau*j/8.
            v=X*cos(t)+Z*sin(t)
            brace(b,q+v*1.117,q+v*7.318,1.144,1.018,c.oak[4])
            b.bore(q+v*7.177+side*Y*.413,q+v*7.177+side*Y*.914,.343,c.gold[4],8)
        b.bore(q-Y*.716,q+Y*.716,1.972,c.ash[2],16)
        b.hoop(q+Y*.553*side,1.684,.28,c.gold[4],axis=Y,n=18)
    for i in range(12):
        angle=tau*i/12.
        rot=Matrix.Rotation(-angle,3,"Y")
        pos=p+rot@X*7.687
        b.eased(pos,(2.814,11.392,.658),.163,c.ash[4+i%2],n=1,turn=rot)
        b.eased(pos+rot@Vector((1.238,0.,-.511)),(.471,11.111,.861),.14,c.ash[2],
                n=1,turn=rot@Matrix.Rotation(.403,3,"Y"))
    b.bore(p-Y*9.884,p+Y*9.884,.999,c.iron[3],14)
    b.lathe(p-Y*9.61,[(0.,1.625,c.iron[1]),(.516,1.749,c.iron[4]),
             (.841,1.53,c.gold[5]),(1.117,.985,c.iron[2]),(1.543,.797,c.gold[4])],8,-Y)
    b.finish()


def channel():
    b=trestle("Flume",60.331,5.694)
    b.eased((0.,0.,6.248),(54.649,22.42,1.131),.698,c.iron[2])
    b.eased((0.,0.,7.392),(53.179,20.176,1.766),.692,c.teal[4])
    for sign in (-1,1):
        v=sign*10.764
        b.eased((0.,v,8.077),(55.772,1.236,4.414),.383,c.iron[3])
        b.eased((0.,v,10.313),(55.971,1.373,.621),.221,c.iron[5])
        b.eased((sign*27.377,0.,8.077),(1.236,22.421,4.414),.341,c.iron[3])
        for j in range(9):
            x=-25.714+6.429*j
            b.bore((x,v,8.412),(x,v+sign*.971,8.412),.381,c.gold[3],8)
        q=Vector((-13.231,sign*8.218,16.852))
        for s in (-1,1):
            brace(b,q+X*(4.389*s)-Z*10.644,q,1.784,2.149,c.iron[3])
        b.bore(q-Y*1.486,q+Y*1.486,2.324,c.iron[3],16)
        b.hoop(q+Y*(1.499*sign),1.871,.342,c.gold[4],axis=Y,n=16)
    for j in range(11):
        x=21.494-j*3.998
        y=5.548*sin(1.73*j)
        b.bore((x,y,8.293),(x+2.769,y,8.293),.135,c.teal[6],6)
    # Four posts with open tracks and a threaded lift. The moving gate
    # can rise through the gap underneath the brass collar.
    for y in (-8.752,8.752):
        for x in (9.019,12.761):
            b.eased((x,y,14.667),(1.267,2.217,16.816),.279,c.iron[3])
            b.eased((x,y,20.883),(1.655,2.593,1.328),.286,c.gold[3])
        b.eased((10.889,y,11.786),(6.671,1.732,1.201),.154,c.iron[4])
    b.eased((10.889,0.,22.109),(6.171,20.905,1.937),.371,c.iron[2])
    b.lathe((10.889,0.,22.177),[(0.,2.482,c.gold[3]),(1.21,2.381,c.gold[4]),
             (1.573,1.728,c.gold[3]),(2.861,1.671,c.gold[4])],14)
    for j in (0,1):
        x=22.662
        z=14.389+3.432*j
        b.hoop((x,-8.033,z),1.377,.362,c.gold[4],n=14)
    b.bore((22.662,-8.033,7.286),(22.662,-8.033,20.637),1.328,c.iron[3],16)
    b.bore((22.662,-8.033,19.921),(22.662,-8.033,21.436),2.132,c.red[3],16)
    b.finish()
    b=Joinery("Gate",c)
    for j in range(4):
        b.eased((10.889,0.,8.731+1.976*j),(2.312,17.783,1.898),.18,c.ash[3+j%2])
    for y in (-6.339,6.339):
        b.eased((9.672,y,11.654),(.623,1.364,8.421),.143,c.iron[3])
        for z in (8.874,11.644,14.476):
            b.bore((9.61,y,z),(9.114,y,z),.354,c.gold[4],7)
    b.bore((10.889,0.,15.),(10.889,0.,27.892),.626,c.iron[4],12)
    b.bend([(10.889+.684*cos(i*pi/4),.684*sin(i*pi/4),15.617+i*.088)
            for i in range(137)],.156,c.gold[3],5)
    p=Vector((10.889,0.,27.181))
    b.hoop(p,4.213,.566,c.red[4],n=20)
    for j in range(3):b.bore(p,p+ray(tau*j/3)*4.241,.459,c.red[3],7)
    b.bore(p-Z*.734,p+Z*.733,1.116,c.gold[4],10)
    b.finish()


def gauge():
    b=trestle("Regulator",28.711,6.027)
    b.eased((0.,-.131,6.778),(21.624,11.746,1.428),.841,c.iron[2])
    b.eased((0.,-.131,7.632),(18.894,9.282,.971),.469,c.iron[3])
    b.bore((-11.432,-.347,9.247),(11.432,-.347,9.247),1.032,c.gold[3],14)
    for x in (-9.884,9.884):
        b.bore((x,-.347,7.451),(x,-.347,15.146),1.001,c.gold[4],14)
        b.hoop((x,-.347,14.986),2.621,.449,c.red[4],n=16)
        for i in range(4):
            p=Vector((x,-.347,14.991))
            b.bore(p,p+ray(i*pi/2)*2.716,.289,c.iron[3],7)
        b.bore((x,-.347,14.431),(x,-.347,15.537),.767,c.gold[3],8)
    b.lathe((0.,0.,7.992),[(0.,2.934,c.iron[2]),(.579,3.166,c.iron[4]),
         (1.668,1.974,c.gold[4]),(2.837,1.933,c.gold[3]),(4.368,2.562,c.gold[4]),
         (6.745,2.421,c.iron[2])],14)
    p=Vector((0.,2.714,20.757))
    b.lathe(p,[(0.,7.384,c.iron[2]),(.863,8.342,c.iron[3]),(4.711,8.342,c.iron[3]),
          (4.881,8.41,c.gold[3]),(5.612,8.216,c.gold[5]),(5.744,7.667,c.gold[4]),
          (5.581,7.061,c.walnut[1]),(5.333,6.746,c.ivory[5])],40,-Y)
    for j in range(31):
        a=3.621-4.121*j/30
        v=X*cos(a)+Z*sin(a)
        tone=c.red[4] if j<6 or j>26 else c.juniper[4] if j>=17 else c.iron[3]
        b.bore(p-Y*5.392+v*(5.457 if j%5 else 4.314),p-Y*5.392+v*6.281,
               .148 if j%5 else .248,tone,6)
    b.hoop((0.,-2.669,20.757),3.94,.099,c.oak[4],axis=Y,n=26,sides=5)
    b.bore((0.,-2.627,20.757),(0.,-4.423,20.757),1.016,c.gold[4],14)
    b.knob((0.,-4.413,20.757),.673,c.iron)
    b.finish()
    b=Joinery("Needle",c)
    turn=Matrix.Rotation(-2.781,3,"Y")
    b.rotation=turn
    b.origin=Vector((0.,-3.516,20.757))
    b.relief([(-2.379,-.831),(5.793,-.157),(6.013,0.),(5.793,.157),(-2.379,.831)],.233,.487,c.red[4])
    b.bore((-2.379,.387,0.),(-2.379,-.402,0.),.932,c.iron[2])
    b.finish()


def service():
    b=trestle("Service",28.832,7.172)
    # An open vice with a threaded lead screw and sliding handle.
    b.lathe((-5.634,2.127,7.311),[(0.,6.147,c.iron[3]),(1.111,6.246,c.iron[4]),
            (1.377,5.861,c.gold[3]),(2.751,4.787,c.iron[2])],18)
    b.eased((-5.669,1.632,11.574),(11.766,11.989,3.481),.526,c.sky[2])
    b.bore((-5.622,-11.949,11.895),(-5.622,7.762,11.895),1.176,c.iron[4],12)
    for y in (-4.647,3.812):
        b.front((-5.667,y,14.655),(10.567,3.667,8.631),1.214,c.sky[3])
        b.eased((-5.667,y,18.731),(11.486,4.277,1.791),.421,c.iron[4])
        b.eased((-5.667,y+(-1.917 if y>0 else 1.917),18.871),(11.469,.545,1.667),
                .163,c.iron[6])
    b.lathe((-5.622,-7.117,11.895),[(0.,2.174,c.sky[2]),(2.17,2.194,c.sky[3]),
         (2.337,1.832,c.gold[3]),(4.854,1.681,c.iron[4])],16,-Y)
    for i in range(2):
        a=Vector((cos(.559+i*pi),0.,sin(.559+i*pi)))
        p=Vector((-5.622,-10.716,11.895))
        b.bore(p,p+a*6.496,.391,c.iron[6],8)
        b.bore(p+a*5.999,p+a*7.294,.784,c.ash[4],9)
    b.lathe((7.666,1.349,7.394),[(0.,3.112,c.red[2]),(.557,3.423,c.gold[3]),
          (5.988,3.197,c.red[4]),(6.6,2.993,c.red[3]),(8.889,1.361,c.red[4]),
          (9.145,1.546,c.gold[3]),(9.911,1.457,c.gold[4]),(12.31,.604,c.iron[4])],18)
    b.bend([(7.666,1.349,19.634),(7.604,1.389,20.728),(6.934,1.474,21.712),
            (5.911,1.622,22.319),(1.165,1.731,24.172)],.423,c.gold[4],8)
    b.hoop((10.461,1.354,12.178),2.362,.416,c.iron[4],axis=Y)
    b.front((7.671,-1.938,10.943),(3.714,.411,2.477),.471,c.paper[4])
    for j in range(3):
        b.bore((2.014,-7.713-j*1.338,7.794),(11.571,-7.713-j*1.338,7.794),.408,c.iron[6],7)
        b.hoop((1.613,-7.713-j*1.338,7.867),.759,.275,c.iron[4],n=8,sides=5)
    b.finish()


def spares():
    b=trestle("Spares",28.816,6.344)
    b.eased((0.,-.014,6.688),(24.923,23.613,.788),1.443,c.juniper[1])
    for x,y,r,n,pal in ((-4.737,3.641,6.71,16,c.gold),(5.349,-1.333,3.883,10,c.iron)):
        p=Vector((x,y,8.216))
        b.hoop(p,r-.891,.928,pal[3],n=n*2)
        b.hoop(p,r-1.646,.381,pal[4],n=n*2)
        for j in range(n):
            a=tau*j/n
            v=ray(a)
            b.eased(p+v*r,(1.779,1.227,1.826),.166,pal[4],n=1,turn=Matrix.Rotation(a,3,"Z"))
        b.hoop(p,1.718,.633,pal[4],n=16)
        for j in range(5):
            v=ray(j*tau/5)
            b.bore(p+v*1.672,p+v*(r-.768),.576,pal[3],7)
    for i in range(6):
        x=-9.775+3.91*i
        b.hoop((x,-9.247,7.511),1.351,.448,c.iron[4],n=11,sides=6)
        b.bore((x,-9.247,7.117),(x,-9.247,9.537),.672,c.iron[5],10)
        b.bore((x,-9.247,9.537),(x,-9.247,10.428),1.051,c.gold[4],6)
    b.finish()


channel()
wheel()
gauge()
service()
spares()
export(MODELS/"northstar_furnishings"/"milltable.glb")
parts=[(node,-20.,6.4,0.) for node in ("Flume","ModelWheel","Gate")]
parts.extend((node,32.,6.4,0.) for node in ("Regulator","Needle"))
parts.extend([("Service",-29.744,-28.166,0.),("Spares",9.547,-28.166,0.)])
room_studio(scene,source,studio,c,"milltable",parts,camera=(31.,-131.,93.),
            focus=(-3.,-7.,9.853),depth=83,back=24.,wall=48,lens=47,width=1412,height=919)
