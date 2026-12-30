"""Quarry Practice. Basalt ribs carry a vaulted hall and the Boomruff carving."""

from math import pi
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_districts import lamp, nameboard, outline
from northstar_docks import barrel_roof, industrial_sash
from northstar_drummers import boomruff
from northstar_duluth import Lot
from northstar_housewares import X, Y, Z


def buttress(x,y,w,h):
    # Splayed like the cracked columns on the quarry face. Keyed into the sill.
    p=Vector((x,y,.031))
    b.lathe(p,[(0.,w*1.088,rock[2]),(4.451,w*1.109,rock[4]),
            (5.612,w,iron[1]),(h*.617,w*.902,rock[3]),(h*.641,w*.977,iron[2]),
            (h*.674,w*.953,iron[3]),(h-.91,w*.829,rock[4]),
            (h+.189,w*.878,m.sand[4])],6,smooth=False)
    cap.bore(p+Z*h,p+Z*(h+1.319),w*.862,m.snow[6],6,w*.773)


def sound(p,sign,paint):
    # Two mirrored banks of practice lights. The dampers echo the fan.
    b.front(p,(12.381,2.143,18.51),2.1,iron[2])
    b.front(p-Y*.911,(11.636,1.322,17.476),1.617,paint[2])
    b.bore(p-Y*1.234,p-Y*2.018,2.341,m.gold[4],18)
    b.bore(p-Y*2.017,p-Y*2.66,1.932,m.cream,16)
    for i in range(3):
        a=p+Z*(i*3.773-3.773)
        b.bore(a+X*(sign*4.511)-Y*1.337,a+X*(sign*4.511)-Y*2.11,.741,paint[5],9)
    for k in (-1,1):
        for j in range(2):
            b.arch(p.x,p.y-1.584,p.z,4.717+j*2.512,.714,.731,
                   paint[5] if j else m.gold[4],start=pi*(.217 if k==1 else 1.217),
                   end=pi*(.783 if k==1 else 1.783),count=14)


def facade():
    for x,w,h in ((9.817,4.897,30.373),(24.686,3.374,27.317),
                  (55.314,3.374,27.317),(85.428,5.363,30.373)):
        buttress(x,10.393,w,h)
    for x in (17.838,62.913):
        lamp(b,m,x,12.614,16.747)
    industrial_sash(m,72.639,13.528,7.918,13.818,13.639,
                    rows=3,posts=3,lit=True,frame=m.lime)
    for x in (9.873,25.238,70.691,86.152):
        industrial_sash(m,x,13.614,26.867,8.518,4.914,frame=iron,lit=x<41.)
    m.door_at(13.677,double=True,paint=m.red,trim=m.milk,glass=m.warm)
    m.shed((22.738,4.387,57.262,14.261),28.613,2.621,iron,trim=m.sand)
    nameboard(b,m,"PRACTICE",40.,4.612,26.373,1.031,iron[2],m.cream)
    for x,paint,s in ((24.737,m.red,-1),(55.263,m.blue,1)):
        sound(Vector((x,7.937,15.028)),s,paint)
    # A radial oak soundboard leaves room for the outstretched fan.
    p=Vector((40.,9.911,47.178))
    b.bore(p+Y*2.417,p-Y*.734,16.321,iron[1],32)
    b.hoop(p-Y*.811,15.937,.792,m.sand[4],Y,n=32,sides=7)
    boomruff(m,p.x,9.921,p.z)
    for s in (-1,1):
        a=.502 if s>0 else pi+.811
        for j in range(3):
            r=18.664+j*3.266
            b.arch(p.x,10.981,p.z-3.467,r,1.43,1.754,
                   m.sand[3+j],start=a-.982,end=a-.311,count=10)


m=Lot("echohall","Quarry Practice",96,64)
b,cap,iron,rock=m.b,m.cap,m.jet,m.ledge
rect=(5.411,14.141,90.589,57.824)
m.shell(rect,34.238,m.jet,trim=m.sand,step=11.713,row=4.014)
m.returns(rect,[8.791],m.sand,w=10.983,h=15.828,arch=True,spacing=15.496)
for x in (5.643,90.357):
    for y in (15.316,34.646,55.912):
        buttress(x,y,3.656,32.819)
outline(b,cap,rect,32.821,2.336,iron[3],over=2.119)
barrel_roof(m,(3.245,10.174,92.755,60.872),34.871,22.469,m.plum,7,glass=True)
facade()
m.finish()
