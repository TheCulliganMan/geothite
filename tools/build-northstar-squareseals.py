"""Bronze, vitreous enamel and paving stone insets for Minnesota's towns and landings."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Marks of a place")
c=HousePaint()

from northstar_yard import field_study


def flat(b,loop,z,ink,thickness=.066):
    if sum(x*v-y*u for (x,y),(u,v) in zip(loop,loop[1:]+loop[:1]))<0:
        loop=loop[::-1]
    b.prism([(x,y,z-thickness) for x,y in loop],Z*thickness,ink)


def wire(b,loop,z,r,ink,closed=False):
    points=[(x,y,z) for x,y in loop]
    if closed:
        points.append(points[0])
    b.bend(points,r,ink,6)


def pin(b,x,y,z,r,ink,n=10):
    b.bore((x,y,z-.096),(x,y,z+.034),r,ink,n,r*.831)


def bezel(b,ink):
    b.lathe((0,0,0),[(-.05,7.491,c.gold[0]),(.081,7.698,c.gold[2]),(.139,7.415,c.gold[5]),
                     (.141,6.924,c.gold[2]),(.102,6.712,ink),(.103,.001,ink)],32)
    b.hoop((0,0,.164),6.556,.116,c.gold[5],n=32,sides=6)
    for j in range(16):
        t=ray(j*pi/8+pi/16)*7.223
        pin(b,t.x,t.y,.193,.167,c.gold[6],6)


def framed(name,ink):
    b=Joinery(name,c)
    b.eased((0,0,.031),(13.628,13.211,.173),1.419,ink[1],n=3)
    b.eased((0,0,.114),(13.044,12.629,.093),1.262,ink[4],n=3)
    b.eased((0,0,.165),(12.425,12.108,.041),1.15,c.ivory[4],n=3)
    for s in (-1,1):
        b.eased((0,s*5.844,.219),(3.931,.639,.134),.316,ink[2],n=2)
        for k in (-1,1):
            wire(b,[(3.914*k,5.342*s),(5.37*k,5.342*s),(5.37*k,3.925*s)],.217,.231,ink[3])
            pin(b,k*4.598,s*4.511,.239,.314,c.gold[4])
    return b


def heart():
    b=framed("Care",c.plum)
    half=[(0,2.531),(.91,3.271),(1.795,3.673),(2.824,3.562),(3.904,2.66),
          (4.203,1.432),(4.045,.331),(3.468,-.842),(2.432,-2.121),(0,-4.218)]
    loop=half+[(-x,y) for x,y in half[-2:0:-1]]
    flat(b,loop,.284,c.plum[3],.113)
    wire(b,loop,.278,.176,c.plum[1],True)
    flat(b,[(-3.767,1.53),(-2.352,3.033),(-1.64,2.944),(-3.229,.498)],.327,c.plum[6])
    wire(b,[(.417,-3.376),(1.95,-1.941),(3.178,-.503)],.352,.121,c.red[2])
    b.finish()


def shop():
    b=framed("Shop",c.teal)
    arc=[(1.596*cos(i*pi/12),1.173+2.67*sin(i*pi/12)) for i in range(13)]
    wire(b,arc,.274,.444,c.teal[2])
    flat(b,[(-3.887,1.64),(-3.211,-3.782),(3.133,-3.782),(3.821,1.64)],.283,c.teal[3],.111)
    b.eased((0,1.287,.312),(8.236,1.046,.146),.294,c.teal[2])
    wire(b,[(-2.793,-2.941),(2.617,-2.941),(3.088,-.521)],.35,.124,c.teal[5])
    for k in (-1,1):
        pin(b,k*1.648,1.222,.396,.36,c.gold[5])
        b.eased((k*1.364,-.99,.361),(.699,2.151,.155),.332,c.teal[6])
    b.finish()


def cup_seal():
    b=framed("Cup",c.iris)
    b.eased((0,-3.764,.254),(5.321,.814,.147),.392,c.iris[2])
    b.eased((0,-2.701,.274),(1.373,2.663,.173),.22,c.iris[3])
    for s in (-1,1):
        pts=[(s*(2.392+1.606*cos(i*pi/9-pi/2)),.959+1.793*sin(i*pi/9-pi/2)) for i in range(10)]
        wire(b,pts,.318,.385,c.gold[3])
    flat(b,[(-2.617,3.293),(-2.356,.117),(-1.579,-1.255),(0,-1.939),(1.579,-1.255),
            (2.356,.117),(2.617,3.293)],.386,c.iris[2],.202)
    flat(b,[(-2.023,2.592),(-1.758,.186),(-1.12,-.828),(.661,-1.203),(1.058,2.592)],.42,c.iris[3])
    b.eased((0,3.121,.46),(6.04,.908,.142),.33,c.gold[4])
    wire(b,[(-1.473,2.231),(-1.247,.363),(-.661,-.357)],.456,.131,c.gold[5])
    b.finish()


def pine():
    b=Joinery("PineSeal",c)
    turn=Matrix.Rotation(pi/4,3,"Z")
    for j,(d,ink) in enumerate([(11.741,c.gold[1]),(11.358,c.gold[5]),(10.391,c.juniper[2])]):
        b.eased((0,0,.018+j*.065),(d,d,.151),.956,ink,turn=turn)
    b.box(0,-3.473,.241,1.111,2.791,.118,c.gold[4])
    for i in range(3):
        y=-2.817+i*2.041
        x=3.815-i*.831
        z=.291+i*.063
        flat(b,[(-x,y),(-x*.549,y+.356),(.0,y+3.751),(x*.549,y+.356),(x,y)],z,c.juniper[5],.09)
        flat(b,[(-x,y),(.0,y+3.751),(0,y+.364)],z+.035,c.gold[5-i%2])
        wire(b,[(-x,y),(0,y+.262),(x,y)],z+.041,.135,c.juniper[1])
    for s in (-1,1):
        pin(b,5.567*s,0,.277,.364,c.gold[5])
    b.finish()


def sail():
    b=Joinery("Sail",c)
    bezel(b,c.teal[3])
    b.box(0,1.671,.195,.372,7.646,.153,c.gold[5])
    flat(b,[(-5.15,-1.508),(-3.685,-3.462),(3.281,-3.462),(5.142,-1.508)],.234,c.sky[0],.125)
    wire(b,[(-5.15,-1.514),(5.142,-1.514)],.261,.275,c.gold[5])
    flat(b,[(-.66,4.743),(-4.87,-.492),(-.66,-.492)],.25,c.ivory[6],.143)
    flat(b,[(.66,3.717),(4.362,-.492),(.66,-.492)],.229,c.sun[4],.122)
    wire(b,[(-3.826,-4.237),(-2.07,-4.762),(0,-4.09),(1.98,-4.704),(3.972,-4.291)],.203,.196,c.teal[6])
    pin(b,0,5.491,.252,.261,c.gold[6])
    b.finish()


def wheel():
    b=Joinery("Millwheel",c)
    bezel(b,c.iron[3])
    for j in range(6):
        a=j*pi/3
        p=ray(a)
        q=Z.cross(p)
        b.bore(Z*.257+p*.934,Z*.257+p*5.541,.361,c.gold[5],6,.283)
        b.bore(Z*.252+p*5.292-q*1.363,Z*.252+p*5.292+q*1.363,.561,c.gold[2],6)
        for s in (-1,1):
            t=p*5.211+q*.837*s
            pin(b,t.x,t.y,.788,.184,c.gold[5],6)
    b.hoop((0,0,.292),4.666,.286,c.gold[3],n=32,sides=6)
    b.bore((0,0,.11),(0,0,.517),1.672,c.gold[4],12,1.465)
    pin(b,0,0,.602,.984,c.iron[1])
    pin(b,0,0,.686,.667,c.gold[6],6)
    b.finish()


def star():
    b=Joinery("NorthStar",c)
    b.hoop((0,0,.136),4.494,.234,c.gold[2],n=28,sides=7)
    for j in range(8):
        v=ray(j*pi/4)
        t=Z.cross(v)
        r=7.423 if j%2==0 else 6.476
        w=1.673 if j%2==0 else .771
        start=v*.655+Z*(.518 if j%2==0 else .169)
        delta=Z*.076
        tip=v*r+delta
        for s in (-1,1):
            side=t*w*s+v*1.673+delta
            pts=[start,tip,side] if s==1 else [start,side,tip]
            b.panel(pts,c.gold[3+2*(s==1)-j%2])
            b.panel([pts[1],pts[2],pts[2]-delta*2,pts[1]-delta*2],c.gold[0])
    b.bore(Z*.08,Z*.522,1.441,c.gold[2],16,1.42)
    pin(b,0,0,.602,1.015,c.gold[6])
    b.finish()


def rosette():
    b=Joinery("Rosette",c)
    for j in range(6):
        v=ray(pi/2+j*pi/3)
        t=Z.cross(v)
        loop=[(1.512,0),(2.996,-1.731),(5.168,-1.882),(6.672,-1.206),
              (7.248,0),(6.672,1.206),(5.168,1.882),(2.996,1.731)]
        shape=[(v*x+t*y).xy[:] for x,y in loop]
        flat(b,shape,.216,c.plum[4] if j%2 else c.red[3],.224)
        wire(b,shape,.212,.213,c.gold[4],True)
        wire(b,[(v*2.39).xy[:],(v*5.847).xy[:]],.251,.242,c.plum[1])
    b.bore(Z*.072,Z*.339,2.244,c.plum[1],18,2.044)
    b.hoop(Z*.348,1.771,.295,c.gold[5],n=18,sides=6)
    pin(b,0,0,.416,1.192,c.sun[4],8)
    b.finish()


def crossing():
    b=Joinery("Arch",c)
    for s in (-1,1):
        b.eased((s*12.776,.217,.092),(1.961,8.501,.285),.398,c.teal[2])
        b.eased((s*12.776,3.957,.247),(2.366,1.186,.167),.417,c.gold[4])
        b.eased((s*12.776,.163,.246),(.52,5.82,.189),.225,c.teal[5])
        for j in range(3):
            h=4.567+j*1.266
            b.eased((s*(9.612-2.271*j),-3.521+h/2,.139),(1.022,h,.282),.372,c.teal[3])
    span=[(i*1.6,.653+3.55*cos(i*pi/16)) for i in range(-8,9)]
    for h,z,ink in [(1.38,.279,c.teal[1]),(.932,.348,c.teal[4])]:
        flat(b,[(x,y-h) for x,y in span]+[(x,y+h) for x,y in span[::-1]],z,ink,.205)
    for s in (-1,1):
        wire(b,[(x,y+s*1.167) for x,y in span],.348,.219,c.gold[5])
    for x,y in span[1:-1:2]:
        pin(b,x,y,.423,.222,c.teal[6])
    b.eased((0,-3.386,.139),(28.256,1.139,.346),.424,c.gold[4])
    for i in range(5):
        x=(i-2)*5
        wire(b,[(x-2.13,-5.893),(x,-5.176),(x+2.131,-5.871)],.123,.419,c.teal[4+i%2])
    b.finish()


def braid():
    b=Joinery("Braid",c)
    for s in (-1,1):
        prev=None
        for j in range(65):
            t=j*pi/16
            y=cos(t)*2.315*s
            h=.145+.125*s*sin(t)
            band=b.verts((j*.48-15.36,y+off,h+dz) for off,dz in
                         [(-.718,-.07),(-.482,.08),(-.028,.131),(.515,.067),(.718,-.06)])
            if prev:
                for k in range(4):
                    ink=(c.gold if s==-1 else c.juniper)[[2,4,6,3][k]]
                    b.face([prev[k],band[k],band[k+1],prev[k+1]],ink)
            prev=band
    b.finish()


def pennants():
    b=Joinery("Pennants",c)
    wire(b,[(j*3.682,2.145+.075*j*j) for j in range(-4,5)],.137,.363,c.gold[2])
    for i in range(-2,3):
        x=i*5.965
        y=2.145+.216*i*i
        bottom=y-5.568
        pts=[(x-2.603,y),(x,bottom),(x+2.603,y)]
        flat(b,pts,.179,c.plum[3] if i%2 else c.sun[5],.194)
        flat(b,[(x,y),(x,bottom),(x+2.603,y)],.196,c.red[2] if i%2 else c.gold[3])
        wire(b,pts,.208,.213,c.plum[1])
        pin(b,x,y,.458,.417,c.gold[5])
    b.finish()


heart()
shop()
cup_seal()
pine()
sail()
star()
wheel()
rosette()
braid()
pennants()
crossing()
export(MODELS/"northstar_furnishings"/"squareseals.glb")
field_study(scene,source,studio,c,"squareseals",[("Care",-30,17),("Shop",-10,17),("Cup",10,17),
        ("PineSeal",30,17),("Millwheel",-30,0),("NorthStar",-10,0),("Sail",10,0),("Rosette",30,0),
        ("Arch",-19.763,-17.514),("Pennants",19.185,-13.159),("Braid",19.185,-21.165)],
    camera=(0,-53,132),focus=(0,0,0),area=(85,55),earth=c.wool[3],width=1360,height=922)
