"""Duluth harbor workshop. The radio watch sits just uphill from the lift."""
from math import pi, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import bead, ray
from northstar_districts import lamp, nameboard
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import Joinery, X, Y, Z
from northstar_marine import dial
from northstar_navigation import panes
from northstar_shipyard import cable, life_ring

m = Lot("signalworks", "Channel watch", 96, 64)
b, cap, c = m.b, m.cap, m.c
brass, navy, enamel, red, snow = m.gold, m.jet, m.milk, m.red, m.snow


def floats():
    # The engineer's two yard sticks. Striped floats ride at different
    # heights, with a brass collar at the previous high water mark.
    b.front((72.2,9.17,15.08),(27.5,3.743,23.78),1.574,navy[1])
    b.front((72.2,7.232,15.08),(26.41,.995,22.43),1.077,navy[4])
    b.front((72.2,6.714,15.08),(25.028,.817,21.81),.708,navy[0])
    for i, (x, level) in enumerate([(65.61,11.197),(78.843,17.906)]):
        ink = red if i==0 else m.glaze
        b.box(x,6.21,15.029,11.537,.306,20.917,m.pane[2])
        b.box(x,5.971,15.071,2.81,.253,19.63,m.pane[4])
        b.box(x,5.829,15.069,1.94,.148,19.641,m.sea)
        for j in range(11):
            length = 3.081 if j%2==0 else 1.671
            z = 5.931+j*1.804
            for s in (-1,1):
                b.box(x+s*(5.398-.5*length),5.743,z,length,.329,.324,
                      enamel[6] if j!=8 else red[5])
        b.bore((x,4.411,4.811),(x,4.411,24.913),.252,brass[4],8)
        b.lathe((x,4.411,level),[(-3.742,.496,brass[2]),(-2.18,.614,brass[3]),
                (-1.076,1.822,ink[3]),(-.71,1.962,ink[5]),(.587,1.976,enamel[5]),
                (1.067,1.911,ink[6]),(2.241,.843,ink[5]),(2.648,.48,brass[4])],16)
        b.hoop((x,4.411,20.651),.622,.177,brass[4],n=10)
        for z in (4.993,24.837):
            b.eased((x,5.236,z),(2.27,3.562,.76),.32,brass[3],n=2)
    for z in (3.844,26.243):
        b.eased((72.224,6.445,z),(28.517,5.616,1.452),.484,enamel[4],n=2)
    for x in (59.024,72.193,85.378):
        b.front((x,5.47,15.039),(1.064,1.112,21.896),.293,navy[5],1)
        for z in (6.311,23.636):
            b.bore((x,4.94,z),(x,4.42,z),.334,brass[5],6)
    cap.eased((72.224,4.861,27.327),(27.8,2.46,.912),.373,snow[6])


def beacon():
    # Openwork radio aerial and the stays that keep it upright in a gale.
    c0 = Vector((70.5,34.,50.))
    poles = [ray(pi/6 + tau*j/3) for j in range(3)]
    for i in range(6):
        h = 5.471
        r = 4.81-i*.633
        lo, hi = c0+Z*h*i, c0+Z*h*(i+1)
        color = red if i%2==0 else enamel
        for j,v in enumerate(poles):
            p = lo+v*r
            q = hi+v*(r-.633)
            u = poles[(j+1)%3]
            b.bore(p,q,.386,color[5],7,.357)
            b.bore(p,lo+u*r,.243,color[3],6)
            b.bore(p,hi+u*(r-.633),.182,color[4],6)
    b.lathe(c0,[(32.031,1.681,navy[3]),(32.493,1.557,brass[3]),
             (33.44,1.489,brass[4]),(33.569,1.125,red[3]),
             (34.911,1.118,c.berry),(35.441,.53,c.berry),(35.601,.191,brass[5])],12)
    for j in (-1,1):
        p = c0+Z*24+X*j*8
        b.bore(p,p-X*j*7.6,.212,m.zinc[3],6)
        b.bore(p-Z*4.412,p+Z*4.381,.244,m.zinc[4],7)
        bead(b,p+Z*4.346,Z*.796,.383,red[4:6],6)
    for j in (-1,1):
        p = Vector((70.5+j*14.2,18.,44.116))
        cable(b,c0+Z*19.96,p,1.143,.159,navy[2])
        b.bore(p-Z*1.74,p+Z*.431,.494,brass[2],8)


