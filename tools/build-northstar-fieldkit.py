"""Ranger's field displays and the weather room instruments."""
from math import cos, pi, sin, sqrt, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The weather study")
c=HousePaint()


def base(b,w,d,ink):
    b.eased((0,0,.335),(w,d,.671),.631,ink[2])
    b.eased((0,0,.756),(w-.145,d-.131,.239),.118,c.gold[4])
    b.eased((0,0,.969),(w-.469,d-.437,.309),.149,ink[4])


def tent():
    b=Joinery("tent",c)
    base(b,11.749,9.688,c.juniper)
    b.eased((0,0,1.134),(10.796,8.978,.276),.671,c.leaf[3])
    b.eased((0,0,1.468),(8.573,6.913,.486),.531,c.teal[3])
    b.relief([(-3.913,1.711),(0,8.646),(3.913,1.711)],3.267,6.608,c.sun[3])
    b.relief([(-2.474,1.681),(0,7.264),(2.474,1.681)],-3.281,.176,c.plum[0])
    b.relief([(-.137,6.864),(1.769,1.689),(2.608,1.681)],-3.393,.212,c.sun[5])
    b.box(.859,-3.606,1.775,2.682,1.328,.237,c.red[3],.146)
    for s in (-1,1):
        b.prism([(0,-3.672,8.718),(4.479*s,-3.672,1.992),(4.479*s,3.698,1.992),
                 (0,3.698,8.718)][::s],(0,0,.246),c.sun[5 if s==1 else 4])
        for k in (-1,1):
            b.bore((0,3.644*k,8.808),(4.473*s,3.644*k,1.931),.177,c.red[3],7)
            b.bore((s*2.873,2.514*k,4.608),(s*4.861,3.856*k,1.691),.077,c.ivory[5],6)
            b.bore((s*4.759,3.856*k,1.246),(s*5.114,3.856*k,2.349),.162,c.iron[3],7)
    b.bore((0,-3.901,8.864),(0,3.973,8.864),.224,c.ash[3],8)
    b.finish()


def house():
    b=Joinery("house",c)
    base(b,11.414,9.053,c.teal)
    b.eased((0,0,1.366),(10.434,8.314,.489),.416,c.wool[6])
    b.box(0,0,3.824,8.433,6.241,4.792,c.red[4])
    b.relief([(-4.232,6.213),(0,9.566),(4.232,6.213)],3.12,6.245,c.red[3])
    for s in (-1,1):
        b.prism([(0,-3.824,9.498),(5.082*s,-3.824,5.492),(5.082*s,3.851,5.492),
                 (0,3.851,9.498)][::s],(0,0,.762),c.teal[2])
        b.bore((0,-3.825,9.917),(s*5.088,-3.825,5.931),.244,c.ivory[5],7)
        for j in range(4):
            y=(j-1.5)*1.873
            b.bore((0,y,10.312),(s*5.102,y,6.187),.106,c.teal[4],6)
        b.box(s*3.954,-3.097,3.697,.461,.387,4.157,c.ivory[5])
        b.front((s*2.466,-3.163,4.286),(1.888,.389,2.192),.187,c.ivory[6],2)
        b.box(s*2.466,-3.343,4.343,1.38,.257,1.596,c.lit)
        b.box(s*2.466,-3.493,4.323,.186,.154,1.862,c.ash[3])
        b.box(s*2.466,-3.493,4.267,1.524,.154,.159,c.ash[3])
    b.box(2.773,1.235,9.256,1.531,1.554,3.155,c.walnut[4])
    b.box(2.773,1.235,10.876,1.861,1.876,.413,c.wool[4])
    b.front((0,-3.128,3.253),(2.227,.543,3.469),.171,c.wool[5])
    b.front((0,-3.408,3.184),(1.818,.291,3.257),.138,c.juniper[3])
    b.knob((.474,-3.528,3.128),.19)
    b.bore((0,-3.056,7.106),(0,-3.363,7.106),.784,c.ivory[4],12)
    b.bore((0,-3.299,7.106),(0,-3.461,7.106),.572,c.lit,12)
    b.finish()


