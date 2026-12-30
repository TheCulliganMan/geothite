"""The hill climber's steel road frame, parked or hung from wall hooks."""
from math import cos, sin, tau

from mathutils import Vector
from northstar_housewares import X, Y, Z


def bicycle(b, x, y, blue, iron, zinc, leather, gold, reflector, *, stand=True):
    def v(a,z,d=0.):
        return Vector((x+a,y+d,z))
    for a in (-6.057,6.057):
        p=v(a,4.717)
        b.hoop(p,4.256,.452,iron[0],Y,28,7)
        b.hoop(p,3.912,.194,zinc[5],Y,28,5)
        b.bore(p-Y*.849,p+Y*.849,.584,iron[4],9)
        for i in range(14):
            t=tau*i/14.
            b.bore(p+Y*((-1)**i*.581),p+X*(3.921*cos(t))+Z*(3.921*sin(t)),.055,zinc[6],5)
        b.arch(p.x,p.y+.527,p.z,5.093,.187,1.055,blue[4],.619,2.879,16)
    q=v(-1.298,4.926)
    back=v(-6.057,4.717)
    seat=v(-2.884,10.57)
    p=v(4.298,9.646)
    for s in (-1,1):
        d=s*.727
        for a in (q,seat):
            b.bore(back+d*Y,a,.181,blue[4],7)
        b.bend([v(6.057,4.717,d),v(5.094,5.291,d),v(4.421,8.672,d*.47),p],.234,blue[4],7)
    b.bore(q,seat,.286,blue[4],8)
    b.bore(q,p,.348,blue[4],8)
    b.bore(q.lerp(seat,.806),p,.251,blue[4],7)
    b.bore(seat,v(-3.127,11.712),.242,zinc[5],7)
    b.eased(v(-3.284,11.726),(3.33,1.986,.884),.646,leather[1],n=3)
    b.bore(p,v(4.127,12.611),.303,zinc[4],7)
    b.bend([v(4.246,12.415),v(5.113,12.933)],.237,iron[4],7)
    for s in (-1,1):
        b.bend([v(5.113,12.933),v(5.297,12.938,s*1.182),
                v(4.739,13.137,s*1.854),v(3.219,13.262,s*2.873)],.182,zinc[6],7)
        b.bore(v(4.581,13.158,s*1.898),v(3.179,13.28,s*2.884),.337,iron[1],7)
        b.bore(q+Y*s*.616,q+Vector((1.33*s,.616*s,.934*s)),.177,zinc[5],7)
        b.box(x-1.298+1.33*s,y+s*.93,4.926+.934*s,.831,1.753,.389,iron[2])
    b.hoop(q-Y*.491,1.162,.184,iron[3],Y,14,5)
    for t in (-1,1):
        b.bore(back+Z*(t*.572)-Y*.761,q+Z*(t*1.171)-Y*.546,.102,iron[1],6)
    if stand:
        b.bore(q+Y*.483,v(-2.593,.066,2.173),.142,iron[4],6)
    b.lathe(v(4.997,12.786,-1.524),[(0.,.597,iron[2]),(.581,.63,gold[3]),
           (.794,.518,gold[4]),(.884,.318,gold[5])],10)
    for i in range(4):
        p=v(4.746+i*.145,13.397+.112*sin(i*2.),-2.061)
        b.bore(p,p-Y*(.147+.047*cos(i*2.44)),.101,leather[1+i%2],7)
    b.bore(v(-7.89,8.946),v(-7.919,9.713),.512,reflector[5],8)
