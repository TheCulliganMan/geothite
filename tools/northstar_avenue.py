"""Fittings and signwork along West Seventh Street and Lowertown."""

from math import cos, pi, sin

from northstar_districts import faces
from northstar_farmstead import brace
from northstar_navigation import panes, rotate
from northstar_streetside import disk


def stacks(m,x,y,z,w,h,levels,*,seed=0):
    """Case with brass shelf labels. Leave space for the last leaning book."""
    b,c=m.body,m.c
    covers=[c.juniper,c.red,c.ash,c.sky,c.sun,c.iris,c.teal,c.walnut]
    b.front((x,y,z+h*.5),(w,2.012,h),.427,c.walnut[1])
    for side in (-1.,1.):
        b.eased((x+side*(w*.5-.572),y-2.774,z+h*.5),(1.258,5.677,h+.818),.181,c.ash[3])
    height=h/levels
    for row in range(levels):
        shelf=z+height*row
        b.eased((x,y-2.661,shelf),(w+.77,6.317,1.031),.186,c.walnut[4])
        b.box(x,y-5.886,shelf,4.489,.196,.71,c.gold[4])
        n=int((w-3.24)/2.442)
        dx=(w-4.621)/n
        for j in range(n):
            k=j+seed+row*3
            ink=covers[(7*j+seed+3*row)%len(covers)]
            b.book((x-w*.5+1.287+(j+.5)*dx,y-3.382,shelf+.521),
                   (dx-.069,3.651,(height-1.173)*(.773+(k*3%5)*.052)),
                   ink,.224 if j==n-1 else .0)
    b.eased((x,y-2.731,z+h+.291),(w+1.366,6.609,1.242),.242,c.ash[4])


def sunset(m,x,y,z,r):
    b,c=m.body,m.c
    disk(m,x,y,z,r,m.blue)
    b.relief([(x+.779*r*cos(pi*j/18.),z+.779*r*sin(pi*j/18.)) for j in range(19)],
             y-.182,.637,c.sun[4])
    for i in range(3):
        w=(.778,.663,.411)[i]*r
        b.bend([(x-w+w*j/5.,y-.763,z-r*(.095+i*.243)+.047*r*sin(j*1.874))
                for j in range(11)],.059*r,m.milk[6] if not i else c.teal[5],7)


def upper(m,z,h,trim,*,arch=True):
    """Upper sashes wrapped around the returns and rear facade."""
    b=m.body
    for j,(a,p,span) in enumerate(faces(m.rect)):
        if not j:
            continue
        rotate(b,a,p)
        n=max(1,round(span/17.18))
        for i in range(n):
            x=(i+.5)*span/n
            panes(b,x,-.738,z,8.638,h,trim,(i+2*j+m.seed)%4==1,arch)
            b.eased((x,-1.167,z-.732),(11.361,2.675,1.326),.2,m.lime[4],n=2)
        rotate(b)


def freight_case(m,x,y,z,w,h,*,pitch=0.,label=True):
    b,c=m.body,m.c
    rotate(b,pitch,(x,y,z))
    d=w*.682
    b.eased((0.,0.,h*.5),(w,d,h),.403,c.ash[3],n=2)
    for i in range(5):
        u=(i-2.)*w/5.
        b.box(u,-.499*d,.5*h,.191*w,.346,h-.672,c.oak[3+i%2])
        b.box(u,0.,h,.191*w,d-.472,.237,c.ash[4-i%2])
    for sign in (-1.,1.):
        b.eased((sign*(w*.5-.57),0.,h*.5),(1.147,d+1.044,h+.633),.183,c.ash[2])
        b.box(sign*w*.226,0.,h*.5,.753,d+.451,h+.811,m.tin[3])
    for height in (.546,h-.546):
        b.eased((0.,-d*.5-.231,height),(w+.264,.713,1.263),.226,c.ash[4])
    if label:
        b.front((0.,-d*.5-.57,.633*h),(.513*w,.289,.364*h),.233,c.wool[6])
        for i in range(2):
            b.box(-.037*w,-d*.5-.764,h*(.675-i*.084),(.326-i*.112)*w,.117,.421,m.tin[1])
    else:
        brace(b,(-.427*w,-d*.5-.363,h-.738),(.427*w,-d*.5-.369,.738),1.326,.867,c.ash[2])
    rotate(b)
