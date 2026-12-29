"""Riverside, north shore and lakeshore recovery stations."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_care import heart, trace
from northstar_copper import folded, metal_hip, seal
from northstar_districts import awning, courses, faces, lamp, nameboard, outline
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate


def winona(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.lime,m.pale,seed=39,crown=m.port)
    m.door(m.pale)
    m.arcade((3.479,13.014,34.987,47.858,60.527),m.brick,m.pale,base=21.495)
    m.bay(8.21,7.572,c.walnut,n=2,bow=1.27)
    m.bay(41.288,10.236,c.walnut,n=3,bow=1.714)
    m.bay(54.192,9.771,c.walnut,n=3,bow=1.214,lit=False)
    m.planter(8.244,4.736,6.192,m.port)
    m.planter(41.263,4.636,8.757,m.port)
    m.plate()
    # The portico under the heart is a recessed semicircular transom.
    for i in range(9):
        a=pi*i/9.
        u=pi*(i+1)/9.
        b.relief([(24.,24.27),(24.+6.82*cos(a),24.27+5.043*sin(a)),
                  (24.+6.82*cos(u),24.27+5.043*sin(u))],9.616,.637,
                 m.hot if i%2==0 else m.pane[4])
        b.bore((24.,8.796,24.27),(24.+6.82*cos(a),8.796,24.27+5.043*sin(a)),
               .135,c.gold[4],7)
    b.box(24.,8.88,24.043,14.199,1.324,.682,m.pale[5])
    metal_hip(b,s,m,(1.01,1.069,62.99,62.931),m.eave,8.96,21.36,15.6,m.red,
              badge=seal,bays=10,seed=71)
    # Two narrow ventilators with copper mesh sit on the sheltered rear deck.
    for x in (15.357,48.623):
        b.eased((x,36.682,51.272),(6.558,8.527,1.472),.635,m.port[2])
        for j in range(3):
            b.eased((x,36.682,52.201+j*.581),(6.291,8.233,.532),.331,m.tin[3+j%2])
        b.eased((x,36.682,54.316),(7.731,9.691,1.368),.61,m.red[4])
        s.eased((x,36.682,55.34),(7.838,9.836,1.341),1.316,m.snow[5])


def brainerd(m):
    b,s,c=m.body,m.s,m.c
    m.house(c.ash,m.ledge,m.sand,mode="logs",seed=105,arched=False)
    m.door(c.ash,light=True)
    m.bay(9.207,7.119,c.ash,y=9.462,n=2,h=12.261)
    m.bay(47.346,20.919,c.ash,y=8.736,n=5,h=13.518)
    m.truss(3.635,60.243,25.667,c.walnut,m.sand,height=5.34,sections=14)
    for x in (13.282,34.684):
        b.lathe((x,5.393,.091),[(0.,1.631,m.ledge[2]),(3.153,1.62,m.ledge[4]),
                (3.567,1.734,m.sand[5]),(3.721,1.112,c.ash[2]),
                (23.356,1.036,c.walnut[4]),(23.623,1.391,m.sand[4]),
                (25.283,1.527,c.ash[3])],10,smooth=False)
        for sign in (-1,1):
            brace(b,(x,5.316,21.29),(x+sign*4.384,5.316,25.827),1.075,1.065,c.ash[5])
    m.bench(45.561,18.104,3.961,m.sand)
    m.planter(8.311,4.238,6.869,m.sage)
    # Glazed pulse register on the Brainerd truss.
    b.front((50.636,3.273,27.743),(15.46,1.266,7.428),.629,c.gold[4])
    b.front((50.636,2.654,27.743),(14.741,.924,6.818),.428,m.port[2])
    trace(b,50.67,1.971,27.73,1.061,m.milk[5])
    metal_hip(b,s,m,(1.024,1.191,62.976,62.809),m.eave,14.48,26.,17.52,m.blue,
              badge=seal,bays=12,seed=21)
    # Clipped stone flue behind the west hip.
    from northstar_winona import flue
    flue(b,s,m,11.783,42.613,39.281,53.58,m.ledge)


def detroit(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.milk,m.ledge,m.sage,mode="wood",seed=91,arched=False)
    m.door(m.sage)
    m.bay(8.382,8.184,m.sage,y=10.281,n=3,h=11.432,bow=2.218)
    m.bay(47.642,23.347,m.sage,y=10.714,n=6,h=12.414,bow=3.074)
    m.planter(8.547,4.528,8.542,m.sage)
    m.planter(47.341,3.841,20.317,m.sage)
    for x in (3.62,13.301,34.7,60.197):
        b.eased((x,7.476,14.432),(1.843,2.231,28.77),.173,m.ledge[4])
        b.eased((x,7.204,3.166),(2.441,2.64,6.239),.461,m.ledge[3])
        b.eased((x,7.141,6.493),(2.892,2.88,.688),.172,m.ledge[5])
        b.eased((x,7.117,24.163),(2.783,3.117,1.62),.214,m.milk[5])
    for x,w,n in ((8.362,11.76,5),(47.268,27.228,9)):
        m.hood(x,10.612,25.712,w,7.151,3.636,m.sage,m.milk,n)
    m.hood(24.,9.437,25.223,19.321,6.916,2.531,m.port,m.milk,7)
    b.eased((23.99,5.437,27.792),(18.948,6.889,6.819),.482,m.sage[2])
    m.escutcheon(24.,2.049,28.812,5.334)
    # Bronze wave inlay carried on the turned-out canopy rail.
    b.front((47.689,6.948,28.266),(25.124,2.336,4.887),.328,m.sage[2])
    for k in (0,1):
        b.bend([(35.32+j*.94,5.624,27.656+.666*sin(.68*j)+k*1.47)
                for j in range(27)],.299,c.gold[4] if k else m.milk[5],7)
    metal_hip(b,s,m,(1.,1.146,63.,62.854),m.eave,14.48,26.,17.52,m.blue,bays=12,seed=33)
    # A small copper ventilator, with punched roundels in its four vents.
    x,y,z=41.756,32.14,52.421
    b.lathe((x,y,z),[(0.,4.616,m.tin[2]),(1.248,4.228,m.sage[4]),(1.428,3.519,m.sage[2]),
            (4.726,3.471,m.sage[3]),(4.961,4.12,c.gold[5]),(5.217,4.592,m.sage[4]),
            (8.271,.654,m.sage[4]),(9.679,.398,c.gold[4])],12,smooth=False)
    for i in range(12):
        a=(i+.5)*tau/12
        v=Vector((cos(a),sin(a),0.))
        p=Vector((x,y,z+3.111))
        b.bore(p+v*3.184,p+v*3.431,.689,m.tin[1],9)
    s.lathe((x,y,z),[(5.406,4.461,m.snow[4]),(6.294,4.157,m.snow[5]),
            (8.876,.822,m.snow[6])],12,smooth=False)


def ring(b,m,p,r,*,lobes=4):
    # A life ring secured to the pier entrance by four canvas wraps.
    p=Vector(p)
    b.hoop(p,r,.271*r,m.milk[5],axis=Y,n=36,sides=9)
    for i in range(lobes):
        a=i*tau/lobes
        b.bend([p+Vector((cos(a+.111*k),0,sin(a+.111*k)))*r for k in range(-2,3)],
               r*.296,m.red[4],sides=9)
    b.hoop(p+Y*.018,r*1.292,.055*r,m.c.oak[5],axis=Y,n=32,sides=5)


def porthole(b,m,p,r,ink,lit=True):
    p=Vector(p)
    b.lathe(p,[(-.368*r,r*1.141,ink[2]),(-.02*r,1.187*r,ink[3]),
              (.12*r,1.103*r,ink[4]),(.158*r,r*.996,ink[5]),(.147*r,.882*r,ink[4]),
              (.02*r,.824*r,m.tin[2]),(.035*r,.817*r,m.hot if lit else m.cold)],24,axis=-Y)
    for i in range(8):
        a=i*pi/4
        b.bore(p+Vector((cos(a),0,sin(a)))*r,
               p+Vector((cos(a),-.204,sin(a)))*r,.064*r,ink[2],7)


def split(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.pale,m.ledge,m.sage,crown=m.sage,seed=217)
    m.door(m.pale)
    m.bay(9.111,7.336,m.sage,y=9.22,z=8.319,h=11.912)
    m.bay(43.113,12.564,m.sage,y=10.116,z=7.643,h=12.487,n=3)
    for x in (4.118,59.669):
        b.box(x,8.328,14.467,3.168,7.969,28.981,m.ledge[3])
        for j in range(9):
            b.eased((x,8.212,1.653+3.113*j),(3.477,8.267,3.042),.172,m.lime[3+j%3])
    m.truss(4.437,59.436,25.816,m.sage,m.ledge,sections=12,height=4.414)
    m.planter(9.241,4.467,6.672,c.ash)
    m.bench(42.128,15.103,3.761,m.sand)
    m.escutcheon(24.,2.124,28.792,5.621)
    # Rope rack and the drum facing the Split Rock ferry approach.
    b.box(54.842,10.92,13.556,5.328,4.812,19.146,c.walnut[3])
    for h in (8.313,17.757):
        b.box(54.812,8.163,h,5.817,1.067,1.841,m.sand[4])
    ring(b,m,(54.863,7.177,14.263),3.853)
    metal_hip(b,s,m,(1.03,1.226,62.97,62.774),m.eave,9.84,20.08,17.68,m.sage,
              bays=8,seed=16)
    # Roof hatch, storm cowl and flashing on the sheltered side of the ridge.
    outline(b,s,(13.231,26.576,25.31,37.234),52.423,1.519,m.tin[2],snow=m.snow[5])
    outline(b,s,(13.641,27.061,24.911,36.768),53.817,.516,m.sage[4])
    for x in (46.759,51.173):
        b.lathe((x,32.,52.222),[(0.,2.071,m.tin[2]),(1.396,1.876,m.tin[4]),
              (1.851,1.242,m.tin[3]),(4.361,1.277,m.tin[4]),(4.797,1.523,m.tin[5]),
              (6.216,1.406,m.tin[1]),(6.274,2.134,m.tin[2]),(7.614,.39,m.sage[3])],12)
        s.lathe((x,32.,58.673),[(0.,2.095,m.snow[4]),(.597,1.796,m.snow[5]),
                (1.626,.531,m.snow[6])],12)


def marais(m):
    b,s,c=m.body,m.s,m.c
    m.eave=33.12
    m.house(c.oak,m.ledge,m.milk,mode="wood",seed=42,crown=m.port,arched=False)
    m.door(m.milk,m.port,light=True,lanterns=False)
    for x,w,n in ((8.739,9.364,2),(47.481,22.277,5)):
        m.bay(x,w,m.milk,n=n,y=9.537,z=8.257,h=13.628,bow=1.662)
    m.planter(8.254,4.987,8.55,m.port)
    b.eased((47.627,10.63,25.463),(24.993,10.517,2.629),.513,c.oak[2])
    b.eased((47.627,10.477,25.163),(25.219,10.924,.519),.194,m.milk[5])
    for x in (12.519,35.478):
        m.hanging(x,4.098,26.491,5.648)
    # Slate shelter over the two glazed doors. The shallow cornice turns at
    # the corner and the display sill stays red, like the original counter.
    b.eased((24.,6.043,26.481),(28.182,9.028,1.142),.667,m.ledge[4])
    b.eased((24.,6.312,27.22),(27.937,8.851,1.469),.491,m.port[3])
    b.eased((24.,6.575,28.358),(26.411,8.27,.834),.318,m.red[4])
    s.eased((24.,6.65,28.911),(26.248,8.412,1.046),.847,m.snow[5])
    for sign in (-1,1):
        u=24.+sign*11.193
        b.bore((u,10.231,30.751),(u,2.284,26.892),.239,m.tin[3],9)
        b.bore((u,10.231,21.25),(u,2.483,26.621),.328,m.milk[4],9)
    b.eased((47.52,5.977,4.044),(24.186,6.231,6.651),.317,m.port[3])
    b.eased((47.52,5.825,7.508),(24.688,6.779,.772),.293,m.port[4])
    s.eased((47.52,5.825,8.132),(24.599,6.677,.844),.391,m.snow[5])
    for i in range(4):
        b.front((38.679+i*5.931,2.794,4.24),(5.227,.481,4.717),.227,m.port[2])
        b.front((38.679+i*5.931,2.486,4.24),(4.493,.217,4.153),.183,m.port[4])
    # Swept hip. Six courses along the curve, continuous corner seams and
    # a folded copper fascia. No other North Shore clinic has this roof.
    def fold(t,z):
        x=3.04+20.32*t
        d=3.04+27.44*t
        return [Vector((u,y,z)) for u,y in ((x,d),(64-x,d),(64-x,64-d),(x,64-d))]
    shape=[(0.,0.),(.18,.12),(.44,.41),(.71,.74),(.92,.96),(1.,1.)]
    edge=fold(0.,m.eave)
    for j,(t,h) in enumerate(shape[1:]):
        high=fold(t,m.eave+h*13.36)
        for i in range(4):
            a,q=edge[i],edge[(i+1)%4]
            u,w=high[i],high[(i+1)%4]
            loop=[a,q,w,u]
            b.prism([v-Z*1.012 for v in loop],Z*1.02,m.tin[2+j%3])
            s.prism(loop,Z*.909,m.snow[5])
            b.bore(a+Z*.111,u+Z*.111,.412,m.sage[3],8)
            b.bore(a,q,.187,m.tin[5],7)
            for k in range(1,8):
                p=a.lerp(q,k/8)
                r=u.lerp(w,k/8)
                b.bore(p+Z*.137,r+Z*.137,.126,m.tin[4],6)
        edge=high
    b.prism(edge,Z*.512,m.port[4])
    s.prism([p+Z*.488 for p in edge],Z*.922,m.snow[5])
    # Heart and trace on the projecting red signboard. Tie the feet back
    # to the slope so the bottom edge clears the snow lip.
    for x in (17.312,30.688):
        b.box(x,6.46,33.48,1.542,2.694,9.26,c.walnut[2])
        b.bore((x,5.813,39.47),(x,17.812,38.039),.434,m.tin[2],8)
    b.front((24.,5.313,38.562),(18.288,3.131,16.766),1.738,m.port[2],4)
    b.front((24.,3.876,38.558),(17.613,1.851,15.982),1.52,m.red[4],4)
    m.escutcheon(24.,2.826,38.565,6.727,pulse=True)
    # Freshwater channel markers on the fixed ends of the counter.
    for i,x in enumerate((36.742,57.929)):
        p=Vector((x,8.312,18.651))
        b.bore(p-Z*9.337,p+Z*6.947,.222,c.gold[4],8)
        b.bore(p+Z*5.941,p+Z*6.924,.578,c.gold[3],8,.218)
        b.relief([(x,17.669),(x+3.,15.632),(x,13.371)],7.953,.431,
                 m.red[4] if i==0 else m.sage[4])


def duluth(m):
    b,s,c=m.body,m.s,m.c
    m.house(m.grey,m.ledge,m.tin,seed=316,arched=False,crown=m.blue)
    m.door(m.zinc,m.port,lanterns=False)
    m.bay(8.704,8.573,m.tin,y=9.146,z=7.314,h=13.179,lit=False)
    m.bay(47.536,24.616,m.tin,y=7.695,z=8.144,h=13.318,n=5)
    # The steel-and-glass display continues around the lake corner.
    rotate(b,pi/2,(60.831,7.283,0.))
    b.box(4.738,1.282,4.039,10.481,3.713,8.014,m.tin[3])
    for i in range(3):
        x=1.647+i*3.322
        b.box(x,-.517,14.689,3.291,.438,13.339,m.hot if i%2 else m.cold)
        b.box(x-1.582,-.817,14.627,.661,.784,14.719,m.zinc[4])
    for z in (7.883,17.593,21.736):
        b.box(4.837,-.371,z,10.981,2.583,.714,m.tin[3])
    rotate(b)
    for x in (3.613,13.22,34.716,60.807):
        b.eased((x,6.758,13.073),(2.24,1.952,25.715),.261,m.tin[3])
        for z in (1.842,22.267):
            b.box(x,6.663,z,3.171,2.529,2.959,m.zinc[4])
            for u in (-1,1):
                b.knob((x+u*.844,5.329,z),.244,m.tin)
    b.eased((47.419,5.267,5.218),(23.426,4.277,5.169),.337,m.blue[2])
    for j in range(3):
        b.front((39.734+7.712*j,3.017,5.242),(7.078,.483,4.283),.281,m.blue[3])
    b.eased((47.421,5.117,7.598),(24.031,4.826,.799),.313,m.milk[5])
    m.bench(48.661,18.826,3.472,c.ash)
    m.planter(8.284,4.448,7.624,m.blue)
    # Riveted canopy suspended by double stays, with port and starboard lamps.
    b.eased((32.,6.471,24.189),(60.263,10.411,1.463),.587,m.tin[2])
    b.eased((32.,6.364,24.963),(60.716,10.984,.724),.531,m.port[4])
    s.eased((32.,6.486,25.573),(60.712,10.879,.995),.913,m.snow[5])
    for i in range(27):
        b.knob((3.158+i*2.208,1.197,24.087),.188,m.zinc)
    b.box(32.,10.98,28.815,56.083,5.612,6.988,m.tin[3])
    b.box(32.,7.588,28.518,57.691,1.468,6.216,m.blue[2])
    for x in (8.417,16.672,25.131,33.379,41.721,50.023,56.648):
        porthole(b,m,(x,6.861,28.071),2.369,m.zinc,x in (16.672,33.379,41.721))
    for x in (4.021,12.594,36.317,46.671,60.224):
        b.bore((x,7.281,31.582),(x,1.622,25.132),.27,m.zinc[4],7)
        b.bore((x,6.937,31.241),(x,5.941,30.108),.461,m.tin[4],8)
    for x in (12.183,35.835):
        m.hanging(x,3.971,23.579,4.832)
    metal_hip(b,s,m,(1.08,1.274,62.92,62.726),m.eave,6.08,28.32,24.56,m.blue,
              badge=lambda b,m,p,n:seal(b,m,p,n,radius=10.606,pulse=True),bays=13,seed=81)
    # A pair of roof windows with cast metal fins straddles the seal.
    for x in (12.451,51.549):
        b.front((x,16.881,47.258),(9.972,12.136,8.991),.553,m.tin[2])
        porthole(b,m,(x,10.641,47.821),3.217,c.gold,x<32.)
        b.eased((x,17.156,52.144),(11.483,14.637,.824),.363,m.zinc[3])
        s.eased((x,17.141,52.881),(11.598,14.878,1.321),.676,m.snow[5])
        for d in (-1,1):
            b.box(x+4.311*d,10.589,47.965,.476,1.212,7.462,m.zinc[4])