def camera():
    b=Joinery("camera",c)
    b.front((0,.966,3.155),(10.913,5.339,6.214),.646,c.iron[2])
    b.front((0,.817,3.068),(11.216,5.137,5.219),.589,c.walnut[3])
    for i in [-1,1]:
        b.eased((0,.861,3.184+i*2.723),(11.304,5.433,.901),.611,c.iron[5])
        b.box(5.347*i,.866,3.339,.631,5.054,4.923,c.ash[3])
        b.hoop((5.443*i,.021,4.893),.486,.133,c.gold[3],Y,12,6)
    b.front((-3.817,-1.571,3.26),(2.438,2.608,4.524),.743,c.iron[1])
    for j in range(5):
        b.front((-3.812,-2.802,1.849+.692*j),(1.829,.231,.181),.069,c.iron[3],1)
    b.lathe((.638,-1.471,3.13),[(0,2.671,c.iron[2]),(.744,2.568,c.iron[3]),
          (.891,2.616,c.gold[5]),(1.452,2.529,c.iron[1]),(2.743,2.422,c.iron[2]),
          (3.046,2.241,c.iron[5]),(3.137,1.974,c.iron[1]),(3.013,1.769,c.iron[3]),
          (3.174,1.619,c.sky[1]),(3.337,1.124,c.teal[2]),(3.354,.947,c.iris[1])],24,-Y)
    for i in range(24):
        a=i*tau/24
        b.bore((.638+2.527*cos(a),-2.834,3.13+2.527*sin(a)),
               (.638+2.438*cos(a),-4.118,3.13+2.438*sin(a)),.112,c.iron[3],6)
    b.bore((1.371,-4.74,4.056),(1.371,-4.931,4.056),.334,c.sky[6],9)
    b.bore((.864,-4.781,4.491),(.864,-4.937,4.491),.14,c.ivory[6],8)
    b.relief([(-1.984,6.032),(-1.266,7.771),(2.603,7.771),(3.214,6.032)],
             2.741,4.341,c.iron[3])
    b.front((.638,-1.594,6.921),(2.513,.741,1.162),.146,c.iron[1])
    b.front((.638,-1.952,6.921),(2.072,.211,.898),.078,c.ivory[5])
    for s in (-1,1):
        b.lathe((4.045*s,.683,6.244),[(0,1.041,c.iron[2]),(.647,1.034,c.iron[3]),
                (.722,.961,c.iron[5]),(.931,.581,c.red[4] if s<0 else c.iron[3])],14)
    b.knob((4.278,-1.733,4.622),.414,c.red)
    b.finish()


