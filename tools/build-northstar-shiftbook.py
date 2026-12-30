"""The dock crews' Union Hall. An open shift book, a builder's pencil and a toothed wheel."""

from math import pi, sin
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_canalstone import fan, lantern, pier
from northstar_districts import faces, lamp, nameboard, outline
from northstar_docks import flagstaff
from northstar_duluth import Lot
from northstar_farmstead import brace, star
from northstar_housewares import Y, Z
from northstar_marine import wheel
from northstar_navigation import panes, rotate


def badge(x,y,z):
    """A pressed-copper shift ledger, carried on the wheel of the dock crews."""
    q=Vector((x,y,z))
    b.bore(q+Y*1.327,q,12.163,m.jet[1],28)
    b.bore(q,q-Y*.217,9.311,m.sage[2],28)
    wheel(b,q,12.31,24,spokes=8)
    b.bore(q-Y*2.821,q-Y*3.06,8.687,m.red[2],24)
    p = q-Y*3.227
    for s in (-1,1):
        def page(u,v):
            return p+Vector((s*8.317*u,-1.737*sin(u*pi)-.481*u,v+1.76*sin(u*pi*.819)))
        for i in range(8):
            lo,hi=i/8,(i+1)/8
            path=[page(lo,-4.282),page(hi,-4.282),page(hi,3.922),page(lo,3.922)]
            b.prism(path[::s],-Y*.538,m.milk[5+(i==6)])
        for j in range(4):
            b.bend([page(.143+i*.104,2.437-1.469*j)-Y*.589
                    for i in range(8 if j<3 else 5)],.194,m.plum[3],5)
        b.bend([page(i/8.,-4.34)-Y*.29 for i in range(9)],.487,m.gold[4],6)
    b.bore(p-Z*4.337-Y*.514,p+Z*3.814-Y*.514,.336,m.wheat[4],7)
    delta=Vector((.393,0.,.917))
    b.lathe(p+Vector((4.986,-3.141,-4.397)),[(0.,.095,m.jet[1]),(1.13,.321,m.jet[1]),
        (3.804,.949,m.sand[6]),(14.762,.949,m.wheat[5]),(16.16,.972,m.zinc[4]),
        (17.773,.891,m.red[5]),(18.141,.611,m.red[6])],6,delta,smooth=False)


def steps(x):
    for s in (-1,1):
        for i in range(2):
            y=6.814+i*6.67
            pier(m,x+14.987*s,y,.324,22.834,1.72,m.lime,m.plum)
        lamp(b,m,x+s*10.636,14.458,14.137)
    lintel=(x-19.128,3.728,x+19.128,18.968)
    outline(b,cap,lintel,22.843,2.982,m.plum[2],r=.273)
    outline(b,cap,lintel,25.793,1.326,m.lime[5],over=1.294,snow=m.snow[5])
    nameboard(b,m,"UNION",x,2.105,25.912,1.166,m.sage[1],m.cream)
    m.rail((x-17.431,5.,26.892),(x+17.431,5.,26.892),h=5.252,trim=m.plum)
    for s in (-1,1):
        m.rail((x+17.43*s,5.,26.892),(x+17.43*s,14.137,26.892),h=5.252,trim=m.plum)


def hall():
    rect = (5.328,16.341,154.672,87.819)
    m.shell(rect,48.317,m.plum,trim=m.lime,step=9.338,row=3.029)
    outline(b,cap,rect,23.511,1.221,m.lime[4],over=1.341)
    m.cornice(rect,47.93,m.lime,7.112)
    for a,p,span in faces(rect)[1:]:
        rotate(b,a,p)
        n=round(span/18.68)
        for i in range(n):
            x=(i+.5)*span/n
            for k,z in enumerate((7.64,28.99)):
                panes(b,x,-.262,z,10.363,10.383,m.lime,i%3==k,True)
        rotate(b)
    m.hip((3.042,13.591,156.958,90.204),49.22,16.116,m.sage,ridge=(.702,.222))
    for i,x in enumerate((14.997,65.492,85.116,104.74,124.364,143.988)):
        panes(b,x,15.751,7.473,11.693,10.716,m.lime,i in (1,3,5),True)
        panes(b,x,15.832,28.674,11.731,9.915,m.lime,i in (0,2,3),False)
        fan(m,x,15.728,38.511,5.842,m.lime,m.plum,lit=i in (0,2,3))
        for h in (3.321,25.427):
            b.box(x,15.17,h,13.923,2.332,1.334,m.lime[5])
    for i in range(5):
        x=55.691+i*19.627
        b.box(x,15.87,24.114,3.587,3.46,47.281,m.plum[3])
        for z in (1.986,6.12,23.583,45.714):
            b.box(x,14.99,z,4.211,3.973,1.914,m.lime[3+(i%2)])
    # The entry tower carries the native x=40 threshold and a tall glazed fanlight.
    rect=(21.121,11.79,58.879,42.212)
    m.shell(rect,56.421,m.brick,step=7.411)
    m.door_at(11.738,paint=m.sage,trim=m.lime,double=True)
    steps(40.)
    for s in (-1,1):
        b.box(40+s*16.545,11.377,39.712,4.659,4.619,34.916,m.brick[3])
        for j in range(8):
            b.box(40+s*16.545,10.411,27.294+3.782*j,4.918,3.423,1.861,m.plum[5])
    b.front((40.,11.61,35.583),(24.389,2.545,14.714),.531,m.jet[2])
    for j in range(-3,4):
        b.box(40.+j*3.265,10.063,35.836,2.789,.723,12.391,m.cream if j%2 else m.warm)
    fan(m,40.,10.911,41.237,11.594,m.lime,m.sage,n=15)
    outline(b,cap,rect,56.551,1.877,m.lime[5],over=1.327)
    m.hip((19.04,9.664,60.96,44.286),58.797,10.74,m.sage,ridge=(.411,.521))
    lantern(m,40.,26.771,65.821,8.919,12.396,m.sage,m.lime)
    # A carved attic follows the long street. The ledger faces the forecourt.
    b.relief([(66.24,48.221),(104.74,66.415),(143.24,48.221)],42.448,29.612,m.plum[3])
    for s in (-1,1):
        a=Vector((104.74,12.394,66.497))
        t=Vector((104.74+38.671*s,12.394,48.226))
        brace(b,a,t,2.146,3.804,m.lime[5])
        brace(cap,a+Z*1.381,t+Z*1.381,1.179,4.322,m.snow[6])
        for i in range(2):
            star(b,(104.74+s*(21.433+5.581*i),12.312,51.38),2.44-i*.958,m.gold)
    for s in (-1,1):
        pitch=[Vector((104.74+s*38.686,12.854,48.519)),Vector((104.74,12.854,66.851)),
               Vector((104.74,42.509,66.851)),Vector((104.74+s*38.686,42.509,48.519))]
        b.prism(pitch[::-s],Z*.641,m.sage[3])
        cap.prism([v+Z*.741 for v in pitch[::-s]],Z*1.336,m.snow[6])
        for i in range(7):
            a=Vector((0.,4.864*i,.733))
            b.bore(pitch[0]+a,pitch[1]+a,.278,m.sage[5],6)
    badge(104.74,12.09,59.148)
    flagstaff(m,122.,51.,64.51,26.236,[m.sage[3],m.milk[5],m.red[4]],.992)
    m.stack(140.,71.,52.,70.28,m.brick,3.674)


m = Lot("shiftbook","Union hall",160,96)
b,cap=m.b,m.cap
hall()
m.finish()
