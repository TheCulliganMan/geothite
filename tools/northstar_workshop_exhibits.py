"""Touchable north-wall displays in the Minnesota workrooms."""

from math import cos, sin, tau

from northstar_court_goods import hat
from northstar_housewares import Joinery, Y
from northstar_millwork import pit_lamp
from northstar_shop_trim import boardwall, star
from northstar_workbenches import apple, bell, loop


def dial(b,x,y,z,r,angle):
    c=b.c
    b.bore((x,y+1.589,z),(x,y,z),r,c.gold[3],24)
    b.bore((x,y+.02,z),(x,y-.347,z),r*.883,c.ivory[6],24)
    for j in range(12):
        a=j*tau/12.
        b.bore((x+cos(a)*r*.718,y-.415,z+sin(a)*r*.718),
               (x+cos(a)*r*.835,y-.415,z+sin(a)*r*.835),.211,c.iron[1],6)
    b.bore((x,y-.651,z),(x+cos(angle)*r*.67,y-.651,z+sin(angle)*r*.67),.297,c.red[3],6)
    b.bore((x,y-.414,z),(x,y-.947,z),.589,c.iron[1],8)


def tank(b):
    c=b.c
    # The oldest carbonator. Sight glass, bleed valve and one last bubble.
    for x in (8.,22.):
        b.lathe((x,15.271,1.114),[(0.,6.529,c.iron[1]),(1.355,6.615,c.iron[3]),
                (1.546,5.517,c.gold[3]),(4.122,6.034,c.gold[2]),(20.672,6.137,c.gold[4]),
                (21.374,6.331,c.gold[2]),(22.353,6.426,c.gold[4]),(24.722,4.316,c.gold[5]),
                (25.673,1.245,c.gold[4]),(28.361,1.114,c.gold[2])],18)
        for z in (6.232,18.815):
            b.hoop((x,15.271,z),6.147,.536,c.iron[4],n=16,sides=6)
        b.bore((x,8.697,5.366),(x,8.697,19.276),1.338,c.teal[4],12)
        for i in range(4):
            z=7.991+2.136*i
            b.box(x,7.517,z,1.751,.521,.396,c.ivory[5])
    b.bend([(8.,15.271,28.461),(8.,15.271,32.172),(9.866,15.271,33.867),
            (20.173,15.271,33.867),(22.,15.271,32.172),(22.,15.271,28.461)],
           .919,c.gold[3],10)
    dial(b,15.,9.635,28.415,5.391,1.193)
    b.hoop((21.988,8.059,22.128),2.412,.713,c.red[4],axis=Y,n=14,sides=7)
    b.bore((8.,7.493,16.188),(8.,7.185,16.188),.787,c.cool,9)


def lamp(b):
    c=b.c
    # A sheet of indigo paper with a star cut through it.
    b.front((16.,24.421,22.848),(25.347,2.431,24.761),1.172,c.ash[4])
    b.front((16.,22.961,22.848),(23.974,1.541,23.421),.757,c.iris[1])
    star(b,16.,21.924,23.211,10.881,c.lit)
    b.eased((16.,12.653,6.017),(24.263,16.291,11.994),.851,c.walnut[2])
    b.drawer(16.,4.233,8.087,21.772,4.524,c.ash)
    b.eased((16.,12.,12.663),(27.422,18.378,1.411),.419,c.ash[4])
    for i,x in enumerate((7.481,16.,24.519)):
        pit_lamp(b,x,10.883,13.392,1.067,i==1)
    for x in (3.653,28.347):
        b.bend([(x,23.76,35.743),(x,14.328,35.743),(x,13.864,35.416),(x,13.864,27.31)],
               .391,c.gold[2],6)
        b.hoop((x,13.899,26.496),1.492,.389,c.gold[3],axis=Y,n=10,sides=6)


def grain(b):
    c=b.c
    for x in (4.,28.):
        for y in (7.,24.):
            b.eased((x,y,17.446),(2.631,2.662,34.892),.378,c.oak[2])
    b.lathe((16.,15.,2.),[(0.,2.897,c.iron[2]),(6.311,2.941,c.iron[4]),
              (8.973,3.177,c.iron[2]),(21.143,12.453,c.ash[4]),
              (29.214,12.623,c.oak[4]),(30.361,13.451,c.iron[3]),(30.411,11.613,c.iron[1]),
              (31.668,8.678,c.sun[5]),(32.854,1.341,c.sun[4])],12,smooth=False)
    for z in (23.718,29.763):
        b.hoop((16.,15.,z),12.719,.793,c.iron[3],n=12,sides=6)
    for i in range(21):
        x=16.+8.25*sin(i*7.264)
        y=15.+5.927*cos(i*.993)
        b.eased((x,y,33.326-abs(x-16.)*.161),(1.437,2.369,1.134),.566,c.sun[4+i%3],n=1)
    b.drawer(16.,4.941,3.316,20.858,5.167,c.walnut)
    b.box(16.,4.561,9.339,11.411,1.164,1.387,c.gold[3])


