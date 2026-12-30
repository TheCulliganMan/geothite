"""The press on Summit and the move tutor across the lane."""

from math import cos, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import bead, ray
from northstar_districts import lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_housewares import X, Y, Z
from northstar_navigation import panes


def north_lights(m, rect, z):
    """The type cases are lit by two long banks of clerestory panes."""
    b, cap = m.b, m.cap
    x, y, u, v = rect
    d = (v-y)*.5
    w = u-x
    for row in range(2):
        start = y+row*d
        rear = start+d
        for side in (x,u-1.285):
            b.prism([(side,start,z-.421),(side,start,z+8.427),
                     (side,rear,z+.122)],X*1.285,m.brick[3])
        b.box(x+w*.5,start+.417,z+3.794,w-.688,1.42,8.417,m.jet[2])
        for j in range(8):
            px = x+1.83+(j+.5)*(w-3.66)/8
            b.box(px,start-.371,z+4.327,(w-3.66)/8-.654,.421,5.223,
                  m.pane[4+(j+row)%2] if j%5 != 2 else m.warm)
            b.box(px,start-.633,z+4.412,6.427,.241,.384,m.jet[4])
        for side in (x+.793,u-.793):
            b.eased((side,start+.216,z+3.67),(1.714,1.47,8.982),.237,m.lime[4],n=1)
        for mesh, offset, ink in ((b,0.,m.sage[2+row]),(cap,.971,m.snow[6-row])):
            hi, lo = z+8.413+offset, z+.328+offset
            mesh.prism([(x-1.26,start-.831,hi),(u+1.26,start-.831,hi),
                        (u+1.26,rear,lo),(x-1.26,rear,lo)],Z*.974,ink)
            mesh.bore((x-1.28,start-.589,hi+.283),(u+1.28,start-.589,hi+.283),
                      .604,m.sage[5] if not offset else m.snow[7],8)
        for j in range(10):
            px = x-.967+j*(w+1.934)/9
            b.bore((px,start-.831,z+9.38),(px,rear,z+1.283),.315,m.sage[4],6)


def platen(m):
    """A cast iron hand press, paper feed and large spoked flywheel."""
    b, cap = m.b, m.cap
    x = 47.37
    b.eased((x,8.733,1.031),(20.931,10.736,2.062),.733,m.ledge[3])
    for s in (-1,1):
        a = x+s*7.642
        b.relief([(a-2.33,1.78),(a+2.331,1.78),(a+.841,9.27),
                  (a+.864,20.63),(a-1.023,20.63),(a-1.023,10.)],12.824,5.417,m.jet[2])
        b.box(a,9.916,3.412,4.347,5.831,1.137,m.jet[4])
    b.eased((x,9.613,7.62),(18.781,6.681,1.564),.365,m.jet[3])
    for j in range(2):
        q = Vector((x,8.722,10.717+3.042*j))
        b.lathe(q,[(-10.716,.813,m.gold[2]),(-7.267,.827,m.gold[4]),
                   (-7.143,1.584,m.jet[3]),(7.147,1.584,m.jet[1+j]),
                   (7.222,.818,m.gold[3]),(10.741,.821,m.gold[5])],n=12,axis=X)
    b.front((x,9.811,19.815),(19.31,5.518,3.662),1.13,m.jet[2],2)
    b.box(x,6.681,19.873,12.477,.873,2.371,m.gold[4])
    hub = Vector((x,5.033,17.57))
    b.hoop(hub,7.388,.869,m.red[3],axis=Y,n=32,sides=8)
    b.hoop(hub-Y*.64,7.451,.249,m.gold[4],axis=Y,n=32,sides=5)
    b.bore(hub+Y*4,hub-Y*1.48,1.824,m.jet[4],12)
    b.knob(hub-Y*1.272,1.173)
    for i in range(6):
        a = tau*(i+.24)/6
        rim = hub+Vector((cos(a),0.,sin(a)))*7.312
        b.bore(hub,rim,.669,m.red[4],8,.344)
        if i == 0:
            b.bore(rim,rim-Y*2.581,.708,m.gold[4],10)
    cap.bend([hub+Vector((cos(a*.122),0.,sin(a*.122)))*8.273
              for a in range(8,18)],.573,m.snow[6],6)


