"""Two shallow hillside lots. Lake clay, blue glaze and rhubarb in a lattice crust."""

from math import cos, pi, sin, sqrt, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import ray
from northstar_districts import awning, lamp, shingled_pitch
from northstar_docks import industrial_sash
from northstar_duluth import Lot
from northstar_housewares import X, Y, Z, cup
from northstar_ironrange import round_stack
from northstar_navigation import panes
from northstar_winona import flowers


def kiln(m,x,y):
    b,cap,iron=m.b,m.cap,m.jet
    p=Vector((x,y,.018))
    b.lathe(p,[(0.,12.917,m.ledge[3]),(3.212,12.968,m.ledge[4]),
            (4.418,12.751,iron[2]),(24.951,12.018,m.brick[1]),
            (28.467,10.744,m.brick[3]),(32.493,6.318,m.brick[4]),
            (33.828,4.633,iron[2])],24)
    for j in range(10):
        z=4.344+j*2.577
        count=12 if j<8 else 11
        r=12.904-j*.071-max(0,j-7)*.728
        for i in range(count):
            u=tau*(i+.023+.5*(j%2))/count
            v=tau*(i+.977+.5*(j%2))/count
            arc=[ray(u+(v-u)*t/4.) for t in range(5)]
            ink=(m.plum if (i+j)%7==1 else m.brick)[3+(i*41+j*17)%3]
            b.prism([p+d*r+Z*z for d in arc]+[p+d*(r-1.421)+Z*z for d in arc[::-1]],
                    Z*2.426,ink)
    for z,r in ((5.712,12.952),(23.426,12.527),(30.458,9.166)):
        b.bore(p+Z*z,p+Z*(z+1.371),r+.328,iron[2],24)
        for i in range(16):
            d=ray(i*pi/8)
            q=p+Z*(z+.624)+d*(r+.158)
            b.bore(q,q+d*.334,.314,m.gold[4],7)
    b.front((x,y-12.287,14.927),(12.298,3.391,14.612),3.138,iron[1],4)
    b.front((x,y-13.717,14.927),(11.812,1.566,13.811),2.822,iron[4],4)
    m.port((x,y-14.311,16.312),3.343,m.gold,lit=True,bars=False)
    for j in range(5):
        b.box(x+(j-2)*1.376,y-14.591,10.961,.682,.416,2.531,m.c.lit)
    for z in (10.939,18.372):
        b.bore((x-5.806,y-14.338,z),(x-5.806,y-14.338,z+2.362),.687,iron[2],8)
    b.bend([(x+4.84,y-14.299,z) for z in (16.118,13.822)]+
           [(x+6.563,y-14.321,13.822)],.394,m.gold[4],7)
    round_stack(m,x,y,31.423,52.613,4.461,m.plum)
    cap.lathe(p,[(28.922,11.122,m.snow[5]),(30.047,11.223,m.snow[5]),
              (33.141,7.463,m.snow[6]),(33.531,5.373,m.snow[6])],24)


def potter():
    m=Lot("fogkiln","Pottery House",64,32,24)
    b,cap=m.b,m.cap
    rect=(4.423,11.349,39.892,26.714)
    m.shell(rect,28.741,siding=m.sand,trim=m.blue)
    m.returns(rect,[8.612],m.milk,w=8.517,h=11.062,spacing=12.42)
    m.door_at(10.791,paint=m.blue,trim=m.milk,glass=m.warm)
    lamp(b,m,34.671,9.931,15.765)
    panes(b,9.794,10.461,12.641,6.078,10.219,m.blue,True,False)
    b.box(9.31,8.691,6.867,8.491,6.428,1.317,m.c.ash[2])
    for x in (6.493,12.127):
        b.box(x,8.669,3.491,1.377,4.517,6.969,m.c.ash[3])
    b.lathe((9.331,7.951,7.516),[(0.,2.441,m.plum[2]),(.327,2.683,m.plum[4]),
            (1.641,2.393,m.lime[4]),(2.221,2.256,m.brick[3])],12)
    shingled_pitch(b,cap,m,(1.937,5.614,41.892,30.282),29.183,13.886,
                   m.blue,m.glaze,m.milk,seed=107)
    m.shed((12.716,2.167,35.917,12.847),26.827,2.176,m.blue,trim=m.milk,count=6)
    b.eased((21.627,6.174,28.561),(17.293,7.814,1.463),.791,m.blue[3])
    # The wedding-sky glaze hangs above the door on a shelf of its own.
    cup(b,20.538,4.526,29.243,m.c.teal,2.072,filled=False,angle=.041)
    kiln(m,49.542,16.874)
    m.finish()


