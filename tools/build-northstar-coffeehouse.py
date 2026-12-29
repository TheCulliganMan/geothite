"""International Falls • ceramic tiles, coffee urn and a cooling sill for the Border Café."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Border Café • International Falls")
c=HousePaint()

from northstar_districts import District, courses, faces, lamp, nameboard, outline, seamed_roof, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_navigation import panes, rotate
from northstar_yard import exhibit

m=District(c)
tin=m.tin
snow=m.snow
lime=m.lime
milk=m.milk

from northstar_carving import curl, oval
from northstar_districts import awning

b=Joinery("BorderCafe",c)
cap=Joinery("BorderCafeSnow",c)
gold=c.gold
red=m.red
tea=m.sage
cherry=c.red
case=c.walnut


def hips():
    # The two long eaves rake in toward a short, raised ridge. The edge
    # tiles are cut to the hip and meet a rounded terracotta capping.
    joins=[(1.921,10.376,32.728),(94.321,10.376,32.728),
           (94.321,62.671,32.728),(1.921,62.671,32.728)]
    west,east=Vector((27.943,36.524,46.217)),Vector((68.298,36.524,46.217))
    corners=[Vector(p) for p in joins]
    for i in range(4):
        left=corners[i]
        right=corners[(i+1)%4]
        a=west if i in (0,3) else east
        d=east if i<2 else west
        u=right-left
        n=u.cross(a-left).normalized()
        rows=7
        def course(v):
            return left.lerp(a,v),right.lerp(d,v)
        footprint=[left,right,d,a] if a!=d else [left,right,d]
        b.prism([p-n*1.412 for p in footprint],n*1.429,red[2])
        # Differentiate the outer courses with a full iron drip tray.
        b.bore(left-Z*.769,right-Z*.769,.796,red[2],9)
        b.bore(left-Z*.994,right-Z*.994,.688,milk[5],10)
        for k in range(rows):
            p,q=course(k/rows)
            r,s=course(min(1.,(k+1.053)/rows))
            count=max(1,round((q-p).length/4.251))
            for j in range(count):
                a0=j/count
                a1=(j+1)/count
                material=red[(3,4,3,4,4,5,4)[(k*11+j*5+i)%7]]
                low=p.lerp(q,a0)+n*.683
                high=p.lerp(q,a1)+n*.683
                top=r.lerp(s,a1)+n*.246
                end=r.lerp(s,a0)+n*.246
                points=[low,high,top] if top==end else [low,high,top,end]
                b.prism([v-n*.783 for v in points],n*.782,material)
                b.bore(low,end,.446,red[4+(k+j)%2],7,.333)
        # Small changes in the lower snow edge expose the overlapping tiles.
        for j in range(13):
            def strip(t):
                l,r=course(.184+.121*sin(t*13.143+i)+.043*cos(34*t))
                return l.lerp(r,t)+n*1.442,a.lerp(d,t)+n*1.316
            l,v=strip(j/13)
            r,u=strip((j+1)/13)
            patch=[l,r,u,v] if u!=v else [l,r,u]
            cap.prism([p-n*1.526 for p in patch],n*1.656,snow[6])
        b.bore(left+Z*.301,a+Z*.746,1.167,red[4],10)
        cap.bore(left.lerp(a,.432)+Z*1.734,a+Z*1.236,.891,snow[6],10)
    b.bore(west+Z*.432,east+Z*.432,1.243,red[4],10)
    cap.bore(west+Z*1.529,east+Z*1.529,1.079,snow[6],10)
    # Flue and sheltered roof vent above the range.
    x=18.469
    b.lathe((x,44.167,33.183),[(0.,3.143,tin[3]),(10.658,3.258,tin[4]),
                  (11.469,2.823,tin[3]),(16.761,2.639,tin[4]),(18.756,4.166,tin[2]),
                  (19.375,4.414,m.zinc[3]),(20.414,.378,m.zinc[5])],16)
    for z in (45.731,49.283):
        b.hoop((x,44.167,z),2.738,.317,m.zinc[4],n=14)
    cap.lathe((x,44.167,52.496),[(0.,4.277,snow[4]),(.953,3.467,snow[6]),
                                   (1.856,1.412,snow[6]),(1.937,.138,snow[6])],15)


def marquee():
    # Curved enamel backplate and brass bulb border.
    x,y,z=49.231,10.881,34.172
    b.front((x,y+1.192,z),(68.331,5.261,13.413),4.349,red[2],5)
    b.front((x,y-.635,z),(67.236,2.223,12.356),3.989,gold[4],6)
    b.front((x,y-1.411,z),(65.963,1.249,11.218),3.646,red[3],6)
    casting(b,"BORDER CAFE",lambda u,v:Vector((x+1.114*u,y-2.299,z+1.228*v)),milk[6],.472)
    for sign in (-1,1):
        star(b,(x+sign*29.683,y-2.119,z),2.194,gold)
        for i in range(17):
            u=x+(i-8)*3.407
            b.bore((u,y-2.035,z+sign*4.123),(u,y-2.465,z+sign*4.123),
                   .348,c.cream,7,.275)
    # Round café cup, saucer and two curls of copper steam.
    b.lathe((x,13.235,39.267),[(0.,6.268,case[3]),(.893,9.259,tea[2]),
            (1.629,9.736,tea[3]),(2.317,9.513,milk[5]),(2.366,7.145,tea[4]),
            (2.051,6.138,tea[2])],24)
    b.lathe((x,13.235,41.352),[(0.,3.346,milk[3]),(.75,3.521,milk[4]),
            (1.151,3.758,red[4]),(2.146,5.049,milk[5]),(4.635,6.117,milk[5]),
            (6.824,6.321,milk[4]),(7.405,6.426,red[3]),(7.891,6.338,milk[6]),
            (7.954,5.811,milk[6]),(7.297,5.737,milk[3]),(6.899,5.691,case[2])],27)
    b.bend([(x+5.519+3.461*cos(j*pi/16),13.238,45.991+2.274*sin(j*pi/16)) for j in range(-8,9)],
           .885,milk[5],10)
    for j in (-1,1):
        path=[]
        for i in range(12):
            t=i/11
            path.append((x+j*2.053+1.118*sin(pi*2*t+.784*j),13.294,
                         48.071+t*(8.471+j*1.381),.498-.316*t))
        curl(b,path,gold[4],8)
    cap.lathe((x,13.235,48.491),[(0,6.079,snow[5]),(.791,6.314,snow[6]),
                 (1.637,5.271,snow[6]),(1.962,3.315,snow[6]),(2.129,.698,snow[6])],22)


def shop():
    rect=(4.368,16.497,91.727,59.489)
    outline(b,cap,rect,.026,3.814,m.ledge[3],.687)
    courses(b,m,rect,3.814,32.345,milk,6.228,3.173,seed=23)
    for z,h,over,mat in [(3.853,1.573,.887,red[3]),(7.301,.757,.621,tea[4]),
                         (26.165,1.551,1.658,red[4]),(27.638,2.388,1.353,milk[4]),
                         (29.987,2.414,2.343,milk[5])]:
        outline(b,cap,rect,z,h,mat,over)
    for j,(a,p,w) in enumerate(faces(rect)[1:]):
        rotate(b,a,p)
        count=5 if j==1 else 2
        for k in range(count):
            x=(k+.5)*w/count
            panes(b,x,-.714,9.177,11.486,12.319,tea,(k+j)%2==1,False)
            b.eased((x,-.879,8.731),(14.964,3.332,1.122),.489,milk[5])
            for side in (-1,1):
                b.box(x+side*6.898,-.798,15.783,.687,2.459,14.579,red[3])
        for k in range(round(w/3.879)):
            x=2.573+3.879*k
            b.front((x,-1.441,28.772),(2.986,.437,1.439),.451,
                    red[4] if k%2 else tea[3],n=2)
        rotate(b)
    for x in (6.112,23.749,41.913,69.857,89.775):
        b.eased((x,15.217,15.367),(2.416,3.611,22.979),.43,tea[3])
        for z in (5.75,25.362):
            b.eased((x,15.019,z),(3.165,3.833,1.443),.418,gold[3])
    for x in (15.057,32.934,79.581):
        panes(b,x,14.731,10.276,12.996,13.037,tea,True,False)
        b.eased((x,14.727,9.745),(16.075,2.91,1.818),.351,case[3],n=2)
        for i in range(5):
            b.eased((x+(i-2)*2.456,13.347,22.604),(2.524,.832,2.42),.421,
                    red[4] if i%2 else milk[6],n=2)
    shopdoor(b,m,56.,14.076,red,milk,double=True,glass=m.pane[3])
    for x in (43.961,67.957):lamp(b,m,x,13.881,19.181,red)
    b.eased((56.,4.386,.278),(19.968,5.692,.537),.611,tea[2])
    for x in (47.32,64.731):b.box(x,4.351,.557,.473,5.434,.073,milk[5])
    star(b,(56.,11.198,25.681),1.373,gold)
    awning(b,cap,m,48.176,14.522,28.831,87.885,10.388,3.373,17,red,milk)
    # One sill opens over the street. The cooling tray shares its scale
    # and tray handles with the live bread counter on the inside.
    for x in (11.922,35.949):
        b.eased((x,10.813,4.446),(2.647,2.683,8.839),.426,tea[2])
        b.eased((x,10.813,1.341),(3.458,3.505,2.638),.331,lime[5])
        b.bore((x,10.813,3.945),(x,4.014,8.679),.574,gold[3],8)
    b.eased((23.633,9.027,8.64),(32.027,13.668,1.717),.818,red[4])
    b.eased((23.633,9.027,9.47),(31.249,13.348,.635),.587,milk[5])
    for j in range(8):
        x=80.014+2.413*(j-3.5)
        b.box(x,8.356,3.614,2.341,7.153,7.218,tea[3+j%2])
    b.eased((80.014,8.411,7.287),(20.726,8.117,1.314),.653,tea[2])
    jars(b,74.134,8.473,7.941,8.584,2.438,red)
    for x in (80.762,86.127):
        b.lathe((x,8.193,7.912),[(0.,2.032,milk[4]),(.192,2.321,milk[5]),
                              (.309,2.231,milk[6])],17)
        cup(b,x,8.193,8.243,red,.946,angle=-.42)


shop()
hips()
marquee()
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"coffeehouse.glb")
exhibit(scene,source,studio,c,"coffeehouse",camera=(-21.,-157.,91.),focus=(48.,31.,23.059),
        snow_camera=(122.,-154.,96.),references={"breadpan":[("HotRolls",23.633,9.027,9.814,-.016,.862)]},
        width=1491,height=971,lens=57,samples=17)