def school_map(m):
    """The reader's new print carries the bridge held by two pebbles."""
    b = m.b
    x = 46.87
    # Tilt the print towards the sidewalk so the river shows at player height.
    def paper(u,v,h=0.):
        return Vector((x+u,1.183+.713*v-.701*h,3.281+.701*v+.713*h))
    corners = [(-11.,0.),(11.,0.),(11.,11.47),(-11.,11.47)]
    b.prism([paper(u,v,-.861) for u,v in corners],paper(0.,0.,.819)-paper(0.,0.),m.sand[2])
    b.panel([paper(u*.94,.362+v*.95) for u,v in corners],m.milk[6])
    for offset in (-.513,.241):
        b.bend([paper(u,v+offset,.163) for u,v in
               [(-10.,8.),(-6.,6.),(-3.,6.766),(1.,5.),(5.,5.37),(10.,3.)]],.504,m.pane[5],6)
    for i in (-1,1):
        b.bore(paper(i*1.23,2.,.671),paper(i*1.23,8.,.664),.286,m.sand[1],6)
        bead(b,paper(-6.872+i*.813,2.566,.202),Z*1.269,1.369,(m.ledge[2+i],m.ledge[3+i]),7)
    for i in range(6):
        b.bore(paper(-1.647,2.143+i*1.085,.724),paper(1.647,2.143+i*1.085,.724),
               .423,m.sand[4+i%2],6)
    for u,v in ((-7.,9.),(5.,8.127),(7.711,7.83)):
        b.bore(paper(u-1.,v,.143),paper(u+1.,v,.143),.615,m.plum[4],6)


def press():
    m = Lot("imprint", "Summit Press", 64, 64, door=24, town="St. Paul")
    b, cap = m.b, m.cap
    lot = (3.253,13.763,60.439,60.572)
    m.shell(lot,32.,m.brick,trim=m.lime,step=5.728,row=2.373)
    m.returns(lot,[9.562],m.lime,spacing=13.,w=8.717,h=14.73,arch=True)
    m.cornice(lot,31.43,m.lime,step=4.622)
    outline(b,cap,lot,26.763,.834,m.lime[4],over=.692)
    north_lights(m,lot,32.732)
    m.door_at(13.633,paint=m.sage,trim=m.lime)
    panes(b,9.224,13.57,9.271,6.214,12.717,m.lime,True,True)
    for x in (40.355,53.546):
        panes(b,x,13.587,8.643,9.548,14.238,m.lime,x>50,False)
    for x in (14.12,33.87):
        lamp(b,m,x,12.628,17.228,m.jet)
    m.shed((12.312,6.773,35.682,13.782),25.216,2.872,m.sage,m.gold,count=6)
    nameboard(b,m,"PRESS",24.,12.14,30.236,1.281,m.jet[1],m.milk[7])
    platen(m)
    school_map(m)
    m.stack(52.8,51.5,33.2,50.5,m.brick,r=3.347)
    m.finish()


def lantern(m):
    """Eight-sided reading room topped by a brass model of two move paths."""
    b, cap = m.b, m.cap
    base = Vector((43.87,29.54,38.431))
    b.lathe(base,[(-5.643,12.437,m.blue[1]),(5.613,12.312,m.blue[3]),
                  (6.527,12.978,m.lime[4]),(7.141,12.977,m.lime[6]),
                  (7.786,11.577,m.jet[1]),(17.481,11.577,m.warm),
                  (18.331,11.976,m.sage[1]),(19.125,13.251,m.gold[4]),
                  (19.882,13.471,m.glaze[2]),(22.143,10.024,m.glaze[4]),
                  (30.411,3.318,m.sage[3]),(32.371,1.97,m.glaze[4]),
                  (33.237,2.282,m.gold[4])],n=8,smooth=False)
    for i in range(8):
        v = ray(i*tau/8)
        u = ray((i+1)*tau/8)
        p = base+v*11.47
        b.bore(p+Z*6.94,p+Z*18.535,1.13,m.sage[2],8,.912)
        mid = (u+v)*5.96
        b.bore(base+mid+Z*7.587,base+mid+Z*17.794,.386,m.sage[3],5)
        a, q, r = [base+v*w+Z*h for w,h in ((13.381,19.761),(10.093,22.21),(1.994,32.256))]
        b.bend([a,q,r],.429,m.glaze[6],6)
        cap.bend([a+Z*.547,q+Z*.535,r+Z*.614],.635,m.snow[6],6)
        cap.prism([a+Z*.244,base+u*13.381+Z*20.005,base+u*10.093+Z*22.454,q+Z*.244],
                  Z*1.21,m.snow[6-i%2])
        for z in (9.51,15.75):
            b.bore(base+v*11.781+Z*z,base+u*11.781+Z*z,.341,m.sage[2],6)
    q = base+Z*42.581
    b.bore(base+Z*32.46,q+Z*9.472,.663,m.gold[4],8)
    b.hoop(q,9.481,.648,m.gold[5],axis=Vector((.24,1.,-.062)),n=32)
    b.hoop(q,8.231,.714,m.gold[4],axis=Vector((-.611,-.18,1.)),n=28)
    bead(b,q-Z*3.448,Z*7.44,3.973,(m.gold[4],m.warm),12)
    bead(b,q+Z*8.537,Z*3.692,1.528,(m.gold[3],m.gold[6]),8)


