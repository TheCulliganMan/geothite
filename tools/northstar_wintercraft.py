"""Wool, oilcloth and bread for International Falls."""
from math import cos, pi, sin, tau

from mathutils import Matrix, Vector

from northstar_carving import form, oval
from northstar_housewares import X, Y, Z


def mitten(b,p,ink,scale=1.,tilt=0.,side=1,*,flat=False,pattern=True,thumb=None):
    """Tie the wrist, loft the palm and set a separate curved thumb."""
    c=b.c
    q=Vector(p)
    turn=Matrix.Rotation(tilt,3,'Z' if flat else 'Y')
    if flat:turn=turn@Matrix.Rotation(-pi*.5,3,'X')
    turn=turn@Matrix.Scale(scale,3)
    def at(x,y,z):
        return q+turn@Vector((x,y,z))
    form(b,[(0,0,1.328,1.319,.788),(-side*.151,0,2.786,1.886,.933),
            (-side*.273,0,4.693,2.006,1.093),(-side*.413,0,5.979,1.93,.948),
            (-side*.447,0,6.868,1.633,.773),(-side*.453,0,7.502,1.065,.614),
            (-side*.507,0,7.71,.273,.216)],ink[4],n=16,about=(q,turn))
    form(b,[(.801*side,0,2.297,.612,.521),(1.382*side,-.059,2.837,.791,.687),
            (2.042*side,-.041,3.412,.816,.719),(2.621*side,-.079,4.396,.687,.621),
            (2.737*side,-.124,4.823,.553,.417),(2.795*side,-.121,5.186,.153,.153)],
            (thumb or ink)[4],n=12,about=(q,turn))
    cuff=c.ivory if pattern else ink
    form(b,[(0,0,0,1.551,.843),(0,0,.174,1.737,.946),(0,0,1.466,1.731,.982),
            (0,0,1.758,1.562,.941)],cuff[5],n=14,power=.769,about=(q,turn))
    if not pattern:return
    for i in range(13):
        a=tau*i/13
        b.bore(at(1.699*cos(a),.937*sin(a),.312),at(1.693*cos(a),.933*sin(a),1.438),
               .128*scale,cuff[4],5)
    x=-side*.289
    for i in range(4):
        a=pi*i*.25
        v=Vector((cos(a),0,sin(a)))*(.962 if i%2 else 1.342)
        mid=at(x,-1.066,4.791)
        b.bore(mid-turn@v,mid+turn@v,.11*scale,c.ivory[5],6)
    b.bore(at(x,-1.054,4.791),at(x,-1.281,4.791),.257*scale,c.sun[5],8)


def scarf(b,p,length,ink,stripe,*,width=3.033,lean=.17,seed=0):
    """Drape a woven strip over a peg. Each hanging end has a different length."""
    q=Vector(p)
    def fold(t,j):
        return .159*cos(j*pi*.846+seed*.832)+.081*sin(5*t+j*.221)
    for sign in (-1,1):
        depth=length*(1. if sign<0 else .647)
        count=17 if sign<0 else 11
        def at(t,j):
            f=(j/8-.5)*width
            x=f+2.418*lean*t+sign*width*(.285*t+.139*sin(3.14159*t))
            y=sign*(1.075-.177*t+.221*sin(t*4.768))+fold(t,j)
            return q+Vector((x,y,-depth*t+.054*f*t))
        for i in range(count):
            t=i/count
            k=(i+1)/count
            dye=stripe if i in (count-6,count-4,count-3) else ink
            for j in range(8):
                color=dye[3+((j*5+seed)%3)]
                loop=[at(t,j),at(t,j+1),at(k,j+1),at(k,j)]
                b.prism(loop if sign>0 else loop[::-1],Y*sign*.37,color)
        for j in range(8):
            start=at(1,j+.5)
            end=start+Vector((.274*sin(j*1.942),-.204,.146*cos(j*2.2)-1.217))
            b.bore(start+Z*.126,end,.149,ink[4+j%2],6,.1)
    for j in range(8):
        def arc(a):
            return [q+Vector(((k/8-.5)*width,cos(a)*(1.261+fold(0,k)*cos(a)),sin(a)*1.217))
                    for k in (j,j+1)]
        for i in range(9):
            loop=arc(pi*i/9)+arc(pi*(i+1)/9)[::-1]
            b.prism(loop,-Vector((0,cos(pi*(i+.5)/9),sin(pi*(i+.5)/9)))*.36,
                    ink[3+((j*5+seed)%3)])
