"""A double-sided Union Depot clock, split-flap wings and live ICE placard."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Glacier Line • Union Depot clock")
c=HousePaint()


from northstar_rail import clock_face, compass, enamel, studio_view


enamel(c)
t=c.tin
a=c.gold
i=c.iron


from northstar_housewares import channels


def drum(b):
    b.lathe((0,0,28.754),[(-4.419,10.476,t[2]),(-4.139,11.234,a[4]),
                          (-3.622,11.602,a[5]),(-3.365,11.496,t[2]),
                          (3.365,11.496,t[3]),(3.622,11.602,a[5]),
                          (4.139,11.234,a[4]),(4.419,10.476,t[2])],axis=Y,n=40)
    for side in (1,-1):
        b.rotation=Matrix.Rotation(pi if side<0 else 0.,3,"Z")
        b.lathe((0,-4.249,28.754),[(0,10.623,a[3]),(.412,10.394,a[5]),(.541,9.881,t[1]),
                              (.622,9.291,c.pan[6])],axis=-Y,n=40)
        for j in range(24):
            angle=j*tau/24
            v=Vector((sin(angle),0,cos(angle)))
            mid=Vector((0,-5.056,28.754))
            w=.277 if j%2==0 else .111
            m=7.078 if j%6==0 else (7.683 if j%2==0 else 8.302)
            b.bore(mid+v*m,mid+v*8.686,w,c.claret[3] if j%6==0 else t[1],7)
        compass(b,(0,-5.019,25.759),1.965,a)
        b.bore((0,-5.108,28.754),(0,-5.713,28.754),.784,c.claret[4],13,.591)
    b.rotation=Matrix.Identity(3)
    for j in range(9):
        x=j-4
        z=39.447-x*x*.084
        b.lathe((1.407*x,0,z),[(0,.621,a[2]),(2.012-.241*abs(x),.598,a[4]),
                  (4.093-.472*abs(x),.444,a[5]),(4.721-.581*abs(x),.101,a[6])],n=8)


def board(b,x,k):
    b.front((x,-3.141,13.924),(15.599,5.702,23.329),1.264,t[1])
    b.front((x,-5.995,13.917),(14.954,.558,22.779),.748,a[3])
    b.front((x,-6.381,13.946),(14.323,.49,22.122),.718,t[2])
    b.eased((x,-2.421,25.679),(15.856,9.349,.958),.72,a[4])
    for row in range(7):
        z=22.883-row*2.783
        b.front((x,-6.676,z),(12.589,.593,2.607),.297,i[1])
        for col in range(5):
            u=x+(col-2)*2.343
            b.box(u,-6.983,z,2.107,.366,2.128,i[2])
            b.box(u,-7.193,z,1.019+.267*((col+row+k)%3),.217,1.121,
                  c.claret[5] if col==4 and row%2 else c.pan[5+row%2])
            b.box(u,-7.302,z-.066,1.871,.142,.243,i[0])


def station_clock():
    b=Joinery("Clock",c)
    for h,d,w,z,m in [(1.658,15.183,63.824,.842,i[2]),(.682,14.372,63.463,1.963,a[4]),
                      (1.092,14.083,63.124,2.941,t[2]),(16.863,8.471,62.738,11.182,t[3])]:
        b.eased((0,0,z),(w,d,h),.758,m)
    for s in (-1,1):
        board(b,s*23.267,s)
        for j in (-1,1):
            b.front((s*13.587,-5.081*j,15.312),(2.616,3.39,25.519),.831,t[2])
            b.front((s*13.587,-6.666*j,14.311),(.863,.893,19.817),.264,a[4])
        b.lathe((s*13.587,0,26.141),[(0,2.241,t[2]),(1.523,2.279,a[4]),(1.887,1.414,t[1]),
                  (2.841,1.789,c.lit),(5.617,1.421,c.glaze),(6.621,.241,a[4])],n=12)
        for x in range(5):
            b.front(((x+.664)*s*2.364,-4.771,10.869),(1.361,1.623,12.779),.663,t[2])
        b.front((s*23.267,3.986,11.896),(14.994,1.2,16.781),.981,a[3])
        b.front((s*23.267,4.563,11.962),(14.284,.838,16.172),.891,c.pan[5])
        for j in range(5):
            b.box(s*23.267,4.963,6.22+j*2.69,9.35+1.84*cos(j),.438,.533,t[2])
    b.front((0,-5.442,10.831),(9.777,1.611,10.612),2.233,t[1])
    compass(b,(0,-6.277,10.786),5.014,a)
    drum(b)
    b.finish()


def signal():
    b=Joinery("Ice",c)
    b.front((0,-.123,14.166),(63.838,6.674,19.431),1.639,t[2])
    b.front((0,-3.751,14.166),(63.039,1.045,18.561),1.39,a[5])
    b.front((0,-4.175,14.166),(61.931,.952,17.134),1.036,c.claret[2])
    b.front((0,-4.713,14.323),(60.927,.573,16.139),.941,c.claret[3])
    channels(b,"ICE",10.073,14.282,10.49,[(-5.142,.986,i[1]),(-5.614,.841,c.glaze)])
    for s in (-1,1):
        for j in (1,-1):
            b.box(22.5*s,-1.371,22.72+j*1.176,11.02,5.816,.721,t[2])
        b.eased((s*22.718,0,.866),(12.743,14.908,1.714),.819,t[2])
        b.eased((s*22.718,0,2.007),(11.645,14.211,.774),.867,a[3])
        b.box(s*22.718,0,4.054,4.232,6.187,4.727,t[3])
        b.bore((s*22.718,-4.776,14.126),(s*22.718,-5.226,14.126),6.473,c.claret[1],18)
        for j in range(2):
            r=3.623+2.171*j
            b.bend([(s*22.718+cos(pi*k/12)*r,-5.678,13.735+sin(pi*k/12)*r)
                    for k in range(13)],.438,c.pan[6],sides=7)
        b.bore((s*22.718,-5.537,10.042),(s*22.718,-5.537,14.075),.548,c.pan[6],9)
        b.bore((s*22.718,-5.248,14.075),(s*22.718,-5.862,14.075),1.228,c.glaze,11)
        for x in (-3.44,3.44):
            b.box(s*22.718+x,-4.742,9.541,1.683,.817,.643,a[4])
    b.finish()


station_clock()
signal()
clock_face(c,"GrandDial",28.754,4.941,9.238,double=True)
export(MODELS/"northstar_rail"/"stationclock.glb")
clock_face(c,"LongHands",28.754,4.941,9.238,double=True,studio=True)
studio_view(scene,source,studio,c,"stationclock",
            [("Clock",-34,1,0),("GrandDial",-34,1,0),("LongHands",-34,1,0),
             ("Ice",34,-3,0)],(39,-168,79),(3,1,18.175),
            lens=44,width=1512,height=696,ground=False)
