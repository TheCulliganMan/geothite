"""Grand Marais and Headwaters pier furniture, fitted to 32-pixel timber bays."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, begin, export, ramp, ray
from northstar_housewares import HousePaint, Joinery, X, Y, Z


scene,source,studio=begin("Timber at the pier")
c=HousePaint()


wood=ramp("Weathered cedar","251c22 402b26 633e31 85573f aa7851 cc9a66 e3c78d",.86)


def line(b,start,end,drop,width,cord,twists=5):
    start,end=Vector(start),Vector(end)
    def at(t):
        return start.lerp(end,t)-Z*(drop*(4*t*(1-t)))
    axis=(end-start).normalized()
    side=axis.cross(Z).normalized()
    step=twists*8
    for strand in range(3):
        path=[]
        for i in range(step+1):
            t=i/step
            a=(strand/3+twists*t)*tau
            path.append(at(t)+(Z*cos(a)+side*sin(a))*(width*.389))
        b.bend(path,width*.572,cord[3+strand],5)


def pier():
    b=Joinery("Crib",c)
    # The first plank starts at y=1, leaving a separate bronze edge.
    for z,d,h,k in [(-6.84,2.622,12.461,1),(-1.39,4.658,3.071,3),(.327,4.722,.724,4)]:
        b.eased((0,.71,z),(31.995,d,h),.191,wood[k],n=2)
    for j in range(4):
        y=-3.327-j*3.341
        b.eased((0,y,-.442),(31.895,3.27,1.118),.208,wood[2+j%3],n=2)
        for x in (-12.71,12.71):
            b.bore((x,y,.094),(x,y,.225),.233,c.iron[2],7)
    for j in range(4):
        b.eased((0,-14.181,-1.668-3.289*j),(31.991,3.68,3.247),.31,wood[3-min(j,2)],n=2)
    for s in (-1,1):
        for j in range(4):
            b.bore((s*13.67,-15.948,-1.63-3.28*j),(s*13.67,-16.19,-1.63-3.28*j),.387,
                   c.iron[3],6,.31)
        b.bore((s*11.383,-.452,-.635),(s*10.338,-15.061,-6.678),.781,wood[2],7)
    for height,sag,r in [(5.21,1.214,.394),(10.244,1.768,.501)]:
        line(b,(-15.641,.041,height),(15.641,.041,height),sag,r,c.wool,6)
    b.finish()


def pile():
    b=Joinery("Pile",c)
    b.lathe((0,0,0),[(-14.89,1.617,wood[0]),(.969,1.454,wood[2]),
        (1.524,1.468,c.iron[3]),(1.926,1.296,c.iron[2]),(10.681,1.183,wood[3]),
        (11.371,1.286,wood[4]),(11.498,1.486,c.iron[2]),(12.252,1.465,c.iron[3]),
        (12.386,1.328,c.gold[4]),(12.548,1.041,wood[5]),(12.563,.574,wood[4])],12,smooth=False)
    for z in (5.21,10.244):
        for s in (-1,1):
            b.hoop((0,0,z+s*.349),1.34,.326,c.wool[4],n=14,sides=6)
        b.bore((0,-1.468,z),(0,-1.921,z),.42,c.gold[3],7)
    b.lathe((0,-15.99,0),[(-17.658,1.338,wood[0]),(-6.883,1.362,wood[1]),
        (-5.228,1.448,wood[2]),(-2.278,1.417,wood[3]),(-1.91,1.684,c.iron[2]),
        (-.195,1.68,c.iron[3]),(.124,1.632,c.iron[2]),(.51,1.483,wood[4]),(.846,1.309,wood[5])],10,smooth=False)
    b.eased((0,-7.991,-.364),(2.179,14.633,1.694),.22,wood[3],n=2)
    b.eased((0,-7.76,.559),(.886,12.775,.324),.141,c.iron[3],n=2)
    for y in (-4.3,-12.71):
        b.bore((0,y,.657),(0,y,.981),.347,c.gold[2],7)
    b.finish()


def buoy():
    b=Joinery("Ring",c)
    p=Vector((0,-1.305,6.336))
    first=len(b.polys)
    for j in range(40):
        a=j*tau/40
        k=(j+2)%10
        color=c.ivory[6] if k<4 else c.red[4]
        low=[]
        for phi in [a,a+tau/40]:
            v=X*cos(phi)+Z*sin(phi)
            r=1.31 if k<4 else 1.24
            loop=b.verts(p+v*4.593+(v*cos(tau*i/10)-Y*sin(tau*i/10))*r for i in range(10))
            if low:b.connect(loop,low,color)
            low=loop
    b.polished.extend(range(first,len(b.polys)))
    for j in range(4):
        a=j*pi/2
        path=[]
        for i in range(11):
            theta=a+i*pi/20
            path.append(p+(X*cos(theta)+Z*sin(theta))*(5.652+.66*sin(pi*i/10)))
        b.bend(path,.177,c.wool[5],6)
    b.bend([p+Z*4.791+Y*1.24,p+Z*5.978+Y*1.24,p+Z*5.978-Y*.632,
            p+Z*5.36-Y*.991],.178,c.iron[3],7)
    b.finish()


def fender():
    b=Joinery("Fender",c)
    b.lathe((0,-15.889,0),[(-8.448,.68,c.iron[2]),(-7.633,1.779,c.teal[2]),
        (-6.891,1.942,c.teal[3]),(-5.839,1.941,c.ivory[4]),(-2.388,1.881,c.teal[4]),
        (-1.43,1.868,c.ivory[6]),(-.73,1.789,c.teal[4]),(-.148,1.407,c.teal[3]),
        (.337,.81,c.teal[2]),(1.182,.54,c.iron[3])],16)
    path=[]
    for j in range(16):
        t=j/15
        path.append(Vector((0,-16.227+16*t,.862+4.19*t-.799*sin(t*pi))))
    b.bend(path,.229,c.wool[4],7)
    b.hoop((0,0,5.21),.764,.193,c.wool[4],X,12,6)
    b.finish()


def walk():
    b=Joinery("Plank",c)
    for i in range(6):
        x=-16+(i+.5)*32/6
        b.eased((x,16,-.46),(5.241,30.055,2.28),.228,wood[3+(i*7)%3],n=2)
        for y in (2.22,29.621):
            b.bore((x,y,.624),(x,y,.799),.269,c.iron[2],7)
    b.box(0,31.521,-.375,31.996,.948,2.106,wood[2])
    b.finish()


def medal():
    b=Joinery("Bearing",c)
    b.lathe((0,0,0),[(.27,7.439,c.juniper[1]),(.751,7.39,c.gold[4]),(.838,7.13,c.gold[5]),
        (.866,6.85,c.juniper[3]),(.874,5.899,c.juniper[1])],32)
    for j in range(16):
        v=ray(j*tau/16)
        b.bore(v*6.377+Z*.871,v*6.377+Z*.941,.143 if j%2==1 else .21,c.gold[4],7)
    for j in range(8):
        a=j*pi/4
        for s in (-1,1):
            point=ray(a)*(5.899 if j%2==0 else 3.989)+Z*.914
            base=ray(a+s*.39269)*1.798+Z*.914
            b.panel([Z*.989,point,base] if s>0 else [Z*.989,base,point],
                    c.gold[4] if s>0 else c.ivory[5])
    b.finish()


def beacon(name, enamel, glass, fluted):
    """The dark collar sleeves the last inch of the native piling."""
    b = Joinery(name, c)
    b.lathe((0, 0, 0), [
        (1.68, 1.69, c.iron[2]), (2.59, 1.73, enamel[2]),
        (2.93, 1.78, c.gold[4]), (3.24, 1.43, enamel[3]),
        (5.47, 1.27, enamel[4]), (6.24, 1.37, c.ivory[5]),
        (6.68, 1.33, enamel[3]), (7.73, 1.96, c.iron[2]),
        (8.08, 2.23, c.gold[4]), (8.49, 1.86, c.iron[2]),
        (9.26, 1.73, glass), (11.68, 1.71, glass), (12.19, 1.62, glass),
        (12.36, 2.22, c.gold[5]), (12.88, 2.36, enamel[2]),
        (13.53, 1.79 if fluted else 1.21, enamel[4]), (14.29, .68, enamel[3]),
        (14.74, .48, c.gold[4]), (14.91, .28, c.gold[5]),
    ], 12 if fluted else 8, smooth=False)
    for j in range(4):
        q = ray(j*pi/2+pi/4)*1.79
        b.bore(q+Z*8.24, q+Z*12.34, .139, c.iron[3], 6)
    if fluted:
        for z in (9.44, 10.39, 11.34):
            b.hoop((0, 0, z), 1.712, .105, c.ivory[4], n=16, sides=5)
    b.finish()


def mooring():
    b = Joinery("Hitch", c)
    b.lathe((0, 0, 0), [
        (1.68, 1.74, c.iron[2]), (2.58, 1.78, c.iron[3]),
        (2.92, 1.65, c.gold[3]), (3.17, 1.47, wood[2]), (6.05, 1.41, wood[4]),
        (6.33, 1.58, c.iron[2]), (6.71, 1.58, c.iron[3]), (6.88, 1.29, wood[5]),
    ], 10, smooth=False)
    path = []
    for i in range(41):
        a = tau*i/14
        path.append(ray(a)*1.61 + Z*(3.66 + i*.052))
    b.bend(path, .348, c.wool[4], 7)
    b.hoop((0, -1.549, 1.88), .942, .238, c.gold[3], Y, 15, 6)
    b.finish()


def dock_ladder():
    b = Joinery("SwimSteps", c)
    for side in (-1, 1):
        x = side*3.91
        bend = [Vector((x, .65, .3))]
        for i in range(13):
            a = pi*i/12
            bend.append(Vector((x, -1.38+2.03*cos(a), 3.28+2.03*sin(a))))
        bend.append(Vector((x, -3.41, -17.21)))
        b.bend(bend, .446, c.iron[6], 9)
        b.bore((x, .65, .45), (x, .65, 1.13), .885, c.iron[3], 10)
        b.bore((x, -3.41, -8.71), (x, -.17, -8.71), .388, c.iron[4], 8)
    for i in range(4):
        b.eased((0, -3.41, -1.38-4.5*i), (8.68, 1.96, .598), .18, c.gold[4], n=1)
    b.finish()


beacon("Cranberry", c.red, c.lit, False)
beacon("SeaGlass", c.juniper, c.cool, True)
mooring()
dock_ladder()
pier()
pile()
buoy()
fender()
walk()
medal()
export(MODELS/"northstar_furnishings"/"keelson.glb")

