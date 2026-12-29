"""North Shore bakery and smokehouse wares, measured from the serving board."""
from math import cos, pi, sin, sqrt, tau
from mathutils import Matrix, Vector

from northstar_housewares import Z


def lattice(b, pos, radius, *, sign=False):
    """A pierced fruit pie. +Z is the top, even on the vertical shop sign."""
    p=Vector(pos)
    c=b.c
    r=radius
    rim=c.oak if sign else c.iron
    jam=c.iris
    n=40 if sign else 20
    b.lathe(p,[(r*h,r*w,ink) for h,w,ink in [
        (.015,.733,rim[3]),(.061,.832,rim[4]),(.217,.926,rim[5]),
        (.228,1.,rim[4]),(.314,1.,rim[5]),(.318,.921,c.sun[3]),
        (.376,.861,c.sun[2]),(.399,.793,jam[1]),(.443,.663,jam[2]),
        (.467,.43,jam[1]),(.486,.162,jam[2])]],n)
    # Crimp the crust right through the rim, and run two families of strips
    # across the dome. Each rises over, then passes under the next crossing.
    ring=[]
    for j in range(2*n+1):
        a=tau*j/(2*n)
        ring.append(p+Vector((.904*cos(a),.904*sin(a),.374+.031*cos(n*a*.5)))*r)
    b.bend(ring,.094*r,c.sun[4],sides=8 if sign else 6)
    for j in range(2):
        basis=Matrix.Rotation(pi*(.25+.5*j),3,"Z")
        for i in range(-2,3):
            y=i*.312
            chord=sqrt(.879**2-y*y)
            last=None
            amount=16 if sign else 8
            for k in range(amount+1):
                x=chord*(2*k/amount-1.)
                z=.512-.159*(x*x+y*y)+.029*cos(pi*(i+j+x/.312))
                strip=b.verts(p+basis@Vector((x,y+u,z+v))*r
                              for u,v in ((-.064,-.026),(.064,-.026),(.061,.017),
                                          (.041,.036),(-.041,.036),(-.061,.017)))
                if last:
                    b.connect(last,strip,c.sun[4+(i+j)%2])
                else:
                    b.face(strip[::-1],c.sun[2])
                last=strip
            b.face(last,c.sun[2])


def cheddar(b,p,r,yaw,*,dark=False):
    """Rind, exposed cut face and a small wedge missing from the wheel."""
    p=Vector(p)
    c=b.c
    wax=c.red if dark else c.oak
    rings=[]
    for h,scale in ((0.,.91),(.062,.997),(.531,.997),(.615,.897)):
        arcs=[]
        for j in range(22):
            a=yaw+(.925+j*5.358/21.)
            arcs.append(Vector((cos(a)*scale,sin(a)*scale,h))*r+p)
        rings.append(b.verts([p+Z*(h*r),*arcs]))
    b.face(rings[0][::-1],wax[2])
    for j,(bottom,top) in enumerate(zip(rings,rings[1:])):
        for i in range(len(bottom)):
            k=(i+1)%len(bottom)
            cut=i==0 or k==0
            b.face([bottom[i],bottom[k],top[k],top[i]],c.sun[5] if cut else wax[j+2])
    b.face(rings[-1],wax[4])
    for a in (yaw+.925,yaw+tau):
        u=Vector((cos(a),sin(a),0))
        normal=Vector((-u.y,u.x,0))
        for x,z,size in ((.31,.41,.085),(.53,.196,.055),(.796,.352,.116)):
            q=p+(u*x+Z*z)*r
            b.bore(q-normal*(.011*r),q+normal*(.011*r),size*r,c.sun[2],7)
