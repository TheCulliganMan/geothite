"""Cast emblems shared by Minnesota's gym entrances."""
from math import cos, sin, tau

from mathutils import Vector

from northstar_farmstead import star
from northstar_housewares import Y, Z


def cup(m, center):
    """Three-quarter turned cup, loop handles and an inset sunburst on the front."""
    b = m.b
    p = Vector(center)
    b.lathe(p,[(-4.433,9.933,m.plum[2]),(-1.771,10.74,m.gold[2]),
               (-.671,10.583,m.gold[4]),(-.292,9.942,m.gold[5]),
               (-.061,9.531,m.plum[1]),(.066,9.129,m.c.walnut[1])],n=36,axis=-Y)
    b.hoop(p,9.364,.337,m.gold[4],axis=Y,n=36)
    for j in range(24):
        a = tau*j/24
        v = Vector((cos(a),0.,sin(a)))
        u = Vector((-v.z,0.,v.x))
        b.panel([p+v*4.326-Y*.092,p+v*8.913-u*.439-Y*.087,
                 p+v*8.913+u*.439-Y*.087],m.plum[3+j%2])
    b.front(p-Y*.351-Z*5.172,(8.971,1.271,1.851),.612,m.gold[3],2)
    b.front(p-Y*.891-Z*5.281,(5.573,.673,1.144),.34,m.gold[6],2)
    first = len(b.points)
    b.lathe(p-Y*.659,[(z,w,ink) for z,w,ink in (
        (-4.548,2.731,m.gold[2]),(-3.681,1.226,m.gold[4]),
        (-1.656,1.126,m.gold[5]),(-1.137,2.311,m.gold[3]),
        (.283,3.527,m.gold[5]),(2.147,4.24,m.gold[4]),
        (4.25,4.372,m.gold[4]),(4.473,4.793,m.gold[3]),
        (5.12,4.779,m.gold[6]),(5.231,4.051,m.gold[2]))],n=18)
    for point in b.points[first:]:
        point.y = p.y-.659+(point.y-p.y+.659)*.419
    for sign in (-1,1):
        b.bend([p+Vector((x*sign,-.863,z)) for x,z in
                ((3.621,3.581),(5.964,3.738),(6.317,2.341),(5.47,.731),
                 (3.323,-.562),(2.481,-.374))],.663,m.gold[4],8)
    star(b,p-Y*2.347+Z*2.298,1.73,m.milk)
