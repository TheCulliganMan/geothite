"""Moorhead • zinc bins, covered conveyors and the grain elevator."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Red River • two grain lots")
c=HousePaint()

from northstar_districts import District, courses, faces, lamp, nameboard, outline, seamed_roof, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_navigation import panes, rotate
from northstar_yard import exhibit

m=District(c)
tin=m.tin
snow=m.snow
lime=m.lime
milk=m.milk

from northstar_shipyard import cable, rail

zinc=m.zinc
red=m.red
b=Joinery("Elevator",c)
cap=Joinery("ElevatorSnow",c)


def grain_bin(x,side,top):
    # The upper and lower rolled seams are continuous, even on the river side.
    y=63.
    lo=36.82
    r=22.286
    levels=[(lo,22.71,tin[1]),(lo+1.716,22.71,tin[3]),(lo+2.014,r,zinc[4])]
    height=top-(lo+2.014)
    for i in range(11):
        z=lo+2.014+height*(i+1)/11
        levels.extend([(z-.297,r+.188,zinc[4+(i+1)%2]),(z,r-.109,zinc[3])])
    levels.extend([(top+.146,r+.956,tin[2]),(top+.938,r+1.021,tin[4]),
                   (top+1.252,r+.752,tin[5]),(top+7.833,4.117,tin[4]),
                   (top+8.683,4.134,zinc[4]),(top+9.193,3.746,tin[2])])
    base=Vector((x,y,0))
    b.lathe(base,levels,40)
    for i in range(16):
        v=ray((i+.5)*tau/16)
        b.bore(base+v*(r+.884)+Z*(top+1.371),base+v*3.864+Z*(top+7.941),.299,zinc[5],6)
        if i%2==0:
            b.bore(base+v*(r+.28)+Z*(lo+1.727),
                   base+v*(r+.28)+Z*(top+.117),.469,zinc[3],6)
    cap.lathe(base,[(top+1.059,22.96,snow[4]),(top+1.749,23.377,snow[5]),
                    (top+2.391,22.978,snow[6]),(top+8.871,4.277,snow[6])],40)
    # A stencil shield on each bin. These correspond to the two samples in the sorter.
    panel_z=(lo+top+1.7)*.5
    mount=(x,y-r-.663,panel_z)
    ink=red if side<0 else m.blue
    b.lathe(mount,[(-1.764,6.957,tin[2]),(.13,7.387,ink[3]),(.287,7.053,milk[5]),
                   (.38,6.219,milk[5]),(.528,6.041,ink[4])],24,axis=-Y)
    casting(b,"W" if side<0 else "E",
            lambda u,v:Vector((x+1.976*u,y-r-1.467,panel_z+v*1.726)),milk[6],.592)
    # Inspection ladder bolted to the outer rib with a flared return at the rim.
    rotate(b,side*pi/2-.279*side,(x,y,0))
    for s in (-1,1):
        u=s*2.352
        b.bend([(u,-r-2.354,lo+1.124),(u,-r-2.354,top+3.434),
                (u,-r-1.887,top+4.546),(u,-r-.242,top+4.872),
                (u,-r+1.189,top+3.878),(u,-r+1.671,top+1.311)],.41,red[5],8)
        for z in (lo+4.422,top-1.881):
            b.bore((u,-r+1.,z),(u,-r-2.491,z),.366,tin[2],6)
    for i in range(round((top-lo)/2.714)):
        z=lo+i*2.714+1.82
        b.bore((-2.536,-r-2.354,z),(2.536,-r-2.354,z),.313,zinc[6],6)
    rotate(b)
    # Delivery from the central head to the crown of each bin.
    b.lathe((x,y,top+8.536),[(0,3.5,tin[2]),(1.134,3.892,tin[4]),
                           (1.467,2.639,red[3]),(3.378,2.555,red[4])],16)
    link=Vector((80+side*16,y,77.545))
    q=Vector((x,y,top+11.484))
    brace(b,q,link,3.877,6.536,tin[3])
    for j in range(5):
        p=q.lerp(link,j*.2+.054)
        brace(b,p,p.lerp(link,.036),4.553,7.345,zinc[5])
    brace(b,q+Z*2.201,link+Z*2.201,.84,7.595,red[5])
    brace(cap,q+Z*3.041,link+Z*3.041,1.175,7.627,snow[6])
    brace(b,(80+side*17.295,y,61.761),q.lerp(link,.434)-Z*1.53,1.394,3.713,tin[4])
    cable(b,link+Z*8.979,q+Z*2.196,1.949,.147,tin[1])


def tower():
    rect=(61.25,41.,98.75,85.)
    b.box(80,63,62.782,37.5,44,52.993,red[2])
    for a,p,width in faces(rect):
        rotate(b,a,p)
        n=round(width/3.07)
        for j in range(n):
            x=(j+.5)*width/n
            b.box(x,-.171,62.97,width/n-.114,.636,52.824,red[3+(j*7%9<3)])
        for u in (1.116,width-1.116):
            b.box(u,-.413,63.077,1.833,1.198,52.993,milk[4])
        for j in range(3):
            panes(b,width/2+(j-1)*9.364,-.652,76.535,6.633,7.852,milk,j==1,False)
        if a:
            b.front((width*.5,-.523,59.),(16.,1.31,11.91),.591,red[1],2)
            for j in range(7):
                b.box(width*.5,-1.417,54.827+j*1.454,14.847,1.393,.898,tin[5])
    rotate(b)
    outline(b,cap,rect,86.63,.973,milk[4],1.151)
    outline(b,cap,rect,88.415,1.716,tin[2],1.458)
    seamed_roof(b,cap,m,(58.999,38.528,101.001,87.472),90.461,11.386,tin,milk)
    # High inspection catwalk, braced under each end.
    b.eased((80.,37.37,74.661),(39.036,7.142,1.081),.397,tin[3],n=2)
    cap.eased((80.,37.37,75.388),(39.213,7.178,.658),.318,snow[5],n=2)
    rail(b,m,[(60.89,40.378,75.124),(60.89,34.151,75.124),
              (99.11,34.151,75.124),(99.11,40.378,75.124)],4.445,8.567,milk[5])
    for sign in (-1,1):
        for j in (8.522,16.446):
            x=80+sign*j
            b.bore((x,34.329,74.47),(x,41.,69.733),.53,tin[3],6)
    nameboard(b,m,"MOORHEAD",80,39.679,65.097,1.048,m.blue[2],milk[6],milk[5])
    # The gilded wheat sheaf casts its shadow across the vermilion siding.
    for i in range(-1,2):
        direction=Vector((i*.381,0,1)).normalized()
        origin=Vector((80+i*.43,39.333,42.161))
        stalk_top=origin+direction*(15.769-abs(i)*1.487)
        b.bore(origin,stalk_top,.273,c.gold[5],7)
        for k in range(4):
            for s in (-1,1):
                p=stalk_top-direction*(k*2.142+.428)
                v=direction*1.669+Vector((direction.z,0,-direction.x))*s*1.419
                b.bore(p,p+v,.846,m.wheat[6 if s<0 else 4],7,end_radius=.109)
    b.lathe((80,39.498,94.734),[(0,4.186,red[1]),(.518,4.224,tin[3]),
                                        (.922,3.989,red[3])],20,axis=-Y)
    star(b,(80,38.479,94.734),3.748,c.gold)


tower()
grain_bin(31.677,-1,62.817)
grain_bin(128.323,1,65.192)
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"elevator.glb")
exhibit(scene,source,studio,c,"elevator",camera=(181.,-193.,133.),focus=(80.,59.,68.),
        water=(36.775,m.ledge[4]),width=1320,height=728,samples=16)
