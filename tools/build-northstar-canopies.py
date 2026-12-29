"""Glacier Line canopy, north-wall glass and the five station nameplates."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Glacier Line • stations")
c=HousePaint()

from northstar_housewares import channels
from northstar_rail import compass, enamel, studio_view


enamel(c)
t=c.tin
a=c.gold
i=c.iron


def roof():
    b=Joinery("Bay",c)
    # The masonry stops at 32, on the rear face of the rail bed.
    # Cover the coping with a lead cill and build the transom from it.
    for z,d,h,y,ink in [(31.829,5.584,1.917,1.68,t[1]),(32.849,5.953,.614,1.548,a[3]),
                        (33.311,5.359,.723,1.799,t[3]),(43.718,3.123,20.644,2.184,c.pane[2]),
                        (54.349,5.972,1.74,1.623,t[1]),(55.358,6.189,.665,1.602,a[4])]:
        b.box(0,y,z,31.999,d,h,ink)
    for x in (-15.023,15.023):
        b.eased((x,.442,43.5),(1.913,3.725,22.425),.527,t[2])
        b.front((x,-1.516,43.723),(.774,.515,19.042),.241,a[3])
        for z in (34.636,52.884):
            b.eased((x,.416,z),(1.95,4.749,1.863),.433,t[4])
            b.bore((x,-1.929,z),(x,-2.236,z),.444,a[4],9,.281)
    # Two-tier glass with a leaded sunburst above a row of warm panes.
    b.front((0,.442,43.117),(28.473,.838,19.268),.412,c.pane[1])
    for j in range(6):
        x=(j-2.5)*4.548
        b.front((x,-.053,38.679),(4.291,.421,8.713),.451,c.pane[4])
        b.front((x,-.341,40.183),(4.067,.2,5.052),.253,c.pane[5])
        b.front((x,-.469,40.411),(4.132,.177,.473),.146,t[2])
        b.front((x,-.359,36.101),(3.942,.176,1.714),.151,c.pane[3])
    b.front((0,-.431,43.313),(28.272,.759,1.021),.264,t[4])
    for j in range(12):
        arc=[]
        for k in range(5):
            h=(j+k/4)*pi/12
            arc.append((13.501*cos(h),43.448+8.589*sin(h)))
        b.relief([(0,43.448)]+arc,-.157,.079,c.teal[5 if j%3==2 else 4])
        b.bore((0,-.373,43.448),(arc[0][0],-.373,arc[0][1]),.182,t[2],6)
    for r,q,tone in [(1.,.392,a[3]),(.673,.274,t[1]),(.413,.317,a[5])]:
        b.bend([(13.501*cos(j*pi/24)*r,-.597,43.448+8.589*sin(j*pi/24)*r)
                for j in range(25)],q,tone,6)
    b.lathe((0,-.493,43.694),[(0,2.233,t[1]),(.341,2.16,a[5]),(.646,1.632,t[2])],14,-Y)
    compass(b,(0,-1.162,43.694),1.458,a)
    # Cantilevered glass awning. The forward edge is above the running
    # envelope and never has a supporting column on the passenger side.
    for x in (-14.914,14.914):
        path=[(x,-1.517,43.117),(x,-2.774,47.129),(x,-5.186,50.197),
              (x,-8.479,52.361),(x,-12.882,53.205)]
        b.bend(path,.574,t[3],7)
        for j in range(1,4):
            u,v,h=path[j]
            b.bore((u,v,h),(u,v,54.777),.224,a[3],6)
        b.bore((x,-1.628,54.423),(x,-13.916,53.658),.751,t[2],8)
        b.hoop((x,-4.209,51.518),1.879,.251,t[4],X,14,6)
    tilt=Matrix.Rotation(.069,3,"X")
    for x in (-12,-4,4,12):
        b.eased((x,1.073,55.961),(7.976,28.374,.87),.273,c.pane[4],n=1,turn=tilt)
    for x in (-15.683,-8,0,8,15.683):
        b.eased((x,1.073,56.481),(.581,28.428,.673),.15,t[3],n=2,turn=tilt)
    for z,w,h,y,tone in [(54.208,1.742,2.714,-13.168,t[2]),(53.151,2.052,.643,-13.651,a[3]),
                          (55.572,2.148,.701,-13.271,t[4]),(56.079,2.401,.478,-13.274,a[4])]:
        b.box(0,y,z,32,w,h,tone)
    b.front((0,-14.066,54.126),(24.176,.389,.976),.344,t[1])
    b.front((0,-14.343,54.152),(22.967,.259,.547),.217,c.cream)
    for x in (-13.614,13.614):
        b.bore((x,-14.073,54.138),(x,-14.522,54.138),.62,a[4],10,.373)
    b.finish()


def masonry():
    b=Joinery("Masonry",c)
    b.box(0,2.243,15.69,31.997,2.664,31.374,c.iron[3])
    for j in range(4):
        for x0,x1 in ([(-16,-8),(-8,8),(8,16)] if j%2 else [(-16,0),(0,16)]):
            b.front(((x0+x1)*.5,.748,1.714+j*3.655),(x1-x0-.069,1.259,3.536),
                    .248,c.iron[4+(j+int(x0/8))%2],n=1)
    for z,h,d,dye in [(1.427,2.873,3.409,t[1]),(3.052,.743,3.558,t[3]),
                      (15.375,1.833,3.461,t[3]),(16.366,.647,3.621,a[4]),
                      (30.713,1.112,3.579,a[3])]:
        b.box(0,3.624-d*.5,z,31.991,d,h,dye)
    for j in range(5):
        x=(j-2)*5.741
        b.front((x,1.051,23.281),(5.635,1.896,14.186),.428,c.pane[2])
        b.front((x,.261,23.053),(5.143,.353,12.226),.467,c.pane[3])
        b.front((x,.144,25.284),(4.908,.277,7.429),.409,c.pane[4])
        b.front((x,.141,25.261),(5.253,.282,.527),.096,t[1])
    for s in (-1,1):
        b.box(15.204*s,1.642,16.017,1.579,3.328,31.972,t[2])
        b.front((15.203*s,.182,21.781),(.579,.413,16.067),.166,a[3])
    b.finish()


def lantern():
    b=Joinery("Pendant",c)
    y=-9.488
    b.lathe((0,y,41.314),[(0,.528,t[1]),(.323,.982,a[4]),(.918,1.174,t[3]),
            (1.513,1.272,t[1]),(1.872,2.641,a[4]),(2.131,2.602,t[4]),
            (2.366,2.137,c.cream),(5.787,2.69,c.glaze),(6.137,3.329,a[5]),
            (6.737,3.712,t[3]),(7.316,3.473,t[4]),(8.864,1.147,t[2]),
            (9.473,.727,a[4]),(12.671,.428,t[2]),(13.617,1.883,t[3])],10)
    for j in range(5):
        p=Vector((0,y,43.446))
        v=ray(j*tau/5+pi/5)
        b.bore(p+v*2.178,p+v*2.72+Z*3.859,.179,t[1],6)
    b.finish()


def badge(name,ink,width):
    b=Joinery(name,c)
    y=-14.699
    z=51.944
    for s in (-1,1):
        for x in (width*.294,width*.429):
            u=s*x
            b.bore((u,-7.447,56.858),(u,y,54.227),.621,i[3],8)
    b.front((0,y,z),(width,2.457,14.674),2.373,ink[1],5)
    b.front((0,y-1.267,z),(width-.396,.982,14.034),2.167,a[3],5)
    b.front((0,y-1.699,z),(width-1.359,.55,13.286),1.889,a[5],5)
    b.front((0,y-2.083,z),(width-2.31,.668,12.492),1.596,ink[2],5)
    b.front((0,y-2.451,z),(width-3.375,.656,11.538),1.277,ink[3],5)
    pitch=(width-21.332)/len(name)
    channels(b,name,pitch,z,7.873,[(-17.449,.87,ink[1]),(-17.793,.68,c.pan[6])])
    for s in (-1,1):
        x=(width*.5-6.193)*s
        b.bore((x,-17.184,z),(x,-17.742,z),3.444,ink[1],16)
        compass(b,(x,-17.764,z),3.13,a)
        for k in (-1,1):
            b.bore((x,-17.437,z+4.538*k),(x,-17.717,z+4.538*k),.427,a[5],9)
    b.finish()


roof()
masonry()
lantern()
plates=[("WINONA",c.claret,74.117),("ST CLOUD",c.sky,87.293),
        ("STAPLES",c.oak,79.612),("DETROIT LAKES",c.juniper,119.047),("UNION DEPOT",c.tin,103.139)]
for name,ink,width in plates:
    badge(name,ink,width)
export(MODELS/"northstar_rail"/"canopies.glb")
pose=[("Bay",32*(j-3),0,0) for j in range(7)]
pose+=[("Pendant",x,0,0) for x in [-80,80]]
pose.append(("WINONA",0,0,0))
pose+=[("STAPLES",-63,-8,-20),("DETROIT LAKES",47,-8,-20),
       ("UNION DEPOT",-51,-16,-38),("ST CLOUD",51,-16,-38)]
studio_view(scene,source,studio,c,"canopies",pose,(16,-297,97),(0,-8,34),lens=45,
            width=1824,height=745,samples=15,ground=False)
