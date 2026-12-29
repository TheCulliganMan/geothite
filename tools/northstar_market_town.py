"""Stone, iron and copper trading rooms in the Twin Cities."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_clinic_styles import porthole
from northstar_copper import folded, metal_hip
from northstar_districts import courses, faces, lamp, nameboard, outline
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate

from northstar_clinic_branches import gable, sawteeth
from northstar_clinic_city import sunburst
from northstar_pitched import hip, pitch, ridge
from northstar_winona import flue


def minneapolis(m):
    b,s,c=m.body,m.s,m.c
    dark=m.tin
    m.eave=36.561
    m.house(m.brick,m.grey,m.grey,seed=218,crown=dark)
    m.door(m.sage,dark,light=True,lanterns=False)
    m.corner(dark,n=2,bow=.351,h=14.131)
    m.window(dark,m.sage,n=6,h=14.162,lit=False)
    m.truss(2.427,61.573,22.624,dark,m.grey,y=4.284,height=6.338,sections=9)
    for x in (13.232,34.713):
        b.eased((x,4.366,11.325),(1.817,2.147,22.655),.264,dark[2])
        b.eased((x,4.117,2.774),(2.89,3.731,5.417),.281,m.grey[4])
        b.box(x,4.046,5.716,3.153,3.923,.572,c.gold[3])
        b.bore((x,3.218,21.878),(x,3.218,5.967),.296,c.gold[4],7)
    for x in (8.069,40.376,54.644):
        m.hanging(x,4.464,22.276,4.312)
    m.fascia(25.778,y=2.827,scale=.721,paint=dark)
    b.box(32.,10.977,26.497,56.936,4.335,13.464,m.sage[2])
    for i in range(16):
        x=5.75+i*3.5
        b.box(x,8.576,26.756,3.097,.742,9.413,m.hot if i%5 else m.cold)
    # Steel access bridge above the truss. Its bracket carries
    # the emblem below the northlights so all three folds stay visible.
    b.eased((32.,6.121,29.791),(60.621,5.337,.869),.315,dark[1])
    for i in range(23):
        x=2.637+i*2.669
        b.box(x,3.863,31.917,.383,.413,4.266,dark[2])
        if not i%3:b.knob((x,3.928,34.246),.468,c.gold)
    b.bore((2.483,3.871,33.882),(61.517,3.871,33.882),.367,c.gold[4])
    s.box(32.,6.084,30.451,60.836,5.43,.706,m.snow[6])
    sawteeth(m,sheet=m.sage,brick=m.grey)
    m.sign(47.47,27.434,y=3.548,scale=.753,paint=m.enamel,sides=12)
    for i in (0,1):
        # Two iron flues bolted above a continuous cast base.
        x=17.319+i*20.083
        y=46.78-i*4.321
        b.lathe((x,y,45.2),[(0.,3.517,dark[2]),(9.419,3.426,dark[3]),
          (9.963,3.731,c.gold[4]),(10.156,2.521,dark[1]),(16.463,2.711,dark[3]),
          (17.473,3.294,c.gold[3]),(18.191,3.283,dark[2]),(18.283,2.365,dark[1]),
          (17.761,2.317,dark[1])],n=14)
        s.hoop((x,y,63.701),2.781,.542,m.snow[5])


def rose_tower(m):
    # Octagonal drum set on the corner pier. Slender colonnettes support
    # the bell-shaped copper roof and shelter the fanlights on all sides.
    b,s,c=m.body,m.s,m.c
    x,y,z=49.763,14.227,45.632
    copper=m.sage
    o=Vector((x,y,z))
    b.lathe(o,[(-12.271,11.846,c.walnut[2]),(-7.874,11.852,m.pale[4]),
               (-7.047,12.038,c.gold[3]),(-6.593,11.569,m.lime[3]),
               (-.798,11.516,m.lime[4]),(0.,11.732,m.pale[3]),(1.314,12.371,m.pale[4]),
               (2.293,12.447,c.gold[4]),(3.741,11.331,m.lime[4]),
               (18.116,11.331,m.lime[4]),(18.928,12.147,m.pale[5]),
               (19.946,12.613,c.gold[4]),(20.464,12.848,copper[2])],n=8,smooth=False)
    for i in range(8):
        angle=(i+.5)*pi/4
        radial=Vector((cos(angle),sin(angle),0.))
        rotate(b,angle+pi/2,o+radial*10.344)
        b.front((0.,-.084,10.773),(7.466,1.37,13.387),2.974,c.walnut[2],5)
        b.front((0.,-.831,10.773),(6.563,.394,12.572),2.83,c.gold[4],4)
        b.front((0.,-1.087,10.773),(5.813,.423,11.812),2.723,
                m.hot if i%4!=2 else m.cold,5)
        b.box(0.,-1.318,12.91,6.633,.382,.458,c.walnut[3])
        b.box(0.,-1.311,9.294,.524,.448,7.362,c.walnut[4])
        for side in (-1,1):
            brace(b,(0.,-1.293,13.128),(side*1.992,-1.293,15.781),.328,.426,c.walnut[3])
        b.eased((0.,-.633,4.526),(7.644,2.841,1.126),.361,m.pale[5])
        rotate(b)
        p=o+Vector((cos(i*pi/4),sin(i*pi/4),0.))*11.347
        b.lathe(p,[(2.48,1.186,m.pale[3]),(4.411,1.094,m.pale[5]),
                 (5.213,.716,c.gold[4]),(16.234,.643,m.pale[4]),(17.143,1.167,c.gold[4]),
                 (18.441,1.112,m.pale[5])],n=8)
    profile=[(20.292,12.916),(21.457,12.812),(22.983,10.572),(25.138,8.278),
             (28.969,6.132),(34.587,3.323),(38.33,1.125)]
    b.lathe(o,[(h,r,copper[2+i%3]) for i,(h,r) in enumerate(profile)],n=16,smooth=False)
    s.lathe(o,[(h+.684,r+.12,m.snow[4+i%3]) for i,(h,r) in enumerate(profile)],n=16)
    for i in range(16):
        a=i*tau/16
        b.bend([o+Vector((r*cos(a),r*sin(a),h+.141)) for h,r in profile],.221,
               copper[5] if i%2 else c.gold[3],7)
    b.lathe(o+Z*38.236,[(0.,1.694,m.tin[3]),(.643,1.747,c.gold[4]),
                          (1.164,.749,c.gold[3]),(2.58,1.626,c.gold[5]),
                          (3.774,.571,c.gold[4]),(7.813,.071,c.gold[3])],12)


def stpaul(m):
    b,s,c=m.body,m.s,m.c
    m.eave=35.071
    m.house(m.lime,m.grey,m.pale,seed=319,crown=m.sage)
    m.door(c.walnut,m.sage,light=True)
    m.window(m.sage,c.walnut,n=5,bow=1.662,lit=True,h=15.382)
    m.corner(c.walnut,h=13.671,n=2,bow=.816,lit=False)
    m.arcade((3.418,13.473,34.532,60.582),m.pale,m.lime,base=20.714,rise=8.22)
    sunburst(b,m,24.,7.972,23.179,8.466,6.675,c.gold)
    sunburst(b,m,47.461,9.329,22.981,9.196,6.114,m.sage)
    b.box(8.394,10.448,26.461,8.619,5.312,9.856,m.sage[2])
    star(b,(8.394,7.498,25.017),1.812,c.gold)
    m.fascia(28.392,scale=.691,y=2.982,paint=m.sage)
    # Broad hip under the cross gable. The tall painted bay rises through it.
    metal_hip(b,s,m,(1.121,1.633,62.879,62.367),m.eave,9.583,15.427,
              14.216,m.sage,bays=14,seed=148)
    gable(m,21.311,35.131,56.719,35.23,20.661,m.sage,m.pale,c.walnut)
    for x in (9.76,32.862):
        b.box(x,2.896,36.722,1.124,1.494,9.634,m.pale[4])
        b.eased((x,2.871,32.916),(1.821,2.038,1.277),.276,c.gold[4])
    m.sign(21.311,41.618,y=3.996,scale=.834,paint=m.sage)
    star(b,(21.311,2.692,50.078),1.374,c.gold)
    rose_tower(m)
    flue(b,s,m,14.227,42.387,47.226,59.643,m.lime)
