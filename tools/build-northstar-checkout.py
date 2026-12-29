"""Fluted elm counter, cast green scale, nickel-key register and change tray."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Corner shop • Made in Ely")
c=HousePaint()


def counter(crest):
    b=Joinery("TillStand" if crest else "TillRail",c)
    # Both long faces are finished. The clerk's side has shallow drawers.
    o,w,j,g=c.oak,c.walnut,c.juniper,c.gold
    b.box(0,0,.59,15.44,10.71,1.18,w[1])
    b.box(0,0,4.72,15.67,11.14,7.65,j[1])
    for h,d,t,paint in [(1.28,11.84,.62,w[3]),(1.69,11.61,.22,g[3]),
                        (8.29,11.67,.48,w[3]),(8.63,12.11,.26,o[5]),
                        (8.91,12.49,.35,w[2])]:
        b.eased((0,0,h),(15.955,d,t),.18,paint)
    for i in range(-6,7):
        x=i*1.09
        b.front((x,-5.589,4.87),(.984,.284,6.14),.309,j[3+i%2])
        b.box(x-.276,-5.747,4.82,.078,.044,5.19,j[5])
    for s in [-1,1]:
        b.front((7.517*s,-5.602,4.94),(.76,.68,6.91),.136,w[4])
        b.box(s*7.56,-5.96,4.826,.104,.072,5.659,o[5])
        b.box(s*7.826,0,4.961,.13,10.32,5.909,j[3])
        b.box(s*7.921,0,4.933,.063,9.32,5.123,j[2])
        for h in [3.33,6.541]:
            b.front((s*3.78,5.683,h),(7.18,.27,2.95),.17,w[4])
            b.front((s*3.78,5.868,h),(6.42,.18,2.29),.13,w[3])
            b.bend([(s*3.78+x,y,h) for x,y in [(-1,5.9),(-.89,6.38),(.89,6.38),(1,5.9)]],.124,g[4])
    b.eased((0,0,9.566),(15.993,13.628,1.274),.283,o[3])
    b.eased((0,0,10.187),(15.985,13.45,.22),.239,o[5])
    for i in range(5):
        b.box(0,i*2.178-4.443,10.306,15.836,.052,.025,o[3])
    b.bore((-7.983,-6.861,9.566),(7.983,-6.861,9.566),.126,g[5])
    if crest:
        # A North Star rosette cast into the central escutcheon.
        b.lathe((0,-5.669,4.898),[(0,2.824,g[1]),(.16,2.726,g[5]),(.281,2.461,j[1])],24,-Y)
        b.hoop((0,-5.916,4.898),2.594,.089,g[4],-Y,24)
        b.relief([(cos(i*pi/8)*(2.312 if i%4==0 else 1.724 if i%2==0 else .807),
                  4.898+sin(i*pi/8)*(2.312 if i%4==0 else 1.724 if i%2==0 else .807))
                  for i in range(16)],-5.94,.21,g[5])
        b.knob((0,-6.133,4.898),.411,c.red)
    else:
        for z in (2.472,7.334):
            b.bore((-6.863,-5.777,z),(6.863,-5.777,z),.065,g[4],7)
            for x in [-6.585,6.585]:
                b.knob((x,-5.805,z),.182,g)
    b.finish()


def register():
    b=Joinery("Register",c)
    o,w,j,g=c.oak,c.walnut,c.juniper,c.gold
    for z,d,h,ww,p in [(.232,8.4,.464,9.831,w[2]),(.529,8.056,.232,9.632,g[4]),
                        (1.248,7.943,1.296,9.35,j[1]),(2.093,8.21,.617,9.612,j[4])]:
        b.eased((0,.848,z),(ww,d,h),.586,p)
    b.front((0,4.899,1.254),(8.298,.213,1.094),.145,j[3])
    b.bend([(x,y,1.367) for x,y in [(-1.55,4.999),(-1.38,5.489),(1.38,5.489),(1.55,4.999)]],.148,g[4])
    for h,d,ww,paint in [(3.38,3.841,8.45,j[3]),(4.18,3.4,7.97,j[4]),(4.97,2.9,7.422,j[3])]:
        b.eased((0,-.775,h),(ww,d,2.068),.894,paint)
    b.front((0,-2.672,3.718),(6.912,.196,1.742),.651,g[4])
    b.front((0,-2.788,3.71),(6.51,.16,1.416),.609,j[1])
    for i in range(7):
        b.front(((i-3)*.813,-2.899,3.739),(.369,.128,.994-.131*abs(i-3)),.17,g[5],2)
    # Small geared indicator housing. The raised flag cards face the aisle.
    b.front((0,-.751,6.89),(8.252,2.07,3.954),1.398,j[1])
    b.front((0,-1.717,6.98),(7.798,.596,3.431),1.204,g[4])
    b.front((0,-2.013,6.761),(7.081,.248,2.399),.443,w[0])
    for i in range(4):
        x=(i-1.5)*1.602
        b.front((x,-2.168,6.754),(1.382,.138,1.967),.214,c.cream)
        for s in [-1,1]:
            b.box(x+s*.376,-2.246,6.798,.181,.039,1.348,j[1])
            b.box(x,-2.246,6.798+s*.616,.825,.039,.217,j[1])
    b.hoop((0,-1.883,8.427),.612,.158,g[5],-Y,16)
    for s in [-1,1]:
        b.lathe((s*3.879,-.651,4.438),[(0,.98,g[3]),(.472,.789,g[4]),(.546,.453,w[2])],16,X*s)
    b.bend([(4.349,-.65,4.438),(4.865,-.65,4.438),(5.019,.888,5.826),(5.991,.888,5.826)],.173,g[5])
    b.lathe((5.311,.888,5.826),[(0,.225,w[1]),(.131,.442,w[3]),(.746,.352,w[2]),(.857,.123,g[5])],12,X)
    for row in range(3):
        y=1.49+row*1.228
        z=3.766-row*.524
        b.eased((0,y,(z+1.978)*.5),(8.255,1.582,z-1.978),.243,j[2])
        for i in range(6):
            x=(i-2.5)*1.298
            ink=[c.red[4],c.wool[5],c.sun[4]][(row+(i==5))%3]
            b.lathe((x,y,z),[(0,.152,g[2]),(.276,.152,g[5]),(.351,.463,g[4]),
                              (.509,.476,g[6]),(.593,.369,ink)],10)
    b.finish()


def change():
    b=Joinery("Change",c)
    b.eased((-.921,-.124,.183),(8.79,5.31,.366),.878,c.walnut[2])
    b.eased((-.921,-.124,.452),(8.66,5.117,.278),.823,c.gold[5])
    b.eased((-.921,-.124,.534),(8.1,4.63,.234),.662,c.juniper[2])
    for i,(x,y,h) in enumerate([(-3.85,-1,2),(-3.66,.766,1),(-1.58,.212,3),
                                 (.33,-1.27,1),(1.015,.664,2)]):
        p=c.ivory if i in (0,1,4) else c.gold
        for j in range(h):
            b.lathe((x+j*.104,y,.653+j*.213),[(0,.638,p[2]),(.108,.719,p[5]),(.214,.668,p[4])],12)
        b.hoop((x+.104*(h-1),y,.655+h*.213),.497,.042,p[6],n=12,sides=5)
    for i in range(3):
        b.book((4.447,1.977,i*.437),(3.286,6.458,.429),[c.red,c.sky,c.sun][i],.045+(i-1)*.133)
    b.finish()


def scale():
    b=Joinery("Beam",c)
    j,g,r=c.juniper,c.gold,c.red
    b.eased((0,0,.335),(9.544,6.45,.67),.941,j[1])
    b.eased((0,0,.729),(9.124,6.03,.44),.889,j[4])
    b.eased((0,0,1.059),(8.786,5.659,.26),.756,g[4])
    b.front((0,-.47,3.262),(5.057,3.023,5.165),1.413,j[3])
    b.lathe((0,-1.166,3.735),[(0,2.715,j[1]),(.991,2.731,j[3]),
                             (1.162,2.52,g[5]),(1.298,2.349,c.paper[5])],28,-Y)
    b.hoop((0,-2.469,3.735),2.373,.146,g[4],Y,24)
    for i in range(17):
        a=(i-8)*pi/11
        x,z=1.872*sin(a),3.735+1.872*cos(a)
        b.bore((x,-2.498,z),(x*.843,-2.498,3.735+(z-3.735)*.843),.052 if i%4 else .109,j[1],6)
    b.relief([(-.244,3.791),(-.872,5.413),(.28,3.649)],-2.554,.14,r[4])
    b.knob((0,-2.694,3.735),.325,g)
    b.lathe((0,0,5.522),[(0,.91,g[2]),(.541,.827,g[5]),(1.295,.599,g[4]),(1.459,1.953,g[5]),
                         (1.656,2.668,g[3]),(2.68,4.802,g[4]),(2.88,4.869,g[6]),
                         (2.804,4.424,g[4]),(1.903,2.521,g[5]),(1.899,.163,g[5])],22)
    for i in range(5):
        a=i*tau/5
        p=Vector((cos(a)*2.257,sin(a)*2.257,8.958))
        b.lathe(p,[(z,r,c.red[min(i%3+h,6)]) for z,r,h in
                [(-1.346,.42,1),(-1.09,.956,1),(0,1.291,2),(.82,1.218,3),
                 (1.216,.731,4),(.931,.268,3)]],11)
        b.bore(p+.85*Z,p+1.649*Z+ray(a)*.314,.11,c.walnut[3])
        bead(b,p+1.327*Z,ray(a)*1.139+.47*Z,.363,[c.leaf[3],c.leaf[4]])
    b.finish()


counter(True)
counter(False)
register()
scale()
change()
export(MODELS/"northstar_furnishings"/"checkout.glb")
pieces=[]
for i,label in enumerate(["Beam","ledger","Register","Change","bell"]):
    x=16*(i-2)
    pieces.extend([("TillStand" if i==2 else "TillRail",x,0,0),(label,x,0,10.329)])
room_studio(scene,source,studio,c,"checkout",pieces,
            camera=(23,-104,65),focus=(0,0,9.04),lens=47,depth=56,back=21,wall=42,
            references={"stationery":["bell"],"library":["ledger"]})
