"""Marine fittings, timber and rigging in street pixels on the Duluth waterfront."""
from math import atan2, cos, pi, sin, tau

from mathutils import Vector

from northstar_art import bead, ray
from northstar_farmstead import brace
from northstar_housewares import Joinery, X, Y, Z
from northstar_navigation import rotate
from northstar_shipyard import cable


def flagstaff(m, x, y, base, length, colors, size=1.):
    """Signal halyard with an articulated sewn pennant. The west edge is fixed."""
    b, iron, g = m.b, m.jet, m.gold
    top = base+length
    p = Vector((x,y,top))
    b.lathe((x,y,base),[(0.,2.431,iron[1]),(1.928,2.173,iron[4]),
        (4.223,1.114,m.milk[4]),(length-.272,.462,m.milk[6]),
        (length,.915,g[4]),(length+.734,.717,g[5])],10)
    for h in (12.848,16.697):
        b.bore(p-X*7.211-Z*h*size,p+X*7.211-Z*h*size,.368,iron[4],7)
    for s in (-1,1):
        b.bore(p-X*6.821*s-Z*12.848*size,p-Z*9.346*size,.198,iron[4],5)
        cable(b,p+X*6.161*s-Z*12.848*size, (x+6.51*s,y,base+.183),.336,.134,iron[1],n=6)
    cloth = Joinery("HarborFlag",m.c)
    def at(t,u):
        fly = 20.618*t
        crease = t*.721*sin(11.87*t+.477*u)
        return p+Vector((.336+size*fly, size*(2.2*sin(8.7*t)+u*t*.55+1.21*t),
                         -size*(1.383+9.872*u+1.238*t+crease)))
    for side in (0.,1.):
        for j in range(24):
            def tail(t):
                return .5+(side-.5)*max(0.,(t-.741)/.259)
            u,v = j/24,(j+1)/24
            panel=[at(u,side),at(v,side),at(v,tail(v)),at(u,tail(u))]
            if j==23:
                panel.pop(2)
            shade = colors[0 if j<6 else 2 if j>15 else 1]
            for sign in (-1,1):
                cloth.panel(panel[::sign],shade)
    # The star on both sides follows the cloth's own coordinates.
    for j in range(8):
        def arm(i):
            a = i*tau/8.
            k = 1. if i%2==0 else .321
            return at(.455+.154*k*cos(a),.5+.407*k*sin(a))
        for s in (-1,1):
            cloth.panel([v+Y*(s*.494*size) for v in (at(.455,.5),arm(j),arm(j+1))][::s],m.cream)
    cloth.finish()


def helm(m,center,r):
    b, g, timber = m.b, m.gold, m.sand
    p = Vector(center)
    for i in range(8):
        arm = X*cos(i*pi/4)+Z*sin(i*pi/4)
        b.lathe(p,[(z*r,d*r,ink) for z,d,ink in (
            (.084,.087,timber[1]),(.184,.081,g[3]),(.249,.048,timber[2]),
            (.529,.045,timber[3]),(.572,.058,g[4]),(.711,.051,timber[2]),
            (.881,.046,timber[1]),(.916,.065,timber[3]),(.969,.064,timber[4]),
            (1.,.022,g[4]))],n=8,axis=arm)
    b.hoop(p,.647*r,.071*r,timber[2],Y,n=32)
    b.hoop(p-Y*(.053*r),.663*r,.029*r,g[4],Y,n=32)
    b.lathe(p,[(-.081*r,.181*r,g[2]),(.073*r,.167*r,g[4]),
               (.131*r,.127*r,g[5]),(.174*r,.093*r,m.jet[1])],16,-Y)
    b.bore(p-Y*.171*r,p-Y*.198*r,.059*r,g[5],10)


def rope_drum(m,p,r,layers=5,trim=None):
    """Two cheeks carrying coils of sisal on a single wooden spindle."""
    b, wood = m.b, trim or m.sand
    p=Vector(p)
    span = r*1.187
    b.bore(p,p+Z*span,.392*r,wood[2],12)
    for h in (r*.087,span-r*.087):
        b.bore(p+Z*(h-r*.087),p+Z*(h+r*.087),r,wood[3],16)
    b.bore(p+Z*span,p+Z*(span+.173),.181*r,m.jet[2],10)
    for i in range(layers):
        z = .184*r+span*.699*(i+.5)/layers
        b.hoop(p+Z*z,.74*r,span*.363/layers,m.milk[2+i%2],n=16,sides=5)
    b.bend([p+Y*r*-.76+Z*(span*.414),p+Vector((.73,-1.,.35))*r,
            p+Vector((1.17,-1.,.079))*r,p+Vector((1.36,-.485,.08))*r],.072*r,
            m.milk[3],6)


