"""River chemistry worktop, specimen log, paired instruments and contact maps."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northstar | Field science")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen


def vial(b,x,y,h,ink,tall):
    b.lathe((x,y,h),[(0,1.63,c.iron[2]),(.43,1.779,c.teal[3]),(1.1,1.74,ink[2]),
             (1.37,1.912,ink[3]),(tall-1.46,1.933,ink[4]),
             (tall-1.225,1.89,ink[5]),(tall-.848,1.467,c.teal[6]),
             (tall,1.436,c.sky[6]),(tall+.13,1.79,c.iron[1]),
             (tall+1.126,1.789,c.iron[3]),(tall+1.307,1.48,ink[4])],16)
    b.bore((x,y,h+tall+1.294),(x,y,h+tall+1.416),1.167,ink[6],14)
    b.front((x,y-1.83,h+3.466),(2.395,.253,1.998),.266,c.paper[5])
    b.box(x,y-1.983,h+3.696,1.65,.105,.28,c.iron[2])
    for j in range(3):
        b.box(x-.658+j*.507,y-1.975,h+3.121,.22,.097,.381,ink[2])
    for i in range(4):
        b.bore((x+.636,y-1.89,h+tall-2.114-.44*i),(x+1.15,y-1.603,h+tall-2.114-.44*i),
               .073,c.sky[7],6)


def rack(b,x,y,z,n,inks):
    span=n*4.851+1.482
    b.eased((x,y,z+.556),(span,7.993,1.112),.719,c.teal[2])
    for s in (-1,1):
        b.eased((x+s*(span/2-.551),y,z+3.36),(.898,7.086,6.67),.34,c.teal[3])
        b.bore((x-span*.5,y+s*2.647,z+5.991),(x+span*.5,y+s*2.647,z+5.991),.342,c.gold[3],9)
    for i in range(n):
        vial(b,x+(i-(n-1)*.5)*4.851,y,z+1.116,inks[i],8.445-(i%2)*.986)


b=Joinery("Research",c)
bench(b,64,32,11,drawers=2)
rack(b,7.666,8.632,11,4,[c.juniper,c.teal,c.plum,c.sky])
journal(b,21.646,-4.728,11.064,1.104,-.113,c.teal)
pen(b,(29.353,-12.728,11.373),(.872,10.426,0),c.sun)
b.eased((-17.742,0,11.035),(27.758,21.816,.079),.92,c.juniper[2])
# The slide set and articulated microscope are shared with Rochester.
b.eased((5,-4.392,11.16),(13.487,13.79,.327),1.125,c.teal[1])
for i in range(2):
    for j in range(2):
        x,y=1.649+6.487*i,-7.843+6.617*j
        b.lathe((x,y,11.32),[(0,2.768,c.sky[3]),(.29,2.834,c.sky[5]),
                (1.547,2.849,c.teal[6]),(1.58,2.52,c.ivory[6]),
                (1.274,2.37,c.sky[5])],15)
        for k in range(4+i-j):
            v=ray(k*2.407+j*1.27)
            p=Vector((x,y,12.784))+v*1.184
            bead(b,p-.42*v,.822*v+Z*.272,.452,[c.leaf[2+i],c.leaf[4+j]],6)
b.lathe((23.728,8.127,11),[(0,3.696,c.teal[2]),(.586,3.884,c.teal[4]),
       (1.182,3.57,c.ivory[4]),(2.48,3.389,c.gold[4]),(2.718,2.881,c.iron[2])],16)
for i in range(3):
    p=Vector((23.728,8.127,13.41))+ray(i*tau/3)*.789
    pen(b,p,ray(i*tau/3)*1.89+Z*(7.014-i*.33),[c.plum,c.teal,c.sun][i])
b.finish()


def terminal(b,x,tuning):
    b.eased((x,3.21,7.959),(13.786,8.173,.917),.912,c.iron[3])
    b.front((x,3.864,12.939),(13.543,6.52,10.16),1.079,c.ivory[4])
    b.front((x,.797,13.351),(12.838,1.46,8.114),.891,c.iron[4])
    b.front((x,.236,13.317),(12.348,.81,7.619),.797,c.iron[0])
    b.front((x,-.116,13.313),(11.747,.474,7.085),.769,c.juniper[0])
    if tuning:
        for k in range(7):
            size=(1.61,2.345,4.335,3.867,2.79,3.381,1.144)[k]
            b.front((x-4.413+k*1.475,-.432,11+.5*size),(1.024,.216,size),.217,c.cool if k!=2 else c.lit)
    else:
        for k in range(3):
            b.box(x,-.366,11.258+2.047*k,10.753,.121,.145,c.teal[3])
        b.bend([(x+i*.416,-.486,13.17+sin(i*.578)*1.86+sin(i*.936)*.697) for i in range(-12,13)],.198,c.cool)
    b.eased((x,-3.805,7.889),(13.435,6.161,.795),.662,c.iron[3])
    for j in range(3):
        for k in range(7):
            b.eased((x-5.231+1.743*k,-2.042-1.723*j,8.392),(1.568,1.231,.358),.194,
                    c.ivory[5] if k!=6 else (c.teal[5] if j else c.plum[4]),n=1)


b=Joinery("Screens",c)
bench(b,32,16,7.5,count=2,drawers=1)
terminal(b,-7.473,False)
terminal(b,7.473,True)
b.finish()

b=Joinery("Readings",c)
bench(b,32,16,7.5,ink=c.walnut,top=c.ash,drawers=1)
frame(b,32,16,8,16.7,4.05,c.teal)
for x in [-12.06,11.71]:
    b.lathe((x,-3.75,7.501),[(0,2.112,c.iron[1]),(.475,2.254,c.gold[3]),
             (.64,1.949,c.gold[4]),(1.781,1.713,c.iron[3]),(1.913,1.473,c.iron[4])],16)
    b.box(x,-3.166,9.417,.238,1.199,.161,c.cream,-.45)
b.eased((0,-3.25,7.79),(17.228,5.62,.651),.721,c.iron[2])
for j in range(8):
    x=(j-3.5)*2.012
    b.eased((x,-3.25,8.294),(1.663,3.864,.731),.333,
            c.ivory[5] if j<6 else c.plum[4] if j==6 else c.teal[4],n=2)
b.finish()

export(MODELS/"northstar_furnishings"/"laboratory.glb")
from northstar_fieldlab import study
study(source,studio,c,"Readings",14,0,0)
room_studio(scene,source,studio,c,"laboratory",
            [("Research",-34,0,0),("Optics",-51.5,-4,11,0,.84),("Readings",14,0,0),("Screens",46,0,0)],
            camera=(14,-142,102),focus=(-2,0,12),lens=44,back=19,depth=92,width=1600,height=818,
            references={"revival":["Optics"]})
