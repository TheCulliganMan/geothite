"""Three urban gardens. Hill cold frame, Lakeside fruit stand, Point windbreak."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_art import bead, blade, ray
from northstar_districts import awning, lamp, outline, seamed_roof, shingled_pitch
from northstar_docks import industrial_sash
from northstar_duluth import Lot
from northstar_housewares import X, Y, Z, jars
from northstar_navigation import panes, rotate
from northstar_southslope import trellis
from northstar_winona import flowers


def bed(m,x,y,w,d):
    b=m.b
    b.eased((x,y,2.431),(w,d,4.832),.649,m.c.ash[3])
    for z in (1.436,4.527):
        b.eased((x,y,z),(w+.416,d+.471,1.027),.628,m.sand[3])
        for k in (-1,1):
            b.bore((x+k*(w*.5-1.),y-d*.5,z),(x+k*(w*.5-1.),y-d*.5-.47,z),
                   .297,m.tin[2],7)
    b.eased((x,y,4.928),(w-.746,d-.761,.511),.486,m.c.walnut[1])
    m.cap.eased((x,y,5.386),(w+.263,d+.22,1.638),.787,m.snow[6])


def carrot(b,m,root,h,slope=0.):
    """Tapered orange root with a ruff of branching leaves."""
    d=(Z+X*slope).normalized()
    p=root+d*h
    r=.221*h
    b.lathe(root,[(0.,r*.093,m.red[4]),(.294*h,.428*r,m.red[5]),
            (.842*h,r,m.red[6]),(.943*h,r*.873,m.red[7]),(h,.332*r,m.wheat[4])],9,d)
    for i in range(5):
        v=ray(i*2.372)
        stem=(v*.313+d*(.618-.044*i))*h
        b.bore(p,p+stem,.083*h,m.c.leaf[3],5,.013*h)
        for j in (-1,1):
            side=v.cross(Z)*j
            blade(b,p+stem*.516,stem*.616+side*h*.211,
                  side*h*.102,Z*.198,m.c.leaf[2:5],True)


def cold_frame(m):
    """Angled run of glass, with a wedge of colored reflections between each rail."""
    b,cap=m.b,m.cap
    x=48.387
    strip=(37.423,13.246,59.351,54.284)
    outline(b,cap,strip,.019,5.383,m.ledge[3])
    industrial_sash(m,x,13.257,5.83,20.973,13.716,posts=4,rows=3,frame=m.sage,lit=True)
    for j in range(3):
        rotate(b,pi/2,(59.358,20.144+j*13.535,0.))
        industrial_sash(m,0.,0.,5.663,12.615,13.822,posts=2,rows=3,frame=m.sage,lit=j==1)
    rotate(b)
    b.box(x,34.243,12.669,21.227,41.028,13.992,m.jet[2])
    b.relief([(37.11,19.619),(37.11,30.773),(59.981,19.619)],54.238,40.784,m.glaze[4])
    for i in range(7):
        a=12.+6.411*i
        q=Vector((36.014,a,31.771))
        r=Vector((61.647,a,19.614))
        b.bore(q,r,.438,m.sage[5],7)
        if i==0:continue
        for j in range(3):
            u,v=q.lerp(r,j/3.),q.lerp(r,(j+1)/3.)
            pts=[u-Y*6.411,v-Y*6.411,v,u]
            b.prism(pts,Z*.273,(m.glaze,m.pane,m.pane)[j][3+i%2])
            cap.prism([p+Z*.283 for p in pts],Z*.917,m.snow[6])
    for j in range(4):
        p=q.lerp(r,j/3.)+Z*.188
        b.bore(p-Y*38.466,p,.533,m.milk[4],7)
    for s in (-1,1):
        b.box(x+10.964*s,13.157,12.441,1.49,1.956,15.393,m.sage[4])


def hill():
    m=Lot("carrots","Hill Garden",64,64,24)
    b,cap=m.b,m.cap
    rect=(4.639,13.182,37.782,57.622)
    m.shell(rect,32.361,siding=m.sand,trim=m.sage)
    m.returns(rect,[8.843],m.sage,w=9.421,h=12.347,arch=True,spacing=16.188)
    m.door_at(12.441,paint=m.sage,trim=m.milk,glass=m.warm)
    panes(b,9.666,12.363,8.226,5.977,13.732,m.sage,False,False)
    trellis(m,24.,12.362,27.217,22.312,9.217,m.sage,m.milk)
    shingled_pitch(b,cap,m,(2.184,5.728,40.238,60.817),32.673,17.887,m.sand,
                   m.red,m.milk,seed=37)
    m.port((21.231,8.238,37.847),5.183,m.sage,lit=True)
    cold_frame(m)
    bed(m,48.564,6.934,23.851,7.416)
    for i in range(6):
        q=Vector((39.17+i*3.677,6.63+.462*cos(i*1.451),3.11))
        carrot(m.garden,m,q,4.642+.412*sin(i),.098*cos(i*3.117))
    # Painted carving on a short iron bracket at the eave.
    carrot(b,m,Vector((7.413,7.147,22.947)),5.946,.338)
    b.bore((8.528,7.131,26.371),(8.528,13.73,26.371),.481,m.jet[3],7)
    m.stack(10.,41.,33.477,49.332,m.brick,2.616)
    m.finish()


def bushel(m,p,n):
    b,oak=m.b,m.c.oak
    b.lathe(p,[(0.,2.639,oak[2]),(.436,2.982,oak[4]),(3.631,3.617,oak[2]),
            (4.113,3.356,oak[4]),(3.932,3.184,oak[5]),(3.181,2.899,oak[2])],14)
    for j in range(3):
        b.hoop(p+Z*(.647+j*1.537),2.974+j*.344,.214,
               m.sage[3] if j==0 else oak[4],Z,n=14,sides=5)
    for j in range(10):
        d=ray(j*pi/5)
        b.bore(p+d*2.871+Z*.391,p+d*3.639+Z*3.877,.163,oak[3+j%2],5)
    b.arch(p.x,p.y,p.z+3.567,3.818,.375,.461,oak[4],count=14)
    for i in range(6):
        d=ray(i*tau/5+n*.517)
        q=p+d*(2.031 if i!=5 else 0.)+Z*(4.161 if i!=5 else 5.021)
        color=m.red if (i+2*n)%7 else m.c.leaf
        b.lathe(q,[(-.741,.491,color[2]),(-.634,.932,color[3]),(.414,1.132,color[4]),
                (.922,.871,color[5]),(1.037,.513,color[5]),(.771,.246,color[3])],8)
        b.bore(q+Z*.789,q+Z*1.272+d*.147,.087,m.c.walnut[2],5)
        bead(b,q+Z*1.202,d*.926+Z*.381,.233,m.c.leaf[3:5],5)


def harvest():
    m=Lot("applebutter","Orchard House",64,64,24)
    b,cap=m.b,m.cap
    rect=(5.173,17.694,58.827,57.037)
    m.shell(rect,33.541,siding=m.red,trim=m.milk, row=3.218)
    m.returns(rect,[8.778],m.milk,h=14.944,arch=True)
    m.door_at(16.913,paint=m.sage,trim=m.milk,glass=m.warm)
    lamp(b,m,12.815,16.253,17.539)
    panes(b,8.798,16.731,8.421,5.367,12.114,m.milk,False,False)
    industrial_sash(m,46.463,16.717,11.713,20.227,16.643,posts=4,rows=3,
                    frame=m.sage,lit=True)
    m.shed((12.343,6.337,35.127,18.129),27.762,3.143,m.sage,m.milk)
    # The pack shelf is divided into six places with a handle at each shoulder.
    for j in range(2):
        z=1.217+9.477*j
        b.eased((47.626,9.363,z),(26.848,11.922,1.136),.327,m.c.walnut[3],n=2)
        for i in range(3):
            bushel(m,Vector((39.431+i*8.279,9.273,z+.556)),i+3*j)
    for x in (34.774,60.378):
        for y in (5.412,13.932):
            b.box(x,y,5.931,1.166,1.392,11.854,m.sand[3])
            b.bore((x,y-.821,10.712),(x,y-.512,10.712),.318,m.gold[4],6)
    # A wooden case of apple butter on the other side of the door.
    b.box(8.162,10.129,2.031,9.311,8.313,4.041,m.sand[2])
    for j in range(4):
        jars(b,6.028+j%2*4.336,8.269+j//2*3.987,4.084,4.792,1.861,m.plum)
    awning(b,cap,m,47.183,17.491,31.126,28.715,14.719,4.817,7,m.sage,m.milk)
    m.hip((2.383,13.377,61.617,60.837),34.671,14.138,m.jet,
          ridge=(.534,.432),trim=m.milk)
    b.box(25.,23.873,37.626,25.767,23.263,12.689,m.red[3])
    seamed_roof(b,cap,m,(10.424,10.918,39.576,38.942),44.493,9.791,m.sage,m.milk,5)
    # A single embossed panel with a shallow notch below the stem.
    q=Vector((25.,11.873,39.717))
    b.bore(q+Y*1.327,q-Y*.893,8.513,m.gold[3],32)
    b.bore(q-Y*.878,q-Y*1.114,7.898,m.milk[5],32)
    last=None
    for scale,d,ink in ((1.,1.018,m.red[2]),(1.,1.674,m.red[3]),
                        (.891,2.396,m.red[4]),(.618,2.763,m.red[5])):
        def fruit(a):
            u,v=cos(a),sin(a)
            w=6.252*(1.+.139*v)
            h=5.837-(1.877 if v>0 else .961)*v**12
            return q+Vector((scale*w*u,-d,scale*h*v))
        top=b.verts(fruit(j*tau/32) for j in range(32))
        if last:b.connect(last,top,ink)
        else:b.face(top[::-1],ink)
        last=top
    b.face(last,m.red[5])
    b.bore(q+Z*3.572-Y*1.942,q+Vector((.577,-1.942,7.376)),.398,m.c.walnut[1],8)
    blade(b,q+Z*5.428-Y*2.421,X*4.317+Z*1.613,Z*1.382,-Y*.681,m.c.leaf[2:5],True)
    b.bend([q+Vector((x,-2.661,z)) for x,z in ((-4.716,.516),(-4.109,1.851),
            (-3.272,2.616))],.443,m.cream,7)
    m.stack(52.,39.,36.613,53.176,m.brick,3.171)
    m.finish()


def beans(m):
    """The west stake snapped. The gardener has lashed on a shorter cane."""
    b,sprout,oak=m.b,m.garden,m.sand
    bed(m,47.754,6.323,23.336,7.841)
    for j in range(3):
        x=39.527+8.163*j
        lo=Vector((x,6.327,5.021))
        kink=lo+Vector((.361,1.318,9.342))
        v=Vector((1.721 if j==0 else -.371,.616,6.681 if j==0 else 12.121))
        b.bore(lo,kink,.387,oak[2],7,.294)
        if j==0:
            b.bore(kink-Z*2.176+X*.671,kink+v,.314,oak[4],7,.141)
            b.bore(kink,kink+X*1.953+Z*.937,.327,oak[2],6,.164)
            for t in range(3):
                b.hoop(kink-Z*(.681*t)+X*.512,.787,.153,m.gold[3],Z,n=12,sides=5)
        else:
            b.bore(kink,kink+v,.313,oak[3],7,.163)
        def creeper(f):
            t=f*(1.701 if j==0 else 2.211)
            q=lo.lerp(kink,t) if t<1. else kink.lerp(kink+v,(t-1.)/(.701 if j==0 else 1.211))
            return q+ray(f*19.84+j)*.813
        sprout.bend([creeper(t/25) for t in range(26)],.24,m.c.leaf[3],6)
        for k in range(1,14):
            q=creeper(k/14.)
            f=sprout
            d=(X*(1 if k%2 else -1)-Y*.479).normalized()
            blade(f,q,d*(2.493+.642*cos(k))+Z*sin(k),Y*.413+Z*.961,
                  Z*.613,m.c.leaf[1+k%2:4+k%2],True)
            if k%3:continue
            a=q-Y*.664+d*.619
            for l in range(5):
                t=tau*l/5
                bead(f,a,(X*cos(t)+Z*sin(t))*.967,.486,m.c.plum[3:5],6)
            bead(f,a-Y*.263,-Y*.572,.434,m.wheat[4:6],6)
        for k in (4,9):
            a=creeper(k/13.)
            sprout.bend([a,a-Y*1.418-Z*.648,a-Y*1.727-Z*2.811,a-Y*2.081-Z*3.512],
                         .427,m.c.leaf[5],6)
    for z in (7.311,11.562,16.637,20.318):
        b.bore((39.776,8.036,z),(56.119,8.036,z),.283,m.sand[3],6)
    for x in (39.918,56.111):
        b.bore((x,7.914,16.712),(x,15.231,9.191),.327,m.c.ash[3],7)


def point():
    m=Lot("beanpole","Point Garden",64,32,24)
    b,cap=m.b,m.cap
    rect=(4.436,15.474,59.564,26.813)
    m.shell(rect,29.486,siding=m.sage,trim=m.milk)
    m.returns(rect,[7.181],m.milk,w=6.313,h=11.649,arch=False,spacing=14.266)
    m.door_at(14.896,paint=m.wheat,trim=m.milk,glass=m.warm)
    for x in (9.436,41.528,53.741):
        panes(b,x,14.731,8.187,6.742,13.216,m.milk,x>40.,True)
    trellis(m,24.,14.311,27.644,23.218,10.918,m.red,m.lime)
    m.hip((2.297,11.491,61.703,29.883),30.551,11.437,m.red,
          ridge=(.838,.121),trim=m.milk,seams=4.924)
    # Recessed upper window facing the lane above a hanging basket.
    b.box(23.229,17.682,33.781,20.977,14.218,13.329,m.sage[3])
    seamed_roof(b,cap,m,(10.431,6.223,36.027,28.266),40.661,8.841,m.red,m.lime,6)
    m.port((23.229,9.974,35.864),3.772,m.milk,lit=False)
    flowers(b,cap,m.garden,m,9.512,10.838,6.437,9.531,m.wheat,32)
    flowers(b,cap,m.garden,m,23.229,8.621,29.175,14.272,m.sage,119)
    beans(m)
    m.stack(49.,23.,32.614,45.714,m.ledge,2.226)
    m.finish()


{"carrots":hill,"applebutter":harvest,"beanpole":point}[sys.argv[sys.argv.index("--")+1]]()
