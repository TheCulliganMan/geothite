"""A painted zinc flower and its two folded leaves, for the garden sellers."""
from math import cos, sin, tau
from mathutils import Vector

from northstar_art import bead, blade
from northstar_housewares import X, Y, Z


def petals(b,m,p,r,paint,phase=0.,count=8):
    c=m.c
    for j in range(count):
        a=phase+tau*j/count
        d=X*cos(a)+Z*sin(a)
        across=Z*cos(a)-X*sin(a)
        pts=[]
        for i in range(13):
            angle=tau*i/13.
            u=.574+.416*cos(angle)
            q=d*u+across*(.322+.109*cos(angle))*sin(angle)*7.847/count
            pts.append(p+q*r)
        b.prism(pts,-Y*r*.171,paint[4+j%2])
        b.bend([p+(d*u-Y*(.158+.115*u))*r for u in (.11,.392,.786)],
               r*.063,paint[6],6)
    b.lathe(p,[(r*z,r*w,ink) for z,w,ink in (
        (.117,.347,c.oak[3]),(.218,.35,c.gold[3]),(.342,.313,c.sun[4]),
        (.427,.242,c.sun[5]),(.48,.096,c.sun[6]))],n=18,axis=-Y)


def sprig(b,m,p,d,size):
    c=m.c
    for i in range(4):
        angle=-.34+.399*i
        outward=X*(cos(angle)*d)+Z*sin(angle)
        t=p+outward*size*(.817+.133*i)
        blade(b,p,outward*size*(.817+.133*i),Y.cross(outward)*.237*size,
              -Y*.173*size,c.leaf[1+i%2:4+i%2],True)
        b.bore(p-Y*.097,t-Y*.067,.067*size,c.leaf[4],7)


def hanging_bowl(m,x,y,z,paint):
    b,s,v,c=m.body,m.s,m.v,m.c
    p=Vector((x,y,z))
    b.lathe(p,[(-3.711,.778,c.oak[1]),(-3.444,2.391,c.oak[3]),
            (-1.721,4.221,paint[3]),(-.536,4.612,paint[4]),(-.212,4.926,c.oak[3]),
            (.286,4.743,c.oak[4]),(.477,4.124,c.gold[4]),(.136,4.062,c.walnut[1])],16)
    for j in range(3):
        a=tau*j/3.1
        r=Vector((cos(a),sin(a),0.))
        b.bore(p+r*4.582,p+Z*7.347,.13,m.tin[2],6)
    b.hoop(p+Z*7.918,.798,.221,c.gold[4],axis=Y,n=11,sides=6)
    for i in range(13):
        a=2.39996*i
        d=Vector((cos(a),sin(a),0.))
        top=p+d*(1.874+2.388*(i%2))+Z*(3.823+2.266*cos(i))
        v.bore(p+d*.942,top,.158,c.leaf[1],5)
        for j in (-1,1):
            k=d*.692+Z.cross(d)*j
            blade(v,top.lerp(p,.414),k*1.966+Z*.671,k.cross(Z)*.679,Z*.746,c.leaf[2:5],True)
        if i%2:
            bead(v,top,d*1.084+Z*.972,.894,[paint[4],paint[6]],7)
        else:
            bead(v,top,d*.472+Z*.634,.762,c.sun[3:5],7)
    s.eased(p+Z*.576,(8.961,8.961,1.543),4.32,m.snow[6],n=6)