def folded(glass):
    b=Joinery("glass" if glass else "map",c)
    b.eased((0,.541,.213),(11.863,9.641,.423),.263,c.ash[3])
    def point(x,y,h=0):
        v=.489 if glass else .681+abs((x/2.68+1)%2-1)*.847
        return Vector((x,y+.551,v+h))
    for i in range(4):
        u=(i-2)*2.679
        p=point(u,-4.237)
        q=point(u+2.68,-4.237)
        b.prism([p,q,q+Y*8.613,p+Y*8.613],Z*.156,c.paper[5-i%2])
        for y in (-4.046,4.178):
            b.bore(point(u,y,.226),point(u+2.667,y,.226),.068,c.red[3],5)
        for k in range(2):
            x=u+k*1.331
            z=1.16*cos(x*1.736)+.317*x
            b.bore(point(x,z,.204),point(x+1.334,1.16*cos((x+1.331)*1.736)+.317*(x+1.331),.204),
                   .178,c.sky[5],7)
            b.bore(point(x+.084,-3.362,.213),point(x+.084,3.494,.213),.037,c.paper[2],5)
    for j in range(13):
        x=-4.713+(.71*j)
        y=2.488+.419*sin(j*1.211)
        b.bore(point(x,y,.214),point(x+.247,y-.125,.217),.103,c.red[4],5)
    for x,y in [(-4.713,2.498),(-.641,-2.714),(3.432,2.746)]:
        b.bore(point(x,y,.131),point(x,y,.437),.414,c.red[4],10)
    if glass:
        b.hoop((-1.543,.678,1.314),3.01,.428,c.gold[4],Z,29,8)
        b.hoop((-1.543,.678,1.327),2.622,.127,c.sky[6],Z,29,6)
        b.bend([(-1.543+2.34*cos(i*.087+.817),.678+2.34*sin(i*.087+.817),1.289)
                for i in range(8)],.136,c.ivory[6],6)
        b.lathe((.678,-1.346,1.324),[(0,.513,c.gold[2]),(.593,.544,c.gold[4]),
                   (.733,.455,c.gold[5]),(1.934,.633,c.walnut[3]),(3.934,.653,c.walnut[4]),
                   (4.234,.718,c.gold[4]),(4.472,.489,c.gold[5])],13,Vector((.75,-.623,0)))
    else:
        b.hoop((3.833,-2.006,1.864),1.177,.188,c.gold[4],Z,17,7)
        b.bore((3.833,-2.006,1.272),(3.833,-2.006,1.898),1.171,c.ivory[6],17)
        for s,ink in [(-1,c.red[4]),(1,c.sky[3])]:
            b.prism([(3.572,-2.118,1.942),(4.105,-1.917,1.942),
                    (3.836-s*.621,-2.016+s*.907,1.942)][::s],Z*.077,ink)
    b.finish()


def weather(label):
    snow=label=="snow"
    wind=label=="wind"
    b=Joinery(label,c)
    pal=c.teal if snow else (c.juniper if wind else c.red)
    base(b,9.313,5.136,pal)
    x=0
    z=6.617
    b.bore((0,.492,1.063),(0,.492,6.73),.297,c.gold[3],11)
    if wind:
        for s in (-1,1):
            r=1.671-.186*s
            start=z+s*1.217
            curlz=start+s*r
            b.bore((-4.52,.113,start),(2.319,.113,start),.351,pal[5],9)
            b.bend([(2.246+r*cos(a),.113,curlz+s*r*sin(a))
                    for a in [-pi*.5+i*4.569/14 for i in range(15)]],.354,pal[5],8)
        b.front((0,.223,z),(1.661,1.311,5.936),.396,c.gold[4])
        b.bore((-4.96,-.652,z),(4.466,-.652,z),.197,c.gold[3],9)
        b.relief([(3.387,z-1.043),(5.474,z),(3.387,z+1.043)],-.178,.862,c.red[4])
        b.relief([(-4.933,z+.083),(-5.53,z+1.117),(-4.316,z+.928),(-3.672,z)],-.211,.662,c.red[4])
        b.knob((0,-.643,z),.569,c.iron)
    elif snow:
        b.lathe((0,1.237,z),[(0,4.307,c.iron[2]),(.461,4.669,pal[3]),(1.213,4.721,pal[4]),
                (1.411,4.379,pal[6]),(1.354,4.096,pal[2]),(1.397,.641,pal[3])],23,-Y)
        b.hoop((0,-.141,z),4.223,.188,c.gold[4],Y,24,6)
        for j in range(6):
            a=tau*j/6+pi*.5
            def p(u,v):
                return (cos(a)*u+sin(a)*v,-.523,z+sin(a)*u-cos(a)*v)
            b.bore(p(0,0),p(3.741,0),.198,c.ivory[5],7)
            for s in [-1,1]:
                b.bore(p(1.911,0),p(2.971,.928*s),.166,c.sky[7],7)
        b.knob((0,-.456,z),.588,c.teal)
    else:
        for j in range(12):
            a=tau*j/12
            def p(u,v):
                return (x+cos(a)*u+sin(a)*v,z+sin(a)*u-cos(a)*v)
            b.relief([p(2.651,-.763),p(5.139-j%2*.911,0),p(2.651,.763)],1.044,1.433,c.gold[4+j%2])
        b.lathe((0,1.314,z),[(0,2.615,c.ash[1]),(.247,3.13,c.gold[4]),(1.674,3.264,c.gold[3]),
            (1.963,3.01,c.gold[5]),(1.861,2.611,c.sun[4]),(1.81,.201,c.sun[5])],23,-Y)
        for j in range(11):
            a=j*tau/14-pi*.213
            u,v=p(2.113,0)
            m,n=p(2.488,0)
            b.bore((u,-.679,v),(m,-.679,n),.086,c.ash[3],5)
        b.bore((0,-.767,z),(1.411,-.74,z+1.411),.154,c.iron[2],7)
        b.knob((0,-.793,z),.4,c.red)
    b.finish()


