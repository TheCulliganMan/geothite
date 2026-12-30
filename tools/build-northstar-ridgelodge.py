"""The ridge report. A fieldstone observatory stitched into a cedar lodge."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import ray
from northstar_districts import courses, lamp, log_walls, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import brace
from northstar_fog import field_chart, report, spyglass
from northstar_housewares import Z
from northstar_navigation import panes, rings, rotate


def beacon(x,y):
    # Battered wall with locally coursed rust, slate and gray granite.
    rotate(b,0.,(x,y,0.))
    rings(b,[(0.,14.619,rock[2]),(2.621,14.693,rock[4]),
            (3.311,13.697,rock[1]),(48.,11.738,rock[1]),(50.563,12.314,rock[4]),
            (51.718,12.841,rock[5]),(53.449,12.893,iron[2]),(54.627,16.213,iron[3]),
            (56.717,16.214,iron[4]),(57.266,16.037,m.milk[4])])
    rotate(b)
    for j in range(8):
        a=tau*j/8.
        rotate(b,a,(x,y,0.))
        for i in range(15):
            z=4.853+3.068*i
            r=13.913-i*.136
            half=r*.411
            x0=(-.179 if (i+j)%2 else .244)*r
            for k,(l,u) in enumerate(((-half,x0),(x0,half))):
                color=(m.ledge,m.jet,m.plum,m.ledge,m.jet,m.lime,m.ledge)[(j*41+i*71+k*53+i*j)%7]
                b.box((l+u)*.5,-r,z,u-l-.103,1.024,2.934,color[3+(i*7+j+k)%2])
        if j in (0,1,2,3):
            for i,z in enumerate((15.961,34.631)):
                panes(b,0.,-14.211+i*.711,z,4.811,8.848,m.lime,(j+i)%2==0,True)
        b.bore((0.,-13.,50.319),(0.,-15.417,55.428),.873,m.sand[2],7)
    rotate(b)
    # An open gallery. The rails and binoculars sit within the octagon.
    for j in range(8):
        u,v=(j-.5)*pi/4,(j+.5)*pi/4
        p=Vector((x,y,57.15))
        a=p+ray(u)*16.342
        q=p+ray(v)*16.342
        m.rail(a,q,5.487,iron,5.04)
        post=p+ray(u)*11.462
        b.lathe(post,[(0.,1.109,m.sand[1]),(1.643,1.107,m.sand[4]),
            (1.834,.776,m.sand[2]),(13.64,.776,m.sand[3]),(15.836,1.527,m.sand[4]),
            (17.667,1.922,m.sand[2])],8)
    for angle in (0.,-.921,2.773):
        spyglass(m,(x+8.661*sin(angle),y-8.661*cos(angle),57.268),angle,.928)
    rotate(b,0.,(x,y,0.))
    rings(b,[(74.638,15.143,iron[1]),(75.941,16.107,m.lime[4]),
             (76.233,16.376,m.sage[2]),(77.116,16.117,m.sage[4]),(85.931,6.146,m.sage[3]),
             (88.688,4.43,m.sage[4]),(90.329,1.193,m.sage[3])])
    rotate(cap,0.,(x,y,0.))
    rings(cap,[(77.262,16.027,m.snow[5]),(78.648,15.637,m.snow[6]),
               (87.194,6.277,m.snow[6]),(91.253,1.335,m.snow[6])])
    for j in range(8):
        u=ray((j+.5)*pi/4)/cos(pi/8)
        b.bend([u*16.046+Z*77.168,u*6.12+Z*86.043,u*4.411+Z*88.813,
                u*1.211+Z*90.512],.519,m.sage[5],6)
        b.bend([u*8.821+Z*74.799,u*7.737+Z*71.972,u*2.076+Z*69.757],
               .189,m.jet[4],5)
    b.lathe((0.,0.,68.431),[(0.,2.274,iron[2]),(.917,2.873,m.gold[4]),
           (1.174,2.566,m.gold[2]),(5.237,2.279,m.cream),(6.591,2.712,iron[3])],10)
    b.lathe((0.,0.,89.586),[(0.,2.127,iron[1]),(2.452,1.742,m.gold[4]),
            (3.887,1.132,iron[3]),(5.628,.991,m.c.berry),(6.135,.257,m.gold[4])],9)
    rotate(b)
    rotate(cap)


def lodge():
    rect=(7.328,14.583,74.522,88.341)
    courses(b,m,rect,.05,5.411,m.ledge,9.417,2.574)
    log_walls(b,m,rect,5.223,22.667,m.sand,3.157,24)
    outline(b,cap,rect,27.134,2.319,m.jet[2],over=2.145)
    log_walls(b,m,rect,28.64,18.813,m.sand,3.176,124)
    m.door_at(13.271,paint=m.red,trim=m.milk,glass=m.warm)
    m.returns((5.891,13.012,76.419,90.184),[7.342,31.949],
              m.milk,w=9.34,h=11.112,arch=False,spacing=18.1)
    panes(b,58.237,12.751,7.898,10.514,12.376,m.milk,True,False)
    for x in (17.846,31.414,44.981,57.398):
        panes(b,x,12.864,31.119,10.996,11.687,m.sage,x<50.,False)
    for x in (28.179,51.821):
        lamp(b,m,x,11.131,15.337)
    # Project the reading deck out over the door under heavy back braces.
    b.eased((36.718,9.112,26.821),(61.927,14.091,2.513),.427,iron[3],n=2)
    b.box(36.718,8.867,28.016,62.219,13.841,.751,m.sand[4])
    cap.eased((36.718,8.767,28.691),(61.937,13.927,.891),.441,m.snow[6])
    for x in (9.463,26.327,53.673,63.677):
        b.bore((x,4.143,.096),(x,4.143,26.093),1.134,m.sand[2],8)
        b.bore((x,4.143,.021),(x,4.143,4.938),1.734,m.ledge[3],8)
        for k in (-1,1):
            brace(b,(x,4.143,20.918),(x+4.08*k,4.143,25.877),1.137,1.316,m.sand[3])
    m.rail((6.774,3.389,28.191),(66.346,3.389,28.191),trim=iron)
    m.rail((6.774,3.389,28.191),(6.774,13.831,28.191),trim=iron)
    spyglass(m,(15.865,7.728,28.391),-.451,.846)
    nameboard(b,m,"LOOKOUT",40.,2.611,26.386,1.132,m.sage[1],m.cream)
    seamed_roof(b,cap,m,(3.241,10.818,76.759,92.762),47.321,17.533,
                m.red,m.milk,bays=12)
    # A long side deck sits on the foundation below the gallery.
    outline(b,cap,(74.295,28.416,92.139,88.812),.042,3.367,m.ledge[3],over=.266)
    for i in range(18):
        b.box(83.933,30.673+i*3.191,3.621,18.071,3.081,.711,m.sand[3+i%2])
    cap.eased((83.633,58.16,4.417),(17.899,59.247,1.292),.437,m.snow[5])
    m.rail((92.176,23.864,3.749),(92.176,87.846,3.749),5.671)
    m.rail((76.271,87.846,3.749),(92.176,87.846,3.749),5.671)
    spyglass(m,(86.215,61.143,3.864),1.411)
    m.stack(19.,66.,50.,67.292,m.plum,3.448)
    report(m,40.,11.631,54.944)
    field_chart(m,17.371,11.968,13.528,15.213,ink=m.glaze)


m=Lot("ridgelodge","Ridge lookout",96,96)
b,cap,rock,iron=m.b,m.cap,m.ledge,m.jet
lodge()
beacon(77.687,17.831)
m.finish()
