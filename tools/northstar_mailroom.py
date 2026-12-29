"""Parcel knots, waybills and northern freight office stores."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_housewares import Joinery, X, Y, Z


def seal(b,at,r,ink):
    c=b.c
    b.lathe(at,[(0,r,ink[2]),(.242,r,ink[3]),(.331,.84*r,ink[4]),
                (.326,.63*r,ink[3]),(.265,.61*r,ink[2])],n=11)
    b.bore(Vector(at)+Z*.245,Vector(at)+Z*.387,r*.391,c.gold[4],5)


def mail(b,at,r=1.,slant=0.,turn=0.,ink=None):
    c=b.c
    if ink is None:
        ink=c.red
    t=Matrix.Rotation(turn,3,"Z")@Matrix.Rotation(slant,3,"X")
    def point(x,y,z):
        return Vector(at)+t@Vector((x,y,z))*r
    def path(v,m,h):
        b.bend([point(*q) for q in v],r*h,m,sides=5)
    b.eased(point(0,0,.219),(11.719*r,7.73*r,.438*r),.27*r,c.paper[5],turn=t)
    path([(-5.527,3.622,.485),(-.367,-.28,.485),(.313,-.28,.485),
          (5.527,3.622,.485)],c.oak[3],.136)
    for s in (-1,1):
        path([(s*5.53,-3.628,.486),(s*1.864,.842,.486)],c.oak[4],.116)
    b.bore(point(0,-.041,.478),point(0,-.041,.76),1.051*r,ink[3],9)
    b.bore(point(0,-.041,.751),point(0,-.041,.87),.623*r,ink[4],6)


def parcel(b,at,size,paper,twine,lift=1.,stamp=True):
    x,y,z=at
    w,d,h=size
    c=b.c
    b.eased((x,y,z+h*.5),(w,d,h),.645*lift,paper[3],n=3)
    # Fold lines wrap around the short sides of the paper.
    for s in (-1,1):
        u=x+s*w*.501
        for l in (-1,1):
            b.bend([(u,y+l*d*.391,z+h*.089),(u,y+l*d*.101,z+h*.494),
                    (u,y+l*d*.391,z+h*.911)],lift*.104,paper[1],sides=5)
        b.box(x,y+s*d*.497,z+h*.813,w-.679,.117,.25*lift,paper[4])
    r=.169*lift
    for axis,gap in [(X,w*.5),(Y,d*.5)]:
        b.bend([Vector((x,y,z+zz))+axis*t for t,zz in [
            (-gap+.63,.109),(-gap,.42),(-gap-r*.61,h-.517),(-gap+.45,h+.093),
            (gap-.45,h+.093),(gap+r*.61,h-.517),(gap,.42),(gap-.63,.109)]],r,twine[4],sides=6)
    for s in (-1,1):
        b.bend([(x+s*lift*a,y+s*lift*t,z+h+lift*f)
                for a,t,f in [(0,0,.243),(.721,1.641,.474),(1.706,2.032,1.272),
                              (2.526,1.491,1.416),(2.243,.674,.916),(0,0,.343),
                              (1.317,-1.056,.184),(2.961,-.803,.161)]],r,twine[4],sides=6)
    seal(b,(x,y,z+h+.151),.822*lift,c.red)
    if stamp:
        u=x-w*.254
        b.front((u,y-d*.5-.056,z+h*.48),(.356*w,.211,.507*h),.218,c.paper[4])
        b.box(u,y-d*.5-.198,z+h*.555,.244*w,.144,.087*h,c.iron[2])
        b.box(u-w*.021,y-d*.5-.198,z+h*.413,.195*w,.141,.051*h,c.iron[2])
        b.box(x+.334*w,y-d*.5-.11,z+h*.636,.187*w,.224,.186*h,c.red[4])


def folders(b,x,y,z,ink,number,flip=1):
    c=b.c
    b.eased((x,y,z+4.391),(13.412,16.317,8.782),.312,ink[2])
    b.eased((x,y,z+8.413),(13.782,16.84,1.351),.427,ink[4])
    b.box(x,y-8.234,z+4.426,8.479,.357,4.622,c.gold[3])
    b.box(x,y-8.491,z+4.426,7.612,.186,3.711,c.paper[4])
    for j in range(2):
        b.box(x+flip*.671*j,y-8.613,z+5.053-1.087*j,5.857-j*1.328,.135,.49,c.iron[1])
    for j in range(number):
        b.box(x+flip*(5.103-.947*j),y,z+9.131,.468,14.512,.139,c.paper[5])
