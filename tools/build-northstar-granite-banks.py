"""The campus, workshops and houses on either bank of St. Cloud's river."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead
from northstar_districts import awning, lamp, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes


def address(key, title, w=64, door=24):
    return Lot(key, title, w, 64, door=door, town="St. Cloud")


def corner_box(m, x, y, z, w, paint):
    """Painted window box. The dried stems give way to a snow load."""
    b, cap, garden = m.b, m.cap, m.garden
    b.eased((x,y,z),(w,3.422,2.435),.367,paint[3])
    for h in (-.93,.93):
        b.eased((x,y,z+h),(w+.41,3.717,.494),.198,paint[5])
    cap.eased((x,y,z+1.47),(w+.34,3.91,1.522),.647,m.snow[5])
    for j in range(round(w/1.58)):
        root = Vector((x-w*.457+j*1.58,y+.48*cos(j),z+.973))
        for d in (-1,1):
            bead(garden,root,Vector((d*.868,-.91,1.723+.83*sin(3*j+d))),.647,
                 [m.sage[3],m.sage[5]],sides=5)
        if j%3:
            bead(garden,root+Z*1.63,Z*1.511,.809,
                 [m.red[4],m.red[6]] if j%2 else [m.sand[5],m.sand[7]],sides=6)


def reading_room():
    m = address("stacks","Campus Library",96,56)
    b, cap = m.b, m.cap
    rect = (4.61,10.44,91.39,59.32)
    m.shell(rect,47.93,m.brick,trim=m.lime,step=11.18,row=4.94)
    m.returns(rect,[7.29,30.61],m.lime,w=9.4,h=11.74,spacing=19.,arch=True)
    m.door_at(10.47,paint=m.sage,double=True,trim=m.lime)
    for x in (13.3,26.43,39.56,72.68,84.41):
        panes(b,x,10.19,6.96,8.78,13.64,m.lime,x in (26.43,72.68),True)
        panes(b,x,10.19,31.25,8.21,10.63,m.lime,x>60.,True)
    outline(b,cap,rect,25.57,1.693,m.lime[4],over=1.194)
    m.cornice(rect,47.1,step=6.754)
    m.hip((1.77,7.884,94.23,62.),48.6,14.417,m.sage,ridge=(.54,.064))
    for x in (45.38,66.62):
        b.lathe((x,6.117,0),[(0.,2.056,m.ledge[2]),(2.72,2.05,m.lime[2]),
            (3.224,1.586,m.lime[4]),(24.2,1.337,m.lime[5]),
            (25.824,2.141,m.lime[6]),(27.84,2.146,m.lime[4])],n=10)
    b.eased((56.,7.15,29.17),(32.54,10.58,5.45),.896,m.lime[5])
    nameboard(b,m,"LIBRARY",56.,1.71,29.16,.752,m.sage[1])
    cap.eased((56.,7.152,32.145),(32.95,10.78,1.08),.424,m.snow[5])
    # An open book in a roundel. Each half curves up toward the binding.
    b.lathe((56.,8.138,40.37),[(0,8.791,m.lime[3]),(1.17,8.691,m.gold[3]),
                                (1.652,7.576,m.jet[2])],n=28,axis=-Y)
    for s in (-1,1):
        for i in range(3):
            x, z = 56+s*.12, 36.2+i*1.09
            for j in range(5):
                a = x+j*s*1.089
                h = z+sin(j*.59)*1.326
                q = z+sin((j+1)*.59)*1.326
                face = [(a,h),(a+s*1.089,q),(a+s*1.089,q+5.251),(a,h+5.251)]
                b.relief(face[::s],6.62-i*.549,.664,[m.gold[4],m.sand[4],m.milk[6]][i])
    m.stack(19.3,34.44,54.27,70.24)
    m.finish()


def flat():
    m = address("studyloft","Student Flat")
    b, cap = m.b, m.cap
    rect = (4.53,11.74,59.33,59.535)
    m.shell(rect,46.53,siding=m.sage,trim=m.milk,row=3.278)
    m.returns(rect,[7.22,30.574],m.milk,spacing=16.31)
    m.door_at(11.91,paint=m.sand)
    for x in (10.33,39.67,52.43):
        panes(b,x,11.52,7.86,7.163,12.724,m.milk,x>49,False)
    for x in (12.449,25.481,38.513,51.545):
        panes(b,x,11.54,30.71,9.11,11.746,m.milk,x in (25.481,38.513),False)
    outline(b,cap,rect,25.372,1.386,m.jet[3],over=1.235)
    m.shed((12.31,1.541,35.691,11.983),25.62,3.276,m.sage,m.milk)
    corner_box(m,45.92,8.83,6.398,21.361,m.sand)
    # Railing hung from a cantilever. A small telescope points over campus.
    b.eased((37.15,7.562,28.33),(37.61,8.775,1.681),.414,m.milk[3])
    for x in (19.3,55.):
        m.rail((x,3.48,29.),(x,11.36,29.),5.818)
    m.rail((19.3,3.48,29.),(55.,3.48,29.),5.818)
    pivot = Vector((46.17,6.491,37.9))
    for j in range(3):
        a=j*tau/3
        b.bore(pivot+Vector((3.02*cos(a),3.02*sin(a),-9.17)),pivot,.343,m.sand[4],6)
    axis=Vector((.72,-.545,.438)).normalized()
    b.lathe(pivot,[(-5.4,.784,m.jet[0]),(-3.71,.814,m.gold[2]),(-3.68,1.217,m.sand[3]),
                   (5.731,1.62,m.gold[3]),(5.77,1.927,m.milk[5]),(6.655,1.927,m.milk[5]),
                   (6.79,1.522,m.pane[4])],n=10,axis=axis)
    seamed_roof(b,cap,m,(1.714,8.616,62.247,62.21),47.,16.841,m.jet,m.milk)
    m.port((32.,9.116,53.279),3.975,m.sand,lit=True)
    m.stack(9.921,41.91,48.83,62.34)
    m.finish()


def works():
    m = address("splitstone","Stone Works",96)
    b, cap = m.b, m.cap
    rect = (4.472,10.91,91.533,59.216)
    m.shell(rect,33.764,m.ledge,trim=m.sand,row=5.397,step=13.771)
    m.returns(rect,[12.672],m.jet,w=12.768,h=13.843,spacing=17.6)
    m.door_at(11.01,paint=m.sage)
    panes(b,10.44,10.74,8.627,7.94,11.31,m.milk,False,False)
    m.shed((12.571,2.591,35.429,11.42),26.31,3.342,m.sage)
    for x in (47.964,72.416):
        b.front((x,10.281,14.034),(23.83,1.482,27.64),.435,m.jet[1],2)
        for j in range(7):
            b.box(x+(j-3)*3.098,9.375,13.673,2.947,.842,26.398,m.blue[2+(j%2)])
            b.box(x+(j-3)*3.098,8.881,21.419,2.588,.196,5.112,m.warm if j%3 else m.pane[4])
        for h in (3.13,16.42,25.67):
            b.box(x,8.723,h,21.83,.591,1.057,m.jet[4])
        brace(b,(x-10.43,8.621,16.42),(x+10.43,8.621,3.13),1.331,.61,m.blue[5])
    nameboard(b,m,"STONE WORKS",60.2,8.927,30.225,.941,m.jet[1])
    # Two banks of clerestory panes face north over the railway.
    for i in range(2):
        f=8.52+i*26.56
        for x in (2.328,90.77):
            b.prism([(x,f,33.424),(x,f+26.62,33.424),(x,f+26.62,45.362)],X*3.054,m.brick[3])
        b.box(48.,f+25.789,39.27,85.37,1.42,11.69,m.jet[1])
        for j in range(14):
            b.box(48.+(j-6.5)*6.017,f+26.77,39.41,5.122,.364,8.26,m.pane[3+(i+j)%2])
        roof=[(1.535,f-1.,33.441),(94.465,f-1.,33.441),(94.465,f+27.,45.661),(1.535,f+27.,45.661)]
        b.prism(roof,Z*1.248,m.jet[3])
        cap.prism([Vector(p)+Z*1.151 for p in roof],Z*1.332,m.snow[6])
        for j in range(13):
            a=1.92+j*7.68
            b.bore((a,f-1.12,34.744),(a,f+26.887,46.964),.348,m.jet[5],6)
    m.finish()



def cafe():
    m = address("cardamom","River Café")
    b, cap = m.b, m.cap
    rect = (4.47,12.561,59.522,59.33)
    m.shell(rect,33.721,m.plum,trim=m.sand,step=8.921,row=3.591)
    m.returns(rect,[7.621],m.milk,h=14.391,w=9.93,arch=True)
    m.door_at(12.733,paint=m.red)
    panes(b,10.531,12.393,7.772,7.873,12.338,m.milk,False,False)
    b.front((45.9,12.,14.38),(22.619,1.831,18.801),.76,m.sand[4],3)
    for i in range(3):
        x=38.933+i*7.044
        b.front((x,10.875,14.868),(6.401,.52,16.225),.649,m.jet[1],2)
        b.box(x,10.537,14.123,5.712,.213,13.662,m.pane[2])
        b.box(x,10.509,19.212,5.571,.198,3.416,m.warm)
        # Cardamom buns on copper trays inside the shop window.
        for h in (7.267,11.923):
            b.eased((x,9.237,h),(6.835,3.136,.518),.184,m.gold[4])
            for q in (-1,1):
                p=Vector((x+q*1.493,9.128,h+.386))
                b.lathe(p,[(0.,1.143,m.sand[1]),(.641,1.353,m.sand[3]),
                           (1.544,1.015,m.sand[5]),(1.694,.624,m.sand[6])],n=8)
                b.bend([p+Vector((cos(j*.715)*j*.084,sin(j*.715)*j*.084,1.741-.0014*j*j))
                        for j in range(13)],.145,m.milk[5],sides=5)
    corner_box(m,46.,8.167,5.536,22.541,m.sage)
    awning(b,cap,m,32.,11.61,26.56,56.442,8.434,3.027,13,m.red,m.milk)
    nameboard(b,m,"RIVER CAFE",32.,10.883,30.733,.842,m.sage[1])
    m.hip((1.81,8.662,62.129,62.21),34.62,13.232,m.red,ridge=(.312,.08),trim=m.milk)
    m.stack(52.7,44.8,36.62,55.29)
    # White porcelain cup and handle on the low roof sign.
    o=Vector((32.,15.1,39.415))
    b.lathe(o,[(0.,8.641,m.red[1]),(.776,9.11,m.sand[3]),(1.123,8.649,m.milk[5]),
               (1.166,3.744,m.milk[2]),(2.263,4.276,m.milk[4]),(4.319,5.921,m.milk[5]),
               (8.094,6.314,m.milk[6]),(8.819,6.457,m.milk[4]),(8.857,5.79,m.gold[5]),
               (8.378,5.62,m.plum[1])],n=22)
    b.hoop(o+Vector((6.11,0,5.566)),2.62,.824,m.milk[5],axis=Y,n=16,sides=7)
    m.finish()


def porter():
    m = address("porters","Depot Duplex")
    b, cap = m.b, m.cap
    rect = (4.37,10.47,59.63,59.78)
    m.shell(rect,44.036,m.brick,trim=m.lime,row=3.872,step=9.3)
    m.returns(rect,[7.13,28.441],m.lime,h=11.733)
    m.door_at(10.63,paint=m.blue,trim=m.lime)
    for x in (10.385,39.18,51.526):
        panes(b,x,10.14,7.433,7.035,12.672,m.lime,x<11.,True)
    for x in (12.1,25.38,38.66,51.94):
        panes(b,x,10.184,28.441,8.671,11.53,m.lime,x>30.,False)
    for x in (8.93,55.073):
        b.box(x,6.733,12.18,2.255,2.255,24.24,m.milk[4])
        b.eased((x,6.733,3.324),(3.38,3.387,6.648),.454,m.lime[3])
    outline(b,cap,rect,24.177,1.38,m.lime[4],over=.812)
    m.shed((5.23,3.492,58.77,10.83),25.867,3.145,m.jet,m.lime)
    m.cornice(rect,43.5,m.lime)
    # Two narrow gables and paired tenons above the shared landing.
    for i in range(2):
        l=1.947+30.053*i
        seamed_roof(b,cap,m,(l,7.034,l+30.072,62.388),45.,14.76,m.blue,m.lime)
        m.port((l+15.096,7.645,50.21),3.279,m.red,lit=i==0)
        for x in (l+7.722,l+22.471):
            b.eased((x,6.81,44.19),(1.679,2.687,2.471),.247,m.sand[4])
    m.stack(17.,49.273,55.23,66.285)
    lamp(b,m,35.16,9.45,17.932)
    m.finish()


def cutter():
    m = address("letterstone","Cutter House")
    b, cap = m.b, m.cap
    rect = (4.421,11.44,59.579,59.21)
    m.shell(rect,30.421,m.ledge,trim=m.sage,row=4.661,step=10.972)
    m.returns(rect,[7.29],m.milk,w=11.28,h=13.45,arch=True)
    m.door_at(11.54,paint=m.sage,trim=m.sand)
    panes(b,10.33,11.18,9.62,6.733,10.27,m.milk,True,False)
    for x in (40.28,51.16):
        panes(b,x,11.152,9.36,8.342,10.587,m.milk,False,False)
    m.shed((12.46,3.871,35.54,11.717),25.937,3.36,m.sage,m.milk)
    seamed_roof(b,cap,m,(1.719,8.36,62.293,62.28),31.263,18.229,m.plum,m.sand)
    b.front((32.,9.136,37.),(14.732,1.842,13.528),1.087,m.ledge[2],3)
    b.front((32.,8.13,37.),(13.321,.5,12.193),.723,m.ledge[5],3)
    star(b,(32.,7.717,37.),5.726,m.jet)
    # A hand-cut inscription sample and a pair of stone chisels.
    for x in (38.317,53.661):
        b.eased((x,6.728,1.423),(3.432,6.779,2.846),.36,m.ledge[3])
    b.eased((46.,6.728,3.049),(21.27,7.236,1.459),.594,m.ledge[4])
    b.front((46.,6.216,5.64),(16.19,3.806,4.289),.291,m.ledge[5],2)
    for j in range(6):
        b.box(39.69+j*2.531,4.286,5.641,.441,.177,2.413-.248*(j%3),m.ledge[2])
    for x in (44.,46.773):
        b.bore((x,4.31,8.423),(x+1.2,8.35,8.44),.512,m.jet[4],6,end_radius=.288)
    cap.eased((46.,6.386,8.614),(16.7,4.311,1.49),.656,m.snow[6])
    m.stack(51.,36.391,34.657,50.384,color=m.ledge)
    m.finish()


def tender():
    m = address("bridgewatch","Bridge House")
    b, cap = m.b, m.cap
    rect = (4.536,11.06,59.438,59.314)
    m.shell(rect,30.136,siding=m.blue,trim=m.milk)
    m.returns(rect,[7.111],m.milk,w=10.828,h=12.77)
    m.door_at(11.064,paint=m.red)
    panes(b,10.37,10.86,8.335,7.273,11.785,m.milk,False,False)
    for x in (40.133,51.178):
        panes(b,x,10.877,8.34,8.224,11.882,m.milk,True,False)
    corner_box(m,45.655,8.331,6.837,22.481,m.red)
    m.shed((11.513,2.917,36.488,11.697),25.822,3.341,m.red)
    m.hip((1.69,7.531,62.317,62.29),31.091,11.812,m.jet,ridge=(.23,.103))
    # Glazed lookout, with a clear view in every direction.
    p=Vector((32.,34.929,41.82))
    for j in range(8):
        angle=(j+.5)*tau/8
        d=Vector((cos(angle),sin(angle),0))
        a=p+d*9.646
        q=p+Vector((cos(angle+tau/8),sin(angle+tau/8),0))*9.646
        b.bore(a-Z*3.56,a+Z*13.86,.572,m.milk[4],8)
        for z,h,ink in ((-4.32,8.633,m.blue[3]),(4.31,8.182,m.pane[3+j%2])):
            b.prism([a+Z*z,q+Z*z,q+Z*(z+h),a+Z*(z+h)],(d+Vector((cos(angle+tau/8),sin(angle+tau/8),0)))*-.382,ink)
        b.bore(a+Z*4.17,q+Z*4.17,.731,m.milk[5],6)
    b.lathe(p,[(12.17,11.727,m.milk[4]),(13.472,11.624,m.red[2]),
               (20.818,1.76,m.red[4]),(23.219,.411,m.gold[4])],n=8,smooth=False)
    cap.lathe(p,[(13.592,11.656,m.snow[6]),(14.629,11.439,m.snow[6]),
                 (21.311,1.667,m.snow[6])],n=8,smooth=False)
    m.finish()

BUILDERS = {
    "library": reading_room, "flat": flat, "works": works, "cafe": cafe,
    "depot": porter, "cutter": cutter, "bridge": tender,
}

if __name__ == "__main__":
    keys = sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else BUILDERS
    for key in keys:
        BUILDERS[key]()
