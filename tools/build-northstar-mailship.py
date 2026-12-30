"""Three decks of the Maritime Co-op • trading floor, chandlery and trainer gallery."""
from math import atan2, cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead, blade, ray
from northstar_districts import awning, courses, faces, lamp, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import brace, casting, star
from northstar_housewares import Joinery, X, Y, Z
from northstar_navigation import panes, rotate
from northstar_docks import barrel_roof, flagstaff, helm, industrial_sash, rope_drum
from northstar_shipyard import cable, life_ring

m = Lot("mailship", "The Maritime Co-op | Dawn boat", 192, 192)
b, cap, c = m.b, m.cap, m.c
rim, iron, navy, sea, g = m.milk, m.zinc, m.jet, m.glaze, c.gold
cx, cy, back = 127., 68., 171.
arc = 14


def contour(r, aft):
    # Stagger the front glass by half a bay either side of the central stack.
    path = [Vector((cx+r*cos(i*pi/arc), cy+r*sin(i*pi/arc),0.)) for i in range(arc,arc*2+1)]
    path.extend((Vector((cx+r,aft,0.)),Vector((cx-r,aft,0.))))
    return path


def deck(z,r,aft,layers,drift=False):
    for rise,h,offset,ink in layers:
        path = contour(r+offset,aft+offset)
        b.prism([v+Z*(z+rise) for v in path],Z*h,ink)
    if drift:
        cap.prism([v+Z*(z+rise+h-.061) for v in path],Z*1.216,m.snow[5])


def walk(z,r,aft,scale=1.):
    line = contour(r,aft)
    for high,width,material in ((.41,.575,navy[2]),(2.591,.218,iron[5]),(5.63,.386,navy[3])):
        band = [pt+Z*(z+high*scale) for pt in line+line[:1]]
        b.bend(band,width,material,6)
    for a,q in zip(line,line[1:]+line[:1]):
        n = round((a-q).length/6.676)
        for j in range(n):
            p = a.lerp(q,j/n)+Z*z
            b.bore(p,p+Z*(5.738*scale),.243,navy[2],6)
            if j==0:
                b.bore(p+Z*(5.591*scale),p+Z*(6.136*scale),.381,g[4],7)


def liner(floor,z,r,h):
    aft=back-floor*8.125
    deck(z,r,aft,[(0.,h,0.,navy[2]),(0.,2.349,.223,navy[3]),
         (2.245,1.562,.372,(m.red,sea,navy)[floor][4]),
         (3.791,h-4.188,.13,rim[4]),(h-1.662,1.343,.362,navy[3])])
    line=contour(r+.19,aft+.19)
    for i,(a,q) in enumerate(zip(line,line[1:]+line[:1])):
        # The center of the second deck is the co-op's compass lantern.
        length=(q-a).length
        n=max(1,round(length/15.375))
        delta=q-a
        rotate(b,atan2(delta.y,delta.x),a)
        for j in range(n):
            if i==arc+2 and floor==0 and j>1:
                continue
            x=length*(j+.5)/n
            if floor==0 and i<arc and i%4==1:
                m.port((x,-.195,z+15.196),4.957,navy,lit=True)
            else:
                industrial_sash(m,x,-.237,z+6.511,length/n-2.416,h-10.89,
                                posts=2,rows=3 if floor<2 else 2,
                                lit=(i+j+floor)%5 in (1,4),frame=navy)
            b.box(length*j/n,-.353,z+h*.555,1.052,1.633,h*.791,navy[2])
        rotate(b)
    deck(z+h,r,aft,[(-1.174,.72,1.611,iron[2]),(-.636,1.391,3.656,navy[3]),
        (.725,1.278,4.012,rim[5]),(1.961,.589,3.957,g[4]),
        (2.413,.723,3.246,iron[4])],True)
    walk(z+h+3.048,r+3.131,aft+3.131)
    if floor<2:
        for j in (1,4,9,12):
            v=ray(pi+(j+.5)*pi/arc)
            p=Vector((cx,cy,z+h+3.123))+v*(r+2.741)
            b.bore(p,p+Z*25.366-v*6.153,.692,rim[6],8)
    for i in (3,10):
        a,q=line[i],line[i+1]
        v=q-a
        rotate(b,atan2(v.y,v.x),a.lerp(q,.5))
        life_ring(b,m,(0.,-3.411,z+h+6.076),3.456)
        rotate(b)


