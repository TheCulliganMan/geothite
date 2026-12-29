"""Porches with a deep work bay. All dimensions are in native source pixels."""
from math import cos, sin, tau
from mathutils import Matrix, Vector

from northstar_districts import lamp, outline, shopdoor
from northstar_farmstead import brace
from northstar_housewares import Y, Z


def workshop(m,wall,trim,door,seed,*,wood="wood",eave=33.614,posts=True):
    """Recess the bench into the wall and tie it back to the front posts."""
    m.rect=(4.342,16.732,59.658,59.349)
    m.eave=eave
    m.house(wall,m.ledge,trim,mode=wood,seed=seed,arched=False,cornice=False)
    b,c=m.body,m.c
    m.bay(8.871,8.241,trim,z=8.711,h=14.243,y=12.433,bow=.612,n=2)
    shopdoor(b,m,24.,9.41,door,trim,z=1.757,glass=m.hot)
    b.box(24.,12.982,13.392,17.632,8.033,25.361,trim[2])
    for j in range(5):
        b.eased((24.,3.827+j*1.114,1.767),(16.791,1.05,.197),.067,c.ash[3+j%2])
    for u in (14.574,33.426,58.871):
        if u>50 and not posts:continue
        b.eased((u,6.611,(eave-3.54)*.5),(2.392,2.826,eave-3.528),.307,trim[4])
        b.eased((u,6.661,2.471),(3.364,4.068,4.872),.457,m.ledge[3])
        b.eased((u,6.618,5.146),(3.773,4.352,.792),.412,m.ledge[5])
        for z in (6.46,21.577,24.171):
            b.eased((u,6.588,z),(2.696,3.043,1.238),.294,trim[2])
            b.knob((u,5.094,z),.342,c.gold)
        for sign in (-1,1):
            if sign>0 and u>55:continue
            brace(b,(u,6.605,23.926),(u+sign*6.609,6.605,eave-4.014),
                  1.447,1.739,trim[3])
    lamp(b,m,33.413,5.166,15.911,m.tin)
    outline(b,m.s,(2.889,3.746,61.111,60.843),eave-2.291,1.722,trim[2],over=.716)
    outline(b,m.s,(2.479,2.624,61.521,61.823),eave-.716,1.044,trim[5],over=.832)
    for i in range(11):
        x=4.469+i*5.506
        b.eased((x,8.902,eave-3.047),(1.433,12.361,2.417),.348,trim[3])
        b.bore((x,2.863,eave-3.221),(x,2.532,eave-3.221),.439,c.ash[5],7)


def workbench(m,x,z,w,wood):
    b=m.body
    for side in (-1,1):
        for v in (2.776,11.893):
            b.eased((x+side*(w*.5-1.738),v,z*.465),(1.813,1.962,z*.951),.28,wood[3])
    for j in range(3):
        b.eased((x,3.275+4.044*j,z-.558),(w,3.896,1.116),.222,wood[4+j%2])
    b.eased((x,3.469,z-1.753),(w-1.416,1.085,1.482),.179,wood[2])
    for side in (-1,1):
        b.knob((x+side*(w*.5-1.738),2.003,z-1.793),.317,m.c.gold)


def glass_float(b,p,r,paint):
    c=b.c
    q=Vector(p)
    b.lathe(p,[(r*h,r*w,ink) for h,w,ink in (
        (-1.154,.125,c.iron[1]),(-.974,.223,c.gold[3]),(-.811,.596,c.ivory[4]),
        (-.488,.872,c.ivory[5]),(-.124,.994,c.ivory[6]),(-.083,1.034,c.iron[2]),
        (.034,1.037,c.iron[1]),(.091,.988,c.gold[4]),(.441,.895,paint[3]),
        (.782,.652,paint[4]),(.939,.351,paint[5]),(1.016,.19,paint[5]),
        (1.513,.156,paint[4]),(1.635,.185,c.gold[4]))],20)
    b.hoop(q+Z*(1.804*r),.214*r,.059*r,c.gold[3],axis=Y,n=12,sides=5)
    glint=q+Vector((-.32,-.858,.352))*r
    b.bore(glint,glint-Y*(.086*r),r*.102,c.ivory[6],9)


def bamboo(b,p,h,tilt,wrap,reel=True):
    """Split cane and a thumb-worn grip. Line threaded through four wire guides."""
    c=b.c
    b.origin=Vector(p)
    b.rotation=Matrix.Rotation(tilt,3,"Y")@Matrix.Scale(h/40,3)
    b.lathe((0.,0.,0.),[(0.,1.047,c.walnut[2]),(.649,1.081,c.iron[4]),
        (.808,.873,c.gold[4]),(3.264,.877,c.ash[4]),(4.347,.689,c.ash[3]),
        (5.537,.816,c.ash[4]),(8.641,.858,c.ash[4]),(9.183,.891,c.iron[3]),
        (9.818,.617,c.gold[4]),(21.441,.432,c.oak[4]),(39.963,.143,c.oak[5])],10)
    for v in (1.476,7.621,10.393,20.634,29.815,37.28):
        r=.932-.018*v
        b.bore((0,0,v),(0,0,v+.565),r,wrap[4],8)
    line=[(1.611,-.511,6.195)]
    for z in (13.366,23.895,32.598,39.931):
        r=.871-.018*z
        b.hoop((r*1.806,0,z),.846*r,.092,c.gold[4],n=10,sides=5)
        line.append((r*1.806,0,z))
    b.bend(line,.071,c.wool[5],5)
    if reel:
        p=Vector((1.874,.642,5.773))
        b.lathe(p,[(0.,1.871,c.iron[2]),(.451,2.176,c.iron[3]),(.638,2.129,c.gold[4]),
                    (.722,1.592,c.wool[4]),(1.461,1.613,c.wool[5]),
                    (1.557,2.088,c.iron[2]),(1.923,2.086,wrap[4]),
                    (2.059,1.691,c.gold[4]),(2.142,1.431,c.iron[2])],16,-Y)
        b.knob(p-Y*2.141,.468,c.gold)
        for j in range(6):
            a=j*tau/6
            u,v=p.x+.987*cos(a),p.z+.987*sin(a)
            b.bore((u,-1.487,v),(u,-1.593,v),.278,c.gold[3],6)
        b.bore((2.956,-1.462,5.253),(2.956,-2.718,5.253),.294,c.ash[5],8)
    b.origin=Vector()
    b.rotation=Matrix.Identity(3)
