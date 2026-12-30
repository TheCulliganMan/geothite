"""Weather Study. A lake telescope, marine barometer and working cup rotor."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import ray
from northstar_districts import lamp, nameboard, outline
from northstar_docks import industrial_sash
from northstar_duluth import Lot
from northstar_fog import report
from northstar_housewares import Joinery, X, Y, Z
from northstar_marine import dial, wheel
from northstar_navigation import rotate


def instrument(p):
    """Tapered bearing, open fork, counterweight and an achromatic lens in its hood."""
    look=Vector((-.712,-.493,.541)).normalized()
    across=Z.cross(look).normalized()
    up=look.cross(across)
    c=p+Z*16.839
    b.lathe(p,[(0.,12.183,iron[2]),(3.317,10.128,iron[4]),
            (3.395,10.473,brass[3]),(4.326,10.473,brass[5]),(4.461,9.637,iron[2]),
            (4.538,4.583,iron[2]),(5.863,4.476,green[3]),(6.648,6.563,green[4]),
            (7.817,6.563,green[3]),(8.521,6.374,brass[5])],32)
    # A sheltered snow ring, leaving both the azimuth bearing and aperture free.
    for i in range(32):
        a,v=ray(i*tau/32),ray((i+1)*tau/32)
        h=p+Z*4.461
        cap.prism([h+a*7.134,h+a*9.897,h+v*9.897,h+v*7.134],Z*.828,m.snow[6])
    b.bore(c-across*7.483,c+across*7.483,1.179,brass[4],12)
    for k in (-1,1):
        d=across*k
        b.bend([p+Z*7.068+d*4.192,p+Z*9.878+d*6.527,c+d*6.527],1.433,green[4],10)
        b.lathe(c+d*5.219,[(0.,2.403,iron[1]),(.361,2.711,iron[4]),
                (2.421,2.646,iron[3]),(2.698,2.311,brass[5]),(2.972,1.831,brass[4]),
                (3.267,1.426,iron[1]),(3.767,1.106,brass[5])],16,d)
    wheel(b,c+across*7.411,4.391,24,spokes=6,axle=across,ink=brass)
    b.lathe(c,[(-17.892,1.531,iron[3]),(-16.848,1.536,iron[4]),
            (-16.592,1.122,brass[4]),(-13.431,1.12,brass[3]),(-13.2,2.217,iron[3]),
            (-11.471,2.447,iron[5]),(-10.541,3.426,brass[4]),(-9.147,3.511,brass[5]),
            (-8.921,3.254,iron[2]),(11.122,4.872,m.blue[3]),(11.738,5.418,brass[4]),
            (14.077,5.523,brass[5]),(14.237,5.931,iron[2]),(18.577,5.932,iron[3]),
            (19.265,5.509,brass[4]),(19.269,4.818,brass[5]),(18.171,4.754,iron[0]),
            (18.263,4.543,m.pane[1]),(18.537,3.917,m.pane[3]),(18.641,2.451,m.pane[4]),
            (18.784,1.197,m.pane[5])],28,look)
    for h,r in ((-6.937,3.479),(-5.973,3.573),(7.829,4.653),(9.441,4.833)):
        b.hoop(c+look*h,r,.263,brass[5],axis=look,n=22,sides=6)
    for x,z,r in ((1.711,1.714,.964),(-.066,2.628,.374),(-2.571,-1.014,.639)):
        v=c+look*18.752+across*x+up*z
        b.bore(v,v+look*.115,r,m.cream if x>0 else m.sea,10)
    # The sighting scope's optical axis stays parallel to the main tube.
    finder=c+up*6.712
    for d in (-6.52,.817):
        b.bore(c+look*d,finder+look*d,.443,brass[4],8)
    b.lathe(finder,[(-9.872,.77,iron[3]),(-8.373,.77,brass[4]),
            (-7.819,1.182,brass[4]),(2.247,1.347,green[3]),(2.738,1.518,brass[5]),
            (3.992,1.523,iron[2]),(4.016,1.163,m.pane[5])],14,look)


def anemometer(x,y,base):
    """Three hollow cups, with the fasteners and hub rotating in a single rigid frame."""
    b.lathe((x,y,base),[(0.,3.471,iron[2]),(2.311,3.32,iron[4]),(2.76,1.52,brass[3]),
            (14.221,.872,m.lime[5]),(15.057,1.121,iron[3]),(16.357,.791,iron[3])],12)
    c=Vector((x,y,base+17.181))
    rotor=Joinery("Anemometer",m.c)
    rotor.lathe(c,[(-1.624,1.377,iron[2]),(-1.197,1.517,brass[4]),(1.129,1.536,brass[5]),
                (1.428,1.171,iron[3]),(2.151,.827,m.c.berry),(2.529,.317,m.red[5])],14)
    for i in range(3):
        u=ray(i*tau/3+.414)
        q=c+u*10.661
        v=Z.cross(u)
        # Fasten to the outside of the bowl, keeping the hollow face open.
        foot=q-u*3.261-v*.714
        rotor.bore(c,foot,.433,iron[4],8)
        rotor.bore(foot-u*.527,foot+u*.218,.718,brass[3],10)
        rotor.lathe(q,[(-3.371,.32,brass[3]),(-2.841,1.829,brass[4]),(-2.043,2.641,brass[5]),
                    (-1.143,3.192,brass[4]),(0.,3.374,brass[4]),(.128,3.126,brass[5]),
                    (-1.112,2.799,iron[3]),(-2.186,2.037,iron[2]),(-2.885,.843,iron[1])],16,v)
    rotor.finish()


def salon(x,y,r):
    """The forecast desk curves around the southeast corner of both floors."""
    p=Vector((x,y,0.))
    b.lathe(p,[(0.,r-.632,m.ledge[2]),(4.337,r+.486,m.ledge[4]),
            (5.793,r+.486,m.lime[5]),(6.846,r,green[3]),
            (44.817,r,m.milk[4]),(46.143,r+.687,m.lime[5]),
            (47.619,r+1.362,green[2]),(48.119,r+1.439,green[5])],24)
    cap.bore(p+Z*48.031,p+Z*49.231,r+1.458,m.snow[6],24,r+1.114)
    for k in range(8):
        phi=-pi/4+k*pi/12
        rotate(b,phi,p)
        for j,z in enumerate((8.619,29.362)):
            industrial_sash(m,0.,-r+.271,z,3.029,12.893,posts=1,rows=3,
                            lit=(k+3*j)%8 in (0,1,5,6,7),frame=green)
        rotate(b)
    for z in (6.891,23.118,25.886,43.427):
        b.hoop(p+Z*z,r+.728,.536,green[4],Z,n=32,sides=6)


def station():
    rect=(6.138,15.812,85.731,87.914)
    m.shell(rect,49.743,m.lime,trim=green,step=11.917,row=3.874)
    m.returns((6.138,33.825,85.731,87.914),[8.473,29.121],
              green,spacing=17.819,w=11.324,h=13.167)
    outline(b,cap,rect,23.624,2.014,green[4],over=1.284,snow=m.snow[6])
    for z,t,ink,w in ((46.679,.813,green[4],1.197),(48.813,2.311,iron[2],2.191),
                      (50.841,1.812,green[5],2.499),(52.474,1.134,m.lime[4],2.271)):
        outline(b,cap,rect,z,t,ink,over=w)
    outline(b,cap,rect,53.417,1.211,iron[4],over=.717,snow=m.snow[6])
    for a,q in (((6.,17.,54.),(85.,17.,54.)),((85.,17.,54.),(85.,87.,54.)),
                ((85.,87.,54.),(6.,87.,54.)),((6.,87.,54.),(6.,17.,54.))):
        m.rail(a,q,5.218,iron)
    salon(75.527,18.923,15.682)
    # A calibrated pressure gauge flanks the matching report badge.
    for z in (8.663,29.473):
        industrial_sash(m,16.812,15.03,z,13.813,13.947,rows=3,lit=z<12.,frame=green)
    for x in (27.585,52.415):
        b.front((x,12.963,26.819),(4.477,7.362,53.638),.741,green[3])
        for k in (-1,0,1):
            b.box(x+1.147*k,9.169,27.316,.563,.992,50.624,green[5])
        b.box(x,12.824,3.261,5.131,8.243,6.521,iron[3])
        lamp(b,m,x,7.681,17.417)
    b.box(40.,13.711,28.163,22.411,5.123,56.321,m.lime[5])
    m.door_at(11.063,double=True,paint=m.blue,trim=m.lime,glass=m.warm)
    dial(b,(40.,10.873,37.087),7.037,1.078)
    report(m,40.,10.367,52.161,weather=True)
    m.shed((23.735,2.948,56.265,12.717),27.665,1.937,green,trim=green)
    nameboard(b,m,"WEATHER",40.,3.384,25.761,1.061,iron[2],m.cream)


def tower():
    x,y=21.,53.
    b.lathe((x,y,54.413),[(0.,11.783,iron[2]),(2.033,11.814,iron[4]),
            (3.864,9.727,m.milk[4]),(14.928,9.733,m.lime[4]),
            (15.778,10.672,green[4]),(17.632,10.682,green[2]),
            (18.271,11.129,green[5]),(22.187,3.361,green[3])],12,smooth=False)
    cap.lathe((x,y,72.676),[(0.,10.978,m.snow[4]),(1.137,10.712,m.snow[5]),
               (4.643,3.261,m.snow[6])],12)
    for i in range(12):
        rotate(b,i*pi/6+pi/12,(x,y,54.413))
        industrial_sash(m,0.,-9.349,5.376,3.491,7.989,posts=1,rows=2,lit=i%4<2,frame=green)
    rotate(b)
    anemometer(x,y,76.113)


def access():
    # An insulated hatch beside the instruments, below the sight line.
    rect=(44.117,66.472,62.336,78.121)
    outline(b,cap,rect,54.194,2.812,iron[2],over=1.129)
    outline(b,cap,rect,56.863,1.271,green[3],over=1.428,snow=m.snow[5])
    for x in (47.964,58.519):
        b.bore((x-1.919,79.134,57.891),(x+1.919,79.134,57.891),.771,brass[4],8)
        b.box(x,76.979,58.217,1.537,4.116,.458,green[4])
    b.bend([(50.612,66.972,58.119),(50.612,66.972,60.214),
            (55.785,66.972,60.214),(55.785,66.972,58.119)],.529,brass[4],8)
    for i in range(18):
        p=Vector((57.819,43.124,58.953))+ray(tau*i/18.)*8.434
        b.bore(p,p+Z*.517,.443,brass[4],6)


m=Lot("weatherscope","Weather Study",96,96)
b,cap,iron,brass,green=m.b,m.cap,m.jet,m.gold,m.glaze
station()
instrument(Vector((57.819,43.124,54.441)))
tower()
access()
m.finish()