def industrial_sash(m,x,y,z,w,h,*,posts=3,rows=2,lit=False,frame=None):
    """One welded frame, with cold clerestory glass above the workshop lights."""
    b, frame = m.b, frame or m.jet
    b.box(x,y,z+h*.5,w+1.031,1.517,h+1.522,frame[1])
    for i in range(posts):
        a = x-w*.5+(i+.5)*w/posts
        for j in range(rows):
            paint = m.pane[2+(i+j)%3]
            if lit and j!=rows-1:
                paint = m.cream if (i+j)%3 else m.warm
            b.box(a,y-.864,z+(j+.5)*h/rows,w/posts-.383,.446,h/rows-.534,paint)
    for v in (z,z+h):
        b.box(x,y-.51,v,w+1.67,2.163,1.16,frame[4])
    for a in (x-w*.5,x+w*.5):
        b.box(a,y-.862,z+h*.5,.587,.94,h+.282,frame[4])


def barrel_roof(m, rect, z, rise, color, ribs=10, glass=False):
    """Radial strakes over a clear-span shop. The sill stays under the spring line."""
    b,cap = m.b,m.cap
    l,f,r,a = rect
    def ring(t,y,d=0.):
        angle = pi*(1.-t/16.)
        return Vector(((l+r)*.5+((r-l)*.5+d)*cos(angle),y,z+(rise+d)*sin(angle)))
    b.relief([(ring(i,f,-.74).x,ring(i,f,-.74).z) for i in range(17)],a-.74,a-f-1.481,color[2])
    for i in range(16):
        path = [ring(i,f),ring(i+1,f),ring(i+1,a),ring(i,a)]
        v = ((path[1]-path[0]).cross(Y)).normalized()
        b.prism(path,v*.517,m.pane[3+i%2] if glass and 4<=i<12 else color[3+i%2])
        if 2<=i<14:
            cap.prism([h+Z*.751 for h in path],Z*1.241,m.snow[6])
        if i%2==0:
            b.bore(ring(i,f,.437),ring(i,a,.437),.356,color[5],6)
    for j in range(ribs+1):
        y = f+(a-f)*j/ribs
        b.bend([ring(i,y,.534) for i in range(17)],
               .915 if j in (0,ribs) else .512,m.lime[5] if j==0 else color[5],7)


def kettle(m,x,y):
    """Brass kettle on a coal stove. The spout discharges at (x,y-8.372,16.747)."""
    b,iron,wood=m.b,m.jet,m.c.ash
    b.lathe((x,y,.022),[(0.,5.611,iron[1]),(.931,5.812,iron[3]),
            (1.339,5.417,iron[5]),(7.566,4.482,iron[3]),(8.327,4.874,iron[2]),
            (8.833,5.337,iron[4]),(9.211,4.929,m.gold[3]),(10.387,5.736,m.gold[4]),
            (12.412,5.72,m.gold[3]),(13.318,4.642,m.gold[4]),(14.667,3.774,m.gold[3]),
            (15.012,3.126,m.gold[4]),(15.371,2.828,iron[2]),(15.691,3.141,m.gold[4]),
            (16.373,1.021,m.gold[5]),(17.147,1.14,iron[2])],22)
    b.arch(x,y+.351,12.841,6.932,.734,.946,iron[2],count=19)
    b.arch(x,y+.713,12.841,7.227,1.266,1.523,wood[3],.321*pi,.679*pi,count=13)
    for k in (-1,1):
        b.bore((x+k*4.221,y,12.412),(x+k*6.832,y,12.412),.674,m.gold[4],9)
    b.bend([(x,y-4.337,10.591),(x+.183,y-6.429,11.317),
            (x-.144,y-7.146,14.111),(x,y-8.372,15.836)],1.117,m.gold[4],10)
    b.bore((x,y-8.372,15.623),(x,y-8.372,16.716),1.641,m.gold[5],12)
    b.bore((x,y-8.372,16.691),(x,y-8.372,16.747),1.316,iron[1],12)
    for i in range(5):
        p=Vector((x,y,3.419))
        d=Vector((sin((i-2)*.294),-cos((i-2)*.294),0.))
        b.bore(p+d*5.327,p+d*5.327+Z*1.914,.337,m.c.berry,7)