def entrance():
    # A real single sill at x40. The roll-up bays around it are glazed.
    wall = (7.188,14.126,75.616,180.644)
    m.shell(wall,35.743,m.brick,trim=rim,step=9.163,row=3.266)
    for x in (16.855,64.413):
        industrial_sash(m,x,13.934,6.876,15.895,17.812,posts=4,rows=3,lit=True)
        awning(b,cap,m,x,13.568,25.287,18.129,8.669,3.281,7,sea,rim)
    for x in (8.33,26.382,53.649,74.312):
        b.box(x,13.55,16.63,2.151,2.831,30.873,rim[3])
        b.box(x,13.481,4.611,3.495,3.171,8.992,m.ledge[3])
    for j in range(9):
        rotate(b,-pi/2,(7.188,171.226-j*18.375,0.))
        industrial_sash(m,0.,-.22,7.14,13.63,16.017,lit=j%3==1)
        b.box(8.457,-.776,17.567,2.029,1.553,28.416,m.brick[2])
        rotate(b)
    for x in range(16,75,16):
        rotate(b,pi,(x,180.644,0.))
        industrial_sash(m,0.,-.369,12.327,12.,11.382)
        rotate(b)
    deck_house=(26.744,10.988,53.256,42.641)
    m.shell(deck_house,47.233,navy,trim=rim)
    m.door_at(10.468,paint=m.red,trim=rim,glass=m.warm)
    for x in (29.338,50.662):
        lamp(b,m,x,10.227,17.142,g)
        b.box(x,10.373,34.273,1.396,2.317,18.246,sea[4])
    m.shed((26.326,2.715,53.674,11.837),27.696,3.232,navy,g,count=6)
    nameboard(b,m,"CO-OP",40.,8.867,31.271,1.024,sea[2],c.cream,g[4])
    m.hip((23.821,8.918,56.179,45.857),48.474,12.832,sea,ridge=(.22,.166))
    b.lathe((40.,10.718,44.016),[(0.,9.43,navy[1]),(1.745,9.476,rim[3]),
              (2.267,8.715,rim[6]),(2.686,8.239,sea[2])],28,-Y)
    helm(m,(40.,6.936,44.016),9.331)
    for x in (12.471,20.547,60.551):
        rope_drum(m,(x,6.135,.02),3.505,5)
    outline(b,cap,wall,34.041,2.448,navy[3],1.516)
    outline(b,cap,wall,36.45,1.34,rim[5],1.628,snow=m.snow[5])
    for i in range(2):
        l=6.781+i*30.727
        barrel_roof(m,(l,17.757, l+30.391,182.827),38.084,9.412,
                    navy,ribs=12,glass=True)
    m.rail((6.142,17.957,37.653),(6.142,180.8,37.653),5.117,pitch=7.61)

def funnel(x,y,top):
    p=Vector((x,y,87.616))
    b.lathe(p,[(0.,9.484,navy[2]),(3.71,9.227,navy[4]),
        (4.412,7.063,m.red[1]),(top-9.624,7.037,m.red[4]),
        (top-7.635,7.137,rim[6]),(top-4.36,7.131,m.red[4]),
        (top-4.147,7.514,navy[1]),(top-.851,7.671,navy[2]),
        (top,7.317,navy[4]),(top,6.134,iron[4]),(top-1.136,5.29,navy[1])],24)
    for a in (-1.,1.):
        d=Vector((1.,a,0.)).normalized()
        b.bore(p+d*11.884+Z*3.233,p+d*6.412+Z*12.731,.813,iron[3],8)


def promenade():
    z=88.691
    # Plank ends are scribed to the same curved bow as the upper deck.
    r=45.936
    for j in range(-15,16):
        x=cx+2.85*j
        half=1.363
        low=cy-(r*r-(abs(x-cx)+half)**2)**.5+.33
        b.box(x,(low+157.79)*.5,z,half*2,157.79-low,.183,m.ledge[4+j%2])
    for x in (113.267,140.733):
        b.eased((x,50.,z+1.314),(14.729,13.594,2.621),.891,navy[3],n=2)
        for j in range(4):
            b.eased((x+j*3.364-5.046,50.,z+2.718),(2.61,12.573,.473),.234,m.pane[3+j%2],n=1)
        cap.eased((x,50.,z+3.36),(14.974,13.764,1.215),.646,m.snow[5])
    # Stationary anchor capstan, twin drums and a paid-out length of line.
    p=Vector((cx,34.914,z))
    b.eased(p+Z*.75,(17.284,8.393,1.33),.511,navy[1])
    for s in (-1,1):
        q=p+X*(s*4.836)
        b.lathe(q,[(1.282,3.257,navy[3]),(2.217,3.311,g[3]),
                   (2.431,2.273,navy[1]),(6.733,2.035,navy[2]),
                   (6.812,3.118,m.red[4]),(7.884,3.033,m.red[3]),
                   (8.241,2.681,m.red[5]),(8.353,1.163,g[5])],16)
        for j in range(4):
            b.hoop(q+Z*(2.954+j*.934),2.132,.488,rim[3+j%2],n=16,sides=6)
        b.bend([q+Vector((s*2.112,0.,3.614)),q+Vector((s*2.363,-3.227,2.673)),
                q+Vector((s*8.329,-7.638,.58)),q+Vector((s*10.127,-7.614,.58))],
                .411,rim[4],7)
        for dy in (74.,98.):
            b.eased((cx+s*35.,dy,z+1.278),(12.261,2.615,2.641),.638,navy[2])
        # A rescue launch sits transversely in its two chocks.
        x=cx+s*35.
        prev=None
        for h,w,d,ink in ((1.432,2.231,11.063,navy[3]),(3.023,4.027,15.18,navy[3]),
                (5.144,5.714,17.756,m.red[5]),(6.174,5.753,17.716,rim[6]),
                (6.591,5.912,17.811,navy[2]),(6.732,4.821,16.763,rim[3]),
                (4.511,3.816,15.349,m.sand[3])):
            loop=b.verts((x+w*cos(a)*(1.+.27*sin(a)),86.+d*sin(a),z+h)
                         for a in [tau*j/24 for j in range(24)])
            if prev:
                b.connect(prev,loop,ink)
            else:
                b.face(loop[::-1],ink)
            prev=loop
        b.face(prev,m.sand[3])
        for j in range(4):
            b.box(x,77.+j*6.,z+5.561,7.416 if j!=0 else 5.326,2.174,.807,rim[5])
        b.bore((x-2.112,76.343,z+6.441),(x+1.673,94.474,z+6.441),.373,m.sand[1],7)
        b.eased((x+1.736,96.125,z+6.386),(1.772,5.831,.485),.469,m.sand[5],n=2)
        for j in range(3):
            b.eased((cx+s*28.,121+j*10.,z+2.736),(13.571,9.442,5.311),.689,navy[4])
            for i in range(4):
                b.box(cx+s*28.,118.411+j*10.+1.743*i,z+5.346,11.874,1.115,.471,iron[4])
            cap.eased((cx+s*28.,121+j*10.,z+5.914),(13.441,9.21,1.411),.692,m.snow[6])


