"""Minneapolis apartments, couriers and the two working mill families."""

from math import cos, sin, tau
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_districts import outline
from northstar_navigation import panes
from northstar_pitched import hip
from northstar_residences import Home
from northstar_streetside import climber, gable, ironwork
from northstar_winona import dormer, flue, flowers


def post():
    m=Home("couriers","Minneapolis | The brass-winged envelope",eave=33.418)
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.lime,m.blue,crown=c.ash,seed=689)
    hip(b,s,m,m.roof,m.eave,18.162,16.667,m.blue,m.milk,seed=128)
    flue(b,s,m,12.443,40.211,35.631,57.446,m.brick)
    m.entrance(40.,m.blue,m.tin)
    m.bay(16.343,20.176,m.blue,lit=True,y=10.537,h=12.353,n=3,bow=2.531)
    m.bay(55.811,5.713,m.blue,lit=True,y=9.414,h=12.537,n=1)
    m.sloping_hood(41.18,2.741,12.534,24.106,28.437,4.101,m.blue,m.lime)
    gable(m,40.,32.631,18.512,22.764,m.blue,c.ash,c.ash,back=28.776)
    # Three feathers on each wing, either side of the folded brass cover.
    for side in (-1.,1.):
        for i in range(3):
            z=44.314-i*2.719
            b.relief([(40.+side*6.653,z),(40.+side*(19.082-2.349*i),z),
                      (40.+side*(17.141-2.349*i),z-2.144),(40.+side*6.49,z-2.144)],
                     4.848,1.682,c.gold[3+i%2])
    b.front((40.,3.011,40.936),(17.168,2.441,11.725),1.113,c.walnut[2])
    b.front((40.,1.923,40.934),(15.931,.978,10.613),.712,c.gold[5])
    for side in (-1.,1.):
        b.bore((40.,1.335,39.731),(40.+side*7.391,1.341,45.318),.466,c.walnut[3],7)
        b.bore((40.+side*2.211,1.366,40.781),(40.+side*7.043,1.369,36.413),.293,c.gold[2],7)
    b.bore((40.,1.546,39.726),(40.,.746,39.726),1.647,m.red[3],12)
    b.eased((14.571,5.845,5.158),(14.628,8.343,6.775),1.321,m.blue[3])
    b.eased((14.518,5.673,8.493),(15.339,8.438,1.537),.655,m.tin[3])
    b.box(14.51,1.521,6.081,9.372,.827,2.211,c.gold[3])
    b.box(14.51,1.073,6.078,8.751,.182,1.087,c.iron[0])
    for x in (9.418,19.612):
        b.box(x,6.503,1.371,1.74,4.195,2.692,c.ash[2])
    s.eased((14.51,5.713,9.413),(15.649,8.216,1.842),.696,m.snow[6])
    m.save()


def cooperative():
    m=Home("supperflat","Minneapolis | Save that seat for the next guest",eave=45.676)
    b,s,c=m.body,m.s,m.c
    m.house(m.lime,m.pale,c.ash,seed=702,crown=m.pale,arched=True)
    hip(b,s,m,m.roof,45.585,11.158,13.736,c.iris,m.lime,seed=72,run=14.221)
    flue(b,s,m,11.787,42.412,46.173,62.812,m.brick)
    outline(b,s,(3.181,9.261,60.819,60.178),24.644,1.484,m.lime[3])
    m.entrance(40.,m.sage,m.pale)
    for i,x in enumerate((14.669,32.,49.331)):
        panes(b,x,10.451,28.163,10.641,12.118,m.sage,i==0,True)
        for v in (-1.,1.):
            u=x+v*6.961
            b.eased((u,10.147,35.296),(1.581,4.511,14.772),.217,m.pale[4])
            b.eased((u,9.978,41.074),(2.996,4.776,1.349),.234,m.lime[5])
    ironwork(m,41.454,3.773,26.841,34.896,c.ash,levels=4.913)
    m.bay(17.643,20.833,m.sage,y=9.689,h=14.669,n=3,bow=2.213)
    m.bay(55.421,6.766,c.ash,y=10.117,n=1)
    m.planter(54.963,4.747,11.479,m.sage)
    m.porch_post(6.321,6.226,24.572,m.milk,m.lime)
    climber(m,9.463,4.683,3.221,11.563,35.247)
    m.bench(20.331,13.624,4.238,c.ash)
    m.save()


