"""A trading pavilion, boat shed and two working harbor storefronts."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_clinic_styles import porthole
from northstar_copper import folded, metal_hip
from northstar_districts import courses, faces, lamp, nameboard, outline
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate

from northstar_clinic_city import sunburst
from northstar_clinic_styles import ring
from northstar_copper import rolled
from northstar_housewares import Joinery
from northstar_winona import flue


def brainerd(m):
    b,s,c=m.body,m.s,m.c
    m.house(c.oak,m.grey,c.ash,mode="wood",seed=312,crown=m.enamel)
    m.door(m.blue,c.walnut,light=True,lanterns=False)
    m.window(c.walnut,c.oak,n=4,bow=1.734,h=14.747,slats=True)
    m.corner(m.blue,n=2,bow=1.433,lit=False,h=12.777)
    m.truss(3.197,60.803,22.641,c.walnut,m.blue,y=4.633,height=6.711,sections=10)
    for x in (13.446,34.554):
        m.hanging(x,5.136,23.172,5.342)
    b.eased((32.,10.173,26.417),(57.626,6.478,9.566),.187,c.oak[2])
    for i in range(10):
        x=6.134+5.749*i
        b.front((x,6.921,26.444),(5.012,.423,7.532),.396,m.hot if i%4 else m.cold)
        b.box(x,6.587,28.215,5.069,.468,.373,c.ash[3])
    m.fascia(26.267,paint=c.walnut,scale=.737)
    # Three roof bays of unequal span. Each side vault has its own
    # yellow fanlight and a timber fan on the same radial centers.
    h=m.eave
    for x in (12.068,51.932):
        rolled(m,x,10.89,h,5.763,11.663,(4.829,61.911),m.blue,n=10,bays=7,
               front=8.112,relief=.717,wood=c.ash)
        shift=1 if x<32 else -1
        u=x-2.197*shift
        sunburst(b,m,u,6.672,h+4.37,7.624,8.429,c.oak)
        b.box(u,6.839,h+2.47,15.475,1.956,3.341,m.blue[2])
        for i in range(5):
            p=u+(i-2)*2.637
            b.front((p,5.673,h+2.446),(1.932,.471,2.413),.606,
                    c.gold[4] if i%2==0 else m.milk[5])
        b.bore((u,5.846,h+4.965),(u,5.846,h+13.626),.32,c.walnut[4],8)
    rolled(m,32.,15.838,h,6.416,17.952,(1.524,62.446),m.enamel,n=14,bays=9,
           front=7.366,wood=c.oak)
    for x in (16.824,47.176):
        b.eased((x,5.224,38.217),(1.564,4.612,7.213),.394,c.walnut[3])
        b.eased((x,4.269,35.287),(2.614,5.296,1.357),.282,c.gold[3])
    for j in range(13):
        a=j*pi/12
        p=Vector((32.-14.122*cos(a),4.857,h+6.387+15.921*sin(a)))
        q=Vector((32.-9.074*cos(a),4.857,h+6.387+8.813*sin(a)))
        b.bore(p,q,.493,c.walnut[3],8)
        b.knob(p-Y*.44,.461,c.gold)
    m.sign(32.,45.998,y=5.461,scale=1.217)
    for x in (3.399,60.601):
        for i in range(3):
            b.box(x,7.637,31.244+i*1.261,2.323+i*.371,6.288,.722,c.gold[4])


def detroit(m):
    from northstar_storefronts import signal
    b,s,c=m.body,m.s,m.c
    m.house(m.milk,m.ledge,m.sage,mode="wood",seed=512,arched=False,crown=m.sage)
    m.door(m.sage,c.oak,light=True)
    m.window(m.sage,c.ash,n=6,h=14.976,bow=2.163,lit=True,slats=True)
    m.corner(c.ash,n=2,bow=1.67)
    b.eased((32.,8.621,26.477),(55.634,8.423,8.671),.476,m.sage[2])
    for i in range(13):
        x=6.741+i*4.207
        b.front((x,4.186,27.876),(3.757,.612,4.417),.426,
                m.hot if i%4 in (1,2) else m.cold)
    m.hood(32.,10.147,25.546,59.976,7.741,3.162,m.sage,m.milk,13)
    m.fascia(25.347,paint=m.sage,y=2.047)
    h=m.eave
    rolled(m,32.,30.571,h,2.154,19.663,(1.473,62.527),m.sage,
           front=7.713,wood=c.ash)
    # Canvas-wrapped rings hang from brass uprights either side of the
    # central boathouse sign. A boarded fascia runs through both stanchions.
    for i in range(2):
        b.eased((32.,5.47,h+.461+i*1.079),(59.548,3.573,1.187),.252,m.sage[4-i])
    for x in (11.91,52.09):
        b.lathe((x,5.567,h+1.368),[(0.,1.264,m.sage[2]),(2.687,1.213,m.sage[4]),
            (3.355,.655,c.gold[3]),(12.566,.582,c.gold[4]),(13.162,.817,c.gold[4])],10)
        b.knob((x,5.552,h+14.473),1.143,c.gold)
        ring(b,m,(x,4.255,h+8.63),4.591)
        for z in (h+2.141,h+12.621):
            b.bore((x,4.977,z),(x,7.621,z),.447,c.gold[3],9)
    for side in (-1,1):
        x=32.+side*10.81
        b.front((x,6.445,44.76),(4.162,1.267,12.561),1.747,c.walnut[2])
        b.front((x,5.853,44.76),(3.157,.493,11.424),1.244,m.hot)
        b.box(x,5.471,46.921,3.44,.633,.552,c.gold[4])
    m.sign(32.,45.786,y=5.337,sides=24,scale=1.039)
    # The outer two braces take the pennant halyard through the curved roof.
    signal(m,46.,24.361,portage=True)
    for side in (-1,1):
        b.bore((46.,24.361,59.568),(46.+side*6.335,24.361,49.193),.241,m.tin[2],8)


def harbor_lantern(m):
    # Three panes face each point of the compass. A metal gallery
    # surrounds the watch room at the base of the low copper pyramid.
    b,s,c=m.body,m.s,m.c
    z=m.eave+15.234
    rect=(21.614,20.176,42.386,40.948)
    outline(b,s,rect,z-9.255,11.179,m.milk[4])
    outline(b,s,rect,z+.916,1.573,m.tin[2],over=3.726,snow=m.snow[5])
    outline(b,s,rect,z+2.324,1.418,c.gold[4],over=2.793)
    outline(b,s,rect,z+3.367,11.436,m.tin[1],over=.231)
    for a,p,w in faces(rect):
        rotate(b,a,p)
        for i in range(3):
            x=w*(i+.5)/3
            b.front((x,-.248,z+8.818),(6.554,1.137,10.984),.762,m.tin[3])
            b.front((x,-.851,z+8.981),(5.786,.522,9.926),.584,c.gold[3])
            b.front((x,-1.188,z+9.189),(5.139,.274,9.115),.467,m.hot)
            b.box(x,-1.345,z+12.713,5.34,.286,.386,c.gold[4])
            b.box(x,-1.453,z+7.434,5.254,.314,.311,c.gold[3])
            b.box(x-1.526,-1.328,z+10.126,.464,.273,3.624,c.cream)
        for i in range(7):
            x=-2.849+(w+5.698)*i/6
            b.bore((x,-2.849,z+2.367),(x,-2.849,z+7.091),.221,m.tin[3],7)
            if i%3==0:b.knob((x,-2.849,z+7.137),.451,c.gold)
        for dz in (4.882,6.926):
            b.bore((-2.849,-2.849,z+dz),(w+2.849,-2.849,z+dz),.189,m.tin[2],7)
        rotate(b)
    outline(b,s,rect,z+14.392,1.053,m.tin[2],over=1.839)
    metal_hip(b,s,m,(19.254,17.816,44.746,43.308),z+16.121,11.564,11.564,
              6.797,m.sage,bays=6,seed=41)
    b.lathe((32.,30.562,z+22.763),[(0.,2.157,m.tin[2]),(1.133,2.382,c.gold[3]),
               (1.647,.715,c.gold[4]),(4.632,.482,m.tin[3]),(6.093,.091,c.gold[3])],12)
    b.knob((32.,30.562,z+26.543),1.163,c.gold)


def duluth(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.grey,m.ledge,m.zinc,seed=623,arched=False,crown=m.tin)
    m.door(m.tin,m.enamel,light=True,lanterns=False)
    m.window(m.tin,m.enamel,h=15.669,n=5)
    m.corner(m.tin,n=2,bow=.349,h=13.746)
    # A riveted return wrapping the corner of the eastern display.
    for x in (3.062,13.392,34.607,60.938):
        b.eased((x,5.575,12.164),(1.897,2.156,24.261),.185,m.tin[3])
        for z in (1.642,21.711):
            b.eased((x,5.611,z),(2.726,2.784,3.074),.183,m.tin[2])
            for i in (-1,1):
                b.knob((x+.757*i,4.184,z),.336,c.gold)
    for i in range(2):
        y=8.269+i*3.839
        b.box(60.151,y,13.426,1.721,3.967,19.441,m.tin[1])
        b.box(61.042,y,13.867,.492,3.343,16.661,m.hot if i else m.cold)
        b.box(61.319,y,17.959,.727,3.836,.654,m.zinc[4])
    b.box(60.166,10.213,2.349,2.593,8.341,4.681,m.tin[3])
    b.box(32.,8.158,27.266,56.477,8.614,9.763,m.enamel[2])
    b.eased((32.,7.111,23.694),(61.374,9.984,1.733),.392,m.tin[2])
    b.eased((32.,7.124,24.419),(61.681,10.617,.587),.384,c.gold[3])
    s.eased((32.,7.324,25.123),(60.834,10.222,1.094),.721,m.snow[6])
    for j in range(19):
        b.knob((3.218+3.194*j,2.089,23.647),.208,m.zinc)
    for x in (6.732,14.653,34.766,58.281):
        b.bore((x,3.467,31.811),(x,2.197,24.673),.282,m.zinc[4],8)
        b.bore((x,2.874,28.064),(x,2.594,26.632),.431,c.gold[3],8)
    for x in (10.634,38.643,54.576):
        porthole(b,m,(x,3.872,28.115),2.616,m.zinc,x!=38.643)
    for x in (14.371,33.629):
        m.hanging(x,3.246,23.411,5.772)
    m.fascia(27.317,paint=m.enamel,y=2.831)
    # Front sign carried by the projecting cornice, above the awning.
    metal_hip(b,s,m,(1.283,2.183,62.717,61.817),m.eave,9.624,12.228,15.276,
              m.sage,bays=13,seed=66)
    m.sign(45.323,47.386,y=4.783,scale=.94)
    harbor_lantern(m)


def marais(m):
    b,s,c=m.body,m.s,m.c
    m.eave=35.762
    m.house(m.milk,m.ledge,m.port,mode="wood",seed=88,arched=False,crown=m.sage)
    m.door(m.sage,m.port,light=True,lanterns=False)
    m.corner(m.port,n=3,bow=2.121,h=15.583,lit=True)
    m.window(m.port,c.ash,n=5,bow=1.493,h=15.076,lit=True)
    # Oxide-painted screen wall, nine stripes and a small porch lantern on
    # a cast iron hook. Keep the sconce at the west edge of the doorway.
    b.box(32.,8.962,28.746,57.953,7.716,9.527,m.port[3])
    for i in range(12):
        x=5.982+i*4.734
        b.front((x,5.221,29.591),(4.216,.818,4.732),.621,m.milk[5])
        b.front((x,4.784,29.676),(3.482,.514,3.885),.558,
                m.hot if i%4 in (0,3) else m.cold)
        b.box(x,4.418,30.122,3.733,.617,.387,c.ash[3])
    m.hood(32.,11.494,27.044,58.314,7.817,4.62,c.teal,m.milk,9)
    m.hanging(10.73,4.394,23.184,5.483)
    m.hanging(36.861,4.451,23.271,5.241)
    m.fascia(27.621,paint=m.port,y=3.282)
    # Two enamel sign beds on a swan-neck iron. The original local glyphs
    # are painted onto these recessed faces in the field renderer.
    x=56.381
    b.lathe((61.374,4.414,.062),[(0.,1.419,m.tin[1]),(3.774,1.473,m.tin[3]),
            (4.129,1.578,c.gold[3]),(4.47,.863,c.ash[3]),(29.488,.891,c.ash[3]),
            (30.194,1.213,c.gold[4]),(32.232,.577,m.tin[3])],12)
    b.knob((61.374,4.414,32.474),1.096,c.gold)
    b.bend([(61.374,4.414,29.444),(60.181,2.076,29.856),
            (58.863,1.946,30.669),(52.637,1.946,30.669),
            (51.187,1.946,29.673),(51.452,1.946,28.546)],.347,m.tin[2],9)
    for dx in (-3.072,3.072):
        b.bore((x+dx,1.946,30.417),(x+dx,1.946,16.298),.192,c.gold[4],7)
    for z,w,h in ((23.562,9.638,9.638),(16.319,9.638,4.487)):
        b.front((x,2.117,z),(w,1.733,h),.582,m.tin[1])
        b.front((x,1.216,z),(w-.382,.481,h-.366),.414,c.gold[4])
        b.front((x,.922,z),(w-1.044,.326,h-.955),.261,m.sage[2])
    # The roof follows the shallow pitch of the harbor stores. Twin
    # dormers keep the eaves low by the rear service lane.
    metal_hip(b,s,m,(1.276,2.673,62.724,61.327),m.eave,11.86,24.644,13.364,
              m.sage,seed=13,bays=12)
    for x in (12.147,51.853):
        b.front((x,13.439,41.687),(10.071,10.744,8.621),.732,c.ash[3])
        b.eased((x,13.154,45.915),(11.884,12.161,1.443),.317,m.port[3])
        b.eased((x,13.274,46.72),(12.847,12.816,.721),.441,m.sage[4])
        s.eased((x,13.274,47.486),(12.698,12.479,.914),.573,m.snow[5])
        for i in range(3):
            p=x+(i-1)*3.041
            b.front((p,7.863,42.456),(2.53,.514,4.761),.331,m.hot if i!=1 else m.cold)
        b.box(x,7.416,43.103,9.144,.448,.373,c.gold[4])
    b.eased((x,7.431,39.803),(9.969,1.842,.637),.143,m.port[3])
    m.sign(31.687,46.946,y=5.487,scale=1.008,paint=m.enamel,sides=12)
    flue(b,s,m,20.712,37.819,44.748,55.963,m.grey)
