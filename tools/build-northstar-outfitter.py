"""North shore oar racks, netting and a painted model yacht."""
from math import cos, pi, sin, sqrt, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("In the boathouse")
c=HousePaint()


from northstar_outpost import paddle


def rack(b,wood):
    b.eased((0,1.313,.936),(15.693,11.813,1.873),.487,wood[2])
    b.eased((0,1.297,1.798),(15.969,12.329,.49),.171,wood[4])
    for i in range(5):
        b.box((i-2)*3.072,5.798,12.943,3.041,2.621,22.317,c.juniper[2+i%2])
    for j in (-1,1):
        b.eased((7.334*j,4.693,12.72),(.982,3.546,22.462),.141,wood[4],n=2)
        for z in (2.772,22.986):
            b.knob((7.334*j,2.972,z),.298)
    b.eased((0,4.976,24.242),(15.948,4.767,1.186),.282,wood[4],n=2)
    b.box(0,2.637,24.528,15.511,.346,.324,c.gold[4])
    b.box(0,1.799,2.861,15.924,1.287,1.726,wood[3])
    for i in [-1,1]:
        b.box(0,3.981,10.616+i*6.347,14.923,.831,.844,wood[4])


def oars():
    b=Joinery("oars",c)
    rack(b,c.ash)
    for s,pal in [(-1,c.red),(1,c.sky)]:
        paddle(b,s*.514,13.134,s*.922,1.599,pal)
        b.bore((s*3.221,3.226,8.131),(s*3.221,-1.457,8.131),.334,c.oak[4],10)
        b.knob((s*3.221,-1.444,8.131),.438)
        b.eased((s*5.046,-1.431,3.606),(2.174,3.294,3.147),.45,c.walnut[4])
    b.finish()
    b=Joinery("paddle",c)
    b.eased((0,0,.367),(11.974,4.719,.732),.373,c.oak[3])
    b.eased((0,0,.826),(11.719,4.346,.301),.148,c.gold[4])
    for x,h in [(-3.655,1.381),(2.811,6.786)]:
        b.bore((x,.227,.941),(x,.227,h+.815),.302,c.walnut[3],9)
    paddle(b,.874,5.206,-.194,.972,c.red)
    b.finish()


def nets():
    b=Joinery("nets",c)
    rack(b,c.oak)
    # The mesh stands out against the painted shipside planks.
    b.hoop((0,.325,16.584),5.242,.482,c.oak[4],-Y,26)
    b.hoop((0,.278,16.584),4.762,.154,c.wool[5],-Y,26,5)
    for s in [-1,1]:
        for j in range(-3,4):
            u=1.294*j
            v=sqrt(4.784**2-u*u)
            def point(t):
                return ((u+t)*.707,s*.089+.491,16.584+s*(u-t)*.707)
            b.bend([point(v),Vector(point(0))+Y*1.226,point(-v)],.084,c.wool[4],5)
    b.bore((0,.313,3.581),(0,.313,11.483),.415,c.ash[5],11)
    b.bore((0,.313,10.127),(0,.313,11.626),.521,c.gold[3],11)
    for s in [-1,1]:
        x=4.431*s
        b.bend([(x,.318,3.58),(x-.83,.291,7.494),(x+.671,.298,8.771),
                (x,2.882,15.272)],.136,c.wool[4],6)
        for j in range(3):
            b.lathe((x-j*.319,.259,4.321+j*1.541),[(0,.519,c.red[2]),
                    (.334,.827,c.red[4]),(.928,.845,c.ivory[5]),(1.244,.391,c.red[4])],10)
    for j in range(5):
        b.hoop((-.419,-1.17,2.374+j*.411),3.487-.151*j,.228,c.wool[2+j%2],Z,21,6)
    b.finish()


