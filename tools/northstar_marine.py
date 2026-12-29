"""Lake Superior signal instruments. Work in native pixels facing the aisle."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_art import ray
from northstar_housewares import X, Y, Z


def dial(b,center,r,t,trim=None,*,hand=None):
    c=b.c
    p=Vector(center)
    trim=trim or c.gold
    b.lathe(p,[(0,r,c.iron[1]),(.287,r,c.iron[2]),(.448,r*.971,trim[3]),
               (.631,r*.926,trim[5]),(.647,r*.872,trim[4]),(.692,r*.825,c.paper[5])],36,-Y)
    b.hoop(p-Y*.672,r*.839,.113,c.iron[1],-Y,32,6)
    for i in range(25):
        a=pi*(-.207+i*.05893)
        v=Vector((cos(a),0,sin(a)))
        origin=p-Y*.709
        major=i%4==0
        ink=c.red[3] if i<5 else c.teal[3] if i>18 else c.iron[2]
        b.bore(origin+v*((.553 if major else .668)*r),origin+v*.765*r,
               (.03 if major else .019)*r,ink,5)
    v=Vector((cos(t),0,sin(t)))
    origin=p-Y*.805
    needle=b if hand is None else hand
    needle.bore(origin-v*r*.243,origin+v*r*.718,.068*r,c.plum[3],8,.019*r)
    b.bore(origin,origin-Y*.184,r*.116,c.iron[1],12)
    b.bore(origin-Y*.183,origin-Y*.239,r*.07,trim[5],10)


def wheel(b,p,r,n,a=0,*,spokes=6,axle=-Y,ink=None):
    # Light passes between the spokes. Build the inner wall as well as
    # the tooth faces so the wheel reads in a raking view from the side.
    c=b.c
    p=Vector(p)
    ink=ink or c.gold
    q=Z.rotation_difference(Vector(axle))
    layers=[]
    for d,rad,paint in ((0,.713,ink[1]),(0,.919,ink[1]),(.067,.943,ink[2]),
                       (.18,.943,ink[3]),(.209,.933,ink[5]),(.213,.731,ink[4]),
                       (.182,.71,ink[3]),(0,.713,ink[1])):
        loop=b.verts(p+q@((ray(tau*j/(n*2))*rad+Z*d)*r) for j in range(n*2))
        if layers:b.connect(layers[-1],loop,paint)
        layers.append(loop)
    for i in range(n):
        t=a+(i+.5)*tau/n
        profile=[(-.317,.92),(-.188,1.072),(.188,1.072),(.317,.92)]
        points=[p+q@(ray(t+j*tau/n)*(rad*r)) for j,rad in profile]
        b.prism(points,Vector(axle)*.187*r,ink[4 if i%4 else 3])
    for i in range(spokes):
        v=q@ray(tau*i/spokes+a)
        b.bore(p+(v*.145+axle*.117)*r,p+(v*.766+axle*.117)*r,
               .111*r,ink[3],8,.068*r)
    b.lathe(p,[(0,r*.265,ink[2]),(.211*r,r*.265,ink[3]),(.25*r,r*.221,ink[5]),
               (.265*r,r*.15,c.iron[2]),(.337*r,r*.129,c.iron[3]),(.36*r,r*.113,ink[3])],16,axle)


def lever(b,p,d,ink):
    c=b.c
    p=Vector(p)
    d=Vector(d)
    b.lathe(p,[(0,.875,c.iron[2]),(.58,.876,c.iron[3]),(.668,.727,c.gold[5]),
               (.754,.516,c.iron[1])],12,-Y)
    b.bore(p-Y*.648,p+d,.191,c.iron[5])
    b.lathe(p+d,[(-.419,.436,ink[2]),(-.294,.583,ink[3]),(.231,.571,ink[4]),
                  (.463,.451,ink[4]),(.574,.194,ink[5])],12,d)


def light(b,p,axis=-Y,s=.67,ink=None):
    c=b.c
    ink=ink or c.cool
    b.lathe(p,[(0,s*1.32,c.iron[1]),(s*.26,s*1.29,c.iron[3]),(s*.36,s*1.13,c.gold[4]),
               (s*.385,s*.968,c.iron[1]),(s*.566,s*.832,ink),(s*.76,s*.641,ink),
               (s*.84,s*.356,ink)],16,axis)


def vent(b,x,y,z,width,n):
    c=b.c
    b.front((x,y,z),(width,.52,n*.784+.54),.462,c.iron[2])
    turn=Matrix.Rotation(-.34,3,"X")
    for i in range(n):
        b.eased((x,y-.321,z+(i+.5-n/2)*.784),(width-.628,.656,.403),.175,c.iron[5],turn=turn)


def table_lamp(b,p,s,trim=None):
    c=b.c
    trim=trim or c.gold
    home,turn=b.origin,b.rotation
    b.origin=home+turn@Vector(p)
    b.rotation=turn@Matrix.Scale(s,3)
    b.lathe((0,0,0),[(0,2.236,c.iron[1]),(.37,2.236,c.iron[2]),
        (.661,2.164,trim[4]),(.785,1.961,trim[5]),(1.736,1.822,trim[3]),
        (1.91,1.64,trim[5]),(2.065,1.638,c.iron[1]),(2.445,1.747,c.iron[2]),
        (3.214,1.917,c.cream),(4.187,1.665,c.lit),(5.626,1.089,c.cream),
        (5.797,1.211,c.iron[1]),(6.016,1.489,trim[4]),(6.256,1.374,trim[5]),
        (6.66,1.257,c.iron[2]),(6.918,.886,c.iron[3]),(7.116,.762,trim[3])],20)
    for s in (-1,1):
        b.bend([(s*1.826,0,.761),(s*2.344,0,1.57),(s*2.379,0,4.91),
               (s*2.2,0,5.818),(s*1.774,0,6.153),(s*1.233,0,6.236)],.213,trim[3])
        b.bore((s*2.36,.085,4.88),(s*2.36,-.492,4.88),.309,c.iron[2],8)
        b.bend([(0,s*1.641,2.049),(0,s*2.022,3.537),(0,s*1.284,5.916)],.103,trim[2],6)
    b.hoop((0,0,3.626),1.983,.086,trim[2],n=20,sides=5)
    b.bend([(cos(t*pi/14)*2.392,-.341,4.885+3.527*sin(t*pi/14)) for t in range(15)],.109,c.iron[2],6)
    b.origin,b.rotation=home,turn


def compass(b,p,r):
    c=b.c
    p=Vector(p)
    b.lathe(p,[(0,r,c.iron[1]),(.162*r,r,c.gold[3]),(.222*r,r*.958,c.gold[5]),
               (.223*r,r*.86,c.iron[2]),(.239*r,r*.81,c.paper[5])],28)
    for i in range(8):
        v=ray(tau*i/8+.228)
        u=ray(tau*i/8+.228+pi/2)
        o=p+Z*r*.257
        m=o+v*r*(.44 if i%2 else .786)
        b.panel([o,m,o+u*r*.148],c.red[4] if i in (2,6) else c.teal[3])
        b.panel([o,o-u*r*.148,m],c.gold[4] if i in (2,6) else c.iron[1])
    b.bore(p+Z*r*.247,p+Z*r*.38,.123*r,c.gold[3],8)
