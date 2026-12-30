"""Two west-end neighbors. A hill climber's road bike and the crew cook's trivet."""

from math import cos, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_cycles import bicycle
from northstar_districts import lamp, seamed_roof, shingled_pitch
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes
from northstar_southslope import bay, trellis
from northstar_winona import flowers


def rider():
    m=Lot("hillclimb","The cyclist",64,64,24)
    b,cap=m.b,m.cap
    rect=(4.817,12.632,59.183,57.726)
    m.shell(rect,30.516,siding=m.sage,trim=m.milk)
    m.door_at(12.632,paint=m.wheat,trim=m.milk)
    for x in (10.287,35.801):
        lamp(b,m,x,11.723,14.192)
    m.returns(rect,[7.37],m.milk,w=8.516,h=12.174,spacing=14.612,arch=True)
    b.box(46.477,12.207,17.18,18.713,1.729,13.352,m.milk[3])
    bay(m,46.477,11.441,10.446,18.781,13.663,m.blue,m.milk,depth=3.743)
    trellis(m,24.,12.247,25.131,25.643,8.268,m.red,m.milk)
    shingled_pitch(b,cap,m,(2.5,8.44,61.5,60.552),31.922,18.813,m.sage,m.blue,m.milk,seed=857)
    m.stack(14.,44.,34.172,52.697,m.brick)
    p=Vector((32.,10.812,37.486))
    b.bore(p,p-Y*1.214,6.716,m.jet[3],20)
    b.hoop(p-Y*1.188,5.342,.619,m.wheat[5],Y,20,6)
    for j in range(10):
        a=tau*j/10.
        b.bore(p-Y*1.391,p-Y*1.391+(X*cos(a)+Z*sin(a))*5.151,.191,m.milk[5],6)
    b.bore(p-Y*1.238,p-Y*1.852,1.478,m.red[5],9)
    bicycle(b, 48.521, 5.681, m.glaze, m.jet, m.zinc, m.sand, m.gold, m.red)
    flowers(b,cap,m.garden,m,8.731,8.774,1.945,8.067,m.wheat,934)
    m.finish()


def kitchen_window(m):
    b,oak=m.b,m.sand
    x=46.219
    # A raised sash, a checkered sill cloth and a missing corner on the trivet.
    b.front((x,12.384,16.41),(21.276,2.719,19.391),.724,m.lime[5],2)
    b.front((x,11.372,16.417),(19.495,1.511,17.617),.457,m.jet[2],2)
    b.box(x,10.571,16.284,18.76,.27,16.826,m.warm)
    for j in (-1,1):
        b.box(x+j*4.658,10.281,20.681,8.784,.347,7.337,m.cream)
    b.box(x,10.058,16.482,20.113,1.231,1.253,m.lime[4])
    b.box(x,10.12,20.58,.596,1.174,8.487,m.lime[4])
    b.eased((x,7.324,6.673),(23.183,9.427,1.247),.546,oak[2],n=2)
    for k in (-1,1):
        u=x+k*7.866
        b.box(u,11.181,3.737,1.419,1.456,6.747,oak[2])
        b.bore((u,11.181,1.072),(u,3.413,6.533),.777,oak[3],6)
    for i in range(10):
        u=x+(i-4.5)*1.977
        b.box(u,6.317,7.357,1.984,7.729,.137,m.milk[5] if i%2==0 else m.red[6])
        for j in range(3):
            shade=m.red[4] if i%2 and j%2 else m.milk[5] if not(i%2 or j%2) else m.red[7]
            b.box(u,2.599,6.428-j*1.686,1.974,.284,1.729,shade)
    for i in range(2):
        b.eased((x,6.531,7.738+.948*i),(15.841+.572*i,6.328+.249*i,1.314),
                1.084,(m.sage if i==0 else m.milk)[4],n=3)
    b.eased((x,6.531,9.337),(16.839,6.934,.716),1.183,m.red[4])
    b.eased((x,6.531,9.721),(15.669,5.91,.488),1.118,m.sand[1])
    for j in range(3):
        for i in range(8):
            if j<2 and i>5:continue
            p=Vector((x+(i-3.5)*1.849,4.727+j*1.828,9.873))
            b.lathe(p,[(0.,.912,oak[2]),(.693,.863,oak[3+(i+j)%3]),
                       (.927+.176*sin(i*2),.648,m.wheat[4+i%2])],6,smooth=False)
    for s in (-1,1):
        b.hoop((x+s*8.831,6.531,9.447),1.068,.391,m.red[4],Z,10,5)
    m.shed((34.483,3.184,58.161,13.023),27.579,2.107,m.red,m.jet,5)


def foreman():
    m=Lot("hotdish","Foreman's house",64,64,24)
    b,cap=m.b,m.cap
    rect=(4.691,12.649,59.309,57.717)
    m.shell(rect,29.451,m.plum,trim=m.sage)
    m.door_at(rect[1],paint=m.red,trim=m.lime)
    m.returns(rect,[7.131],m.lime,w=9.411,h=12.643,arch=True)
    lamp(b,m,11.72,11.612,15.921)
    trellis(m,24.,12.41,25.146,23.148,8.898,m.sage,m.lime)
    kitchen_window(m)
    m.hip((2.893,9.737,61.107,60.629),30.562,14.653,m.jet,ridge=(.491,.231))
    b.box(37.733,23.497,36.99,25.486,19.474,15.33,m.sage[3])
    seamed_roof(b,cap,m,(23.377,11.461,52.089,34.188),44.918,8.848,m.sage,m.milk,5)
    for x in (32.276,43.19):
        panes(b,x,13.174,33.178,7.744,8.731,m.milk,x<40.,False)
    flowers(b,cap,m.garden,m,37.733,10.471,31.671,20.516,m.red,551)
    m.port((37.733,12.186,47.119),2.698,m.gold,lit=True,rivets=4)
    m.stack(14.,36.,33.97,54.238,m.brick,3.481)
    m.finish()


{"hillclimb":rider,"hotdish":foreman}[sys.argv[sys.argv.index("--")+1]]()