def northeast():
    m=Home("lilacbays","Minneapolis | Twin violet bays on the northeast corner",eave=40.713)
    b,s,c=m.body,m.s,m.c
    m.house(m.pale,m.lime,c.iris,crown=c.iris,seed=73,arched=False)
    hip(b,s,m,m.roof,40.563,14.283,16.578,c.iris,m.milk,seed=116)
    flue(b,s,m,48.741,38.624,41.364,62.317,m.brick)
    for i,x in enumerate((16.252,47.748)):
        m.bay(x,23.599,c.iris,lit=i==1,y=7.443,z=27.291,h=11.776,n=2,bow=2.764)
        dormer(b,s,m,x,40.136,10.838,c.iris,c.iris,23.442)
        b.eased((x,5.011,39.935),(25.844,6.273,1.427),.247,m.milk[6])
    m.entrance(40.,c.iris,m.milk)
    m.bay(16.595,19.545,c.iris,lit=False,y=9.256,n=3,bow=2.974)
    panes(b,55.737,10.394,8.353,6.182,14.689,m.lime,True,False)
    m.sloping_hood(32.,1.922,12.832,24.412,60.319,2.674,c.iris,m.milk)
    m.porch_post(5.964,5.913,24.177,c.iris,m.lime)
    m.porch_post(58.036,5.913,24.177,c.iris,m.lime)
    for x in (13.122,54.453):
        m.planter(x,4.194,10.611,c.iris)
    for i in range(4):
        x=19.737+i*2.332
        b.eased((x,3.852,4.626),(1.685,1.44,9.223),.291,m.pale[5])
    for z in (2.293,6.738):
        b.box(23.239,4.647,z,10.117,1.117,.918,c.ash[3])
    m.save()


def foreman():
    m=Home("rollcall","Minneapolis | Roll call at the mill foreman's house",eave=43.238)
    b,s,c=m.body,m.s,m.c
    m.house(m.lime,m.ledge,m.sage,seed=491,crown=m.pale)
    hip(b,s,m,m.roof,m.eave,14.836,18.764,m.sage,m.lime,seed=43)
    flue(b,s,m,51.489,34.457,43.597,60.161,m.brick)
    m.entrance(40.,m.red,c.ash)
    panes(b,55.424,10.781,7.491,5.684,13.881,m.lime,True,False)
    for i,x in enumerate((33.541,50.932)):
        panes(b,x,10.478,28.027,11.346,11.728,m.sage,i!=0,False)
        flowers(b,s,m.v,m,x,7.283,26.603,13.172,m.sage,18+i)
        b.eased((x,10.774,24.983),(14.382,5.088,.783),.196,m.pale[4],n=2)
    # Three-sided oriel with separate panes on the return sashes.
    for z in (7.913,26.471):
        m.bay(15.611,19.893,m.sage,y=10.568,z=z,h=13.977,n=3,bow=5.445)
    for z,h,color in ((23.799,2.653,m.lime[4]),(25.513,.793,m.milk[5]),
                      (42.171,2.414,m.sage[3]),(43.916,1.118,c.gold[4])):
        b.eased((15.617,10.517,z),(22.237,14.842,h),1.622,color,n=3)
    b.lathe((15.614,14.143,44.361),[(0.,13.994,m.sage[2]),(1.432,13.997,m.sage[4]),
            (14.326,4.123,m.sage[3]),(18.672,1.368,m.sage[5]),
            (19.919,.457,c.gold[4])],8,smooth=False)
    s.lathe((15.614,14.143,44.361),[(1.512,14.08,m.snow[4]),(2.326,14.068,m.snow[6]),
            (15.471,4.124,m.snow[6]),(19.49,.914,m.snow[5])],8,smooth=False)
    for i in range(8):
        a=i*tau/8.
        b.bore((15.614+13.864*cos(a),14.143+13.864*sin(a),45.98),
               (15.614+4.067*cos(a),14.143+4.067*sin(a),58.696),.417,m.sage[5],6)
    b.bore((15.614,14.143,63.14),(15.614,14.143,65.387),1.142,c.gold[4],10,.298)
    m.planter(55.214,3.946,11.497,m.sage)
    climber(m,9.484,3.923,3.664,10.987,26.837)
    m.save()


