"""Inlaid Winona compass rose with river ribbons cut into the annex tile."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("River compass")
c=HousePaint()


b=Joinery("Rose",c)


def pie(a,r,z):
    return (r*cos(a),r*sin(a),z)


def band(r,R,ink,z=.069,n=96):
    for i in range(n):
        a=i*tau/n
        h=(i+1)*tau/n
        b.panel([pie(a,r,z),pie(a,R,z),pie(h,R,z),pie(h,r,z)],ink)


def disc(r,z,ink,n=64):
    for i in range(n):
        b.panel([(0,0,z),pie(i*tau/n,r,z),pie((i+1)*tau/n,r,z)],ink)


# Short arcs of fired tile separated by hairline brass dividers.
disc(24.9,.042,c.juniper[1],96)
band(23.95,24.37,c.gold[3])
band(18.75,19.3,c.gold[4])
band(16.72,18.75,c.ivory[4])
band(16.4,16.72,c.juniper[4])
disc(16.4,.069,c.ivory[5],96)
for i in range(48):
    a=i*tau/48
    d=tau/48
    lo=19.58
    for j in range(2):
        l=a+d*(.024+j*.476)
        h=a+d*(.5+j*.476)
        b.panel([pie(l,lo,.073),pie(l,23.66,.073),pie(h,23.66,.073),pie(h,lo,.073)],
                c.teal[3+(i//3)%2] if i%12 not in (0,11) else c.juniper[5])
    if i%12:
        length=2.34 if i%3==0 else 1.13
        width=.567 if i%3==0 else .324
        r=23.17-length*.5
        b.box(r*cos(a),r*sin(a),.093,length,width,.037,c.ivory[5],a)

# A pair of winding branches disappears under the central boss.
for sign in (-1,1):
    for k in (-1,0,1):
        far=45.55-abs(k)*3.84
        for j in range(32):
            loop=[]
            for u,s in ((j,-1),(j+1,-1),(j+1,1),(j,1)):
                t=u/32
                x=23.25+(far-23.25)*t
                y=3.62*k+1.71*sin(tau*t-.35)+.23*sign
                w=(1.33-abs(k)*.56)*(1-.87*t**4)
                loop.append((x*sign,(y+s*w)*sign,.032))
            b.panel(loop,(c.juniper[4],c.teal[2],c.gold[3])[k+1])

for i in range(16):
    a=i*tau/16
    cardinal=i%4==0
    tip=(25.953 if i==4 else 22.47) if cardinal else 14.97 if i%2==0 else 10.16
    long=5.18 if cardinal else 5.98
    z=.141 if cardinal else .113 if i%2==0 else .095
    inset=.526 if cardinal else .365 if i%2==0 else .211
    pair=(c.plum[3],c.plum[1]) if i==4 else (
        (c.teal[4],c.teal[1]) if cardinal else
        (c.gold[4],c.gold[2]) if i%2==0 else (c.juniper[6],c.juniper[4]))
    center=(0,0,z)
    b.panel([center,pie(a-inset,long,z),pie(a,tip,z)],pair[0])
    b.panel([center,pie(a,tip,z),pie(a+inset,long,z)],pair[1])

for j,(r,ink) in enumerate(((4.48,c.juniper[1]),(3.88,c.gold[4]),(3.06,c.gold[2]),(2.68,c.ivory[5]))):
    disc(r,.154+j*.011,ink,32)
b.finish()
export(MODELS/"northstar_furnishings"/"surveyseal.glb")
room_studio(scene,source,studio,c,"surveyseal",[("Rose",0,0,0)],
            camera=(9,-62,119),focus=(0,-1,0),lens=46,back=43,depth=92,width=1120,height=692)
