"""The ranger, shovel crew and paddler on Duluth's east and west ramps."""

from math import cos, pi, sin, sqrt, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import ray
from northstar_districts import lamp, log_walls, outline, seamed_roof, shingled_pitch
from northstar_drummers import pipboom
from northstar_duluth import Lot
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate
from northstar_outpost import backpack, flask, paddle
from northstar_southslope import bay, trellis
from northstar_winona import flowers


def ranger():
    m=Lot("trailpost","Hill Ranger",64,64,24)
    b,cap,wood=m.b,m.cap,m.c.ash
    rect=(5.869,14.654,58.441,56.517)
    outline(b,cap,rect,.023,4.631,m.ledge[3],over=1.173)
    outline(b,cap,rect,4.313,1.877,m.ledge[4],over=1.291)
    log_walls(b,m,rect,5.781,23.126,wood,3.133,29)
    m.returns((4.518,13.412,59.913,57.798),[9.617],m.sand,w=10.41,h=12.621,arch=False)
    m.door_at(13.033,paint=m.sage,trim=m.sand,glass=m.cream)
    lamp(b,m,11.631,12.128,16.732)
    shingled_pitch(b,cap,m,(2.447,5.137,61.857,61.123),29.473,24.159,m.sage,
                   m.sage,m.sand,seed=33)
    # Braced gable beam and a compass point, visible from the trail.
    b.box(32.126,8.942,29.013,53.272,3.743,2.787,wood[3])
    for x in (7.642,37.428,56.781):
        b.bore((x,8.219,2.821),(x,8.219,28.712),1.244,wood[3],8)
        b.bore((x,8.219,.033),(x,8.219,4.866),1.892,m.ledge[4],8)
        for k in (-1,1):
            if 3.<x+6.*k<61.:
                brace(b,(x,8.219,21.832),(x+6.172*k,8.219,28.471),1.53,1.671,wood[4])
    for x in (20.119,44.122):
        panes(b,x,7.873,30.692,6.417,6.137,m.sand,x<30.,False)
    m.port((32.077,7.391,37.193),6.181,m.sand,lit=False,bars=False)
    star(b,(32.077,6.527,37.193),5.718,m.gold)
    pipboom(m,46.733,11.224,17.423,.982)
    b.eased((47.158,10.191,8.741),(17.449,5.817,1.131),.436,m.sand[3])
    # A sharpened carpenter's pencil along the frame's gutter.
    q=Vector((40.73,9.136,9.814))
    b.lathe(q,[(0.,.488,m.plum[4]),(1.628,.492,m.plum[5]),(2.431,.514,m.zinc[5]),
            (10.837,.496,m.wheat[5]),(12.039,.211,m.sand[6]),(12.474,.037,m.jet[1])],6,X)
    backpack(b,(45.371,5.486,.024),m.red)
    m.stack(12.,39.,34.361,52.839,m.ledge,2.829)
    m.finish()


def shovel(m,x,y):
    """A bent lip, steel wear strip and an open D grip can be read against the wall."""
    b,case=m.b,m.red
    p=Vector((x,y,.097))
    def on(t,u):
        return p+X*(u*6.322)+Y*(sin(pi*.839*t)*2.332-u*u*.816)+Z*(8.264*t)
    for i in range(8):
        for j in range(8):
            t,v=i/8.,j*.25-1.
            b.prism([on(t,v),on(t,v+.25),on(t+.125,v+.25),on(t+.125,v)],
                    -Y*.318,m.zinc[5] if i==0 else case[4])
    for j in range(5):
        u=j*.45-.9
        b.bend([on(t/8.,u)-Y*.384 for t in range(1,8)],.189,case[5],6)
        a=on(.05,u)
        b.bore(a,a-Y*.527,.174,m.jet[2],7)
    q=p+Y*3.644+Z*5.221
    d=Vector((.137,.128,1.)).normalized()
    b.lathe(q,[(0.,1.148,m.jet[3]),(4.276,1.117,m.jet[4]),(5.831,.833,m.zinc[4]),
            (16.411,.739,m.sand[4]),(16.617,.889,m.red[2]),(17.527,.824,m.red[4])],10,d)
    g=q+d*17.143
    b.bend([g+X*2.548+d*3.817,g+X*2.547+d*2.928,g,g-X*2.547+d*2.928,
            g-X*2.547+d*3.817],.469,case[4],8)
    b.bore(g+X*2.579+d*3.621,g-X*2.579+d*3.621,.647,m.jet[2],10)