def rhubarb(m,p):
    """The baker took a slice. Weave the crust only over the remaining filling."""
    b,oak=m.b,m.sand
    b.lathe(p,[(0.,4.965,m.tin[2]),(1.774,6.136,m.tin[4]),(1.817,6.461,m.tin[5]),
                (2.071,6.447,m.tin[4]),(2.098,5.912,m.tin[5]),(.419,4.763,m.tin[4])],36)
    crust=p+Z*2.343
    for i in range(30):
        u,v=(i-3)*pi/18,(i-2)*pi/18
        a,q=ray(u),ray(v)
        b.prism([p+Z*.361,p+a*4.726+Z*.361,p+q*4.726+Z*.361],Z*.477,oak[4])
        b.prism([p+Z*.793,p+a*5.113+Z*.793,p+q*5.113+Z*.793],Z*1.576,m.c.plum[3+i%2])
        b.bore(p+a*4.714+Z*.914,crust+a*5.415,.539,oak[3],7,.719)
        b.bore(crust+a*5.587,crust+q*5.587,.707,oak[4+i%2],8)
    # Every strip bends a little above and below its neighbor.
    for j in (0,1):
        u,v=(X,Y) if j else (Y,X)
        for k in range(-2,3):
            offset=k*1.942
            span=sqrt(5.373**2-offset**2)
            def point(t):
                a=crust+u*offset+v*t+Z*(.294+.189*cos(pi*(k+j+t/1.942)))
                q=a-p
                return a if q.x<=0. or q.y>=-.577*q.x else None
            for i in range(24):
                a=point((i/12.-1.)*span)
                q=point(((i+1)/12.-1.)*span)
                if a is not None and q is not None:
                    b.bore(a,q,.347,oak[4+j],7)


def terrace():
    m=Lot("rhubarb","Terrace Home",64,32,24)
    b,cap=m.b,m.cap
    rect=(4.339,13.749,59.661,26.886)
    m.shell(rect,28.862,siding=m.milk,trim=m.plum)
    m.returns(rect,[8.171],m.plum,w=7.914,h=10.821,arch=True,spacing=13.621)
    m.door_at(13.01,paint=m.plum,trim=m.sand,glass=m.cream)
    lamp(b,m,12.573,12.31,17.287)
    industrial_sash(m,46.393,12.517,9.179,18.746,14.719,posts=4,lit=True,frame=m.plum)
    b.eased((46.393,8.521,7.368),(21.106,13.187,1.627),1.131,m.c.ash[3])
    for s in (-1,1):
        x=46.393+s*8.044
        b.box(x,11.831,3.312,1.421,1.844,6.621,m.c.ash[2])
        b.bore((x,11.337,1.624),(x,3.738,7.286),.616,m.c.ash[3],6)
    rhubarb(m,Vector((46.617,8.306,8.187)))
    for j in (-1,1):
        b.bore((46.733+8.693*j,3.925,8.514),(46.733+8.693*j,12.517,8.514),
               .238,m.tin[5],6)
    awning(b,cap,m,46.811,12.677,26.617,23.442,10.419,2.543,7,m.plum,m.milk)
    m.shed((12.841,3.812,34.993,13.941),26.896,2.426,m.sage,m.milk)
    m.hip((2.074,10.622,61.926,29.651),29.848,13.869,m.plum,
          ridge=(.762,.077),trim=m.milk,seams=4.613)
    for x in (19.912,43.291):
        b.box(x,17.876,34.891,12.846,9.932,11.547,m.milk[4])
        m.hip((x-7.872,11.387,x+7.872,25.871),41.231,5.561,m.sage,ridge=(.322,.721))
        panes(b,x,12.314,31.513,8.651,7.467,m.plum,x<30.,False)
    m.stack(53.,22.,29.017,47.348,m.brick,2.526)
    flowers(b,cap,m.garden,m,9.169,9.214,2.046,8.051,m.plum,429)
    m.finish()


{"fogkiln":potter,"rhubarb":terrace}[sys.argv[sys.argv.index("--")+1]]()
