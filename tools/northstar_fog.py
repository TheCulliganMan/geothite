"""Field optics and the shared sun-and-fog marker on the hill report circuit."""

from math import cos, pi, sin

from mathutils import Vector

from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate


def report(m,x,y,z,weather=False):
    """An enamel morning sun over two banks of mist, on the reporting desk's facade."""
    b,brass,steel=m.b,m.gold,m.jet
    p=Vector((x,y,z))
    b.lathe(p,[(0.,6.832,steel[1]),(.757,6.837,steel[4]),(1.011,6.593,brass[3]),
            (1.259,6.491,brass[5]),(1.372,5.873,brass[4]),(1.501,5.654,m.glaze[1])],28,-Y)
    for i in range(7):
        a=i*pi/6
        v=X*cos(a)+Z*sin(a)
        q=p-Y*1.727+Z*.424
        b.bore(q+v*3.397,q+v*4.388,.193,brass[5],6)
    b.arch(x,y-1.437,z+.157,2.991,2.961,.513,m.warm if weather else brass[5],count=14)
    for j in range(2):
        b.bend([p+Vector((k*(.802-.081*j),-1.783,.267*sin(k*1.141)-j*1.536-.711))
                for k in range(-5,6)],.397,m.cream if j==0 else m.glaze[6],7)
    for k in (-1,1):
        b.bore(p+X*(6.158*k)-Y*1.107,p+X*(6.158*k)-Y*1.581,.231,steel[2],6)


def spyglass(m,p,angle,size=1.):
    """Coin-operated twin objectives, mounted on a single bronze yoke."""
    b,g,steel=m.b,m.gold,m.jet
    start=len(b.points)
    rotate(b,angle,p)
    b.lathe((0.,0.,0.),[(0.,2.531,steel[2]),(.617,2.517,steel[4]),(.878,1.683,g[3]),
            (1.617,.936,steel[2]),(6.24,.797,steel[4]),(6.452,.977,g[4]),
            (6.812,.983,g[4]),(7.348,.746,steel[3])],10)
    b.bore((-3.826,0.,10.334),(3.826,0.,10.334),.763,g[4],8)
    direction=Vector((0.,-1.,-.117)).normalized()
    for s in (-1,1):
        b.bend([(0.,0.,7.17),(s*3.191,0.,7.824),(s*3.497,0.,10.341)],.512,g[4],7)
        q=Vector((s*1.583,0.,10.31))
        b.lathe(q,[(-3.631,.937,steel[1]),(-2.872,.938,steel[3]),(-2.537,.681,g[4]),
                (-1.331,1.119,g[5]),(-1.207,1.113,m.glaze[1]),(2.721,1.499,m.glaze[3]),
                (3.11,1.618,g[5]),(3.923,1.621,steel[2]),(4.113,1.379,g[4]),
                (4.116,1.157,steel[1]),(4.013,.961,m.pane[5]),(4.091,.428,m.pane[3])],12,direction)
        lens=q+direction*4.128+Z*.436-X*.337
        b.bore(lens,lens+direction*.073,.301,m.cream,8)
    rotate(b)
    for q in b.points[start:]:
        q[:]=Vector(p)+(q-Vector(p))*size


def field_chart(m,x,y,z,w,*,ink=None):
    """A folded lake chart. The compass rose points uphill."""
    b=m.b
    ink=ink or m.sage
    h=w*.749
    b.front((x,y,z),(w+1.219,1.283,h+1.541),.543,m.sand[2])
    b.box(x,y-.737,z,w,.349,h,m.milk[5])
    coast=[(-.457,-.44),(-.259,-.082),(-.042,-.13),(.012,.069),
           (.114,.187),(.318,.246),(.446,.445),(.452,-.434)]
    b.relief([(x+u*w,z+v*h) for u,v in coast],y-.883,.234,ink[4])
    for j in (1,2,3,4):
        b.box(x+w*(.2*j-.5),y-1.146,z,.096,.081,h,m.lime[3])
    star(b,(x-.241*w,y-1.286,z+.221*h),w*.161,m.gold)
    for s in (-1,1):
        b.box(x,y-.648,z+s*h*.5,w+1.621,.781,1.018,m.sand[3])
