"""Tripod scopes, a chart desk and a lens calibration bench."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("West from the lantern gallery")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen
from northstar_marine import dial, wheel, lever, light, vent
from northstar_marine import compass, table_lamp


def scope(name,modern):
    b=Joinery(name,c)
    metal=c.iron if modern else c.gold
    body=c.ivory if modern else c.gold
    wood=c.iron if modern else c.ash
    base=Z*9.412
    for i in range(3):
        a=tau*i/3+1.317
        v=ray(a)
        left=ray(a+pi/2)
        foot=v*6.845+Z*.062
        joint=v*1.31+base
        for s in (-1,1):
            h=left*(s*.443)
            b.bore(foot.lerp(joint,.332)+h,joint+h,.343,wood[4],8,.415)
        b.bore(foot,foot.lerp(joint,.672),.374,wood[3],8,.439)
        for u in (0,.33,.428,.845):
            b.bore(foot.lerp(joint,u),foot.lerp(joint,u+.071),
                   .462 if u==0 else .891,metal[3],8)
        b.bore(foot.lerp(joint,.479),Z*4.552,.137,metal[2],8)
        b.bore(joint-left*.91,joint+left*.91,.449,c.iron[2],10)
        b.bore(joint+left*.826,joint+left*1.223,.295,c.gold[4],8)
    b.lathe((0,0,0),[(8.846,1.616,c.iron[2]),(9.332,2.021,metal[4]),(9.855,2.077,metal[3]),
               (10.266,1.792,c.iron[1]),(10.672,1.622,c.iron[3]),(10.939,1.67,metal[4]),
               (11.258,1.294,metal[3]),(12.443,1.153,c.iron[2])],20)
    hub=Vector((0,0,13.139))
    axis=Vector((.698,.774,.319)).normalized()
    t=Vector((axis.y,-axis.x,0)).normalized()
    u=axis.cross(t)
    b.lathe(hub,[(-7.301,.824,c.iron[1]),(-6.885,.923,c.iron[3]),(-6.226,.878,c.iron[2]),
        (-6.159,.709,metal[4]),(-5.118,.709,metal[4]),(-4.976,.971,metal[5]),
        (-4.573,1.193,metal[3]),(-4.068,1.193,c.iron[2]),(-3.868,1.345,metal[5]),
        (-2.471,1.358,metal[4]),(-2.301,1.582,c.iron[2]),(-1.961,1.662,metal[4]),
        (1.934,1.872,body[5]),(2.218,1.962,c.iron[2]),(2.545,2.096,metal[4]),
        (4.441,2.241,body[4]),(4.456,2.39,c.iron[2]),(4.997,2.392,metal[5]),
        (5.246,2.464,metal[3]),(6.723,2.533,c.iron[2]),(6.887,2.478,metal[5]),
        (6.889,2.231,metal[4]),(6.12,2.1,c.iron[1]),(6.183,1.94,c.sky[5]),
        (6.315,1.44,c.teal[3]),(6.384,.814,c.sky[2])],24,axis)
    for i in range(13):
        v=t*cos(tau*i/13)+u*sin(tau*i/13)
        b.bore(hub-axis*4.628+v*1.193,hub-axis*4.141+v*1.193,.085,c.iron[3],5)
    b.lathe(hub,[(-2.108,.62,c.gold[3]),(-1.921,.74,c.iron[3]),(1.866,.811,c.iron[2]),
                 (1.982,.958,metal[4]),(2.364,.961,metal[3]),(2.499,.741,c.iron[1]),
                 (2.707,.559,metal[5])],14,t)
    p=Z*10.145
    b.bore(p,p-axis*5.32+t*2.121,.207,metal[4],8)
    b.bore(p-axis*4.731+t*1.916,p-axis*6.64+t*2.346,.351,wood[3],10,.522)
    b.finish()


def chart():
    b=Joinery("Chart",c)
    bench(b,30.28,25.858,7.621,ink=c.walnut,wood=c.ash,top=c.oak)
    b.eased((0,0,7.746),(27.817,22.82,.244),1.225,c.juniper[2])
    journal(b,-5.782,-3.272,7.865,1.109,-.14,c.plum)
    compass(b,(7.621,-4.153,7.865),4.577)
    table_lamp(b,(8.708,6.674,7.856),1.18)
    for i in range(3):
        p=Vector((-11.479,4.561+i*1.966,8.836))
        v=Vector((12.246+i*1.722,.379,0))
        b.bore(p,p+v,.946,c.paper[3+i],14)
        for j in (.268,.817):
            b.bore(p+v*j,p+v*j+X*.659,1.061,c.red[3],12)
        b.bore(p-X*.026,p,.463,c.ash[2],10)
    pen(b,(1.961,-10.047,7.922),(.81,6.609,.076),c.iron)
    b.finish()


def calibrate():
    b=Joinery("Calibration",c)
    bench(b,30.116,23.482,7.643,ink=c.walnut,wood=c.ash,top=c.oak)
    frame(b,29.581,21.732,8.329,17.012,4.749)
    b.front((0,6.114,12.686),(26.363,.722,8.919),.448,c.juniper[1])
    dial(b,(-8.663,5.694,12.631),4.028,1.343)
    # A brass optical rule holds two sliding glass targets over the rack.
    for i in range(17):
        x=-2.54+i*.848
        b.box(x,5.409,14.132,.132,.653,2.717 if i%4==0 else 1.344,c.paper[5])
    for h in (10.397,11.647):
        b.bore((-2.685,4.713,h),(10.923,4.713,h),.287,c.gold[4])
    b.front((6.042,4.439,11.586),(1.471,.937,4.982),.278,c.plum[3])
    for y in (-6.629,.494):
        b.bore((-12.091,y,8.704),(11.972,y,8.704),.369,c.gold[4])
    for x in (-12.129,-5.986,5.336,12.042):
        b.eased((x,-3.029,8.189),(1.788,9.345,1.179),.399,c.iron[2])
        if abs(x)>10:continue
        b.bore((x,-2.934,8.475),(x,-2.934,12.671),.446,c.iron[2])
        p=Vector((x,-2.934,13.187))
        b.hoop(p,3.364,.409,c.gold[4],X,28)
        b.lathe(p,[(-.619,.873,c.teal[5]),(-.486,2.236,c.sky[6]),(-.184,3.201,c.sky[4]),
                     (.207,3.201,c.teal[3]),(.476,2.331,c.sky[6]),(.617,.886,c.teal[4])],24,X)
    b.finish()


def section():
    b=Joinery("ShoreModel",c)
    b.eased((0,0,.724),(31.28,15.589,1.419),.724,c.walnut[2])
    b.eased((0,0,1.318),(30.694,15.132,.771),.582,c.gold[3])
    b.eased((0,0,1.638),(30.091,14.511,.548),.61,c.teal[3])
    def bluff(x,y,w,d,h,k):
        ring=[(-.95,-.36),(-.71,-.89),(-.02,-1.),(.75,-.84),(1.,-.41),
              (.93,.86),(.76,1),(-.86,.97),(-1,.68)]
        foot=1.911
        lo=None
        for t,expand,ink in ((0,1.0,c.iron[1]),(.28,.919,c.ash[2]),(.356,.955,c.ash[4]),
                             (.423,.871,c.ash[3]),(.902,.826,c.ash[2+k%2]),
                             (.939,.892,c.juniper[1]),(1.,.854,c.juniper[3])):
            q=b.verts((x+a*w*expand,y+v*d*expand,foot+h*t) for a,v in ring)
            if lo:b.connect(lo,q,ink)
            lo=q
        b.face(lo,c.leaf[3])
        for i in range(2):
            b.eased((x+.412,y-d-.358-i*.561,1.989),(w*.933,.283,.17),.132,
                    c.sky[6] if not i else c.teal[4])
        return Vector((x,y,foot+h))
    for j in range(6):
        p=bluff(-11.451+j*4.36,2.552+.295*(j%3),3.217,4.423-.312*j,5.018-.782*j,j)
        if j<5:
            for k in range(3):
                q=p+Vector((k*1.394-1.441,.608*sin(j*2.453+k),0))
                b.bore(q,q+Z*2.223,.197,c.ash[2],6)
                s=1+.226*cos(k+j)
                for v in range(3):
                    b.bore(q+s*Z*(.447+.821*v),q+s*Z*(2.904+.611*v),s*(.97-.147*v),
                           c.juniper[v+1],7,.065)
    for j,(x,y) in enumerate(((-12.17,-3.312),(-6.927,-3.86),(-4.415,-2.841),
                              (1.315,-1.934),(4.716,-1.871),(10.923,-.288),(13.844,1.35))):
        bluff(x,y,1.654 if j!=6 else 1.165,1.257,1.266+.453*cos(j*2.62),j)
    for i in range(8):
        b.eased((12-i*3.63,-6.329+i%3*.399,1.953),(2.031,.252,.127),.111,c.sky[6])
    b.finish()


scope("CliffScope",False)
scope("BreakwaterScope",True)
chart()
calibrate()
section()
export(MODELS/"northstar_furnishings"/"optics.glb")
room_studio(scene,source,studio,c,"optics",[
    ("Calibration",-27.426,3.128,0),("CliffScope",.731,1.868,0,-.24),
    ("BreakwaterScope",15.616,-6.725,0,-1.641),("ShoreModel",34.986,5.333,0),
    ("Chart",-5.168,-21.621,0,.074)],camera=(51,-125,62),focus=(6,-5,7.673),
    lens=47,depth=90,wall=52,back=22,width=1475,height=842,samples=16)
