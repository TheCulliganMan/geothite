"""Hillside Hostel. Sunset porch, quilt rail and a station for muddy boots."""

from math import pi
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_districts import lamp, lake_chair, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import brace
from northstar_fog import field_chart
from northstar_housewares import Z
from northstar_navigation import panes, rotate
from northstar_outpost import backpack, boots
from northstar_winona import flowers


def quilt(x,y,z,paint):
    """A pieced wool star across the blanket's fold."""
    b.eased((x,y,z-.347),(12.491,2.671,1.321),.612,paint[3])
    b.front((x,y-1.037,z-5.173),(12.482,.721,10.716),.286,paint[4],2)
    for s in (-1,1):
        b.box(x+s*5.714,y-1.517,z-5.353,.529,.183,10.138,paint[2])
        b.box(x,y-1.529,z-5.488+s*4.527,11.624,.211,.544,m.sand[6])
    for i in range(8):
        turn=Matrix.Rotation(i*pi/4,3,"Y")
        block=[(0.,0.),(-.873,1.672),(0.,4.252),(1.024,1.625)]
        points=[turn@Vector((u,0.,v)) for u,v in block]
        b.relief([(x+p.x,z-5.461+p.z) for p in points],y-1.416-i%2*.046,.141,
                 m.milk[5] if i%2==0 else m.sand[4])


def veranda():
    rect=(5.314,4.048,122.63,18.681)
    outline(b,cap,rect,25.778,1.711,wood[2],over=.213)
    outline(b,cap,rect,27.391,1.313,wood[4],over=.408,snow=m.snow[6])
    for x in (8.447,24.671,55.329,78.131,99.334,119.695):
        b.box(x,6.437,13.411,2.437,2.493,26.813,wood[3])
        for z,w,h,ink in ((3.631,3.633,7.229,m.ledge[3]),(7.384,3.994,1.191,m.lime[4]),
                          (24.797,3.544,1.493,wood[4])):
            b.eased((x,6.437,z),(w,w,h),.264,ink,n=2)
        for s in (-1,1):
            if 5.<x+7.*s<122.:
                brace(b,(x,6.431,20.667),(x+s*6.482,6.431,25.919),
                      1.167,1.491,wood[3])
    y=3.961
    m.rail((5.471,y,28.513),(122.351,y,28.513),6.861,wood,pitch=4.361)
    for x in (5.471,122.351):
        m.rail((x,y,28.513),(x,17.691,28.513),6.861,wood,pitch=4.361)
    for z in (31.113,35.284):
        b.eased((63.918,y,z),(118.134,1.318,1.169),.326,wood[3],n=2)
    quilt(70.171,y,35.827,m.red)
    quilt(84.273,y,35.827,m.blue)
    nameboard(b,m,"HOSTEL",40.,4.126,26.691,1.278,wood[1],m.cream)
    for x in (14.913,110.774):
        flowers(b,cap,m.garden,m,x,4.582,30.241,13.247,m.sage,81+round(x))
    for x,a in ((13.,-.353),(111.,.216)):
        lake_chair(b,x,10.419,28.661,a,m.red,.708)


def bunk(x,y,z):
    # The iron hanging sign is a side elevation of the two bunks.
    b.front((x,y,z),(17.839,1.718,15.479),2.421,m.sage[1],4)
    b.front((x,y-.836,z),(16.693,.737,14.317),1.977,m.sage[3],4)
    for k in (-1,1):
        b.box(x+k*6.176,y-1.497,z,.849,.647,11.881,m.gold[5])
        p=z+2.387*k
        b.front((x,y-1.491,p-1.121),(12.318,.551,1.532),.391,m.milk[5],3)
        b.front((x-3.973,y-1.788,p-.051),(3.573,.479,1.096),.469,m.cream,3)
    for i in range(5):
        b.box(x+4.722,y-1.864,z-4.116+i*1.745,2.838,.489,.419,m.gold[4])
    b.box(x+3.372,y-1.746,z-1.067,.537,.581,9.643,m.gold[4])


def entry():
    m.door_at(16.963,paint=m.sage,trim=m.lime,double=True,glass=m.warm)
    for x in (27.124,52.876):
        lamp(b,m,x,15.813,16.827)
    for i,x in enumerate((16.,66.478,88.847,110.283)):
        panes(b,x,16.676,8.189,12.619,12.47,m.milk,i!=2,False)
        panes(b,x,16.701,33.271,12.486,12.614,m.milk,i!=0,False)
    b.eased((67.313,10.833,1.211),(19.179,10.181,2.419),.629,wood[3])
    boots(b,62.419,10.663,2.451,m.c.walnut)
    boots(b,71.984,10.121,2.451,m.red)
    backpack(b,(88.242,11.267,.017),m.sage)
    # The sideways port chart is pinned above the bunks in the story.
    b.origin=Vector((40.,16.192,39.826))
    b.rotation=Matrix.Rotation(pi/2,3,"Y")
    field_chart(m,0.,0.,0.,15.491,ink=m.blue)
    rotate(b)


m=Lot("hillhostel","Hillside Hostel",128,96)
b,cap,wood=m.b,m.cap,m.c.ash
lot=(6.537,17.483,121.463,88.433)
m.shell(lot,50.147,siding=m.wheat,trim=wood,row=3.132)
m.returns(lot,[7.861,32.931],m.milk,spacing=20.38,h=13.761,w=11.938)
m.hip((3.114,13.342,124.886,92.083),51.448,21.137,m.jet,
      ridge=(.712,.068),trim=wood)
for x,w,h,t in ((40.,39.363,55.418,19.542),(91.824,27.271,54.437,12.113)):
    b.box(x,32.917,(h+49.361)*.5,w-4.041,43.719,h-49.361,wood[3])
    b.box(x,11.418,49.868,w-3.671,2.393,1.368,wood[4])
    for i in range(-3,4):
        b.box(x+i*(w-6.)/7,11.317,(h+49.849)*.5,1.117,1.454,h-49.732,wood[4])
    for s in (-1,1):
        b.bore((x+s*(w*.5-3.531),11.384,28.632),
               (x+s*(w*.5-3.531),11.384,50.),.882,wood[3],8)
    seamed_roof(b,cap,m,(x-w*.5,8.312,x+w*.5,53.519),h,t,m.red,m.milk,7)
    for s in (-1,1):
        b.box(x+s*(w*.5-1.215),17.211,39.861,1.831,2.412,23.721,wood[3])
        brace(b,(x+s*(w*.5-2.092),9.114,h-.317),(x+s*1.471,9.114,h+t-2.426),
              1.127,1.483,wood[4])
bunk(40.,8.991,60.817)
m.port((91.824,9.023,57.936),4.117,wood,lit=True,rivets=4)
m.stack(15.,66.,51.475,75.996,m.brick,3.681)
entry()
veranda()
m.finish()