def yacht():
    b=Joinery("boat",c)
    b.eased((0,0,.439),(8.948,4.521,.875),.648,c.walnut[3])
    b.eased((0,0,.929),(8.664,4.257,.196),.091,c.gold[3])
    for s in [-1,1]:
        b.box(s*2.514,0,1.291,.714,2.947,.989,c.oak[4])
    def hull(z,w,d):
        return b.verts([(cos(i*tau/16)*w,sin(i*tau/16)*d*(1-.426*abs(cos(i*tau/16))),z)
                        for i in range(16)])
    last=hull(1.287,3.866,1.233)
    b.face(last[::-1],c.plum[2])
    for z,w,d,ink in [(1.788,4.915,1.481,c.red[3]),(2.13,5.249,1.628,c.ivory[5]),
                      (3.043,5.982,1.994,c.teal[2]),(3.217,5.911,1.96,c.gold[4])]:
        ring=hull(z,w,d)
        b.connect(last,ring,ink)
        last=ring
    b.face(last,c.oak[4])
    b.bore((-.223,0,2.715),(-.223,0,11.921),.168,c.ash[3],9)
    b.bore((-4.556,0,3.853),(.379,0,3.853),.114,c.oak[5],8)
    b.relief([(-.309,11.679),(2.183,11.006),(-.309,10.39)],.131,.234,c.red[4])
    for side,pal in [(-1,c.ivory),(1,c.sun)]:
        a=Vector((-.223+.311*side,0,4.019))
        q=a+X*(4.686*side)
        t=a+Z*(6.339-.851*(side==1))
        for j in range(6):
            u=j/6
            v=(j+1)/6
            p=a.lerp(q,u)-Y*(sin(pi*u)*.887)
            r=a.lerp(q,v)-Y*(sin(pi*v)*.887)
            b.prism([p,r,t][::side],Y*(-.143),pal[5-j//3])
            # Follow each face of the bellied cloth, including the seam
            # between the two adjoining panels.
            ink=c.red[4] if side==1 else c.teal[4]
            stripe=[p.lerp(t,.104),r.lerp(t,.104),r.lerp(t,.174),p.lerp(t,.174)]
            b.prism([v-Y*.111 for v in stripe[::side]],-Y*.089,ink)
        b.bore(t,q+X*side*.262-Z*1.048,.068,c.wool[2],5)
    b.finish()


def boots():
    b=Joinery("boots",c)
    for s in [-1,1]:
        yaw=s*.182
        x=s*2.354
        y=1.163+s*.385
        def loc(v,z):
            return (x-sin(yaw)*v,y+cos(yaw)*v,z)
        def slab(v,z,w,d,h,r,ink):
            b.eased(loc(v,z),(w,d,h),r,ink,turn=Matrix.Rotation(yaw,3,"Z"))
        slab(-1.173,.513,4.11,7.417,.759,1.433,c.juniper[1])
        for j in range(5):
            slab(1.54-j*1.336,.155,3.231,.694,.314,.234,c.juniper[2])
        slab(-1.173,.982,4.069,7.273,.398,1.467,c.leaf[4])
        slab(-1.174,1.677,3.961,7.14,1.375,1.513,c.sun[3])
        slab(-1.219,2.297,3.724,6.911,1.075,1.55,c.sun[4])
        slab(-.292,2.971,3.396,5.227,1.047,1.535,c.sun[4])
        b.lathe(loc(0,2.052),[(0,1.936,c.sun[3]),(2.178,1.836,c.sun[4]),
            (5.98,2.122,c.sun[4]),(6.062,2.165,c.sun[6]),(6.377,2.176,c.juniper[3]),
            (6.486,1.759,c.juniper[4]),(5.811,1.661,c.juniper[1]),(2.084,1.386,c.iron[0])],14)
        b.front(loc(-1.928,5.653),(2.131,.39,1.823),.282,c.ivory[5],2)
        b.front(loc(-2.101,5.657),(1.724,.197,1.483),.191,c.red[3],2)
        u,v,z=loc(-2.2,5.667)
        b.relief([(u-.544,z-.427),(u,z+.549),(u+.544,z-.427)],v+.072,.142,c.ivory[5])
        b.bend([loc(1.944,7.561),loc(2.117,8.974),loc(1.605,9.298),
                loc(1.221,9.036),loc(1.431,8.143)],.185,c.ash[2],7)
    b.finish()


def float_set():
    b=Joinery("float",c)
    b.eased((0,0,.364),(10.478,6.622,.7),.761,c.juniper[2])
    b.eased((0,0,.73),(10.188,6.407,.455),.651,c.juniper[4])
    for x,s,pal in [(-2.161,1.,c.red),(2.959,.612,c.sun)]:
        b.hoop((x,0,1.181),2.118*s,.313,c.wool[3],Z,16)
        b.lathe((x,0,.996),[(z*s,r*s,ink) for z,r,ink in [
            (0,1.281,c.sky[1]),(.547,2.216,c.ivory[4]),(1.691,2.877,c.ivory[5]),
            (2.562,3.038,c.ivory[6]),(2.703,3.101,c.iron[1]),(2.853,3.061,c.iron[2]),
            (3.754,2.851,pal[4]),(4.786,2.203,pal[4]),(5.571,.762,pal[5]),
            (6.571,.589,pal[3]),(6.835,.788,pal[4]),(7.226,.761,pal[4])]],18)
        b.hoop((x,0,1.096+7.685*s),.611*s,.147*s,c.gold[4],Y,10,6)
    b.finish()


def tackle():
    b=Joinery("bait",c)
    b.eased((0,0,1.387),(11.396,7.526,2.771),.691,c.teal[3])
    b.eased((0,0,2.653),(11.823,7.946,.436),.489,c.teal[5])
    b.eased((0,0,2.864),(11.426,7.631,.098),.36,c.iron[1])
    b.front((0,3.661,6.172),(11.731,1.021,7.741),.787,c.teal[3])
    b.front((0,3.117,6.441),(10.391,.294,6.242),.417,c.teal[1])
    for s in (-1,1):
        b.front((s*2.972,-3.806,1.88),(1.214,.534,1.76),.215,c.gold[4])
        b.front((s*2.972,-4.075,1.81),(.777,.251,.763),.192,c.iron[2])
        b.box(s*1.771,-.219,3.147,.271,6.361,.817,c.ivory[3])
        b.box(s*2.971,3.133,2.934,2.261,.894,.637,c.gold[3])
        b.bore((s*2.826,-3.965,1.307),(s*2.826,-4.897,1.307),.227,c.iron[1],8)
    b.bore((-2.859,-4.899,1.307),(2.859,-4.899,1.307),.362,c.iron[2],9)
    for j,pal in enumerate([c.red,c.sun,c.teal]):
        x=(j-1)*3.376
        b.hoop((x,2.546,8.276),.411,.092,c.gold[4],Y,12,6)
        b.bore((x,2.881,8.512),(x,2.124,8.512),.194,c.gold[5],8)
        b.lathe((x,2.428,4.985),[(0,.152,c.gold[4]),(.918,.871,pal[3]),(1.476,1.014,pal[5]),
                 (1.986,.912,c.ivory[6]),(3.147,.179,pal[4])],12)
        b.bend([(x,2.418,5.112),(x,2.392,4.293),(x+.498,2.391,3.992),
                (x+.943,2.446,4.475)],.095,c.iron[5],6)
        for i in range(3):
            b.lathe((x,-2.156+i*1.791,3.045),[(0,.541,c.gold[3]),(.398,.86,c.ivory[5]),
                    (1.124,.687,pal[3+i%2]),(1.443,.346,pal[4+i%2])],11)
    b.finish()


def reel():
    b=Joinery("reel",c)
    b.eased((0,0,.517),(10.953,6.073,1.034),.644,c.ash[3])
    b.eased((0,0,1.056),(10.682,5.818,.328),.146,c.gold[4])
    b.front((0,.744,2.212),(6.175,2.814,2.638),.572,c.iron[2])
    z=5.312
    b.lathe((0,2.12,z),[(0,3.68,c.iron[3]),(.28,4.311,c.gold[4]),(1.044,4.232,c.juniper[3]),
            (1.229,3.321,c.iron[3]),(3.523,3.312,c.wool[4]),(3.744,4.282,c.juniper[4]),
            (4.268,4.288,c.juniper[3]),(4.472,3.9,c.gold[4]),(4.627,3.434,c.juniper[2]),
            (4.663,2.908,c.juniper[3]),(4.822,1.29,c.gold[3]),(5.351,1.152,c.gold[4]),
            (5.454,.612,c.gold[5])],23,-Y)
    for j in range(8):
        a=tau*j/8
        b.bore((2.549*cos(a),-2.51,z+2.549*sin(a)),(2.549*cos(a),-2.657,z+2.549*sin(a)),
               .606,c.iron[0],9)
        b.hoop((0,1.094-.318*j,z),3.314,.144,c.wool[5],Y,20,6)
    b.bend([(0,-3.321,z),(-2.751,-3.417,z+.944),(-3.815,-3.622,z+1.412)],.391,c.iron[3],7)
    b.lathe((-3.824,-3.424,z+1.364),[(0,.385,c.gold[3]),(.427,.742,c.oak[5]),
        (1.413,.813,c.ash[4]),(1.814,.52,c.ash[5])],10,-Y)
    b.finish()


oars()
nets()
yacht()
boots()
float_set()
tackle()
reel()
export(MODELS/"northstar_furnishings"/"outfitter.glb")
items=[("oars",-24,6,0),("nets",24,6,0)]
for i,name in enumerate(("boat","float","boots","paddle","reel","bait")):
    x=[-8,8,-24,-8,8,24][i]
    y=6 if i<2 else -13
    items.extend([("Mariner" if i<2 else "sideboard",x,y,0),(name,x,y-(1.219 if i<2 else 0),10.027)])
room_studio(scene,source,studio,c,"outfitter",items,camera=(13,-89,77),focus=(0,-4.111,11.751),
            lens=48,wall=41,depth=49,back=16,width=1504,height=907,
            references={"cabinetry":["Mariner","sideboard"]})
