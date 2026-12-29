"""North Shore lanterns, cast railings, stamped copper and masonry.

Local X=0 runs through the center of the native south-facing threshold.
Only the eight by four visual cells at the foot of a tower are solid.
"""
from math import cos, pi, sin, tau

import bpy
from mathutils import Matrix, Vector

from northstar_art import Work, aim, bead, light, preview, ray, reference_meshes
from northstar_housewares import X, Y, Z


def rotate(b,a=0,p=(0,0,0)):
    b.rotation=Matrix.Rotation(a,3,"Z")
    b.origin=Vector(p)


def rings(b,levels,n=8,phase=pi/8):
    # Dimensions are apothems. Flat sides face the four streets.
    last=None
    for z,r,ink in levels:
        line=b.verts(ray(i*tau/n+phase)*(r/cos(pi/n))+Z*z for i in range(n))
        if last:b.connect(last,line,ink)
        else:b.face(line[::-1],ink)
        last=line
    b.face(last,ink)


def panes(b,x,y,z,w,h,trim,lit=True,arch=True):
    c=b.c
    # Cream stone frames with a recessed sash. Trim repeats on side streets.
    top=z+h
    b.front((x,y,z+h/2),(w+1.46,1.64,h+1.24),.36,trim[1],2)
    b.front((x,y-.24,z+h/2),(w+.38,1.32,h+.4),.18,c.iron[1],2)
    b.box(x,y-.936,z+h/2,w,.126,h,c.sky[3])
    for s in (-1,1):
        b.box(x+s*(w+.72)/2,y-.68,z+h/2,.62,.87,h+.15,trim[5])
        for j in (0,1):
            b.box(x+s*w*.268,y-1.024,z+h*(.253+.49*j),w*.406,.116,h*.423,
                  (c.cream if s>0 else c.lit) if lit else c.sky[4+j])
    b.box(x,y-1.11,z+h/2,.294,.27,h,trim[4])
    b.box(x,y-1.11,z+h/2,w,.23,.34,trim[5])
    b.eased((x,y-.555,z-.24),(w+2.44,2.34,.63),.19,trim[4],n=2)
    if not arch:
        b.box(x,y-.64,top+.27,w+1.73,1.43,.64,trim[5])
        return
    r=w*.5
    fan=[(x+r*cos(i*pi/14),top+r*sin(i*pi/14)) for i in range(15)]
    b.relief(fan,y-.59,.376,c.sky[2])
    for j in range(1,4):
        a=j*pi/4
        b.bore((x,y-1,top),(x+r*cos(a),y-1,top+r*sin(a)),.108,trim[5],6)
    b.arch(x,y,top,r+.73,.81,1.17,trim[4],count=14)
    b.front((x,y-.52,top+r+.37),(1.07,1.63,1.17),.16,trim[6],2)
    b.box(x,y-.62,top,w+.32,1.34,.46,trim[5])


def entry(b,y,steel):
    c=b.c
    trim=c.iron if steel else c.juniper
    w=10.72
    b.front((0,y,10.1),(14.84,2.88,19.36),1.08,trim[1])
    b.front((0,y-.52,9.94),(12.74,2.31,17.97),.66,trim[3])
    b.front((0,y-1.469,9.92),(11.17,.71,17.29),.47,c.iron[1])
    b.front((0,y-1.816,9.84),(w,.22,16.68),.34,c.red[3])
    for s in (-1,1):
        b.front((s*2.331,y-1.939,5.144),(3.828,.334,5.46),.294,c.red[1])
        b.front((s*2.331,y-2.095,5.119),(3.258,.174,4.76),.227,c.red[4])
        b.box(s*6.658,y-1.173,9.89,.967,1.28,17.09,c.ivory[5])
        for z in (2.02,17.91):
            b.box(s*6.658,y-1.298,z,1.433,1.488,1.208,trim[4])
        for z in (3.12,15.59):
            b.box(s*4.967,y-2.1,z,.66,.3,.93,c.iron[2])
    p=Z*12.766-Y*(2.15-y)
    b.lathe(p,[(-.42,3.79,c.iron[1]),(.032,3.72,c.iron[2]),(.162,3.5,c.gold[2]),
               (.222,3.24,c.gold[5]),(.193,2.966,c.iron[1]),(.196,2.754,c.sky[3])],24,-Y)
    for i in range(8):
        a=i*tau/8
        t=p+3.428*(X*cos(a)+Z*sin(a))
        b.bore(t-Y*.159,t-Y*.302,.157,c.gold[6],6)
    for v in (Z,X):
        b.bore(p-v*2.797-Y*.226,p+v*2.797-Y*.226,.149,trim[5],7)
    b.front((4.198,y-2.143,8.653),(.76,.244,2.098),.318,c.gold[2])
    b.knob((4.198,y-2.266,8.986),.397,c.gold)
    for z,d,h,k in [(18.89,1.048,.89,3),(19.94,1.536,1.21,4),(20.75,1.721,.46,2)]:
        b.eased((0,y-.714,z),(12.88+2*d,1.15+d,h),.272,trim[k],n=2)
    for j in range(2):
        b.eased((0,-13.44+j*.515,.374+j*.726),(16.9-j*1.933,4.934-j*1.45,.747),.399,
                c.ivory[2+j],n=2)


def rail(b,z,r,ink,posts=16):
    c=b.c
    for j in range(posts):
        p=ray((j+.5)*tau/posts)*r
        b.bore(p+Z*z,p+Z*(z+6.791),.211,ink[2],7,.156)
        b.bore(p+Z*z,p+Z*(z+1.119),.374,ink[3],8,.279)
        b.bore(p+Z*(z+6.156),p+Z*(z+6.869),.261,c.gold[4] if j%2==0 else ink[3],7)
    for h,w in [(1.48,.119),(3.854,.126),(6.447,.196)]:
        b.hoop((0,0,z+h),r,w,ink[3],Z,posts*3,6)


