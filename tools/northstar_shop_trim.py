"""Joinery in Minnesota's workshops and north bank homes.

Each object occupies one solid area of the room. Local X goes east, Y north, Z up.
"""

from math import cos, sin, tau

from northstar_housewares import Joinery


def woodwork(c, kind):
    return {
        "fizzroom": (c.teal,c.ash,c.plum),
        "flameroom": (c.iron,c.walnut,c.sun),
        "dressingfloor": (c.juniper,c.oak,c.red),
        "splicebench": (c.sky,c.ash,c.sun),
        "goingtrain": (c.iris,c.walnut,c.gold),
        "ciderpress": (c.red,c.oak,c.leaf),
        "coatcheck": (c.juniper,c.walnut,c.sun),
        "tomatosoup": (c.plum,c.ash,c.red),
        "pianoparlor": (c.sky,c.walnut,c.iris),
        "millinery": (c.iris,c.ash,c.teal),
        "kilnroom": (c.red,c.oak,c.teal),
    }[kind]


def boardwall(b,kind,d):
    c=b.c
    paint,wood,accent=woodwork(c,kind)
    b.box(16.,d-2.177,18.54,32.,4.287,37.08,paint[1])
    for i in range(8):
        x=2.+4.*i
        b.box(x,d-4.298,19.,3.876,.711,36.484,paint[3+i%2])
    for z in (1.211,11.721,36.741):
        b.eased((16.,d-3.04,z),(32.,5.772,1.796),.182,wood[2])
        b.eased((16.,d-3.441,z+.904),(32.,6.117,.631),.193,wood[4])
    for x in (.992,31.008):
        b.eased((x,d-3.291,18.728),(1.947,5.826,37.446),.196,wood[2])
        b.eased((x,d-3.873,35.429),(1.958,6.273,1.633),.219,wood[4])
        b.bore((x,d-6.411,35.457),(x,d-7.439,35.457),.418,c.gold[4],7)


def hutch(c,kind,tools):
    b=Joinery("Tools" if tools else "Stock",c)
    paint,wood,_=woodwork(c,kind)
    boardwall(b,kind,32.)
    b.eased((16.,16.378,1.273),(30.527,24.938,2.535),.632,wood[1])
    b.eased((16.,15.784,6.622),(29.762,24.756,9.665),.424,wood[2])
    if tools:
        for z in (4.348,8.615):
            for x in (6.677,16.,25.323):
                b.drawer(x,3.474,z,9.034,3.934,wood)
    else:
        for x in (8.918,23.082):
            b.front((x,3.219,6.733),(13.833,1.176,8.448),.846,paint[3])
            b.front((x,2.562,6.734),(11.84,.896,6.512),.716,paint[2])
            b.front((x,1.997,6.734),(10.536,.448,5.424),.437,paint[3])
            b.knob((x+(3.9 if x<16. else -3.9),1.733,7.006),.558)
    b.eased((16.,14.951,11.649),(31.367,27.228,1.447),.42,wood[4])
    b.box(16.,14.961,12.362,29.624,25.863,.24,wood[3])
    for x in (2.444,29.556):
        b.eased((x,20.511,23.184),(1.672,14.984,21.615),.209,wood[2])
        b.box(x,12.897,22.513,.812,.657,19.581,wood[5])
    for z in (13.067,23.124,33.184):
        b.eased((16.,20.377,z),(29.672,15.784,1.078),.263,wood[3])
        b.box(16.,12.414,z,29.22,.472,.573,c.gold[3])
    return b


def wainscot(c,kind):
    paint,wood,_=woodwork(c,kind)
    for west in (False,True):
        b=Joinery("West" if west else "East",c)
        x=3.284 if west else 12.716
        b.box(x,16.,5.817,6.531,32.,11.582,paint[1])
        for i in range(8):
            a=x+(3.35 if west else -3.35)
            b.box(a,2.+4.*i,5.322,1.149,3.861,10.428,paint[3+i%2])
        b.eased((x+(.912 if west else -.912),16.,11.282),
                (8.373,31.997,2.097),.342,wood[3])
        b.eased((x+(.912 if west else -.912),16.,12.319),
                (8.373,31.997,.638),.274,wood[4])
        for y in (1.682,30.318):
            b.eased((x+(.912 if west else -.912),y,6.445),
                    (8.386,3.175,12.886),.377,wood[2])
            b.bore((x,y,12.873),(x,y,13.576),.827,c.gold[4],8)
        b.finish()


def worktop(c,kind,stone=False,*,name="Bench"):
    paint,wood,_=woodwork(c,kind)
    b=Joinery("Stone" if stone else name,c)
    for x in (3.841,28.159):
        for y in (4.693,27.307):
            b.lathe((x,y,.057),[(0,1.897,wood[1]),(.876,1.924,wood[2]),
               (1.431,1.472,wood[3]),(3.525,1.472,wood[3]),(4.621,1.684,wood[4]),
               (5.786,1.293,wood[2]),(9.644,1.469,wood[2])],8,smooth=False)
    b.eased((16.,16.,2.481),(25.14,23.181,1.086),.226,wood[3])
    b.eased((16.,16.,8.614),(26.755,24.113,4.812),.496,paint[2])
    for x in (9.727,22.273):
        b.drawer(x,3.972,8.732,12.172,4.178,wood)
    b.eased((16.,16.,11.346),(30.177,29.294,1.78),.558,wood[2])
    for j in range(7):
        b.eased((16.,3.617+4.13*j,12.393),(29.632,4.098,.948),.197,wood[3+j%2],n=1)
    for x in (2.617,29.383):
        for y in (3.069,28.931):
            b.bore((x,y,12.679),(x,y,12.974),.516,c.gold[4],6)
    return b


def star(b,x,y,z,r,ink):
    points=[]
    for i in range(10):
        a=tau*(i*.1+.25)
        size=r*(.437 if i%2 else 1.)
        points.append((x+size*cos(a),z+size*sin(a)))
    b.relief(points,y,.458,ink)