def snowbank():
    m=Lot("snowbank","Hill House",64,64,24)
    b,cap=m.b,m.cap
    rect=(5.813,15.261,58.231,57.363)
    m.shell(rect,28.751,m.plum,trim=m.lime)
    m.returns(rect,[8.624],m.lime,arch=True,w=9.493,h=12.128)
    m.door_at(14.819,paint=m.blue,trim=m.lime,glass=m.warm)
    lamp(b,m,12.797,13.982,16.411)
    m.hip((3.321,12.089,61.113,60.327),29.913,13.446,m.jet,
          ridge=(.411,.122),trim=m.lime)
    # A half-story above the hall, with south sun on the two workroom sashes.
    b.box(24.,33.621,35.993,33.038,39.412,17.891,m.blue[2])
    for j in range(6):
        b.box(24.,13.84,29.519+j*2.711,32.667,1.271,2.628,m.blue[4+j%2])
    for x in (8.122,39.878):
        b.box(x,13.146,36.426,1.374,1.116,16.734,m.lime[5])
    seamed_roof(b,cap,m,(4.379,10.692,43.621,56.344),45.868,11.214,m.jet,m.lime)
    for i,x in enumerate((16.949,31.051)):
        panes(b,x,12.672,30.131,9.812,10.781,m.lime,i==1,False)
    m.port((24.,10.817,49.211),3.417,m.lime,lit=True)
    trellis(m,24.,15.111,27.836,24.554,11.474,m.blue,m.milk)
    bay(m,47.265,15.487,8.726,18.871,13.221,m.jet,m.lime,
        depth=4.631,light=False)
    shovel(m,44.719,3.437)
    p=Vector((55.317,5.547,.017))
    b.lathe(p,[(0.,2.236,m.jet[2]),(5.391,3.162,m.zinc[4]),(5.611,3.337,m.zinc[5]),
            (5.923,3.184,m.zinc[5]),(5.476,2.771,m.ledge[2]),(5.918,1.711,m.lime[5])],14)
    b.arch(p.x,p.y,p.z+5.213,3.773,.271,.472,m.jet[2],count=16)
    cap.bore(p+Z*5.76,p+Z*6.727,3.173,m.snow[6],16,2.212)
    flowers(b,cap,m.garden,m,8.472,9.662,2.173,7.811,m.sand,151)
    m.stack(43.,42.,30.124,49.184,m.brick,3.018)
    m.finish()


def dip_net(m,x,y,z):
    """Slack knotted mesh and the cap fished out on the return trip."""
    b,iron=m.b,m.jet
    p=Vector((x,y,z))
    b.hoop(p,6.281,.454,iron[3],Y,n=24,sides=7)
    for s in (-1,1):
        b.bend([p+Vector((s*3.933,0.,-4.941)),p+Vector((s*2.106,0.,-7.836)),p-Z*8.724],
               .381,iron[3],7)
    b.lathe(p-Z*8.311,[(0.,.713,m.gold[3]),(1.921,.727,iron[3]),(5.534,.583,m.sand[4]),
            (5.871,.721,m.sand[4]),(8.477,.677,m.glaze[3]),(8.883,.521,iron[2])],10,-Z)
    for turn in (-1,1):
        for i in range(-4,5):
            dx=i*1.323
            high=sqrt(6.294**2-dx**2)
            def point(v):
                a=high*v
                u=(a+dx)*.7071
                h=(dx-a)*.7071*turn
                sag=1.-(u*u+h*h)/6.294**2
                return p+Vector((u,sag*2.841,h-sag*1.538))
            b.bend([point(j/4.) for j in range(-4,5)],.139,m.lime[5],5)
    # Six stitched panels meet under the brass button.
    rotate(b,-.294,p-Z*3.738-Y*1.261)
    b.rotation=b.rotation @ Matrix.Rotation(-.317,3,"X")
    b.eased((0.,-2.788,-.214),(6.193,4.176,.517),1.992,m.blue[3],n=4)
    b.lathe((0.,0.,0.),[(0.,3.831,iron[1]),(.521,3.927,m.red[2]),
            (2.416,3.751,m.red[4]),(3.741,2.637,m.red[4]),(4.451,.677,m.red[5]),
            (4.884,.632,m.gold[4])],18)
    for i in range(6):
        v=ray(i*pi/3.)
        b.bend([v*r+Z*k for k,r in ((.087,3.872),(2.416,3.763),(3.741,2.671),
                (4.442,.512))],.111,m.red[3],5)
    star(b,(0.,-3.764,2.277),1.213,m.gold)
    rotate(b)


def east_wind():
    m=Lot("eastwind","Lakeside Home",64,64,24)
    b,cap=m.b,m.cap
    rect=(5.543,14.317,58.457,57.941)
    m.shell(rect,29.353,siding=m.glaze,trim=m.milk)
    m.returns(rect,[7.961],m.milk,arch=False,w=9.18,h=12.467)
    m.door_at(13.522,paint=m.red,trim=m.milk,glass=m.warm)
    lamp(b,m,12.781,12.739,17.387)
    trellis(m,24.,13.943,26.412,24.263,9.819,m.blue,m.milk,uprights=False)
    panes(b,46.313,13.492,7.331,16.676,15.121,m.milk,False,False)
    m.hip((2.174,10.314,61.826,60.687),30.592,15.132,m.blue,
          ridge=(.175,.433),trim=m.milk,seams=5.136)
    # A wheelhouse-style dormer and a pair of painted paddles in the tympanum.
    b.box(32.,26.723,36.274,33.684,28.614,13.217,m.glaze[3])
    seamed_roof(b,cap,m,(12.672,8.811,51.328,43.116),43.451,11.213,m.red,m.milk,6)
    for x in (21.671,32.,42.329):
        panes(b,x,11.971,31.394,7.628,9.749,m.milk,x!=32.,False)
    for s in (-1,1):
        paddle(b,1.294*s,47.324,8.861+.396*s,1.086,m.red,32.)
    b.bore((46.642,7.827,22.841),(46.642,13.775,22.841),.532,m.sand[3],8)
    dip_net(m,46.641,7.965,17.211)
    flask(b,(9.186,7.771,.023),m.wheat)
    m.stack(13.,41.,32.462,49.293,m.plum,2.916)
    m.finish()


{"trailpost":ranger,"snowbank":snowbank,"eastwind":east_wind}[sys.argv[sys.argv.index("--")+1]]()