def scan():
    # A balanced marine scanner on a geared pedestal. Two colored end
    # bands make its slow turn visible from the approach to the bridge.
    p = Vector((24.,35.,52.))
    b.lathe(p,[(-2.37,5.079,navy[1]),(-.69,5.117,navy[3]),(0.,3.884,enamel[4]),
               (3.241,3.116,enamel[5]),(3.84,3.779,navy[4]),(4.325,3.715,brass[3]),
               (4.847,1.139,navy[1])],16)
    head = Joinery("Scanner",c)
    head.eased(p+Z*5.11,(15.917,3.933,1.433),.518,navy[1])
    head.eased(p+Z*6.804,(25.931,3.714,3.283),.954,enamel[5])
    for s in (-1,1):
        head.eased(p+Z*6.762+X*10.214*s,(2.014,3.919,3.434),.413,red[5] if s>0 else m.glaze[4])
        head.eased(p+Z*6.726+Y*1.855*s,(11.782,.317,.616),.128,navy[3],n=1)
    head.finish()


def watch():
    # Low hipped roofs on both sides of the raised monitoring room.
    block = (4.084,10.584,91.91,59.42)
    m.shell(block,34.,siding=m.blue,trim=enamel)
    m.returns(block,[10.621],enamel,spacing=15.641,h=13.61,arch=True)
    m.hip((1.959,8.,94.04,61.72),34.916,15.468,m.glaze,ridge=(.584,.137),trim=enamel)
    for x in (6.2,28.,51.94,89.651):
        b.eased((x,9.17,18.004),(2.449,3.36,32.571),.319,enamel[4],n=2)
        for z in (5.33,30.81,32.613):
            b.box(x,9.026,z,3.619,3.481,1.152,navy[3])
    m.door_at(10.147,paint=red,trim=enamel,glass=m.warm)
    for x in (27.722,52.328):
        lamp(b,m,x,7.841,18.164)
    panes(b,16.94,10.013,9.435,12.763,11.618,enamel,True)
    b.eased((16.932,7.972,8.511),(15.622,4.468,1.126),.442,navy[2])
    life_ring(b,m,(16.838,6.229,11.981),4.181)
    floats()
    m.shed((23.31,2.19,56.612,10.534),26.581,2.083,m.glaze)
    nameboard(b,m,"RADIO",40.,6.96,30.327,1.015,navy[2],enamel[6])
    for x in (20.11,60.939,84.686):
        star(b,(x,9.661,30.748),2.186,brass)
    for x in (24.,70.5):
        b.lathe((x,35.,40.5),[(0.,6.74,navy[1]),(9.831,6.742,navy[4]),
                 (10.338,7.221,brass[4]),(11.08,6.94,brass[3])],8,smooth=False)
        cap.lathe((x,35.,51.47),[(0.,6.958,snow[4]),(.741,6.72,snow[6])],8,smooth=False)
    # A double bow of warm panes faces the street above the RADIO board.
    b.eased((40.,20.72,43.087),(26.568,16.579,15.531),1.716,navy[2])
    for i in range(5):
        x = 29.992+i*5.033
        b.front((x,12.257,43.234),(4.572,.627,8.126),.357,m.warm if i in (0,1,4) else m.pane[4],2)
        b.box(x,11.839,44.907,4.884,.521,.44,navy[3])
    for z in (38.574,47.73):
        b.eased((40.,12.,z),(27.487,2.617,1.186),.351,enamel[4],n=2)
    m.hip((25.31,10.364,54.786,30.004),49.85,4.268,red,ridge=(.358,.112))
    m.rail((26.722,8.292,35.818),(53.287,8.292,35.818),4.39,navy)
    b.eased((40.,10.23,35.604),(29.009,6.378,1.106),.413,navy[4],n=2)
    dial(b,(72.254,9.802,31.066),3.341,.383)
    beacon()
    scan()


watch()
m.finish()