def cedar():
    m=Home("cedarrow","Minneapolis | The red brick terrace on Cedar",width=96.,eave=54.337)
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.ledge,m.sage,seed=91,crown=m.lime,arched=False)
    hip(b,s,m,m.roof,54.291,12.471,15.841,m.ledge,m.lime,seed=21,run=15.772)
    flue(b,s,m,17.567,45.716,54.538,72.382,m.brick)
    m.entrance(56.,m.sage,c.ash)
    for i,x in enumerate((17.242,48.,78.758)):
        top=52.379 if i==1 else 56.467
        b.front((x,9.496,39.626),(26.889,7.464,26.117),.785,m.brick[3])
        for j in range(2):
            z=28.126+12.422*j
            for side in (-1.,1.):
                panes(b,x+5.348*side,5.031,z,8.514,9.694,m.sage,(i+j+side)%3==1,False)
            b.eased((x,4.467,z-.743),(24.546,3.993,.968),.21,m.lime[4])
        b.eased((x,8.397,top-2.51),(28.844,10.273,5.113),.518,m.brick[4])
        b.eased((x,8.243,top),(29.823,11.416,1.574),.311,m.lime[5])
        s.eased((x,8.471,top+.793),(29.714,11.672,1.364),.661,m.snow[5])
    m.sloping_hood(48.,2.463,13.761,24.385,92.273,2.484,m.sage,m.lime,14)
    for x in (5.537,23.237,44.432,67.568,90.463):
        m.porch_post(x,6.273,24.162,m.sage,m.lime)
    for i,x in enumerate((14.641,34.028,78.474)):
        m.bay(x,14.414 if i!=2 else 18.762,m.sage,lit=i==1,n=2)
        m.planter(x,4.153,14.574 if i!=2 else 18.276,m.sage)
    climber(m,11.679,4.679,4.847,10.729,28.566,autumn=True)
    m.save()


def workers():
    m=Home("lunchpail","Minneapolis | The lunch pail terrace",width=96.,eave=47.622)
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.ledge,c.iris,crown=m.brick,seed=747,arched=False)
    hip(b,s,m,m.roof,47.573,8.737,13.112,c.iris,m.brick,seed=502,run=11.771)
    flue(b,s,m,74.281,36.24,47.977,63.742,m.brick)
    m.entrance(56.,c.iris,m.milk)
    for i in range(6):
        x=11.452+14.619*i
        panes(b,x,10.732,29.178,9.814,13.248,m.pale,i%3==0,False)
        b.box(x-6.506,10.337,36.018,1.232,4.766,16.313,m.brick[5])
    outline(b,s,(3.181,9.671,92.819,60.916),43.861,2.961,m.brick[3],over=.811)
    for x in (13.927,34.537,78.116):
        m.bay(x,16.492,c.iris,lit=x>20.,y=9.314,z=7.892,h=14.723,n=2,bow=1.771)
        m.planter(x,3.911,16.213,c.iris)
    climber(m,11.351,3.736,4.616,12.842,26.584)
    m.hood(48.,12.471,29.627,91.146,10.442,5.676,c.iris,m.milk,25)
    b.eased((48.,8.477,48.273),(22.763,9.581,11.94),.501,m.brick[3])
    b.eased((48.,8.477,54.291),(23.623,10.344,1.165),.284,m.lime[4])
    s.eased((48.,8.477,55.024),(23.523,10.463,1.428),.567,m.snow[6])
    # The lunch tin hanging over the third window belongs to the family.
    b.front((48.,3.649,47.396),(10.764,1.873,5.653),.827,c.iris[5])
    b.front((48.,3.501,50.112),(11.664,2.127,1.112),.372,m.milk[5])
    b.bend([(45.19,2.943,50.444),(45.571,2.943,52.112),(50.429,2.943,52.112),
            (50.81,2.943,50.444)],.442,m.tin[2],7)
    b.box(48.,2.584,48.631,1.637,1.092,2.468,c.gold[4])
    m.save()


post()
cooperative()
northeast()
foreman()
cedar()
workers()
