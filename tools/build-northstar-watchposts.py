"""Portage check-in racks, book cupboards and field instruments."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Checkpoint stores")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen

from northstar_outpost import flask, paddle


def shelf(b,ink):
    bench(b,32,30,8.657,ink=ink,top=c.ash,drawers=1,wood=c.walnut)
    b.front((0,8.914,16.443),(28.72,1.426,16.366),.761,ink[2])
    for j in range(7):
        b.front(((j-3)*4.016,8.247,16.72),(3.875,.531,16.218),.331,ink[2+j%2])
    for sign in (-1,1):
        x=14.146*sign
        b.eased((x,4.814,16.881),(1.763,10.357,17.341),.337,ink[4])
        b.front((x,-.316,16.788),(.618,.491,15.87),.251,c.gold[3])
    b.eased((0,4.618,25.221),(30.561,10.992,1.276),.591,c.ash[4])
    b.eased((0,4.63,24.576),(30.362,10.84,.419),.618,c.gold[3])


def oars():
    b=Joinery("Oars",c)
    shelf(b,c.juniper)
    b.bore((-13.471,6.33,17.633),(13.471,6.33,17.633),.537,c.iron[3],10)
    for i,ink in enumerate((c.teal,c.red,c.sun,c.juniper)):
        x=(i-1.5)*6.36
        paddle(b,pi+(.14 if i%2==0 else -.14),16.497,3.159,1.207,ink,x)
        b.bore((x,6.51,17.633),(x,3.024,17.633),.281,c.ash[3],8)
        b.hoop((x,3.177,17.633),.782,.201,c.gold[4],n=12,sides=6)
    for i in range(4):
        b.hoop((-8.367,-6.754,9.143+i*.724),4.472-.178*i,.472,c.wool[3+i%2],n=23)
    b.folio((6.761,-7.115,8.661),12.753,8.418,1.321,c.teal,.116)
    pen(b,(4.267,-9.166,10.291),(5.717,5.177,0),c.red)
    b.finish()


def books(b,x,count,z):
    for j in range(count):
        ink=(c.teal,c.plum,c.oak,c.ash,c.sky,c.juniper)[(int(z)+j*5)%6]
        h=4.283+((j*7+int(z))%5)*.457
        b.book((x+j*2.04,3.913,z),(1.852,7.18,h),ink)


def archive():
    b=Joinery("Archive",c)
    shelf(b,c.walnut)
    b.eased((0,4.011,16.226),(27.557,9.346,1.143),.378,c.ash[4])
    for j in range(2):
        books(b,-12.271,13,8.668+j*8.169)
    journal(b,-4.05,-7.498,8.674,.957,-.129,c.juniper)
    pen(b,(3.345,-11.83,8.962),(1.939,9.731,0),c.teal)
    b.sprig((10.541,-7.746,8.714),2.829,c.plum)
    b.finish()


def cubbies():
    b=Joinery("Cubbies",c)
    shelf(b,c.juniper)
    b.eased((0,4.011,16.226),(27.557,9.346,1.143),.378,c.ash[4])
    for i in (-1,1):
        b.eased((i*4.327,4.028,16.472),(1.183,9.392,15.892),.231,c.walnut[4])
    for i in (-1,0,1):
        for j in range(2):
            x,z=i*8.697,8.735+j*8.179
            if i==1 and j==0:
                books(b,5.68,4,z)
                continue
            if i==-1 and j==1:
                for k in range(3):
                    b.folio((x,3.934,z+k*1.562),6.823,8.106,1.543,[c.red,c.juniper,c.sky][k],k*.033)
                continue
            ink=[c.ash,c.sky,c.juniper][(i+j)%3]
            b.eased((x,3.789,z+2.804),(7.296,7.93,5.613),.747,ink[3])
            b.eased((x,3.789,z+5.551),(7.41,8.097,1.002),.757,ink[4])
            b.front((x,-.263,z+3.175),(5.241,.44,2.473),.368,c.gold[4])
            b.front((x,-.506,z+3.175),(4.497,.137,1.854),.209,c.paper[5])
            b.box(x,-.593,z+3.164,2.784,.146,.326,c.walnut[2])
    for j in range(3):
        u=-9.746+6.356*j
        b.eased((u,-6.956,9.256),(5.623,8.696,1.151),.287,c.paper[4+j%2],n=2)
        b.eased((u,-4.943,9.951),(5.445,1.922,.287),.23,[c.red,c.teal,c.sun][j][4])
    flask(b,(9.877,-6.456,8.654),c.teal)
    b.finish()


oars()
archive()
cubbies()
export(MODELS/"northstar_furnishings"/"watchposts.glb")
parts=[(kind,32*(j-1),0,0) for j,kind in enumerate(("Oars","Cubbies","Archive"))]
for dx in (-32,0,32):
    parts.extend([("SideRoof",dx,0,0),("TrailLamp",dx,0,0)])
room_studio(scene,source,studio,c,"watchposts",parts,camera=(7,-109,69),focus=(0,-.12,18.072),
            lens=42,back=17.1,wall=56,depth=87,width=1568,height=912,samples=15,
            references={"gatehouse":["SideRoof","TrailLamp"]})
