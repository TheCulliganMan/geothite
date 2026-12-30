"""Sculpted brass, brick, limestone and book windows on Capitol Hill."""

from math import cos, pi, sin, tau

from northstar_avenue import stacks
from northstar_districts import outline
from northstar_farmstead import star
from northstar_housewares import Y
from northstar_navigation import panes


def arch(m,x,y,z,w,h,r,trim,*,glass=True):
    """Half round iron fanlight with radial glazing bars."""
    b=m.body
    path=[(x+w*.5*cos(i*pi/18.),z+h+r*sin(i*pi/18.)) for i in range(19)]
    b.relief(path+[(x-w*.5,z),(x+w*.5,z)],y,1.163,m.pane[1] if glass else m.blue[0])
    hoop=[(u,y-1.564,v) for u,v in path]
    b.bend(hoop,max(.649,w*.031),trim[5],7)
    for u in (x-w*.5,x+w*.5):
        b.eased((u,y-1.611,z+h*.5),(1.715,1.558,h+.96),.361,trim[4],n=1)
    b.eased((x,y-1.742,z),(w+3.333,2.469,1.947),.32,trim[5],n=1)
    b.eased((x,y-1.542,z+h+r),(2.465,2.317,3.883),.334,trim[6])
    if not glass:
        return
    for i in range(1,9):
        v=pi*i/9.
        end=(x+w*.5*cos(v),y-1.442,z+h+r*sin(v))
        b.bore((x,y-1.339,z+h),end,.311,m.sage[5],6)
    c=max(2,round(w/6.87))
    rows=max(2,round(h/6.354))
    dx=w/c
    dz=h/rows
    for j in range(c):
        u=x-w*.5+dx*(.5+j)
        for i in range(rows):
            v=z+dz*(.5+i)
            ink=m.pane[2+(i+3*j)%3]
            b.box(u,y-1.329,v,dx-.476,.419,dz-.491,ink)
            if (i+3*j)%4==1:
                b.relief([(u-dx*.401,v-dz*.04),(u-dx*.401,v-dz*.248),
                          (u+dx*.263,v+dz*.412),(u+dx*.037,v+dz*.412)],y-1.567,.093,m.pane[5])


def book_sign(m,x,y,z,w):
    """Carved pages, deep red leather, hanging bookmark and gilded edges."""
    b=m.body
    d=w*.5
    for side in (-1.,1.):
        def local(points):
            return [(x+d*side*u,z+d*v) for u,v in points]
        b.relief(local([(0,-.427),(.398,-.254),(1.,-.319),(1.,.427),
                        (.614,.51),(.333,.497),(0,.396)]),y,d*.11,m.port[3])
        b.relief(local([(.023,-.303),(.429,-.159),(.877,-.193),(.877,.414),
                        (.618,.522),(.388,.547),(.023,.389)]),y-d*.113,d*.082,m.sand[5])
        b.relief(local([(.021,-.27),(.35,-.109),(.846,-.152),(.846,.463),
                        (.492,.56),(.309,.536),(.021,.422)]),y-d*.182,d*.082,m.milk[6])
        for i in range(3):
            v=.342-i*.124
            path=local([(.184,v-.061),(.356,v),(.543,v+.018),(.732,v-.017)])
            b.bend([(u,y-d*.272,t) for u,t in path],d*.021,m.sand[3],6)
    b.relief([(x+.1*d,z+.266*d),(x+.228*d,z+.311*d),(x+.228*d,z-.53*d),
              (x+.162*d,z-.437*d),(x+.1*d,z-.53*d)],y-.274*d,d*.052,m.red[4])


def reading_room(m,x,wall,roof,*,left,right):
    """Architrave, entrance lanterns and two deep reading bays."""
    b,s=m.body,m.s
    outline(b,s,(3.186,9.247,m.rect[2]-.028,m.rect[3]),27.487,1.851,wall[5])
    m.entrance(x,m.sage,m.milk)
    m.sloping_hood(x,2.133,10.722,22.911,23.296,2.113,roof,m.lime,4)
    for i,u in enumerate([left,*right]):
        panes(b,u,11.434,7.932,14.862,14.417,wall,False,True)
        stacks(m,u,11.623,4.78,17.667,7.883,1,seed=i+2)
    for u in (6.291,m.rect[2]-3.192):
        m.planter(u,3.761,10.686,m.c.ash)


def pilaster(m,x,height,trim,*,y=8.725,width=5.75):
    """Stone drum with a square plinth, astragal and leaf cap."""
    b=m.body
    for z,w,h,idx in [(2.138,1.311,4.031,3),(4.578,1.425,1.342,5),
                      (height-3.756,1.143,1.862,4),(height-1.258,1.375,2.287,6)]:
        b.eased((x,y,z),(width*w,width*w,h),.248,trim[idx],n=2)
    b.lathe((x,y,0.),[(5.203,width*.644,trim[3]),(5.832,width*.624,trim[4]),
                      (6.55,width*.497,trim[5]),(height-6.729,width*.454,trim[5]),
                      (height-5.93,width*.538,trim[4]),(height-5.566,width*.546,trim[3]),
                      (height-5.128,width*.45,trim[5]),(height-4.171,width*.621,trim[4])],12)


def wagon(m,x,y,z):
    """The display photograph repeated in enamel over the gallery door."""
    b,c=m.body,m.c
    brass=c.gold
    for dx,h,r in [(-19.847,14.417,2.36),(-11.174,21.139,3.125),
                   (3.811,23.546,2.016),(17.74,16.118,3.694)]:
        star(b,(x+dx,y,z+h),r,brass)
    for u in (-12.,12.):
        arc=[(x+u-11.563*cos(i*pi/16.),y,z-8.677+7.154*sin(i*pi/16.)) for i in range(17)]
        b.bend(arc,1.132,brass[3],7)
        for i in range(0,17,2):
            a=arc[i]
            b.bore(a,(a[0],a[1],z),.443,brass[4],6)
        for j in range(2):
            b.eased((x+u+j*3.,y,z-5.41-j*2.),(8.33,.748,.713),.26,m.pane[6],n=1)
    b.eased((x,y,z+.137),(52.117,2.01,1.616),.461,brass[4],n=2)
    b.eased((x,y,z+6.844),(22.334,1.618,3.925),.531,brass[3])
    b.eased((x,y-.722,z+8.761),(23.828,1.919,1.123),.194,brass[6])
    for dx,h,w in [(-7.442,4.172,5.326),(-1.374,7.17,6.349),(5.887,5.39,6.013)]:
        b.eased((x+dx,y,z+8.899+h*.5),(w,1.335,h),.516,brass[5])
        b.eased((x+dx,y-.812,z+8.899+h*.5),(.756,.615,h),.153,brass[2])
    b.bore((x+10.27,y,z+5.649),(x+15.11,y,z+7.384),.592,brass[4],7)
    for dx in [-7.25,7.25]:
        p=(x+dx,y-1.382,z+3.938)
        b.bore(p,(p[0],y+.417,p[2]),3.738,m.blue[1],18)
        b.hoop(p,3.389,.712,brass[5],axis=Y,n=16,sides=6)
        for j in range(6):
            a=tau*j/6.
            b.bore(p,(p[0]+3.378*cos(a),p[1],p[2]+3.378*sin(a)),.267,brass[4],6)
        b.bore(p,(p[0],p[1]-.671,p[2]),.887,brass[6],10)
