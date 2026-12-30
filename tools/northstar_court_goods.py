"""Millinery, umbrellas and bowls for the north bank artisans."""

from math import cos, sin, tau

from northstar_housewares import Y


def hat(b,x,y,z,r,felt,band):
    c=b.c
    # A blocked crown, a folded ribbon and a rolled brim.
    b.lathe((x,y,z),[(0.,r*.462,felt[2]),(.038*r,.926*r,felt[2]),
            (.117*r,r,felt[3]),(.181*r,.964*r,felt[4]),(.157*r,.591*r,felt[4]),
            (.437*r,.574*r,felt[3]),(.69*r,.513*r,felt[4]),
            (.753*r,.419*r,felt[5]),(.738*r,.346*r,felt[3]),(.718*r,.295*r,felt[4])],20)
    b.lathe((x,y,z+.214*r),[(0.,.594*r,band[2]),(.054*r,.599*r,band[3]),
            (.151*r,.591*r,band[4])],20)
    for sign in (-1,1):
        b.bore((x,y-.595*r,z+.29*r),(x+sign*r*.217,y-.575*r,z+.29*r),
               .03*r,band[3],8,.125*r)
    b.bore((x,y-.594*r,z+.29*r),(x,y-.688*r,z+.29*r),.086*r,c.gold[5],8)


def umbrella(b,x,y,z,r,cloth):
    c=b.c
    b.bore((x,y,z+r*.893),(x,y,z-r*1.06),.067*r,c.gold[3],9)
    b.bend([(x+r*.26*(1.+cos(i*tau/20)),y,z-r*(1.06-.255*sin(i*tau/20)))
            for i in range(10,21)],r*.079,c.ash[2],7)
    b.bore((x,y,z+r*.845),(x,y,z+r*1.047),.091*r,c.gold[4],8,.036*r)
    for j in range(8):
        def spine(k,a):
            a=tau*(j+a)/8.
            return x+r*k*cos(a),y+r*k*sin(a),z+r*.918*(1.-k*k*.624)
        for k in (0,.36,.71):
            t=min(1.,k+.359)
            for d in (0.,.5):
                b.prism([spine(k+.008,d),spine(t,d),spine(t,d+.5),spine(k+.008,d+.5)][::-1],
                        (0,0,-.043*r),cloth[4+j%2] if j%3 else c.ivory[6])
            b.bore(spine(k,0.),spine(t,0.),.021*r,c.gold[4],5)


def soup(b,x,y,z,r,handles=False):
    c=b.c
    pot=c.red if handles else c.teal
    b.lathe((x,y,z),[(0.,r*.437,pot[1]),(.089*r,.596*r,pot[3]),
            (.43*r,.945*r,pot[4]),(.701*r,r,pot[3]),(.772*r,r*1.01,c.ivory[5]),
            (.792*r,r*.889,c.ivory[6]),(.654*r,r*.871,c.ivory[4]),
            (.687*r,r*.804,c.sun[2]),(.697*r,r*.74,c.red[4])],20)
    for i in range(5):
        a=tau*i/5
        u,v=x+.466*r*cos(a),y+.389*r*sin(a)
        b.bore((u,v,z+.656*r),(u,v,z+.742*r),r*.106,c.leaf[4] if i%2 else c.paper[4],6)
    if handles:
        for sign in (-1,1):
            b.hoop((x+sign*r,y,z+.59*r),.209*r,.052*r,c.iron[4],axis=Y,n=11,sides=6)
        b.bore((x+.37*r,y,z+.689*r),(x+.97*r,y+.287*r,z+1.261*r),.067*r,c.ash[3],7)


def loaf(b,x,y,z,s):
    c=b.c
    b.eased((x,y,z+1.24*s),(6.341*s,3.514*s,2.483*s),1.725*s,c.oak[4])
    for dx in (-1.73,0.,1.73):
        b.bore((x+(dx-.516)*s,y-.816*s,z+2.431*s),(x+(dx+.516)*s,y+.816*s,z+2.431*s),
               .208*s,c.paper[4],7)


def keyboard(b,x,y,z,n,w,d):
    c=b.c
    b.eased((x,y,z-.433),(w+2.364,d+.928,1.728),.252,c.walnut[2])
    step=w/n
    for i in range(n):
        u=x-w/2.+step*(i+.5)
        b.eased((u,y,z+.531),(step*.954,d,.816),.062,c.ivory[5+i%2],n=1)
        if i%7 not in (2,6) and i+1<n:
            b.eased((u+.49*step,y+d*.198,z+1.193),(step*.566,d*.589,.876),
                    .062,c.iron[1],n=1)
