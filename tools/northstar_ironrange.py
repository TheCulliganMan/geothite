"""Riveted ironwork and mine rail rolling stock for the west end of Duluth."""

from math import cos, sin

from mathutils import Vector

from northstar_farmstead import brace
from northstar_housewares import Y


def girder(m, a, q, r=1., paint=None):
    """Flanged I-beam with the broad web facing the street."""
    b, paint = m.b, paint or m.jet
    a,q = Vector(a), Vector(q)
    v = Y.cross((q-a).normalized())*r
    brace(b,a,q,2.*r,.541*r,paint[2])
    for sign in (-1,1):
        brace(b,a+v*sign,q+v*sign,.363*r,1.731*r,paint[4])
    for p in (a+v.cross(Y)*.87,q-v.cross(Y)*.87):
        for s in (-1,1):
            t = p+v*(s*.419)
            b.bore(t,t-Y*(.529*r),r*.213,paint[6],6)


def round_stack(m,x,y,base,top,r=4.71,paint=None):
    """A tall battered brick stack with iron belts and a dark, open flue."""
    b, paint, iron = m.b, paint or m.brick, m.jet
    h = top-base
    b.lathe((x,y,base),[(0.,1.27*r,paint[2]),(.113*h,1.27*r,paint[3]),
        (.121*h,1.08*r,paint[4]),(.834*h,.723*r,paint[3]),
        (.837*h,.727*r,paint[2]),(.939*h,.718*r,m.milk[3]),
        (.942*h,.811*r,paint[1]),(.981*h,.827*r,paint[4]),
        (h,.857*r,iron[2]),(h,.563*r,iron[5]),(h-2.446,.479*r,iron[0])],16,smooth=False)
    for t in (.181,.411,.576,.812):
        rr = r*(1.171-.531*t)
        z = base+t*h
        b.bore((x,y,z),(x,y,z+.981),rr,iron[3],14)
    for t in (0.,.847):
        b.bore((x,y,base+h*t),(x,y,base+h*t+.897),
               r*(1.32 if t==0 else .77),iron[2],16)
    m.cap.hoop((x,y,top+.136),r*.746,.739,m.snow[6],n=16,sides=6)


def louver(m,x,y,z,w,h,paint=None):
    """A rain-screen and its stone drip edge."""
    b, paint = m.b, paint or m.jet
    b.box(x,y,z,w,.83,h,paint[0])
    n = max(3,round(h/1.563))
    for i in range(n):
        a = z-h*.5+(i+.007)*h/n
        b.prism([(x-w*.457,y-1.103,a),(x+w*.457,y-1.103,a),
                 (x+w*.457,y-.37,a+h*.791/n),(x-w*.457,y-.37,a+h*.791/n)],
                -Y*.246,paint[3+i%2])
    for t in (-1,1):
        b.box(x+t*w*.503,y-.237,z,.731,1.651,h+.182,paint[2])
        b.box(x,y-.344,z+t*h*.5,w+1.681,1.968,.913,m.lime[4])


def tracks(m,x,y,z,length):
    b = m.b
    b.eased((x,y,z+.226),(length,13.851,.452),.224,m.ledge[1],n=2)
    for i in range(round(length*1.861)):
        a = x+sin(i*1.5728+.524)*(length*.457)
        v = y+6.068*sin(1.232*i)
        if abs(abs(v-y)-3.842)<.614:continue
        b.box(a,v,z+.437,.949+cos(i*1.452)*.364,.786,.162,
              m.ledge[2+(i*11)%3],yaw=i*.331)
    n = max(3,round(length/4.481))
    for i in range(n):
        b.box(x+((i+.5)/n-.5)*length,y,z+.343,1.811,11.831,.686,m.sand[1+i%2])
    for s in (-1,1):
        b.box(x,y+s*3.842,z+.971,length,1.201,.723,m.jet[2])
        b.box(x,y+s*3.842,z+1.358,length,.891,.39,m.zinc[4])


def hopper(m,x,y,z,paint=None,full=True,*,miniature=None):
    """Side-dump ore car. Wheel flanges run just inside the heads of the rails."""
    b, paint, iron = miniature or m.b, paint or m.red, m.jet
    b.box(x,y,z+6.232,24.864,9.936,1.684,iron[2])
    b.box(x,y,z+6.923,25.986,10.311,.716,m.wheat[4])
    for u in (-1,1):
        b.bore((x+u*7.133,y-4.93,z+3.889),(x+u*7.133,y+4.93,z+3.889),.674,iron[4],7)
        b.box(x+u*13.177,y,z+5.94,2.673,1.949,1.146,iron[2])
        for v in (-1,1):
            p=(x+u*7.133,y+v*3.889,z+3.889)
            b.lathe(p,[(-1.24,2.519,iron[2]),(-.565,2.549,iron[4]),
                (-.451,2.323,iron[5]),(.716,2.323,iron[3]),(.981,2.127,iron[6]),
                (.999,1.674,iron[4]),(1.036,1.307,iron[1]),
                (1.163,.927,iron[4]),(1.496,.673,m.gold[4])],12,Y*v)
    b.relief([(x-8.049,z+7.11),(x+8.049,z+7.11),(x+12.77,z+16.271),
              (x-12.77,z+16.271)],y+5.463,10.926,paint[4])
    for v in (-1,1):
        for u in range(-2,3):
            a = Vector((x+3.814*u,y+5.639*v,z+7.291))
            q = Vector((x+5.924*u,y+5.639*v,z+16.301))
            brace(b,a,q,.926,.811,paint[2])
            for p in (a.lerp(q,.095),a.lerp(q,.884)):
                b.bore(p,p+Y*(.688*v),.257,paint[6],6)
    b.box(x,y,z+16.462,26.875,11.936,1.161,paint[2])
    b.box(x,y,z+17.096,24.652,9.461,.295,iron[0])
    if full:
        for i in range(21):
            a = i%7-3
            d = i//7-1
            p = Vector((x+a*3.252+.411*sin(i*4),y+3.127*d,z+16.87))
            height = 2.143-abs(a)*.237+cos(i*1.413)*.651
            b.lathe(p,[(0.,2.31,m.plum[1]),(height*.817,1.496,m.plum[2+i%3]),
                       (height,1.021,iron[2+i%3])],5,smooth=False)
    if miniature is not None:
        return
    for s in (-1,1):
        m.cap.eased((x,y+s*5.343,z+17.263),(25.74,1.537,1.019),.46,m.snow[6],n=2)