def agate():
    b=Joinery("rock",c)
    base(b,10.578,6.642,c.walnut)
    ring=None
    for k,(y,r,ink) in enumerate([(2.69,.567,c.ash[3]),(2.038,.927,c.ash[3]),
            (.41,1,c.ash[2]),(-.761,.976,c.ash[4]),(-1.131,.891,c.plum[3]),(-1.194,.863,c.paper[5]),
            (-1.259,.751,c.red[3]),(-1.311,.691,c.sun[5]),(-1.384,.653,c.ivory[5]),
            (-1.42,.584,c.walnut[4]),(-1.463,.526,c.red[4]),(-1.552,.473,c.ivory[4]),
            (-1.231,.411,c.iris[5]),(.289,.387,c.iris[2])]):
        loop=[]
        for j in range(21):
            u=tau*j/21
            size=r*(.98+.079*cos(3*u)+.084*sin(5*u)+.054*sin(4.531*j))
            chip=.346*sin(4.491*j+k*1.212) if k<4 else 0
            x=4.962*size*cos(u)+size*.328+(1-r)*.721
            z=5.116+3.872*size*sin(u)+x*.23+chip
            loop.append((x,y+.489*(z-5.117)+chip,z))
        edge=b.verts(loop)
        if ring is None:
            b.face(edge[::-1],ink)
        else:
            grain=[c.ash[1+(j*7+3*k)%4] for j in range(21)] if k<4 else ink
            b.connect(ring,edge,grain)
        ring=edge
    b.face(ring,c.iris[1])
    for j in range(19):
        a=j*2.401
        u=1.424*sqrt(j/18)
        x=.447+cos(a)*u
        z=5.226+sin(a)*u*.839
        p=Vector((x,.364+.489*(z-5.117),z))
        axis=Vector((-.206*cos(a),-1,.35-.19*sin(a))).normalized()
        d=1.432+.714*sin(j*6.721)
        ink=c.iris if j%3 else c.sky
        b.bore(p,p+axis*d,.353,ink[3+j%3],6,.336)
        b.bore(p+axis*d,p+axis*(d+.434),.336,ink[5+j%2],6,.026)
    b.front((0,-2.697,1.914),(4.721,.653,1.876),.16,c.gold[3])
    b.front((0,-3.039,1.917),(4.184,.119,1.406),.131,c.paper[3])
    for j in range(2):
        b.box(0,-3.153,1.673+.527*j,2.861-j*.422,.132,.249,c.walnut[3])
    b.finish()


tent()
house()
camera()
folded(False)
folded(True)
agate()
for label in ("sun","snow","wind"):
    weather(label)
export(MODELS/"northstar_furnishings"/"fieldkit.glb")
items=[]
for i,label in enumerate(("tent","snow","sun","wind","house","camera","map","glass","rock")):
    x=(i-2)*16 if i<5 else (i-6.5)*16
    y=5 if i<5 else -12
    items.extend([("Hutch" if i<5 else "sideboard",x,y,0),(label,x,y-(1.219 if i<5 else 0),10.027)])
room_studio(scene,source,studio,c,"fieldkit",items,camera=(8,-108,86),focus=(0,-4,11.432),
            lens=50,wall=45,depth=51,back=16,width=1500,height=855,
            references={"cabinetry":["Hutch","sideboard"]})
