"""Working landings for Bemidji, Detroit Lakes and the Grand Rapids ice pier."""

from math import cos, sin, pi
from pathlib import Path
import sys

import bpy

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, begin, export, ramp
from northstar_districts import District
from northstar_housewares import HousePaint, Joinery, X, Y, Z


def post(b, cap, m, x, y, hue, light=False):
    # Wrapped ends, worn iron ferrules and one flush glass insert. No cross
    # rails on these public piers. The outer edge stays open for casting.
    b.lathe((x,y,0), [(-12.7,1.32,m.wood[0]), (-6.7,1.35,m.wood[1]),
             (-2.13,1.38,m.wood[2]),(-1.68,1.46,m.tin[1]),(.34,1.46,m.tin[2]),
             (.73,1.36,m.wood[2]), (2.44,1.38,hue[3]),(3.05,1.48,m.milk[5]),
             (3.58,1.52,hue[4]),(3.976,1.47,m.tin[1]),(4.32,1.34,m.tin[3])],
            n=10,smooth=False)
    if light:
        b.bore((x,y,4.3),(x,y,4.88),1.133,m.warm,10,end_radius=.874)
        b.hoop((x,y,4.54),1.103,.141,m.c.gold[5],n=10,sides=5)
    else:
        cap.bore((x,y,4.21),(x,y,4.861),1.417,m.snow[6],10,end_radius=1.148)


def coil(b, m, x, y):
    for r in (.964,1.412,1.866,2.32):
        b.hoop((x,y,.232),r,.231,m.sand[4 if r<2. else 5],n=14,sides=5)
    b.bend([(x-1.,y+2.,.245),(x-3.817,y+1.981,.253),
            (x-6.07,y+.706,.251),(x-7.5,y+1.136,.25)],.234,m.sand[5],5)


def tie(b, m, x, y):
    b.eased((x,y,.296),(4.512,1.784,.586),.261,m.tin[2],n=2)
    for side in (-1,1):
        b.bore((x+side*.771,y,.49),(x+side*.994,y,1.318),.373,m.tin[4],7)
        b.bore((x,y,1.272),(x+side*2.801,y,1.611),.459,m.tin[3],7,end_radius=.34)


def platform(b, cap, m, left, south, width, depth, count, along=False, mill=False):
    # The top is the gameplay floor. Boards descend into the framing and
    # snow hugs their top, with a worn double track down the center.
    cx=left+width*.5
    cy=south+depth*.5
    b.box(cx,cy,-3.046,width,depth,3.506,m.wood[0])
    length,span=(depth,width) if along else (width,depth)
    pitch=length/count
    for side in (-1,1):
        off=side*(span*.5-1.246)
        w,d=(2.33,length) if along else (length,2.33)
        b.box(cx+(off if along else 0.),cy+(0. if along else off),-4.88,w,d,2.303,m.wood[1])
    for i in range(count):
        mid=(i+.5)*pitch-length*.5
        x=cx+(0. if along else mid)
        y=cy+(mid if along else 0.)
        w,d=(span,pitch-.123) if along else (pitch-.123,span)
        tone=(i*7+i*i*5+count)%4
        b.eased((x,y,-.739),(w,d,1.478),.173,m.wood[(2 if mill else 3)+tone],n=2)
        for side in (-1,1):
            off=side*(span*.5-3.661)
            u=x+(off if along else 0.)
            v=y+(0. if along else off)
            b.bore((u,v,-.18),(u,v,.036),.268,m.tin[2],6,end_radius=.215)
            drift=span*(.164+.016*((i*5+side*13)%5))
            slip=side*(span-drift)*.5
            sw,sd=(drift,d-.041) if along else (w-.041,drift)
            cap.eased((x+(slip if along else 0.),y+(0. if along else slip),.109),
                      (sw,sd,.326),.16,m.snow[5+tone%2],n=2)
        # Slender checks in the grain. Change the grain direction with the
        # lumber at the T joint on the ice landing.
        if i%3!=0:
            slip=.896 if i%2==0 else -1.051
            width_a=3.1+(i*13)%6
            start=((i*2)%7-3)*1.814
            uv=[(slip,start-width_a*.47),(slip+.16,start),
                (slip+.057,start+width_a*.53),(slip-.081,start-.29)]
            pts=[(x+(v if along else u),y+(u if along else v),.016) for u,v in uv]
            b.prism(pts[::-1] if along else pts,Z*.014,m.wood[2])


def long_pier(m, label, width, color):
    b=Joinery(label,m.c)
    cap=Joinery(label+"Snow",m.c)
    half=width*.5
    platform(b,cap,m,-half,-16.,width,32.,int(width/5.6))
    for side in (-1,1):
        for i in range(5):
            x=-half+3.097+(width-6.194)*i/4
            post(b,cap,m,x,side*13.821,color,light=i in (0,4))
            if i<4:
                tie(b,m,x+(width-6.194)/8.,side*14.554)
        # The painted outside rubbing strake follows the actual deck edge.
        b.box(0.,side*15.834,-2.774,width-.121,.314,1.247,color[4])
        for x in (-half+7.,half-7.):
            b.box(x,side*15.89,-2.77,5.163,.206,1.282,m.milk[5])
    coil(b,m,half-10.63,11.89)
    coil(b,m,-half+20.602,-11.79)
    b.finish()
    cap.finish()


def ice_pier(m):
    b=Joinery("Mill",m.c)
    cap=Joinery("MillSnow",m.c)
    platform(b,cap,m,-16.,-24.,32.,64.,13,along=True,mill=True)
    platform(b,cap,m,-32.,-40.,64.,16.,13,mill=True)
    for side in (-1,1):
        for y in (36.9,13.,-10.131):
            post(b,cap,m,side*13.821,y,m.red)
        for y in (-37.801,-26.099):
            post(b,cap,m,side*29.811,y,m.red,light=y<-35.)
        tie(b,m,side*20.612,-37.912)
        b.box(side*15.86,8.,-2.766,.27,63.988,1.148,m.red[4])
    coil(b,m,27.33,-27.979)
    b.finish()
    cap.finish()


def build():
    begin("Northstar | Three public landings")
    m=District(HousePaint())
    m.wood=ramp("Lake cedar","352429 553731 754b35 925c3c aa744d c38b59 d39c6d e8bd8d",.842)
    long_pier(m,"Logging",160.,m.sage)
    long_pier(m,"Sailing",176.,m.blue)
    ice_pier(m)
    export(MODELS / "northstar_furnishings" / "public-piers.glb")
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "public-piers.blend"),compress=True)


if __name__=="__main__":
    build()