def wheelhouse():
    # Pilothouse at the top of the atrium, with angled panes and signal lanterns.
    base, y = 88.624, 64.523
    shell = (103.,y,151.,105.578)
    b.eased((cx,85.019,base+7.939),(47.97,41.08,15.982),2.237,navy[3])
    for angle,p,width in faces(shell):
        rotate(b,angle,p)
        n = 7 if width>43. else 5
        for i in range(n):
            x=width*(i+.5)/n
            b.front((x,-.443,base+9.047),(width/n-1.211,1.353,9.076),
                    .872,m.warm if (i+1)%4 else c.cream,2)
            b.bore((x-width/(2*n),-.011,base+3.321),
                   (x-width/(2*n),-1.13,base+14.161),.494,navy[5],7)
        rotate(b)
    for k,h,paint in ((2.71,1.841,rim[5]),(14.173,1.761,rim[5]),(15.727,1.485,sea[3])):
        outline(b,cap,shell,base+k,h,paint,over=2.449,r=1.147,snow=m.snow[6] if k>15 else None)
    for sign in (-1,1):
        x=cx+sign*24.
        p=Vector((x,y,base+17.231))
        b.lathe(p,[(0.,2.657,navy[2]),(1.451,2.561,navy[4]),
            (4.214,1.749,c.cool if sign==1 else c.berry),(4.917,2.284,navy[3]),
            (5.664,.741,g[4])],12)
    flagstaff(m,127.,81.,105.775,34.416,(m.red[4],navy[2],m.red[5]),1.331)
    for s in (-1,1):
        cable(b,(127.,81.,126.215),(127.+s*28.,98.311,88.625),1.814,.196,navy[2],n=12)
    funnel(116.,137.,26.58)
    funnel(138.,137.,26.58)


def prow():
    # The white castings echo the wings on the Aerial Lift Bridge.
    for i in range(3):
        x,y,z = cx,12.187+i*6.123,15.539+i*27.582
        b.front((x,y,z),(23.815-i*2.412,5.513,25.726),1.935,navy[2])
        for s in (-1,1):
            b.box(x+s*(10.471-i*1.211),y-2.657,z,1.111,1.116,24.912,rim[5])
        if i==0:
            p=Vector((x,y-3.137,z))
            b.hoop(p,8.867,.623,g[4],Y,n=28)
            star(b,p-Y*.486,10.764,g)
            for s in (-1,1):
                for j in range(3):
                    w=14.263-j*2.134
                    b.front((x+s*(11.71+w*.5),y-2.73,z+2.861-j*2.781),
                            (w,2.043,2.264),.732,sea[4+j],2)
        else:
            m.port((x,y-3.,z),6.918,g,lit=True,rivets=10)
    for s in (-1,1):
        x=127.+s*32.
        support=Vector((x,22.496,0.))
        b.lathe(support,[(.017,2.442,m.ledge[3]),(2.826,2.761,rim[3]),
                         (4.214,1.138,navy[2]),(29.211,1.098,navy[3])],10)


entrance()
for i,(z,r,h) in enumerate(((0.,55.483,29.138),(32.237,49.62,24.753),(60.102,42.893,25.431))):
    liner(i,z,r,h)
promenade()
wheelhouse()
prow()
m.finish()
