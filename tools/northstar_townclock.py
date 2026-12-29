"""Porcelain street dials. The hands in studio renders are illustrative."""
from math import cos, pi, sin, tau

from mathutils import Vector

from northstar_housewares import Joinery, X, Y, Z


def clock(b,m,at,r,name,bezel=None):
    """The returned dial is centered on local zero for the live shader."""
    p=Vector(at)
    c=m.c
    gold=bezel or c.gold
    tin=m.tin
    b.lathe(p,[(a*r,h*r,ink) for a,h,ink in (
        (-.461,1.187,tin[1]),(-.336,1.229,tin[4]),(-.215,1.259,gold[3]),
        (-.133,1.246,gold[5]),(-.058,1.191,gold[4]),(-.016,1.134,tin[1]),
        (.018,1.084,tin[3]),(.019,1.014,gold[3]),(-.068,.952,gold[2]))],40,axis=-Y)
    b.hoop(p+Y*r*.045,r*1.071,r*.052,gold[5],axis=Y,n=40,sides=6)
    face=Joinery(name,c)
    face.panel([Vector((cos(j*tau/48)*r,0,sin(j*tau/48)*r)) for j in range(48)],c.ivory[6])
    # Cardinal lozenges, tapered five-minute strokes and fine minute studs.
    for i in range(60):
        a=i*tau/60.
        v=X*sin(a)+Z*cos(a)
        h=X*cos(a)-Z*sin(a)
        size=.101 if i%15==0 else .076 if i%5==0 else .021
        q=p+v*r*(.972-size)-Y*r*.008
        if i%5:
            b.bore(q,q-Y*r*.019,r*size*.661,tin[2],5)
        else:
            k=r*size
            b.prism([q-v*k,q+h*k*.519,q+v*k,q-h*k*.519],-Y*r*.023,tin[1])
    b.bore(p+Y*r*.06,p-Y*r*.084,r*.128,gold[2],14,r*.093)
    b.bore(p-Y*r*.079,p-Y*r*.103,r*.086,gold[6],12,r*.04)
    return face.finish()


def set_time(c,plate,at,r,hour,minute):
    """Called only after scenery export."""
    plate.location=at
    hands=Joinery(plate.name+" studio time",c)
    p=Vector(at)
    for j,(value,length,w) in enumerate((
            ((hour+minute/60.)/12.,.583,.067),(minute/60.,.774,.046))):
        v=Vector((sin(value*tau),0,cos(value*tau)))
        q=p-Y*r*(.036+.022*j)
        hands.bore(q-v*r*.146,q+v*r*length,w*r,c.iron[0],8,w*r*.641)
    hands.finish()