def lesson(m):
    """An impact disc with three pairs of ripples on the practice stand."""
    b, cap = m.b, m.cap
    p = Vector((46.39,7.541,15.368))
    for s in (-1,1):
        base = Vector((p.x+s*6.114,7.372,0.))
        b.eased(base+Z*.987,(6.413,8.56,1.974),.63,m.ledge[3])
        b.bore(base+Z*1.871,p+X*s*3.644,1.138,m.c.walnut[3],8)
        b.bore(base+Y*2.743+Z*1.87,p+X*s*3.644,.73,m.sand[2],6)
    b.lathe(p,[(-1.62,8.79,m.sage[1]),(.731,8.795,m.sage[3]),
               (1.22,8.416,m.gold[4]),(1.611,7.68,m.lime[6]),
               (1.681,6.37,m.lime[6]),(1.71,6.26,m.red[4]),
               (1.762,4.691,m.red[4]),(1.824,4.631,m.milk[6]),
               (1.882,2.492,m.milk[6]),(2.16,2.427,m.red[4])],n=24,axis=-Y)
    for side in (-1,1):
        for i in range(3):
            start = p+X*(9.912*side)+Z*(1.-i)*3.287
            b.bore(start-X*side*1.981,start+Vector((side*(2.674-i%2),0.,(1.-i)*1.971)),
                   .731,m.gold[5],6,.23)
    cap.bend([p+Vector((cos(a*.131),0.,sin(a*.131)))*8.818
              for a in range(7,18)],.942,m.snow[6],7)


def study():
    m = Lot("orbits", "Summit Move Study", 64, 64, door=24, town="St. Paul")
    b, cap = m.b, m.cap
    lot = (4.326,14.976,59.327,59.712)
    m.shell(lot,36.,siding=m.blue,trim=m.milk,row=2.2)
    m.door_at(14.688,paint=m.red,trim=m.milk,glass=m.warm)
    m.returns(lot,[8.44,22.733],m.milk,spacing=15.,w=8.268,h=9.572)
    for x in (9.67,39.587,51.474):
        panes(b,x,14.573,9.863,6.963,15.874,m.lime,x<30,True)
    for x in (12.546,35.454):
        b.lathe((x,6.182,0.),[(0.,1.716,m.ledge[2]),(5.133,1.717,m.ledge[4]),
                  (6.326,1.914,m.milk[5]),(7.211,1.231,m.sage[4]),
                  (24.41,1.068,m.sage[3]),(25.981,1.933,m.gold[4])],8,smooth=False)
        lamp(b,m,x,13.737,18.731)
    m.shed((10.672,4.012,37.328,15.71),28.647,3.067,m.glaze,m.milk,count=6)
    nameboard(b,m,"STUDY",24.,13.617,32.172,1.097,m.blue[1])
    m.hip((1.771,12.617,61.995,62.124),37.314,12.537,m.sage,trim=m.lime)
    m.stack(13.,44.,38.,56.,m.plum)
    lesson(m)
    lantern(m)
    m.finish()


press()
study()
