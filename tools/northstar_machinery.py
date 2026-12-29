"""Cast iron, gauges and pressurized lines shared by Northstar's workshops."""
from math import atan2, cos, pi, sin, tau

from mathutils import Vector
from northstar_art import Botanical, paint, ramp, stalk
from northstar_karst import X, Y, Z
from northstar_cavern import CavernPaint


class WorksPaint(CavernPaint):
    def __init__(self):
        super().__init__()
        self.blue = ramp("Blue enamel","0b1920 112c37 1d4250 245461 427788 779ca2 9aced3",.27,.27)
        self.green = ramp("Sea green","10232b 123b3d 156157 258578 3aa18b 6ac6a4 a2e0bd",.32,.24)
        self.copper = ramp("Copper","42202b 5c2b25 96482c b9663a d8884f f4aa6f ffc194",.28,.46)
        self.red = ramp("Safety red","3a1221 6c1b22 982229 c73127 ea4829 ff693f ff965d",.31,.2)
        self.amber = ramp("Safety amber","753623 b45a29 e7921c ffb735 ffcd5a ffe980",.31,.29)
        self.paper = ramp("Ivory","776553 b5a67d e3d9ae ffeeca",.41,.12)
        self.rope = ramp("Cable","1c1423 251f27 41323a 553b34 745143 92755d",.43,.24)
        self.red_light = paint("Brake light","ff3c22",.24,.14,2.1)
        self.green_light = paint("Clear signal","7bfbcf",.23,.12,2.3)
        self.green_core = paint("Cold core","befff4",.26,.06,1.3)
        self.blue_light = paint("Arc glow","9fddff",.19,.12,1.9)


class Machine(Botanical):
    def __init__(self,name,c):
        super().__init__(name)
        self.c = c

    def bolt(self,p,r=.049,normal=-Y):
        u = Vector(p)
        a = self.c.steel
        self.bore(u-normal*r*.42,u+normal*r*.31,r*1.28,a[1],8)
        self.bore(u+normal*r*.27,u+normal*r*.68,r,a[5],6,r*.877)

    def panel_bolts(self,x,y,z,w,h,r=.049):
        for dx in (-w*.5,w*.5):
            for dz in (-h*.5,h*.5):
                self.bolt((x+dx,y,z+dz),r)

    def seam(self,p,q,r,ink):
        d = Vector(q)-Vector(p)
        a = Vector(p)
        self.bore(a,a+d,r,ink,12)
        for t in (.071,.929):
            b = a+d*t
            step = d.normalized()*r
            self.bore(b-step*.322,b+step*.322,r*1.22,self.c.steel[1],12)
            self.bore(b-step*.22,b+step*.22,r*1.228,self.c.steel[4],12)

    def tube(self,pts,r,ink):
        points = [Vector(p) for p in pts]
        stalk(self,points,[r]*len(points),ink,8)

    def gauge(self,p,r,angle=.84):
        c = self.c
        q = Vector(p)
        for d,t,size,ink in [(-.36,.13,1.05,c.steel[1]),(.08,.29,1.,c.gold[4]),
                (.28,.31,.897,c.steel[0]),(.30,.33,.829,c.paper[3])]:
            self.bore(q-Y*(d*r),q-Y*(r*t),r*size,ink,20)
        def radial(a):
            return X*cos(a)+Z*sin(a)
        pivot = q-Y*(r*.351)
        for i in range(13):
            d = radial(-.5+i*.348)
            self.bore(pivot+d*r*(.52 if i%3==0 else .633),pivot+d*r*.763,
                      .036*r,c.red[3] if i<3 else c.blue[1],4)
        d = radial(angle)
        self.bore(pivot-Y*(.056*r)-d*r*.21,pivot-Y*(.056*r)+d*r*.73,r*.074,c.red[3],5,.031*r)
        self.bore(pivot,pivot-Y*r*.15,.156*r,c.steel[1],8)

    def wheel(self,p,axis,r,ink):
        q = Vector(p)
        d = Vector(axis).normalized()
        u = d.orthogonal().normalized()
        v = d.cross(u)
        def radial(a):
            return u*cos(a)+v*sin(a)
        rings = []
        for i in range(28):
            s = radial(i*tau/28)
            rings.append(self.verts(q+s*r+(s*cos(j*tau/8)+d*sin(j*tau/8))*r*.107
                                    for j in range(8)))
            if i%7==0:
                self.bore(q,q+s*r*.984,r*.077,ink,6)
        for i in range(28):
            self.connect(rings[i],rings[i-1],ink)
        self.bore(q-d*r*.185,q+d*r*.23,r*.246,ink,8)
        self.bolt(q+d*r*.23,r*.126,d)

    def cable(self,p,q,sag,r,ink):
        # A catenary approximated by a succession of shallow tangents.
        self.tube([Vector(p).lerp(Vector(q),i/12)-Z*(sag*4*(i/12)*(1.-i/12))
                   for i in range(13)],r,ink)

    def stripe(self,p,w,h,n,ink=None):
        # The slanted stripes stop within the two edge caps.
        x,y,z = p
        self.box(x,y,z,w,.063,h,self.c.steel[0])
        run = w/n
        for i in range(n):
            start = x-w*.5+run*i
            self.prism([(start+run*t,y-.032,z+h*u)
                        for t,u in ((.013,-.5),(.532,-.5),(.969,.5),(.448,.5))],
                       (0,-.009,0),ink or self.c.amber[4])
