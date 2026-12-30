"""Norek's Duluth rink. Curved steel, lake glass and twin harbor lights."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import bead, ramp, ray
from northstar_districts import nameboard
from northstar_duluth import Lot
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes

m = Lot("icearena", "Norek's ice arena", 96, 64)
c, b, cap = m.c, m.b, m.cap
slate, gold, enamel, snow, red = m.jet, m.gold, m.milk, m.snow, m.red
rink = ramp("Rink blue","111935 13274e 1a396b 1e4d86 2d71a9 408bac 6bbdce b5ecf2",.47,.26)
ice = ramp("Ice facets","133371 13578d 1d8dba 37b8d3 59ddd9 9bebee daffff f5ffff",.287,.21)


def vault():
    # Continuous segmental ribs, standing seams and flush glazed lights.
    def p(j, y, offset=0.):
        a = pi*j/24
        return Vector((48.-(45.12+offset)*cos(a), y, 32.85+(26.55+offset)*sin(a)))
    for j in range(24):
        for k, (y0,y1) in enumerate([(18.645,25.),(25.,39.),(39.,52.),(52.,61.81)]):
            glass = k in (1,2) and j in (6,7,16,17)
            ink = ice[3+j%2] if glass else rink[3+(j%3==1)]
            panel = [p(j,y0),p(j+1,y0),p(j+1,y1),p(j,y1)]
            b.prism([v-Z*1.071 for v in panel],Z*1.071,ink)
            if not glass:
                cap.prism([v+Z*.039 for v in panel],Z*1.36,snow[6])
            if glass:
                for f in (.333,.667):
                    y = y0+(y1-y0)*f
                    b.bore(p(j,y,.224),p(j+1,y,.224),.248,slate[3],6)
        if j>0:
            b.bore(p(j,18.641,.124),p(j,61.81,.124),.279,rink[5],7)
    for i,y in enumerate((18.686,25.,39.,52.,61.468)):
        b.bend([p(j,y,.368) for j in range(25)],1.026 if i in (0,4) else .769,enamel[5],9)
        cap.bend([p(j,y,.368)+Z*1.277 for j in range(25)],.954,snow[6],8)
    for i in range(2):
        # The end fanlights use transparent-looking glazed facets on both streets.
        y = 19.91 if not i else 60.904
        for j in range(24):
            tip = (48.,32.046)
            d,e = p(j,y),p(j+1,y)
            b.relief([tip,(d.x,d.z),(e.x,e.z)],y,.719,rink[2+j%3])
        for j in range(2,24,2):
            brace(b,(48.,y-.824,32.046),p(j,y-.824),.877,.815,enamel[3])
        b.bend([p(j,y-.941,-3.693) for j in range(25)],.513,rink[6],8)
        b.bend([p(j,y-.937,-6.731) for j in range(25)],.432,rink[6],7)
        b.box(48.,y-.847,33.14,90.776,1.782,1.63,enamel[4])
        if not i:
            b.eased((48.,15.581,32.402),(88.491,8.49,1.617),.421,rink[2])
            b.eased((48.,11.674,32.891),(56.032,1.174,1.003),.216,red[5])
            cap.eased((48.,15.811,33.477),(57.145,7.861,1.349),.615,snow[6])
        b.box(48.,y-.861,35.041,89.847,1.667,1.778,red[4])
    for x in (4.252,91.748):
        b.eased((x,40.,32.91),(3.62,43.96,3.634),.661,slate[2])
        b.eased((x,40.,33.81),(3.751,43.917,1.166),.511,red[5])
        cap.eased((x,40.,34.774),(3.661,43.27,1.43),.619,snow[6])


def rose():
    # Six machined arms on the front truss. The lamp is one star-shaped
    # solid, with alternating face colors along the cast-glass edge.
    center = Vector((48.,16.844,47.821))
    b.lathe(center,[(0.,12.44,slate[1]),(.842,12.51,slate[3]),(1.263,12.21,gold[4]),
             (1.419,11.946,enamel[5]),(1.665,11.205,rink[1]),(1.69,9.187,rink[2])],32,axis=-Y)
    b.hoop(center-Y*1.542,10.811,.354,ice[3],Y,n=36)
    center -= Y*1.942
    for i in range(6):
        a = i*tau/6
        direction = X*sin(a)+Z*cos(a)
        tangent = X*cos(a)-Z*sin(a)
        b.bore(center,center+direction*11.241,1.151,ice[5],6,.513)
        for s in (-1,1):
            u = tangent*s
            lo = center+direction*5.614
            q = center+direction*8.839+u*3.151
            b.bore(lo,q,.682,ice[6],6,.417)
            q = center+direction*4.471+u*2.287
            b.bore(center+direction*2.862,q,.521,ice[6],6,.319)
            core = center + direction*5.184 - Y*1.111
            b.panel([center+u*1.24,center+direction*11.492,core],ice[7] if s>0 else c.cool)
        bead(b,center+direction*10.873,direction*2.612,.986,ice[4:6],6)
    b.bore(center-Y*.66,center-Y*2.201,2.319,gold[4],6,1.954)
    b.bore(center-Y*2.211,center-Y*2.739,1.741,c.cream,6,1.192)


def lantern(x, port):
    # Lens, gallery, conical cap and ventilator repeat the pair inside.
    center = Vector((x,9.67,0.))
    paint = red if port else m.glaze
    b.lathe(center,[(.008,9.025,slate[1]),(2.74,8.966,slate[3]),
                    (3.185,8.09,slate[4]),(10.261,7.52,enamel[5]),
                    (14.158,7.31,paint[5]),(27.714,6.77,enamel[5]),
                    (28.619,8.,paint[2]),(29.893,8.233,paint[4]),
                    (30.613,8.263,slate[3]),(30.963,5.121,slate[4]),
                    (32.481,5.221,paint[4]),(39.934,5.021,m.warm if port else c.cool),
                    (40.624,6.448,slate[3]),(41.339,6.571,enamel[4]),
                    (45.766,1.118,paint[4]),(47.129,.977,gold[4]),
                    (47.417,.488,gold[6])],16,smooth=False)
    for j in range(8):
        r = ray(tau*j/8+.391)
        for h,radius,span,thick in [(30.428,7.943,3.839,.211),(32.21,5.069,8.329,.348)]:
            p = center+r*radius+Z*h
            b.bore(p,p+Z*span,thick,slate[2],6)
    for z in (32.615,34.07):
        b.hoop(center+Z*z,7.942,.205,slate[3],n=16,sides=6)
    for z in (34.883,37.691):
        b.hoop(center+Z*z,5.068,.144,slate[2],n=16,sides=6)
    m.port(center-Y*7.093+Z*20.934,2.866,gold,lit=True)
    cap.lathe(center,[(41.133,6.455,snow[4]),(41.919,6.584,snow[5]),
                      (46.52,1.188,snow[6])],16,smooth=False)
    cap.hoop(center+Z*34.422,7.941,.272,snow[6],n=16,sides=6)


def trophy(x, y, z):
    b.front((x,y,z),(12.3,1.469,16.21),2.378,rink[1])
    b.front((x,y-.636,z),(11.019,.751,14.82),1.726,m.pane[3])
    center = Vector((x,y-2.213,z))
    b.eased(center-Z*4.631,(8.328,4.574,1.626),.356,m.ledge[1])
    b.lathe(center,[(-4.22,2.509,gold[3]),(-3.613,2.362,gold[4]),
            (-2.813,.714,gold[3]),(-1.713,.752,gold[5]),(-1.59,1.031,gold[3]),
            (-1.018,2.183,gold[4]),(.737,2.94,gold[5]),(3.145,3.231,gold[4]),
            (3.338,3.617,gold[3]),(3.913,3.588,gold[6]),(3.894,3.047,gold[2])])
    for side in (-1,1):
        b.hoop(center+X*side*3.389+Z*1.284,1.444,.347,gold[4],Y,n=13)
    star(b,center-Y*3.11+Z*1.387,1.42,gold)


def entrance():
    block = (4.278,12.281,91.722,59.464)
    m.shell(block,32.111,m.plum,trim=enamel)
    m.returns(block,[10.641],rink,spacing=12.82,w=9.112,h=16.41)
    for x in (23.778,56.522,72.266):
        panes(b,x,11.918,7.889,9.21,17.5,enamel,x!=56.522,False)
    for x in (29.852,50.17):
        b.front((x,10.251,15.815),(2.572,4.413,30.843),.414,rink[2],2)
        b.front((x,7.91,15.642),(.912,.67,27.381),.214,ice[4],1)
    m.door_at(11.563,paint=rink,trim=enamel,double=True,glass=ice[3])
    trophy(64.368,10.645,14.526)
    # A projecting ticket canopy with inset bulbs. Keep the open sill
    # aligned to the player's real arrival square, left of the trophy.
    b.eased((47.91,7.423,25.368),(48.43,11.212,2.376),.711,slate[2])
    for i in range(19):
        x = 25.731 + 2.441*i
        b.bore((x,2.38,25.47),(x,1.35,25.47),.454,m.warm if i%3 else c.cream,8)
    cap.eased((47.83,5.61,26.82),(48.361,7.252,.993),.461,snow[6],n=2)
    nameboard(b,m,"GYM",40.,5.02,30.251,1.494,rink[1],c.cream,gold[4])
    for x in (22.514,57.371,68.124):
        star(b,(x,9.32,30.192),2.591,gold)
    for j in range(4):
        for k in range(2):
            x = 25.979+j*12.446 + 3.37*k
            b.bore((x,5.383,25.729),(x,5.383,29.881),.452,slate[3],6)
            b.bore((x,5.383,29.881),(x,10.78,33.212),.425,slate[2],6)


entrance()
vault()
lantern(10.769,True)
lantern(85.231,False)
rose()
m.finish()
