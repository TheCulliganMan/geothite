"""Rochester clerk's house. Twin lunch tins wait beside the clinic parcel."""

from math import cos, pi, sin
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead
from northstar_districts import lamp, outline
from northstar_duluth import Lot
from northstar_farmstead import brace, star
from northstar_housewares import Z
from northstar_navigation import panes


def oriel(m):
    b, cap = m.b, m.cap
    # Broad window with leaded side lights and a seedling shelf.
    for z,h,ink in [(5.417,1.837,m.jet[2]),(6.392,1.131,m.sage[4]),
                    (19.661,1.063,m.sage[3]),(20.587,.891,m.sage[4])]:
        b.eased((46.,6.721,z),(23.878,7.345,h),.529,ink)
    b.box(46.,7.346,13.,22.156,5.881,12.982,m.sage[1])
    for j in range(3):
        x=38.947+j*7.053
        b.box(x,4.241,11.883,6.124,.343,8.713,m.pane[3+j%2])
        b.box(x,4.01,17.639,6.124,.272,1.813,m.warm)
        b.box(x,4.,11.241,6.137,.31,.327,m.sage[5])
        b.box(x,4.,11.932,.342,.309,8.744,m.sage[4])
        for d in (-1,1):
            b.eased((x+d*3.442,4.015,13.163),(.894,.841,12.94),.146,m.sage[5])
            b.bore((x+d*3.442,3.498,17.636),(x+d*3.442,3.382,17.636),.27,m.gold[4],8)
    for x in (37.467,54.533):
        b.bore((x,9.71,1.547),(x,4.827,4.922),.781,m.jet[3],7)
    m.shed((33.687,2.712,58.313,10.177),23.392,2.719,m.sage,m.milk)
    for j in range(5):
        q=Vector((37.601+j*4.163,2.634,6.744))
        b.lathe(q,[(0.,1.121,m.brick[2]),(1.439,1.423,m.brick[4]),(1.997,1.482,m.brick[6]),
                   (2.03,1.287,m.jet[1])],n=9,smooth=False)
        for k in range(5):
            a=k*1.2566
            bead(m.garden,q+Z*2,Vector((cos(a)*1.24,sin(a)*1.24,1.681+.37*sin(k+j))),.557,
                 [m.sage[2],m.sage[6]],sides=5)
        bead(m.garden,q+Z*3.341,Z*1.287,.821,[m.sand[5],m.milk[6]],sides=6)
        cap.eased(q+Z*2.3,(2.837,2.838,1.03),.491,m.snow[6])


def porch(m):
    b = m.b
    m.door_at(10.647,paint=m.sage,trim=m.lime)
    lamp(b,m,14.35,9.527,18.54)
    m.shed((13.89,1.873,34.11,10.383),25.525,2.619,m.jet,m.lime)
    # Narrow parcel bench and the two enamel lunch tins, one for each sister.
    for x in (5.62,11.923):
        b.eased((x,6.187,1.471),(1.28,4.091,2.942),.226,m.jet[3])
    b.eased((8.776,6.187,3.041),(9.961,4.544,.88),.263,m.sand[5])
    for x,ink in ((6.528,m.red),(10.885,m.blue)):
        b.eased((x,6.315,4.631),(3.826,2.793,2.245),.53,ink[3])
        b.eased((x,6.315,5.463),(3.977,2.923,.628),.29,m.milk[5])
        b.eased((x,6.315,5.891),(3.825,2.794,.419),.2,ink[5])
        b.front((x,4.834,5.233),(.811,.316,1.271),.1,m.gold[5],1)
        b.bend([(x+d,6.322,6.025+h) for d,h in ((-1,0),(-.81,.974),(.81,.974),(1,0))],
               .177,m.jet[2],sides=6)
    b.eased((10.153,3.176,1.472),(5.113,3.603,2.944),.18,m.sand[4])
    for w,h in ((.361,3.69),(5.152,.36)):
        b.box(10.153,3.176,1.55,w,h,3.091,m.milk[4])
    b.box(11.498,1.33,1.981,1.424,.144,.996,m.milk[5])
    m.cap.eased((10.133,3.199,3.341),(5.293,3.724,.913),.313,m.snow[5])


def roof(m, rect):
    b, cap = m.b, m.cap
    m.cornice(rect,40.747,m.lime,step=4.93)
    m.hip((1.88,7.242,62.12,62.164),41.67,6.266,m.jet,ridge=(.397,.338))
    # A copper pediment on the front roof pitch.
    b.relief([(16.1,40.667),(32.,49.342),(47.9,40.667)],17.926,11.729,m.sage[3])
    for x in (16.1,47.9):
        brace(b,(x,6.03,40.667),(32,6.03,49.342),1.481,1.474,m.lime[6])
        brace(cap,(x,6.118,41.49),(32,6.118,50.165),.983,1.434,m.snow[6])
    b.box(32.,6.33,40.756,32.288,1.931,1.213,m.lime[5])
    star(b,(32.,5.812,44.267),3.397,m.gold)
    m.stack(50.386,48.83,43.152,50.155,color=m.brick,r=2.171)


def build():
    m = Lot("lunchtins","Clerk House",64,64,door=24,town="Rochester")
    rect=(4.328,10.337,59.672,59.71)
    m.shell(rect,40.55,m.brick,trim=m.lime,row=3.326)
    m.returns(rect,[7.452,28.164],m.lime,w=8.7,h=9.72)
    outline(m.b,m.cap,rect,24.381,1.522,m.lime[4],over=1.27)
    for x in (11.457,21.729,32.,42.271,52.543):
        panes(m.b,x,10.121,28.421,6.81,7.64,m.lime,x in (21.729,32.),True)
    panes(m.b,8.874,10.041,8.722,6.714,10.482,m.lime,False,True)
    oriel(m)
    porch(m)
    roof(m,rect)
    m.finish()


if __name__ == "__main__":
    build()