def lantern(b,snow,z,pier):
    c=b.c
    frame=c.red if pier else c.iron
    roof=c.red if pier else c.juniper
    collar=c.ivory if pier else c.gold
    rotate(b,0,(0,0,z))
    b.lathe((0,0,0),[(-2.43,9.86,frame[1]),(-1.32,12.74,frame[2]),(-.743,13.81,frame[4]),
       (-.336,13.89,frame[2]),(0,13.67,frame[4]),(.18,12.72,frame[3]),
       (.183,9.88,frame[1]),(.645,9.57,frame[2]),(1.25,9.5,frame[4]),
       (1.539,9.52,collar[4]),(1.806,9.281,frame[1]),(1.81,6.62,c.iron[2]),
       (2.28,6.263,c.iron[2]),(2.284,5.122,c.gold[3])],48)
    if pier:
        b.lathe((0,0,0),[(2.19,5.45,c.iron[2]),(2.87,5.35,c.red[4]),
            (3.032,5.66,c.iron[2]),(4.61,4.96,c.iron[3])],28)
    rail(b,.14,13.267,frame)
    for j in range(12):
        a=(j+.5)*tau/12
        v=ray(a)
        b.bore(v*8.783+Z*1.524,v*8.783+Z*15.963,.285,frame[2],7,.211)
        for k in (1.597,14.812):
            b.bore(v*8.783+Z*k,v*8.783+Z*(k+1.044),.428,frame[4],8)
        b.bore(v*9.21-Z*5.65,v*12.42-Z*.934,.343,frame[2],7,.503)
    for h in [2.667,14.935]:
        b.hoop((0,0,h),8.79,.156,collar[3],Z,36,6)
    levels=[(15.693,9.034,frame[1]),(16.004,10.29,frame[3]),(16.453,10.4,frame[1]),
        (16.924,10.435,collar[4]),(17.169,10.227,roof[2]),(17.854,9.292,roof[4]),
        (20.036,6.322,roof[3]),(22.138,2.624,roof[3]),(22.598,1.812,roof[4])]
    b.lathe((0,0,0),levels,36)
    for j in range(12):
        a=(j+.5)*tau/12
        v=ray(a)
        b.bend([v*r+Z*(h+.039) for h,r,m in levels[4:]],.136,roof[5],6)
    b.lathe((0,0,0),[(22.39,2.16,frame[1]),(23.081,2.149,frame[4]),
       (23.398,1.134,frame[2]),(25.414,1.098,frame[3]),(25.473,1.818,collar[3]),
       (25.98,1.78,frame[1]),(26.694,.812,frame[4]),(27.051,.331,c.gold[5]),
       (32.878,.098,c.gold[5])],20)
    bead(b,Z*27.37,Z*1.722,.961,c.gold[3:5],14)
    b.bore(X*-4.86+Z*30.63,X*5.47+Z*30.63,.144,c.gold[5],7)
    b.relief([(-5.091,29.447),(-2.478,29.92),(-2.478,31.339),(-5.091,31.884),(-4.31,30.615)],
             .042,.162,c.gold[4])
    b.relief([(3.592,29.583),(6.31,30.622),(3.592,31.687)],.058,.186,c.gold[5])
    rotate(b)
    rotate(snow,0,(0,0,z))
    snow.lathe((0,0,0),[(17.651,9.881,c.ivory[3]),(18.206,9.71,c.ivory[5]),
        (20.451,6.341,c.ivory[6]),(22.611,2.597,c.ivory[6]),(22.8,1.458,c.ivory[5])],36)
    snow.hoop((0,0,6.599),13.267,.191,c.ivory[5],n=48,sides=6)
    rotate(snow)

def exhibit(scene,source,studio,c,name,height,pier,*,camera,focus,winter=False):
    lens="Pier" if pier else "Cliff"
    parts=[lens+"Prisms",lens+"Carriage"]
    refs=reference_meshes("fresnel",parts)
    for part in parts:
        obj=bpy.data.objects.new(part+" on the gallery",refs[part])
        studio.objects.link(obj)
        obj.location=(0,0,height)
        obj.scale=((.758 if pier else .423),)*3
        obj.rotation_euler.z=.13 if pier else -.18
    source.objects["Winter"].hide_render=not winter
    source.objects["Winter"].hide_viewport=not winter
    deck=Work("Jetty study")
    deck.box(6,-7,-2.14,135,48,4.,c.iron[2])
    for i in range(-5,6):
        for j in range(4):
            deck.box(i*12.18+j%2*6.09,-25.15+12*j,-.611,12.143,11.922,1.18,
                     c.ivory[5] if winter else c.ivory[1+(i*7+j)%2])
    deck.box(0,0,-3.59,2400,2400,.89,c.teal[2])
    obj=deck.finish(.13,2)
    source.objects.unlink(obj)
    studio.objects.link(obj)
    cam=bpy.data.objects.new("From the approach",bpy.data.cameras.new("From the approach"))
    studio.objects.link(cam)
    cam.location=camera
    cam.data.lens=52
    aim(cam,focus)
    scene.camera=cam
    scene.world=bpy.data.worlds.new("Superior")
    scene.world.color=(.317,.468,.596)
    f=Vector(focus)
    light("Low sun",f+Vector((-64,-73,83)),f,(1,.793,.567),127000,57)
    light("Lake",f+Vector((65,-51,23)),f,(.46,.732,1.),47500,76)
    light("Late sun",f+Vector((46,46,65)),f,(1,.67,.433),106000,51)
    preview(name,width=1016,height=1232,samples=16)
