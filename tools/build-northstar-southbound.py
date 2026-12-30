"""The stepped Route 19 entrance to Vic and Joan's passenger hall."""

from math import cos, pi, sin
from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_districts import courses, lamp, nameboard, shopdoor
from northstar_farmstead import star
from northstar_housewares import Joinery
from northstar_navigation import rotate
from northstar_residences import Home
from northstar_winona import flowers


def landing(m):
    # Both carpet triggers meet one continuous landing. Only the steps on
    # the far side of the warp descend below the trail. No freestanding roof.
    c, s = m.c, m.s
    deck = Joinery("Landing", c)
    for i in range(8):
        y = 30.79 - i * 3.576
        z = .684 - i * .617
        deck.eased((32., y, z - 1.256), (34., 3.551, 2.512), .113, m.pale[max(1, 5-i//2)], n=1)
        deck.eased((32., y - 1.481, z), (32., .407, .168), .06, m.c.gold[4-i//3], n=1)
        for x in [19., 45.]:
            deck.eased((x, y, z+.132), (1.747, 1.054, .173), .084, m.hot, n=1)
    for i in range(4):
        for j in range(3):
            deck.eased((20. + i*8., 34.76 + 5.257*j, .291), (7.987, 5.241, .821),
                       .104, m.pale[4+(i+j)%2], n=1)
    for x in (24., 40.):
        for sign in (-1., 1.):
            deck.bore((x+sign*4.281, 43.111, .847), (x, 39.14, .847), 1.211, m.port[2], 8)
            deck.bore((x+sign*3.836, 43.28, 1.715), (x, 39.673, 1.715), .608, m.brick[6], 8)
    for x in (8., 56.):
        deck.box(x, 23.92, -.361, 15.819, 47.905, 8.916, m.pale[2])
        for i in range(6):
            deck.eased((x, 6.712+i*7.115, 4.152), (15.806, 7.026, 1.163),
                       .328, m.pale[4+i%2])
        deck.eased((x, 21.075, 5.74), (10.578, 24.145, 2.684), .424, m.grey[3])
        for y in (13.769, 18.491, 23.213, 27.935):
            flowers(deck, s, m.v, m, x, y, 6.385, 10.139, m.blue, int(y))
        s.eased((x, 38.378, 4.753), (15.988, 13.414, 1.028), .514, m.snow[4])
    # The polished handrails begin on solid stone outside both walking lanes.
    for x in (15., 49.):
        for i in range(4):
            y = 38.282 - i * 8.514
            top = 11.274 - i * 1.098
            deck.bore((x,y,4.), (x,y,top), .686, m.blue[1], 8)
            deck.bore((x,y,top-.939), (x,y,top+.311), .864, c.gold[4], 8)
        deck.bend([(x,40.,10.124), (x,39.,11.363), (x,38.282,11.274),
                   (x,12.74,7.98), (x,10.457,7.826)], .693, c.gold[4], 10)
    for x in (7.54, 56.46):
        deck.eased((x, 39.89, 6.416), (8.811, 8.811, 3.671), .576, m.blue[1])
        deck.lathe((x,39.89,7.8), [(0.,3.365,m.tin[2]), (1.255,3.295,m.blue[2]),
            (2.465,1.406,c.gold[3]), (7.621,1.183,m.blue[1]), (8.113,2.936,m.tin[2]),
            (8.796,2.591,c.gold[4]), (14.361,3.393,c.lit), (15.118,3.963,m.tin[2]),
            (16.776,1.178,m.blue[1]), (17.748,.387,c.gold[4])], 8, smooth=False)
        for sign in (-1, 1):
            for edge in (-1, 1):
                deck.bore((x+sign*1.804,39.89+edge*1.804,16.366),
                          (x+sign*2.417,39.89+edge*2.417,22.697), .262, m.tin[1], 6)
        s.bore((x,39.89,22.943),(x,39.89,24.791),3.952,m.snow[5],8,.583)
    deck.finish()


def fanlight(b, m):
    # A sandstone arch cut into the red brick of the actual railway abutment.
    def p(r, angle):
        return (32. + r * cos(angle), 20.2 + r * sin(angle))
    for j in range(15):
        a, d = j*pi/15 + .006, (j+1)*pi/15 - .006
        outer = 18.65 if j == 7 else 17.227
        b.relief([p(12.42,a),p(outer,a),p(outer,d),p(12.42,d)], -.18, 1.755,
                 m.c.gold[4] if j == 7 else m.pale[4 + j%2])
        b.relief([p(.11,a),p(12.289,a),p(12.289,d),p(.11,d)], -.126, .449,
                 m.warm if j%2 else m.hot)
        x, z = p(12.128,a)
        b.bore((32.,-.753,20.2), (x,-.753,z), .292,m.blue[1],6)
    b.bore((32.,-.202,20.2),(32.,-1.975,20.2),3.952,m.blue[1],16)
    star(b,(32.,-2.14,20.2),3.032,m.c.gold)


def vestibule(m):
    b, s = m.body, m.s
    courses(b,m,(.331,.384,63.669,4.196),-5.12,67.876,step=8.474,row=3.607)
    rotate(b, pi, (64.,4.673,0.))
    for x in (3.746,60.254,17.519,46.481):
        for i in range(7 if x in (17.519, 46.481) else 17):
            b.eased((x,-.695,-3.12+i*4.238),(4.832,2.779,4.208),
                    .224,m.pale[4+i%2],n=1)
        for z in (6.639,20.53):
            b.eased((x,-1.074,z),(5.742,3.143,1.053),.226,m.pale[5])
    shopdoor(b,m,32.,-.634,m.sage,m.pale,z=-2.307,double=True,glass=m.hot)
    for x in (21.37,42.63):
        b.front((x,-1.406,9.233),(3.661,1.491,20.243),.28,m.sage[2])
        for z in (3.642,9.227,14.812):
            b.front((x,-2.147,z),(2.754,.736,4.517),.326,m.hot)
    fanlight(b,m)
    for x in (10.,54.):
        lamp(b,m,x,-.493,17.755,m.blue)
        b.front((x,-.574,32.624),(8.75,1.077,12.976),1.795,m.blue[1])
        star(b,(x,-1.352,32.624),3.561,m.c.gold)
    for z in (39., 53., 65.5):
        b.eased((32.,-.611,z),(63.461,3.016,2.167),.334,m.pale[4])
        b.box(32.,-2.029,z,63.3,.723,.619,m.c.gold[3])
    nameboard(b,m,"DETROIT LAKES",32.,-1.937,46.,.951,m.blue[1])
    for j in range(9):
        x = 7.626 + 6.111*j
        b.box(x,-.624,59.152,5.713,1.145,8.416,m.blue[1])
        b.box(x,-1.165,59.152,4.767,.688,7.538,m.cold)
        b.box(x,-1.599,60.45,4.938,.456,.583,m.c.gold[3])
    rotate(b)
    s.eased((32.,2.342,68.562),(63.643,4.188,1.227),.588,m.snow[6])


m = Home("southbound","Detroit Lakes | North stair and passenger arch")
landing(m)
vestibule(m)
m.save()
