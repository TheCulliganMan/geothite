"""Mille Lacs • rotating meridian housing, braced sighting tube and quadrant."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Mille Lacs • lake survey dome")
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

from math import asin
from northstar_marine import wheel

roof=Joinery("Meridian",c)
ice=Joinery("MeridianSnow",c)
brass=c.gold
blue=m.blue
origin=Vector((62.,53.,50.2))
yaw=.681
radius=31.886
cut=8.687
half=asin(cut/radius)


def point(u,v,r=radius):
    return Vector((r*sin(u),-r*cos(u)*cos(v),r*cos(u)*sin(v)))


def skin(b,lo,hi,start,end,r0,r1,ink,steps=20,panes=3):
    # Closed spherical sections. Along the slot the viewer can see the
    # shell thickness, shutter track and curved return on the other side.
    def loop(i,j,r):
        return point(lo+(hi-lo)*i/panes,start+(end-start)*j/steps,r)
    for k,r in enumerate((r0,r1)):
        last=None
        for i in range(panes+1):
            row=b.verts(loop(i,j,r) for j in range(steps+1))
            if last:
                for j in range(steps):
                    ring=[last[j],row[j],row[j+1],last[j+1]]
                    b.face(ring if k else ring[::-1],ink)
            last=row
    for j in (0,steps):
        for i in range(panes):
            path=[loop(i,j,r0),loop(i+1,j,r0),loop(i+1,j,r1),loop(i,j,r1)]
            b.panel(path if j==steps else path[::-1],ink)
    for i in (0,panes):
        for j in range(steps):
            path=[loop(i,j,r0),loop(i,j+1,r0),loop(i,j+1,r1),loop(i,j,r1)]
            b.panel(path if i==0 else path[::-1],ink)


def drift(sign):
    # Continuous windward lip. Let the depth taper down each side of the
    # dome so the seams return where the snow slips off the metal.
    columns=30
    rows=26
    def sample(i,j):
        t=i/columns
        a=j/rows
        leading=.443+.452*t+.077*sin(8.05*t+sign)+.038*cos(21*t-sign)
        trailing=2.593-.237*t+.076*cos(13.22*t+sign)
        w=.977+.065*sin(leading*9+a*11)
        u=sign*(half+.023+(.911+.032*cos(12.3*a))*t)
        v=leading+(trailing-leading)*a
        d=min(1.,i/1.432,(columns-i)/2.171,j/1.787,(rows-j)/1.918)
        thick=-.086+(1.-(1.-d)**2)*(1.723*w+.189*cos(7.441*t+8*a))
        return point(u,v,radius+thick)
    last=None
    for i in range(columns+1):
        row=ice.verts(sample(i,j) for j in range(rows+1))
        if last:
            start=len(ice.polys)
            for j in range(rows):
                ring=[last[j],row[j],row[j+1],last[j+1]]
                ice.face(ring if sign>0 else ring[::-1],snow[6])
            ice.polished.extend(range(start,len(ice.polys)))
        last=row


def housing():
    for s in (-1,1):
        edge=lambda i:s*(half+(pi*.5-.009-half)*i/9.)
        for j in range(9):
            u,v=sorted((edge(j),edge(j+1)))
            skin(roof,u,v,0,pi,radius-1.262,radius,blue[3 if not j%3 else 4],26)
        drift(s)
        roof.bore((s*(radius-1.55),0,0),(s*radius,0,0),1.33,blue[3],12)
        for j in range(9):
            u=edge(j)
            r=.728 if j==0 else .283
            roof.bend([point(u,pi*i/28,radius+.048) for i in range(29)],
                      r,brass[4] if j in (0,5) else m.zinc[4],7)
        for i in range(15):
            v=(i+.5)*pi/15
            p=point(edge(0),v,radius+.549)
            roof.bore(p,p+p.normalized()*.49,.373,brass[6],6)
        for a in (.263,1.55,2.849):
            roof.bend([point(edge(i/2),a,radius+.122) for i in range(19)],
                      .277,blue[2],6)
    # The northern shutter rolls over the crown, leaving a genuine dark slit.
    for i in range(7):
        v=1.416+(pi-1.416)*i/7
        skin(roof,-half,half,v,v+.241,radius-.615,radius+.493,tin[3+i%2],3,8)
        roof.bend([point(half*(k/5.-1),v,radius+.681) for k in range(11)],.371,tin[5],7)
        if i<5:
            skin(ice,-half,half,v,v+.237,radius+.377,radius+1.43,snow[5],3,8)


def telescope():
    b=roof
    v=Vector((0,-.982,.189)).normalized()
    center=Vector((0,0,4.218))
    up=Vector((0,v.z,-v.y))
    b.lathe((0,0,-7.691),[(0,8.463,tin[1]),(1.472,8.227,tin[4]),
            (2.107,5.02,brass[3]),(6.814,4.991,tin[3])],18)
    for s in (-1,1):
        b.bore((s*4.484,-1.,-5.124),(s*5.842,-1.422,5.536),1.473,c.juniper[4],8)
        wheel(b,(s*6.241,0,4.181),4.26,12,axle=s*X,ink=brass)
    profile=[(-16,2.616,tin[2]),(-14,3.165,tin[4]),(-9,3.169,brass[3]),(-8.691,3.732,brass[6]),
             (-7.342,3.932,brass[4]),(-6.905,4.057,tin[1]),(14.531,4.642,m.sage[3]),
             (15.172,5.236,brass[3]),(16.753,5.23,brass[5]),(17.156,4.719,brass[2]),
             (32.17,5.271,m.sage[4]),(32.37,5.806,brass[5]),(33.727,5.862,brass[4]),
             (34.017,5.447,tin[1]),(41.311,5.592,m.sage[4]),(41.796,6.121,brass[4]),
             (42.376,6.131,brass[5]),(42.79,6.526,tin[1]),(46.026,6.792,tin[3]),
             (46.177,6.801,brass[5]),(46.591,6.561,brass[4]),(46.593,5.74,brass[3]),
             (46.067,5.44,tin[1]),(45.556,5.277,m.pane[1]),(45.837,4.865,m.pane[4]),
             (46.008,3.177,m.pane[3]),(46.077,.246,m.pane[2])]
    b.lathe(center,profile,32,v)
    for sign in (-1,1):
        p=center+X*(sign*3.772)+up*2.845
        b.bore(p+v*20,p+v*41,.422,brass[4],7)
    # Glints on the emerald objective and a smaller parallel finder.
    for side,height,r in ((-2.723,2.421,1.013),(-1.596,3.427,.434),(3.115,-1.747,.571)):
        p=center+v*46.153+up*height+X*side
        b.bore(p,p+v*.121,r,m.sea if r<.9 else c.cream,12)
    for d in (19.,28.):
        b.bore(center+up*4.384+v*d,center+up*7.224+v*d,.633,brass[3],7)
    b.lathe(center+up*7.166,[(16.,1.213,tin[3]),(28.,1.317,brass[4]),
                              (30.6,1.72,tin[2]),(30.73,1.473,m.pane[5])],12,v)


def drum():
    b=roof
    b.lathe((0,0,0),[(-15.274,35.183,tin[1]),(-14.236,35.292,m.zinc[5]),
                     (-13.763,34.025,m.lime[3]),(-5.736,34.019,m.lime[4]),
                     (-5.124,34.672,m.zinc[5]),(-4.584,34.666,m.sage[4]),
                     (-4.453,33.817,tin[1]),(-2.447,33.869,tin[2]),
                     (-2.314,34.162,brass[4]),(-1.779,34.144,brass[4]),
                     (-1.553,32.577,tin[1]),(.012,32.796,blue[2])],48)
    for i in range(24):
        a=i*tau/24
        rotate(b,a,origin)
        if i%6==0:
            b.front((0,-34.05,-9.589),(7.536,1.135,7.513),1.351,tin[3],3)
            label="SENW"[i//6]
            casting(b,label,lambda x,z:Vector((x*1.174,-34.979,-9.546+z*1.17)),brass[6],.388)
        else:
            b.front((0,-33.92,-9.559),(7.741,1.01,5.173),.464,tin[3],2)
            b.front((0,-34.392,-9.552),(6.818,.377,4.275),.217,
                    m.sea if i%4==2 else m.pane[3+i%2],2)
            b.box(0,-34.643,-9.548,.418,.346,4.529,m.sage[2])
    rotate(b,0,origin)
    for i in range(64):
        a=(i+.5)*tau/64
        v=ray(a)
        b.bore(v*33.826-Z*3.986,v*33.826-Z*(2.57 if i%4==0 else 3.286),.226,brass[5],5)
    ice.lathe((0,0,0),[(-5.296,34.629,snow[4]),(-4.731,34.829,snow[5]),
                (-4.363,34.344,snow[6]),(-4.327,33.921,snow[6])],48)


rotate(roof,yaw,origin)
rotate(ice,yaw,origin)
housing()
telescope()
roof.finish()
ice.finish()
# The cardinal markers and their drum stay fixed as the instrument slews.
roof=Joinery("Azimuth",c)
ice=Joinery("AzimuthSnow",c)
rotate(roof,0,origin)
rotate(ice,0,origin)
drum()
roof.finish()
ice.finish()
export(MODELS/"northstar_furnishings"/"meridian.glb")
exhibit(scene,source,studio,c,"meridian",camera=(184.,-31.,104.),focus=(62.,49.,57.),
        width=1194,height=838,water=(35.132,m.sage[3]),lens=50)
