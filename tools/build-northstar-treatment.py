"""Six-slot Minnesota recovery cabinet with paired status beacons."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Returning light")
c=HousePaint()
from northstar_care import console, heart


def cabinet():
    b=Joinery("Cabinet",c)
    shell=c.ivory
    coral=c.plum
    blue=c.teal
    metal=c.iron
    b.eased((0,2.669,.519),(29.758,23.178,1.038),2.807,metal[1],n=5)
    b.eased((0,2.73,1.426),(31.289,23.369,1.316),2.778,metal[3],n=5)
    b.eased((0,2.58,3.396),(31.636,23.717,3.886),3.108,coral[3],n=5)
    b.eased((0,2.58,4.845),(31.764,23.887,.602),3.188,coral[5],n=5)
    b.eased((0,2.962,14.812),(30.803,17.928,20.782),3.428,shell[2],n=5)
    b.eased((0,3.584,14.986),(31.489,16.617,20.473),3.285,shell[4],n=5)
    b.eased((0,2.95,24.261),(31.548,20.969,1.162),3.816,coral[3],n=6)
    b.eased((0,2.804,27.147),(31.758,21.689,5.464),4.273,shell[5],edge=1.371,n=6)
    b.eased((0,3.037,29.606),(30.606,20.739,1.144),4.136,shell[4],edge=.39,n=6)
    b.eased((0,3.234,30.215),(28.857,18.873,.638),3.755,shell[6],n=6)
    b.eased((0,3.417,30.529),(24.338,14.047,.389),3.615,shell[3])
    b.eased((0,3.417,30.765),(23.717,13.314,.327),3.511,shell[5])
    heart(b,(0,3.45,30.893),5.85,coral[3],coral[5],Z)
    for s in (-1,1):
        for i in range(7):
            b.eased((s*8.605,3.332+(i-3)*1.415,30.939),(3.336,.712,.182),.322,shell[1],n=2)
            b.eased((s*8.605,3.317+(i-3)*1.415,31.037),(2.856,.416,.072),.196,metal[3],n=2)
        # Two recessed cylinders, each with three individually rimmed
        # windows and a vertical indicator strip on the rounded shroud.
        x=s*12.386
        b.lathe((x,-5.059,5.177),[(0,2.73,shell[3]),(.772,2.935,shell[4]),
                (1.16,2.856,metal[5]),(1.43,2.502,blue[3]),(17.567,2.442,blue[4]),
                (17.91,2.692,shell[2]),(18.584,2.788,shell[4])],20)
        for j in range(3):
            h=8.738+j*6.035
            b.front((x,-7.306,h),(3.683,1.124,5.45),1.613,shell[5],4)
            b.front((x,-7.947,h),(2.944,.514,4.852),1.307,blue[2],4)
            b.front((x,-8.219,h),(2.399,.29,4.188),1.156,blue[5],3)
            b.front((x,-8.386,h-.255),(1.762,.14,2.849),.844,c.cool,3)
            b.front((x-.466,-8.491,h+.73),(.369,.187,1.371),.156,shell[7],3)
        b.bore((s*15.101,-4.866,6.166),(s*15.101,-4.866,22.646),.271,metal[5],9)
        for h in (5.861,23.198):
            b.bore((s*14.257,-4.852,h),(s*15.111,-4.852,h),.408,metal[4],9)
        for i in range(6):
            b.box(s*15.69,3.139,8.771+i*1.265,.269,7.792,.616,metal[3])
        for i in range(4):
            b.front((s*(10.384+i*1.119),-9.243,2.973),(.418,.321,1.839),.184,coral[2])
        b.front((s*11.189,-7.234,27.137),(4.327,1.782,3.442),1.364,coral[3],3)
        b.front((s*11.189,-8.116,27.137),(3.411,.454,2.445),1.146,coral[4],3)
        b.bore((s*11.189,-8.156,27.137),(s*11.189,-8.563,27.137),.827,c.berry,12,.636)
    # Recess the moving lamps just in front of the black glass.
    b.front((0,-7.868,26.804),(16.383,1.22,5.632),2.367,shell[2],4)
    b.front((0,-8.586,26.804),(15.715,.712,4.775),1.813,metal[2],4)
    b.front((0,-8.967,26.804),(14.589,.254,3.837),1.638,metal[1],4)
    for i in range(9):
        b.front(((i-4)*1.476,-9.126,26.828),(.963,.101,1.819),.33,blue[2],2)

    # Axis faces the camera. The live overlay sits at -7.59, between
    # the centre wells and the narrow silver rims, never painted into them.
    b.front((0,-5.994,14.571),(18.804,2.02,19.182),2.189,shell[6],5)
    b.front((0,-6.953,14.788),(17.326,.881,18.531),2.686,metal[3],4)
    b.front((0,-7.386,14.803),(16.888,.182,18.029),2.392,metal[2],4)
    for s in (-1,1):
        x=s*4.041
        for j in range(3):
            h=20.808-j*6.035
            b.lathe((x,-7.421,h),[(0,2.946,metal[3]),(.537,2.979,metal[4]),
                    (.783,2.856,shell[5]),(.849,2.627,shell[6]),(.664,2.443,metal[4]),
                    (.336,2.272,blue[2]),(.095,2.204,metal[1])],22,-Y)
            for a in (pi/2,pi*1.5):
                b.bore((x,-8.068,h+sin(a)*2.722),(x,-8.423,h+sin(a)*2.722),.139,blue[5],7)
            b.hoop((x,-7.562,h),1.939,.061,blue[2],Y,18,5)
            b.front((s*7.942,-7.493,h),(.514,.141,2.089),.249,blue[5],2)
    b.eased((0,-8.656,5.466),(19.864,6.186,.973),1.691,shell[4])
    b.eased((0,-8.756,5.951),(18.117,5.262,.366),1.536,shell[2])
    b.eased((0,-9.557,6.164),(16.032,3.074,.199),1.423,metal[2])
    for x in range(-7,8):
        b.box(x,-9.589,6.272,.353,1.974,.149,metal[4])
    b.front((0,-9.286,3.091),(14.637,.68,2.478),.934,coral[2])
    for i in range(6):
        b.front(((i-2.5)*2.117,-9.692,3.105),(1.366,.221,.772),.351,c.cream)
    b.finish()


def console_stack():
    b=Joinery("Console",c)
    s=c.ivory
    t=c.teal
    for z,w,d,h,ink in [(.501,13.546,12.739,.998,c.iron[2]),(1.651,14.961,13.891,1.722,s[3]),
                        (2.785,14.829,13.947,.744,c.plum[3]),(6.699,14.346,13.491,7.863,s[4]),
                        (10.838,15.678,15.121,.955,s[5]),(11.287,15.052,14.372,.654,s[3])]:
        b.eased((0,0,z),(w,d,h),1.381,ink)
    b.front((0,-6.789,6.987),(11.938,.671,5.529),1.146,s[2])
    b.front((0,-7.137,6.958),(10.975,.383,4.661),.815,s[6])
    b.front((0,-7.331,7.692),(7.153,.345,1.072),.433,t[2])
    b.front((0,-7.524,7.453),(6.621,.281,.354),.142,t[4])
    b.eased((0,2.137,14.019),(6.829,4.699,5.521),1.044,c.iron[3])
    b.eased((0,2.016,14.527),(7.083,4.971,1.481),1.188,t[4])
    b.eased((0,1.952,19.11),(14.17,6.957,10.787),1.461,t[2])
    b.eased((0,1.404,19.24),(14.887,5.964,11.554),1.375,t[4])
    console(b,0,-1.871,19.687,15.279,11.545,c,"ports")
    b.eased((0,-4.213,11.923),(12.884,5.116,.723),.624,t[1])
    for x in (-4.247,-2.174,.036):
        b.lathe((x,-4.357,12.248),[(0,.847,s[2]),(.324,.894,s[4]),(.502,.721,c.cool)],10)
    b.lathe((3.651,-4.231,12.286),[(0,1.751,c.iron[4]),(.341,1.813,s[6]),
           (.572,1.163,c.plum[3]),(.834,1.111,c.plum[5]),(1.291,.81,c.berry)],16)
    b.finish()


cabinet()
console_stack()
export(MODELS/"northstar_furnishings"/"treatment.glb")
room_studio(scene,source,studio,c,"treatment",[("Cabinet",-8,0,0),("Console",16,-8,0)],
            camera=(17,-87,45),focus=(0,0,13.781),lens=50,depth=56,back=16,wall=36,
            width=1392,height=923,samples=16)
