"""Minneapolis shop windows, fanlights, galleries and glass lantern roofs."""
from math import atan2, cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_art import paint, ramp
from northstar_districts import faces, lamp, outline, shopdoor
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate


def gallery(m, x, w, z, h, *, hot=True, back=14.17, n=4, bow=.7):
    """A deep street display, including fluted jambs and lit glass transom."""
    b,c=m.body,m.c
    trim=m.enamel
    m.bay(x,w-.52,trim,z=z,h=h,n=n,bow=bow,y=back,lit=hot)
    for sign in (-1,1):
        a=x+sign*(w*.5+.943)
        b.eased((a,back-2.93,z+h*.5),(2.427,7.054,h+1.195),.367,trim[1],n=2)
        b.front((a,back-6.489,z+h*.5),(1.885,.392,h-.451),.35,trim[4],2)
        b.box(a,back-6.743,z+h*.5,.32,.258,h-.953,c.gold[3])
        for v in (z+.125,z+h-.257):
            b.eased((a,back-3.261,v),(3.215,7.557,.892),.27,trim[3],n=2)
    for v,i,s in ((.598,2,1.133),(z*.5,3,z-.921),(z-.456,2,.832),(z+.076,4,.323)):
        b.eased((x,back-5.396,v),(w+2.089,10.433,s),.411,trim[i] if i!=4 else c.gold[4],n=2)
    for j in range(n):
        q=x+((j+.5)/n-.5)*w
        b.front((q,back-10.666,z*.5-.071),(w/n-.361,.34,z-2.596),.228,trim[1],2)
        b.front((q,back-10.826,z*.5-.088),(w/n-1.158,.177,z-3.283),.173,trim[3],2)
    b.eased((x,back-4.22,z+h+.326),(w+2.813,8.683,.774),.38,c.gold[3],n=2)
    for j in range(1,n):
        a=x+(j/n-.5)*w
        b.box(a,back-8.418,z+h*.86,.484,.591,.28*h,trim[3])
    b.box(x,back-8.441,z+h*.716,w,.715,.646,trim[2])


def fan(b,m,x,y,z,r,rise,trim,snow=None):
    """Segmented arched sash and masonry voussoirs."""
    n=14
    def arc(a,offset=0):
        return (x+(r+offset)*cos(a), z+(rise+offset)*sin(a))
    path=[arc(k*pi/n) for k in range(n+1)]
    b.relief(path,y,.432,m.cold)
    for i in range(n):
        a=i*pi/n
        q=a+pi/n*.974
        b.relief([arc(a),arc(a,1.166),arc(q,1.166),arc(q)],y-.394,.649,trim[4+i%2])
        if i%2==0:
            p,t=arc(a)
            b.bore((x,y-.609,z),(p,y-.609,t),.165,m.enamel[2],6)
    b.bend([(u,y-.764,v) for u,v in path],.281,m.c.gold[3],6)
    b.box(x,y-.772,z,2*r+.943,.523,.681,m.enamel[3])
    if snow:
        snow.bend([(u,y-.758,v+.84) for u,v in path[2:-2]],.674,m.snow[6],7)


def lantern(m,x,y,base,span,run,rise,*,bays=8):
    """An overhead double-pitch skylight with a raised monitor and drains."""
    b,s=m.body,m.s
    width=span*.5
    depth=run/bays
    slope=atan2(rise,width)
    length=(width**2+rise**2)**.5
    for sign in (-1,1):
        turn=Matrix.Rotation(sign*slope,3,"Y")
        mid=x+sign*width*.5
        for j in range(bays):
            v=y+depth*(j+.5)
            color=m.pane[3+int(j%3==1)]
            b.eased((mid,v,base+rise*.5),(length,depth+.08,.782),.14,color,n=1,turn=turn)
            for k in (1,2):
                t=k/3
                b.box(x+sign*width*t,v,base+rise*(1.-t)+.48,.612,depth+.164,.626,m.sage[2])
        for j in range(bays+1):
            b.eased((mid,y+depth*j,base+rise*.5+.399),(length+1.,.918,1.264),.104,
                    m.sage[3+j%2],n=1,turn=turn)
        b.box(x+sign*width,y+run*.5,base,2.754,run+1.818,2.172,m.sage[3])
        s.eased((mid,y+run*.5,base+rise*.5+.594),(length+.127,run+.461,1.217),.241,
                m.snow[5+int(sign>0)],n=2,turn=turn)
        s.eased((x+sign*width,y+run*.5,base+1.218),(3.345,run+1.815,.991),.424,m.snow[6])
    for j,v in enumerate((y,y+run)):
        b.relief([(x-width,base),(x+width,base),(x,base+rise)],v+.36,.732,m.pane[2])
        for k in range(-4,5):
            reach=rise*(1.-abs(k)*.2)
            b.box(x+k*width*.2,v,base+.5*reach,1.166,1.754,reach,m.sage[4])
        b.box(x,v,base,span+2.385,2.221,1.959,m.sage[2])
    b.eased((x,y+run*.5,base+rise+.681),(2.511,run+4.244,2.051),.571,m.sage[4])
    s.eased((x,y+run*.5,base+rise+1.971),(2.713,run+4.24,.972),.452,m.snow[7])


def lantern_stoop(m,x,y,case,paint):
    b,c=m.body,m.c
    b.eased((x,y-2.218,.526),(25.313,13.637,1.052),.572,m.grey[3],n=3)
    shopdoor(b,m,x,y-1.348,paint,case,z=1.923,double=True)
    for sign in (-1,1):
        a=x+12.981*sign
        b.lathe((a,y-5.775,0),[(0.,1.91,case[1]),(3.216,1.91,case[3]),
                (3.264,2.226,case[3]),(4.169,2.226,case[5]),(4.375,1.561,case[4]),
                (20.176,1.286,case[3]),(20.292,1.573,c.gold[3]),(21.448,1.779,case[4]),
                (22.217,2.119,case[3]),(24.749,2.144,case[4])],12)
        b.box(a,y-3.264,24.485,4.845,8.877,1.964,case[5])
        lamp(b,m,a,y-7.196,15.416,m.tin)
    b.eased((x,y-6.273,25.771),(31.738,14.529,1.458),.945,case[3],n=3)
    b.eased((x,y-6.496,26.612),(32.452,14.813,.472),.993,c.gold[3],n=3)
    b.eased((x,y-6.195,27.082),(32.705,14.933,.573),1.352,case[4],n=3)
    m.s.eased((x,y-6.194,27.896),(32.839,15.127,1.219),1.264,m.snow[6],n=4)