def rig(b):
    c=b.c
    # An old ship's wheel, with a white serving on the king spoke.
    b.eased((16.,18.164,7.082),(6.361,7.162,14.013),.655,c.walnut[2])
    b.eased((16.,18.,1.291),(22.177,9.226,2.521),.584,c.ash[4])
    b.bore((16.,19.552,20.866),(16.,11.315,20.866),3.276,c.gold[4],12)
    for j in range(8):
        a=j*tau/8.
        def p(r): return (16.+r*cos(a),14.867,20.866+r*sin(a))
        b.bore(p(2.811),p(11.579),.827,c.ash[4],8)
        b.bore(p(10.823),p(14.371),1.33,c.wool[6] if j==2 else c.oak[4],8,.679)
        b.bore(p(10.921),p(11.72),1.414,c.gold[3],8)
    for r,size,ink in [(10.541,1.539,c.walnut[4]),(11.143,.431,c.gold[4])]:
        b.hoop((16.,14.877 if size>1. else 13.562,20.866),r,size,ink,axis=Y,n=24,sides=8)
    loop(b,8.731,7.637,1.743,5.582,c.wool[4],.653,4)
    loop(b,20.313,8.344,1.481,4.482,c.oak[3],.611,4)


def clock(b):
    c=b.c
    b.front((16.,16.216,17.889),(19.56,13.673,35.401),1.291,c.walnut[3])
    for z in (2.121,20.583,35.248):
        b.eased((16.,15.641,z),(22.861,15.688,2.242),.37,c.ash[4])
        b.eased((16.,15.645,z+1.22),(21.116,15.417,.694),.278,c.gold[3])
    b.front((16.,8.996,11.546),(14.661,1.742,14.382),2.694,c.walnut[0])
    for i in range(3):
        x=11.576+i*4.424
        bottom=6.811+i*2.277
        b.bore((x,7.784,18.425),(x,7.784,bottom),.297,c.gold[3],6)
        b.bore((x,7.784,bottom+2.169),(x,7.784,bottom-1.386),1.829,c.gold[4],12)
    dial(b,16.,7.487,28.438,6.628,2.247)
    b.bore((16.,7.02,28.438),(19.264,7.028,30.368),.345,c.iron[2],7)
    for x in (4.338,27.662):
        bell(b,x,11.662,.542,3.547)


def scale(b):
    c=b.c
    b.eased((16.,15.,2.631),(23.134,16.327,4.972),1.193,c.juniper[3])
    b.eased((16.,15.,6.352),(19.447,13.446,3.342),.788,c.iron[2])
    b.eased((16.,16.,14.97),(14.824,7.293,14.515),.727,c.juniper[4])
    dial(b,16.,9.93,14.637,8.288,-.256)
    b.lathe((16.,15.882,21.677),[(0.,3.659,c.gold[3]),(2.435,3.828,c.gold[4]),
              (4.317,11.728,c.iron[4]),(5.291,12.361,c.iron[6]),
              (5.751,11.739,c.iron[4])],22)
    for i in range(6):
        a=tau*i/6.
        apple(b,16.+7.15*sin(a),15.882+7.15*cos(a),29.811,2.907,i%3==0)
    apple(b,16.,15.882,30.427,3.564,False)
    apple(b,28.227,5.561,2.503,2.638,True)


def hooks(b):
    c=b.c
    b.eased((16.,24.411,29.184),(31.64,3.955,5.31),.772,c.walnut[3])
    b.eased((16.,13.212,7.812),(27.227,18.916,2.731),.665,c.ash[4])
    for i,x in enumerate((6.912,16.,25.088)):
        ink=(c.plum,c.juniper,c.sky)[i]
        b.knob((x,22.137,30.18),1.093)
        b.bend([(x,20.22,30.091),(x-3.341,20.19,26.191),(x+3.341,20.19,26.191),
                (x,20.22,30.091)],.37,c.oak[4],6)
        b.front((x,18.982,19.13),(7.129,4.129,14.837),1.884,ink[4])
        for s in (-1,1):
            b.bore((x+s*2.36,18.56,24.13),(x+s*3.89,17.22,15.472),1.344,ink[3],9)
        b.box(x,16.771,19.676,.519,.483,12.388,ink[2])
        for j in range(4):
            b.bore((x+.592,16.636,16.841+j*2.369),(x+.592,16.381,16.841+j*2.369),
                   .358,c.gold[4],7)
    for x in (5.,27.):
        b.box(x,13.,3.77,3.421,16.609,7.551,c.ash[2])
    hat(b,11.431,9.846,9.249,6.17,c.sun,c.iron)


def mirror(b):
    c=b.c
    b.front((16.,19.873,20.634),(23.81,3.684,30.315),9.636,c.walnut[3],n=5)
    b.front((16.,18.215,20.633),(21.235,2.713,27.714),8.829,c.gold[4],n=5)
    b.front((16.,16.863,20.633),(18.867,1.594,25.614),7.918,c.teal[6],n=5)
    for i in (0.,3.1):
        b.relief([(9.418,16.+i),(9.418,14.886+i),(21.664,24.78+i),(21.664,26.62+i)],
                 16.135,.315,c.teal[7])
    for x in (3.877,28.123):
        b.bore((x,19.,.291),(x,19.,26.177),1.591,c.ash[3],10)
        b.knob((x,17.755,23.321),1.149)
    b.eased((16.,18.737,2.161),(31.33,7.438,3.211),.661,c.walnut[4])
    hat(b,23.164,7.56,1.,6.176,c.iris,c.sky)


CASES={
    "fizzroom":tank, "flameroom":lamp, "goingtrain":clock, "dressingfloor":grain,
    "ciderpress":scale, "splicebench":rig, "coatcheck":hooks, "millinery":mirror,
}


def display(c,kind):
    if kind not in CASES:
        return
    b=Joinery("Display",c)
    boardwall(b,kind,32.)
    CASES[kind](b)
    b.finish()
