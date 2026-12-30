"""Two working riverfront lots in St. Paul, measured from their west sills."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead, ray
from northstar_districts import awning, courses, faces, lamp, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate


def warehouse_wall(m, rect, h, levels, rear_wing=0.):
    b, cap = m.b, m.cap
    x, y, r, d = rect
    # Dressed plinth, pale bands on the brick, narrow steel sash windows
    # with stone sills. Keep every side finished for the orbiting camera.
    courses(b, m, rect, .08, 5.416, m.lime, 11.878, 2.727)
    courses(b, m, rect, 5.411, h, m.brick, 11.19, 4.321)
    outline(b, cap, rect, 5.1, 1.231, m.lime[5], over=.72)
    for z in levels[1:]:
        outline(b, cap, rect, z-4.815, 1.239, m.brick[1], over=.58)
        outline(b, cap, rect, z-3.261, 1.372, m.lime[4], over=.887)
    for wall, (a, p, span) in enumerate(faces(rect)[1:]):
        rotate(b, a, p)
        count = max(2, int(span/19.174))
        for j in range(count):
            u = (j+.5) * span/count
            for k, z in enumerate(levels):
                if wall == 1 and r - u < rear_wing and z < 60.:
                    continue
                glow = (j*3+k*7+wall)%8 in (2,4)
                b.box(u, -.187, z+8., 11.62, .68, 16., m.jet[0])
                for col in range(2):
                    for row in range(2):
                        ink = m.warm if glow else m.pane[2+row+(k+j)%2]
                        b.box(u-2.61+5.22*col, -.618, z+4.67+row*6.921, 4.46, .27, 6.183, ink)
                b.box(u, -.71, z+.1, 13.419, 2.267, 1.14, m.lime[5])
                b.box(u, -.488, z+16., 12.921, 1.693, .831, m.lime[4])
            if j:
                b.box(j*span/count, -.319, h*.5, 2.348, 1.5, h-.376, m.brick[3+(j%2)])
        rotate(b)
    outline(b,cap,rect,h-2.629,1.23,m.jet[1],over=1.138)
    outline(b,cap,rect,h-1.34,1.51,m.sage[4],over=1.81,snow=m.snow[6])
    m.cornice(rect,h-2.61,m.lime,step=8.934)


def bell(b, m, x, y, z, r):
    q = Vector((x,y,z))
    b.lathe(q,[(0.,r,m.gold[1]),(.264,r*1.062,m.gold[5]),(.88,r,m.gold[4]),
               (1.23,r*.762,m.gold[3]),(r*1.346,r*.481,m.gold[5]),
               (r*1.56,r*.224,m.gold[3]),(r*1.68,.647,m.gold[6])],n=14)
    b.bore(q-Z*1.21,q+Z*.1,.28,m.jet[0],6)
    bead(b,q-Z*1.98,Z*1.617,.802,[m.gold[2],m.gold[4]],sides=7)


def exchange():
    m=Lot("lowertown","Lowertown Exchange",160,192,town="St. Paul")
    b, cap, c=m.b, m.cap, m.c
    # The live street runs behind three bays. Only the receiving room
    # under the west tower projects into the back row of blocks.
    rect=(3.49,14.37,156.54,156.33)
    h=88.31
    warehouse_wall(m,rect,h,[8.1,35.749,62.49],rear_wing=62.)
    annex=(4.812,154.082,60.193,187.47)
    courses(b,m,annex,.08,4.346,m.lime,11.582,2.266)
    courses(b,m,annex,4.187,51.39,m.brick,11.051,4.31)
    for z in (4.43,25.4,50.62):
        outline(b,cap,annex,z,1.518,m.lime[4],over=.782)
    seamed_roof(b,cap,m,(3.32,152.548,61.619,189.41),51.548,7.35,m.sage,m.jet,8)
    for i,(a,p,span) in enumerate(faces(annex)[1:]):
        rotate(b,a,p)
        count=4 if i==1 else 2
        for j in range(count):
            u=(j+.5)*span/count
            for z in (7.5,29.93):
                b.box(u,-.387,z+7.,9.443,1.155,14.715,m.jet[2])
                b.box(u,-1.,z+7.,8.023,.483,13.479,m.warm if (i+j)%3==1 else m.pane[3])
                b.box(u,-1.308,z+7.,.624,.452,13.52,m.jet[4])
                b.box(u,-1.36,z+8.264,8.224,.456,.628,m.jet[4])
                b.box(u,-.864,z,10.354,2.54,1.143,m.lime[6])
        rotate(b)
    # Tall sales windows with heavy voussoirs. The upper floors are the
    # Exchange's shop and Robin's room, with a roof lantern over the lift.
    m.hip((2.29,12.9,157.71,157.64),h+.27,17.231,m.jet,ridge=(.727,.71))
    for i, x in enumerate((13.2,70.7,94.3,117.9,141.5)):
        for j,z in enumerate((7.14,35.61,62.55)):
            w = 10.217 if i == 0 else 15.911
            panes(b,x,13.79,z,w,14.071,m.lime,(i*5+j*7)%5 in (0,3),True)
        if i:
            # Projecting gables on the brick cornice.
            b.relief([(x-11.41,85.),(x+11.41,85.),(x,100.91)],22.56,10.934,m.brick[4])
            for side in (-1,1):
                p=Vector((x,11.061,101.639))
                q=Vector((x+side*12.043,11.061,85.059))
                b.bore(p,q,.924,m.lime[5],6)
                cap.bore(p+Z*.71,q+Z*.71,.872,m.snow[6],6)
            m.port((x,11.42,91.286),3.01,m.sage,lit=i==2)
            b.eased((x,12.964,32.522),(23.43,3.173,1.931),.37,m.lime[5])
    for i,x in enumerate((24.36,56.94,82.55,106.021,129.53,152.894)):
        b.box(x,13.52,43.809,3.946,3.527,87.614,m.brick[3+i%2])
        for z in (3.238,28.471,55.67,82.917):
            b.eased((x,13.055,z),(4.951,3.786,1.426),.277,m.lime[4])
    # The narrow corner tower maintains the real west-offset door axis.
    column=(25.829,8.85,54.171,46.331)
    courses(b,m,column,.02,104.123,m.brick,8.291,3.679)
    for z in (3.3,27.566,58.64,88.42,103.71):
        outline(b,cap,column,z,1.814,m.lime[5],over=.795)
    m.door_at(8.577,paint=m.glaze,trim=m.lime,double=True)
    for x in (29.3,50.7):
        b.lathe((x,7.944,.13),[(0.,2.312,m.lime[2]),(3.291,2.041,m.lime[4]),
                (4.58,1.551,m.lime[5]),(22.7,1.273,m.lime[4]),
                (24.063,2.215,m.lime[5]),(25.32,2.24,m.lime[3])],n=9,smooth=False)
        lamp(b,m,x,7.156,16.751,m.jet)
    m.shed((23.991,1.132,56.009,8.71),28.124,2.554,m.sage,m.gold)
    nameboard(b,m,"EXCHANGE",40.,4.611,33.56,1.249,m.jet[1])
    for z in (40.219,64.63):
        for x in (34.731,45.269):
            panes(b,x,8.39,z,7.328,12.18,m.lime,x<40,True)
    b.eased((40.,6.714,59.496),(28.834,7.088,1.318),.312,m.sage[3])
    m.rail((26.5,3.704,60.),(53.5,3.704,60.),pitch=3.357)
    # Twin bells in an inset gallery, each with its own brass clapper.
    b.front((40.,8.492,96.533),(23.417,1.627,12.31),1.427,m.jet[0],4)
    for x,r in ((34.551,3.519),(45.449,4.284)):
        b.bore((x,6.882,95.),(x,6.882,103.19),.641,m.jet[4],6)
        bell(b,m,x,5.98,94.,r)
    m.hip((24.37,7.77,55.63,47.53),105.448,18.093,m.glaze,ridge=(.119,.248))
    b.bore((40.,27.37,123.1),(40.,27.37,133.5),.497,m.gold[4],7)
    star(b,(40.,27.07,132.),4.579,m.gold)
    for x in (76.,108.,140.):
        b.box(x,84.318,106.242,17.194,91.334,1.541,m.jet[1])
        for side in (-1,1):
            for i in range(8):
                y=39.424+i*11.206
                b.prism([(x,y,112.631),(x+side*7.81,y,107.021),
                         (x+side*7.81,y+10.924,107.021),(x,y+10.924,112.631)],
                        Z*.3,m.pane[2+(i%2)])
                b.bore((x,y,112.734),(x+side*7.91,y,107.104),.441,m.sage[4],6)
            b.bore((x,39.251,112.792),(x,128.989,112.792),.473,m.sage[3],6)
    for x in (82.55,129.53):
        awning(b,cap,m,x,11.719,25.716,41.6,8.161,4.328,9,m.sage,m.milk)
    m.stack(31.73,136.254,103.,122.2,m.brick,r=4.725)
    m.finish()


def toolbench(m, x, y):
    b=m.b
    for side in (-1,1):
        for f in (-1,1):
            b.box(x+side*9.8,y+f*2.69,3.063,1.381,1.563,6.08,m.sand[2])
    b.eased((x,y,6.),(23.7,8.8,1.349),.417,m.sand[4])
    for i in range(3):
        b.bore((x-8.+i*4.9,y-2.6,7.04),(x-5.+i*4.9,y+2.016,7.04),.437,m.red[3+i],7)
        b.eased((x-5.+i*4.9,y+2.016,7.224),(3.711,1.784,1.517),.24,m.jet[2+i])
    b.box(x+8.,y-3.6,6.419,6.04,4.144,1.451,m.blue[3])
    b.box(x+8.,y-4.811,4.871,3.931,1.36,2.536,m.blue[2])
    b.bore((x+6.,y-5.488,3.43),(x+10.,y-5.488,5.5),.27,m.lime[5],6)


def eastbank():
    m=Lot("eastbank","Tool Lending",128,96,town="St. Paul")
    b,cap=m.b,m.cap
    warehouse_wall(m,(3.6,14.156,124.4,92.491),56.014,[7.68,33.764])
    seamed_roof(b,cap,m,(2.14,12.27,125.86,94.3),56.081,16.7,m.sage,m.lime,bays=12)
    for i,x in enumerate((14.51,40.,65.49,88.273,111.056)):
        if i!=1:
            panes(b,x,13.691,6.53,14.,13.811,m.lime,i!=4,True)
        panes(b,x,13.661,32.256,14.,13.911,m.lime,i in (1,4),True)
    m.door_at(13.79,paint=m.red,trim=m.gold,double=True)
    awning(b,cap,m,40.,12.629,25.919,28.19,10.152,4.384,7,m.sage,m.milk)
    nameboard(b,m,"TOOL LENDING",86.728,11.182,28.741,1.044,m.jet[1])
    for x in (26.789,53.06):
        lamp(b,m,x,13.,17.911)
    # The shop sign is a ball-peen hammer. Three cut marks in its grip
    # refer to the three names carved into the loaner inside.
    b.bore((40.,9.514,48.),(40.,9.514,75.),.712,m.jet[2],7)
    m.port((40.,8.63,57.873),11.16,m.gold,bars=False,rivets=12)
    u=Vector((.654,0,.756))
    v=Y.cross(u)
    p=Vector((40.,5.,57.73))
    b.bore(p-u*9.,p+u*6.,1.048,m.sand[5],8)
    for j in range(3):
        a=p+u*(-7.6+j*1.174)
        b.bore(a,a+u*.478,1.137,m.jet[1],8)
    p+=u*4.666
    b.lathe(p,[(-6.,1.824,m.cream),(-4.8,1.92,m.milk[4]),(-4.,1.586,m.tin[5]),
               (-2.,1.512,m.tin[5]),(-1.,2.083,m.milk[5]),(1.,2.07,m.milk[6]),
               (2.,1.41,m.tin[4]),(3.,1.27,m.tin[6]),(4.,1.11,m.gold[3])],n=9,axis=v)
    bead(b,p+v*3.,v*3.73,1.91,[m.gold[3],m.gold[5]],sides=8)
    toolbench(m,83.211,7.25)
    m.stack(109.817,50.,66.,81.223,m.brick,r=3.915)
    m.finish()


if __name__ == "__main__":
    builders = {"lowertown":exchange, "eastbank":eastbank}
    names = sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else []
    for name in names or builders:
        builders[name]()
