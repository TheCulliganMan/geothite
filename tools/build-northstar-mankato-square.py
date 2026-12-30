"""Mankato's two matching masonry footprints. Elevations in game source pixels."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_arena import cup
from northstar_art import ramp
from northstar_districts import faces, lamp, outline
from northstar_duluth import Lot
from northstar_farmstead import brace
from northstar_gothic import shingles
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate
from northstar_townclock import clock


def steps(m):
    """Folded copper in three courses, each with its own cap of snow."""
    b, cap = m.b, m.cap
    terraces = [((1.891,3.183,94.109,61.485),28.627,31.081),
                ((11.041,6.612,84.959,57.466),37.566,39.644),
                ((22.98,11.47,73.02,53.23),47.081,49.081)]
    for i,(rect,low,top) in enumerate(terraces):
        l,f,r,v = rect
        h = top-low
        outline(b,cap,rect,low,h,m.copper[1],over=.375)
        outline(b,cap,rect,low+.542,.523,m.lime[5],over=.582)
        outline(b,cap,rect,low+.913,h-.929,m.copper[4],over=.631)
        outline(b,cap,rect,top-.713,.814,m.copper[3],over=.02,snow=m.snow[6])
        count = (15,12,8)[i]
        for j in range(count):
            x = l+(r-l)*(j+.5)/count
            b.box(x,(f+v)*.5,top+.164,(r-l)/count-.154,v-f-.192,.426,m.copper[3+j%2])
            b.bore((x,f+.321,top+.32),(x,v-.143,top+.32),.215,m.copper[5],6)
        if i == 2:
            continue
        a,y,u,q = terraces[i+1][0]
        height = terraces[i+1][1]-top
        block = (a+1.251,y+.974,u-1.251,q-1.148)
        b.box(48.,(block[1]+block[3])*.5,top+height*.5,
              block[2]-block[0],block[3]-block[1],height+.362,m.plum[2])
        for side,(angle,origin,length) in enumerate(faces(block)):
            rotate(b,angle,origin)
            n = round(length/8.218)
            for j in range(n):
                x = length*(j+.5)/n
                shade = m.warm if (side*2+j+i)%7==1 else m.pane[3+(j+side)%2]
                b.front((x,-.284,top+height*.532),(length/n-1.379,.733,height-1.441),
                        .563,shade,n=2)
                b.box(x,-.737,top+height*.532,.354,.314,height-1.272,m.gold[3])
            rotate(b)


def cupola():
    m = Lot("quarrycup","Quarry Course",96,64,door=40,town="Mankato")
    m.copper = ramp("Mankato copper","44222a 592624 7c3e29 994e32 b06842 d18c54 e8ae6c f4d393",.529,.34)
    b, cap = m.b, m.cap
    lot = (3.641,9.436,92.352,59.795)
    m.shell(lot,28.652,m.plum,trim=m.copper,step=7.64,row=2.638)
    m.returns(lot,[8.],m.lime,spacing=14.,w=9.236,h=14.127,arch=False)
    m.door_at(9.397,paint=m.blue,trim=m.gold,double=True,glass=m.pane[4])
    for x,w in ((20.167,14.392),(60.711,14.816),(77.637,13.96)):
        panes(b,x,9.288,7.033,w,15.551,m.gold,37.<x<69.,False)
        for s in (-1,1):
            a = x+s*w*.478
            brace(b,(a,7.682,22.43),(x,7.682,19.341),.624,.649,m.gold[4])
            brace(b,(a,7.616,17.051),(x,7.616,20.381),.38,.546,m.gold[6])
            b.box(x+s*w*.232,7.913,12.74,.384,.388,11.219,m.gold[2])
        b.eased((x,7.421,5.531),(w+2.373,3.326,1.041),.571,m.lime[5])
    for x in (8.137,87.863):
        b.front((x,7.681,15.96),(7.626,6.077,25.407),.93,m.copper[2],2)
        for j in range(5):
            xx = x+(j-2)*1.295
            b.bore((xx,4.386,5.117),(xx,4.386,26.972),.398,m.gold[3+j%2],6)
        for z,w in ((3.287,9.482),(5.31,8.94),(26.,8.49),(27.834,9.681)):
            b.eased((x,6.473,z),(w,6.537,1.737),.577,m.lime[4])
        lamp(b,m,x,5.183,17.937,m.jet)
    for s in (-1,1):
        for i in range(3):
            width = 13.549+i*4.417
            x = 48.+s*(8.174+width*.5)
            z = 32.104+i*2.07
            b.front((x,5.661,z),(width,4.72,1.623),.353,m.gold[4],2)
            b.front((x,3.268,z),(width-.918,.573,.896),.237,m.milk[5],2)
    steps(m)
    cup(m, (48., 3.483, 36.379))
    m.finish()

def finial(m,x,y):
    b = m.b
    b.lathe((x,y,50.616),[(0.,1.853,m.lime[2]),(1.111,1.961,m.lime[5]),
             (1.556,1.326,m.lime[3]),(3.415,1.264,m.lime[5]),
             (4.629,.694,m.gold[3]),(6.785,.144,m.gold[5])],n=8,smooth=False)


def ammonite(m,point):
    """An incised spiral in the keystone above the geology classroom."""
    b = m.b
    p = Vector(point)
    b.lathe(p,[(-.32,3.672,m.lime[2]),(.586,3.814,m.lime[5]),
               (.985,3.461,m.lime[6]),(1.072,3.163,m.lime[3])],axis=-Y,n=20)
    b.bend([p+Vector((cos(.33*i),0.,sin(.33*i)))*(.316+i*.074)-Y*1.13
            for i in range(36)],.243,m.milk[5],5)


def campus_colors(m, x, wool):
    """Pair the courtyard inlay with the two standards on the clock piers."""
    b = m.b
    for side in (-1, 1):
        peg = x + side * 1.036
        b.bore((peg, 6.421, 45.361), (peg, 4.321, 45.361), .345, m.gold[2], 8)
        end = x + side * 4.215
        b.lathe((end, 4.43, 45.361), [(-.19, .29, m.gold[3]), (.25, .535, m.gold[4]),
                                      (.66, .32, m.gold[6]), (.91, .027, m.gold[5])],
                n=8, axis=X * side)
    b.bore((x-4.195, 4.43, 45.361), (x+4.195, 4.43, 45.361), .235, m.gold[4], 8)
    for i in (-1, 0, 1):
        b.eased((x+2.84*i, 4.393, 45.058), (.975, .703, 1.083), .167, wool[1])
    # Double hems run around the point of the pennant, clear of the lamps.
    def shield(half, top, point, back, color):
        shoulder = point + half * .912
        b.relief([(x-half, top), (x+half, top), (x+half, shoulder),
                  (x, point), (x-half, shoulder)], back, .202, color)
    shield(3.552, 44.993, 30.392, 4.492, wool[0])
    shield(3.328, 44.781, 30.756, 4.316, m.gold[5])
    shield(2.957, 44.419, 31.429, 4.143, wool[2])
    for side in (-1, 1):
        b.relief([(x+side*2.92, 44.387), (x+side*1.77, 44.387),
                  (x+side*2.92, 34.155)], 3.962, .058, wool[1])
    # Four folded rays, cut into warm and pale faces like the stone below.
    z = 38.289
    edges = [(0., 4.126), (.854, 1.065), (2.673, 0.), (.854, -1.065),
             (0., -4.126), (-.854, -1.065), (-2.673, 0.), (-.854, 1.065)]
    for i, (a, bpt) in enumerate(zip(edges, edges[1:] + edges[:1])):
        b.relief([(x, z), (x+a[0], z+a[1]), (x+bpt[0], z+bpt[1])],
                 3.976, .236, m.gold[4] if i%2 else m.milk[6])


def clock_hall():
    m = Lot("bedrockhall","Campus Hall",96,64,door=40,town="Mankato")
    b, cap = m.b, m.cap
    m.slate = m.jet
    lot = (3.551,13.551,92.473,59.79)
    m.shell(lot,32.471,m.brick,trim=m.lime,step=6.017,row=2.241)
    m.cornice(lot,32.2,m.lime,step=5.621)
    m.returns(lot,[8.3],m.lime,spacing=14.5,w=9.674,h=15.691,arch=True)
    for x in (13.621,66.621,82.656):
        panes(b,x,13.163,8.073,10.862,15.741,m.lime,x>70,True)
        for s in (-1,1):
            b.box(x+s*2.724,11.944,16.489,.426,.417,14.973,m.jet[2])
        b.eased((x,11.986,6.873),(13.289,4.472,1.252),.342,m.lime[4])
    for x in (3.628,90.589):
        b.prism([(x,13.581,32.416),(x,59.854,32.416),(x,34.194,46.749)],X*2.369,m.brick[3])
        rotate(b,-pi/2 if x<30 else pi/2,(3.792 if x<30 else 92.842,34.194,0.))
        m.port((0.,0.,37.43),3.431,m.lime,lit=True)
        rotate(b)
    for y in (9.614,62.216):
        shingles(b,cap,m,(1.287,y,33.8),(1.287,34.194,47.821),(93.426,0.,0.),
                 19+int(y),7,14,thaw=-.239)
        b.bore((1.81,y,33.136),(94.34,y,33.136),.674,m.lime[5],7)
    b.bore((1.318,34.194,47.654),(94.66,34.194,47.654),1.274,m.jet[5],8)
    cap.bore((1.34,34.194,48.838),(94.63,34.194,48.838),1.239,m.snow[6],8)
    tower = (24.961,9.112,55.039,32.48)
    m.shell(tower,50.981,m.brick,trim=m.lime,row=2.402,step=6.237)
    for j in range(3):
        z = 51.17+2.164*j
        rect = (23.583+j*3.557,6.94+j*.426,56.417-j*3.557,33.624-j*.462)
        outline(b,cap,rect,z,1.78,m.brick[4],over=.37)
        outline(b,cap,rect,z+1.436,.741,m.lime[5],over=.847,snow=m.snow[6])
    for x in (26.467,53.533):
        b.eased((x,7.711,26.47),(2.575,3.221,47.187),.357,m.lime[4])
        for z,d,h in ((4.132,4.773,4.188),(27.831,3.778,2.619),
                      (47.143,3.967,2.172),(49.378,4.668,2.421)):
            b.eased((x,7.524,z),(d,d,h),.351,m.lime[5])
        finial(m,x,8.96)
        lamp(b,m,x,6.142,16.38,m.jet)
    wool = ramp("Campus wool", "321d45 562772 7a3d97", .91)
    for x in (26.467, 53.533):
        campus_colors(m, x, wool)
    m.door_at(9.046,paint=m.sage,trim=m.lime,double=True,glass=m.pane[4])
    b.arch(40.,7.799,23.692,8.674,1.773,3.817,m.lime[5],count=19)
    b.relief([(40.+8.751*cos(j*pi/16),23.454+8.751*sin(j*pi/16))
              for j in range(17)],8.886,1.961,m.pane[3])
    for i in range(7):
        a = pi*(i+1)/8
        b.bore((40.,6.612,23.632),(40.+8.754*cos(a),6.612,23.632+8.754*sin(a)),
               .367,m.gold[3],6)
    ammonite(m,(40.,5.673,32.241))
    clock(b,m,(40.,4.617,45.841),7.592,"StreetDial")
    m.finish()


if "--campus" not in sys.argv:
    cupola()
clock_hall()
