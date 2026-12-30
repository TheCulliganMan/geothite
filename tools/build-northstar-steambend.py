"""Duluth Boat Builder. The Harbor House canoe takes shape over cedar ribs."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_canoe import hull
from northstar_districts import lamp, nameboard, outline, seamed_roof
from northstar_docks import industrial_sash, kettle
from northstar_duluth import Lot
from northstar_farmstead import brace
from northstar_housewares import X, Y, Z
from northstar_ironrange import round_stack
from northstar_navigation import rotate
from northstar_outpost import paddle
from northstar_shipyard import life_ring


def frame(x,y,z):
    """A strongback held in the portage shop's cradles, with half the planking off."""
    rotate(b,0.,(x,y,z))
    b.rotation=Matrix.Scale(1.634,3) @ Matrix.Rotation(.174,3,"X")
    for j in range(-7,8):
        u=j*.121
        path=[hull(u,i/11.,True) for i in range(-11,12)]
        b.bend(path,.229,m.sand[5] if j==2 else m.c.ash[3+j%2],7)
        for sign in (-1,1):
            p=path[0 if sign<0 else -1]
            b.bore(p+Z*.151,p+Z*.682,.176,m.gold[4],6)
    for s in (-1,1):
        # A fully planked far side. Three thin stringers stay visible through the ribs.
        for j in range(7 if s==1 else 2):
            for i in range(30):
                u,v=i/15.-1.,s*j/7.
                path=[hull(u,v),hull(u+1/15.,v),hull(u+1/15.,v+s/7.),hull(u,v+s/7.)]
                n=(path[1]-path[0]).cross(path[2]-path[1]).normalized()
                b.prism(path,n*.114,m.sand[3+j%2])
        for h,r,col in ((1.,.288,wood[2]),(.713,.158,wood[3]),(.381,.173,m.sand[3])):
            b.bend([hull(t/15.,s*h) for t in range(-15,16)],r,col,7)
        b.bend([hull(s,i/10) for i in range(11)],.327,wood[2],8)
    b.bend([hull(i/15.,0.) for i in range(-15,16)],.223,wood[3],7)
    rotate(b)
    for side in (-1,1):
        u=x+side*12.214
        for k in (-1,1):
            a=y+k*6.865
            for j in (-1,1):
                b.box(u+j*1.993,a,z*.492,1.617,1.614,z*.981,wood[2])
            b.eased((u,a,z-.628),(7.137,2.173,1.931),.289,wood[3],n=2)
        b.eased((u,y,z-.877),(2.493,17.826,1.774),.381,wood[4],n=2)
        b.bend([(u,y-7.714,z+2.216),(u,y-4.733,z-.073),(u,y+3.669,z+.122),
                (u,y+7.893,z+2.836)],.611,m.sage[3],8)
        # Iron jaws, threaded slide and bright wing screw.
        for k in (-1,1):
            p=Vector((u,y+k*7.324,z-.327))
            b.bore(p-Z*2.261,p+Z*1.237,.231,m.zinc[5],7)
            b.bore(p-Z*2.281-X*1.417,p-Z*2.281+X*1.417,.233,m.jet[3],7)




def works():
    rect=(6.474,14.417,59.618,56.663)
    m.shell(rect,36.642,siding=m.sage,trim=m.sand)
    m.returns(rect,[9.291],m.sand,w=10.411,h=13.164,arch=False)
    m.door_at(13.576,paint=m.red,trim=m.milk,double=True,glass=m.warm)
    lamp(b,m,26.742,12.776,16.871)
    lamp(b,m,53.258,12.776,16.871)
    for j in range(3):
        x=9.119+j*4.876
        for z in (8.131,23.816):
            b.box(x,13.376,z,5.327,2.123,1.621,wood[3])
        paddle(b,(j-1)*.091,15.492,11.941,1.732,(m.red,m.blue,m.wheat)[j],x)
    m.shed((23.178,4.261,56.822,14.367),26.791,2.149,m.jet,trim=m.sand)
    nameboard(b,m,"BOAT BUILDER",30.331,13.071,31.827,.848,m.jet[2],m.cream)
    seamed_roof(b,cap,m,(3.391,8.497,62.701,60.533),37.381,16.431,m.red,m.milk)
    m.port((33.046,8.678,43.641),5.644,m.sand,lit=True,bars=True)
    round_stack(m,14.,42.,36.461,55.376,3.441,m.brick)
    # Rear plank store and glazed shed. Daylight reaches the steam bending jig.
    rect=(58.284,29.147,122.861,58.862)
    m.shell(rect,34.773,m.brick,trim=iron)
    m.returns(rect,[9.318],m.jet,w=10.321,h=13.126)
    outline(b,cap,rect,33.911,1.366,iron[2],over=1.431)
    b.box(91.541,28.672,17.931,52.161,2.721,30.031,iron[1])
    for i in range(4):
        x=71.729+i*13.215
        industrial_sash(m,x,26.931,11.382,11.312,18.427,posts=2,rows=3,
                        lit=i in (0,1,3),frame=iron)
        for j in range(3):
            b.box(x,26.463,4.313+2.476*j,12.767,2.818,2.381,wood[3+j%2])
    m.hip((56.416,27.184,125.191,61.137),35.733,6.843,m.jet,ridge=(.792,.411))
    b.box(90.101,27.391,38.116,61.476,5.577,6.984,wood[3])
    for x in (79.824,100.375):
        b.bore((x,23.529,41.971),(x,22.777,41.971),.938,m.gold[4],8)
        b.box(x,24.637,38.627,1.373,1.216,6.826,wood[4])
    for i in range(3):
        x=69.549+i*20.551
        seamed_roof(b,cap,m,(x-10.293,23.311,x+10.293,58.796),41.973,6.717,m.sage,m.sand,5)
        b.box(x,39.791,37.861,18.516,28.672,8.614,iron[4])
        industrial_sash(m,x,24.966,36.684,16.667,4.517,posts=4,rows=1,frame=m.sand)


def canopy():
    for x in (60.172,120.911):
        b.box(x,6.537,16.273,2.24,2.26,32.546,wood[3])
        b.eased((x,6.537,3.246),(3.412,3.517,6.485),.647,iron[3],n=2)
        brace(b,(x,6.537,26.037),(x+(1 if x<90. else -1)*7.411,6.537,32.827),
              1.694,1.617,wood[4])
        b.bore((x,6.587,24.337),(x,17.471,33.631),.857,wood[3],7)
        b.box(x,16.577,32.471,1.837,23.112,1.842,wood[3])
    m.shed((57.114,3.631,124.137,30.934),35.675,2.641,m.red,m.sand,count=12)
    b.box(90.542,6.417,32.181,64.461,2.166,1.826,wood[4])
    life_ring(b,m,(60.118,4.871,21.378),6.141)
    for x in (77.241,106.413):
        lamp(b,m,x,9.572,27.613)
        b.bore((x,9.484,30.711),(x,9.484,33.349),.433,iron[3],8)
    for i in range(3):
        b.box(93.419,19.612,1.047+i*1.616,53.714-i*1.541,4.376,1.531,m.sand[3+i%2])


m=Lot("steambend","Boat Builder",128,64)
b,cap,iron,wood=m.b,m.cap,m.jet,m.c.ash
works()
canopy()
frame(94.497,14.243,5.667)
kettle(m,67.741,11.169)
m.finish()
