"""Duluth stonemasonry. Radial voussoirs, lantern roofs and turned columns."""

from math import cos, pi, sin, tau

from mathutils import Vector

from northstar_art import ray
from northstar_housewares import Y, Z
from northstar_navigation import rings, rotate


def pier(m,x,y,z,h,r,paint=None,trim=None,n=10):
    b,stone,trim = m.b,paint or m.lime,trim or m.jet
    b.eased((x,y,z+r*.553),(3.266*r,3.266*r,r*1.106),.211,trim[3],n=2)
    b.lathe((x,y,z),[(r*.999,r*1.472,stone[1]),(r*1.437,r*1.461,stone[4]),
            (r*1.811,r*1.058,stone[5]),(h-r*2.071,.899*r,stone[4]),
            (h-r*1.936,1.129*r,stone[5]),(h-r*1.476,1.129*r,stone[3]),
            (h-r*.763,1.486*r,stone[4]),(h-r*.531,1.486*r,stone[5])],n,smooth=False)
    b.box(x,y,z+h-r*.332,3.31*r,3.31*r,.664*r,trim[4])
    for i in range(n):
        v=ray(tau*i/n)
        p=Vector((x,y,z))
        b.bore(p+v*(1.044*r)+Z*(1.821*r),p+v*(.891*r)+Z*(h-r*2.071),
               .113*r,stone[5],5)


def fan(m,x,y,z,r,stone=None,frame=None,*,lit=True,n=11):
    """An actual semicircular fanlight with lead cames and a projecting key stone."""
    b,stone,frame=m.b,stone or m.lime,frame or m.jet
    def arc(a,w=r):
        return x+w*cos(a),z+w*sin(a)
    b.relief([arc(i*pi/24) for i in range(25)],y+.078,.927,m.pane[1])
    for i in range(8):
        lo,hi=i*pi/8,(i+1)*pi/8
        ink=(m.warm if i%3==0 else m.cream) if lit else m.pane[3+i%2]
        b.relief([(x,z)]+[arc(lo+(hi-lo)*j/3) for j in range(4)],y-.739,.211,ink)
        u,v=arc(lo)
        b.bore((x,y-1.016,z),(u,y-1.016,v),.048*r,frame[4],6)
    b.arch(x,y-.977,z,r*.548,.077*r,.492,frame[4],count=16)
    b.arch(x,y-.92,z,r*1.045,.087*r,.728,frame[2],count=22)
    b.box(x,y-.937,z,r*2.27,1.08,r*.098,frame[3])
    for i in range(n):
        lo,hi=(i+.027)*pi/n,(i+.973)*pi/n
        key=i==n//2
        R=r*(1.416 if key else 1.281)
        d=r*(.926 if key else 1.041)
        b.relief([arc(lo,d),arc(lo,R),arc(hi,R),arc(hi,d)],y+.22,
                 2.577 if key else 1.926,stone[6 if key else 3+(i*7)%3])
    p=Vector((x,y-1.198,z))
    b.bore(p,p-Y*.531,r*.217,frame[3],14)
    b.bore(p-Y*.508,p-Y*.618,r*.128,m.gold[5],14)


def lantern(m,x,y,z,r,h,paint=None,frame=None,*,lit=True):
    """Eight sided belvedere. Posts, panes and corner ribs follow the same arrises."""
    b,cap,paint,frame=m.b,m.cap,paint or m.sage,frame or m.milk
    w=2.*r*sin(pi/8)/cos(pi/8)
    top = h+1.363*r
    rotate(b,0.,(x,y,z))
    rings(b,[(0.,r*1.016,frame[2]),(.127*h,r*1.016,frame[3]),
             (.153*h,r*1.087,frame[5]),(.181*h,r*1.067,frame[4]),
             (.189*h,r*.932,frame[2]),(.884*h,r*.932,m.pane[1]),
             (.891*h,r*1.132,frame[3]),(.974*h,r*1.146,frame[5]),
             (h,r*1.272,paint[1]),(h+r*.086,r*1.257,paint[4]),
             (h+r*.346,r*.718,paint[3]),(h+r*.611,r*.509,paint[4]),
             (top,r*.087,paint[3])])
    for j in range(8):
        v = ray(pi/8+tau*j/8)/cos(pi/8)
        b.bend([v*(r*u)+Z*(h+r*a) for u,a in
                [(1.246,.091),(.718,.346),(.509,.611),(.087,1.363)]],.251,paint[5],6)
        b.bore(v*r*.956+Z*h*.164,v*r*.956+Z*h*.916,.072*r,frame[4],7)
    b.lathe((0.,0.,top-.67),[(0.,r*.148,m.gold[2]),(1.208,r*.144,m.gold[4]),
        (1.714,r*.194,m.gold[4]),(2.604,r*.113,m.gold[5]),(4.343,.092,m.gold[4])],9)
    rotate(b)
    for j in range(8):
        theta=tau*j/8
        rotate(b,theta,(x,y,z))
        b.box(0.,-r*.948,h*.537,w*.823,.321,h*.587,m.warm if lit and j%3!=2 else m.pane[4])
        b.box(0.,-r*.984,h*.537,.454,.524,h*.688,frame[3])
        b.box(0.,-r*.986,h*.689,w*.985,.484,.473,frame[4])
    rotate(b)
    rotate(cap,0.,(x,y,z))
    rings(cap,[(h+.424,r*1.223,m.snow[5]),(h+r*.176,r*1.183,m.snow[6]),
              (h+r*.403,r*.773,m.snow[6]),(h+r*.681,r*.442,m.snow[5])])
    rotate(cap)
