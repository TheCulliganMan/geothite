"""River stone, maple beams and a set of five lamps on forged arms."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Banked coals in the North Shore cabin")
c=HousePaint()



from random import Random
from northstar_art import paint, ramp
from northstar_masonry import flag

r=Random(340472)
rock=ramp("Beachstone","312128 4b3733 644e46 6f5f56 856e5a 84766c 998778 a9957e bcab96",.84)
coal=paint("Coal light","ff4310",.76,0,1.373)
apricot=paint("Firelight","ff8414",.63,0,2.409)




def painting(b):
    b.front((0,-.79,24.849),(16.216,2.331,11.886),.423,c.walnut[2])
    b.front((0,-2.026,24.849),(15.732,.721,11.446),.391,c.oak[4])
    b.front((0,-2.468,24.849),(14.631,.381,10.317),.264,c.gold[3])
    b.front((0,-2.648,24.849),(13.993,.319,9.814),.147,c.sky[2])
    # Golden flowers and burgundy buds in an ironstone vessel.
    for s in (-1,1):
        for i in range(3):
            p=Vector((s*(2.921+i*.736),-2.902,23.929+i*.994))
            b.bore((0,-2.981,22.184),p,.132,c.juniper[4],6)
            bead(b,p-Vector((1.219*s,0,.76)),Vector((1.559*s,0,.302)),.411,
                 [c.leaf[3],c.leaf[4]],7)
            if i>0:
                bead(b,p,Vector((s*.186,0,.71)),.377,[c.plum[4],c.red[5]],8)
    for i,(x,z,size) in enumerate([(-2.253,26.029,1.483),(.244,27.583,1.208),(2.073,25.666,1.322)]):
        b.bore((0,-2.898,21.85),(x,-2.977,z),.149,c.leaf[4],6)
        for j in range(7):
            a=tau*j/7
            d=Vector((cos(a),0,sin(a)))*size
            p=Vector((x,-3.127,z))
            bead(b,p+d*.177,d*.977,.319*size,[c.sun[3],c.sun[5]] if i!=1 else [c.plum[4],c.red[6]],6)
        b.bore((x,-2.886,z),(x,-3.691,z),size*.428,c.walnut[3],10)
    b.relief([(-1.003,20.64),(-1.913,21.773),(-1.75,22.476),(-1.234,23.35),
              (-1.439,23.842),(1.439,23.842),(1.234,23.35),(1.75,22.476),
              (1.913,21.773),(1.003,20.64)],-2.877,.591,c.ivory[4])
    b.front((0,-3.557,21.953),(3.627,.278,.594),.197,c.teal[5])


def surround():
    b=Joinery("Hearth",c)
    b.box(0,4.373,15.832,31.997,7.151,31.664,rock[2])
    for s in (-1,1):
        x=11.978*s
        b.box(x,-.933,8.236,7.76,8.997,16.452,rock[2])
        for i in range(4):
            a=8.2
            for j in range(1+(i%2)):
                edge=11.801+s*.548 if j==0 and i%2 else 15.982
                flag(b,*sorted((s*a,s*edge)),-6.391,2.117+3.162*i,5.233+3.162*i,r.randrange(3,9),rock,r)
                a=edge
    b.box(0,-2.082,15.196,31.914,6.524,2.911,rock[2])
    for j in range(5):
        flag(b,-15.983+j*6.393,-9.597+j*6.393,-6.214,14.351,16.85,r.randrange(4,8),rock,r)
    for i in range(4):
        x=-15.967
        n=5+i%2
        for j in range(n):
            end=-15.967+31.934*(j+1)/n+(r.uniform(-1.389,1.459) if j!=n-1 else 0)
            flag(b,x,end,-.319,19.027+i*3.119,22.122+i*3.119,r.randrange(3,8),rock,r)
            x=end
    b.eased((0,-.111,.978),(31.991,15.725,1.956),.318,rock[4])
    for i in range(4):
        b.eased(((i-1.5)*7.988,-1.593,2.032),(7.943,12.792,.714),.371,rock[6+i%2])
    # A deep, sooted interior behind the arched cast iron throat.
    b.front((0,.242,8.091),(16.86,1.813,11.819),1.319,c.iron[0])
    b.box(0,-3.141,2.484,16.158,7.683,.482,c.iron[1])
    for s in (-1,1):
        b.eased((s*8.196,-3.128,6.673),(1.419,6.739,8.991),.364,c.iron[2])
        b.eased((s*8.183,-5.921,10.493),(1.852,1.809,.957),.336,c.gold[3])
    def curve(x,shift):
        return 10.769+3.209*(1-(x/8.426)**2)+shift
    for i in range(11):
        x=-8.649+i*1.572
        a,z=x+.031,x+1.542
        b.relief([(a,curve(a,-.557)),(z,curve(z,-.557)),(z,14.417),(a,14.417)],
                 -.644,5.478+(i==5)*.456,rock[4+(i*7)%4])
    b.bend([(x,-6.347,curve(x,-.496)) for x in [(j-8)*1.017 for j in range(17)]],
           .381,c.iron[2],7)
    for z,w,d,h,mat in [(16.491,31.454,12.471,.712,c.walnut[2]),
                         (17.118,31.724,13.364,.688,c.walnut[4]),
                         (18.097,31.996,14.739,1.577,c.ash[4]),
                         (18.968,31.882,14.487,.478,c.ash[5])]:
        b.eased((0,.013,z),(w,d,h),.262,mat)
    for s in (-1,1):
        b.bend([(s*12.057,-5.238,13.382),(s*12.057,-7.26,16.568)],.624,c.walnut[3],6)
        b.bore((s*12.057,-7.203,17.769),(s*12.057,-7.709,17.769),.337,c.gold[3],8)
    b.box(0,3.491,31.542,31.981,8.821,1.323,c.walnut[3])
    painting(b)
    b.finish()



def fire():
    b=Joinery("Coals",c)
    for j in range(11):
        x=(j-5)*1.212
        b.bore((x,-6.111,2.967),(x,-1.357,2.977),.182,c.iron[3],6)
        bead(b,Vector((x,-5.7,3.091)),Z*.829,.691,[coal,apricot],7)
    for s in (-1,1):
        b.lathe((s*5.84,-6.472,2.327),[(0,.782,c.iron[3]),(.424,.822,c.iron[2]),(.893,.413,c.iron[3]),
                                      (3.238,.376,c.iron[2]),(3.632,.78,c.gold[2]),
                                      (4.223,.666,c.gold[3]),(4.507,.291,c.gold[4])],10)
    b.bore((-6.533,-6.336,3.596),(6.533,-6.336,3.596),.328,c.iron[3],8)
    for j in range(3):
        p=Vector(((-1)**j*4.623,-5.282+.691*j,4.36+.83*j))
        q=Vector((-p.x,-2.348,4.321+.78*j))
        v=(q-p).normalized()
        b.bore(p,q,1.057-j*.076,c.walnut[1+j%2],9)
        b.bore(p+v*.02,p-v*.206,.819-j*.076,c.oak[3],9)
        b.bore(p-v*.198,p-v*.226,.469-j*.062,c.walnut[4],8)
    for j,(x,h,side) in enumerate([(-4.255,4.817,.933),(-1.946,5.819,-.712),(.591,6.999,1.349),
                                   (3.186,4.844,.935),(4.831,3.425,-.528)]):
        for i,mat in enumerate([coal,apricot,c.cream]):
            y=-4.217-.762*i+.276*(j%2)
            z=4.648
            r=1.571-.398*i
            t=h*(1.-.233*i)
            b.relief([(x-r*.322,z),(x-r,z+t*.216),(x-r*.734,z+t*.379),
                      (x+side*.431-r*.66,z+t*.702),(x+side,z+t),
                      (x+r*.44+side*.367,z+t*.682),(x+r,z+t*.379),(x+r*.795,z+t*.098),
                      (x+r*.49,z)],y,.786,mat)
    b.finish()



def chandelier():
    b=Joinery("Chandelier",c)
    b.box(0,6.524,15.77,31.981,2.802,31.533,c.walnut[2])
    for i in range(9):
        b.eased((((i%2)-.5)*.062,4.337,1.709+i*3.314),(31.917,2.087,3.196),.337,c.ash[3+i%2])
        b.box(0,3.268,i*3.314+.351,31.929,.274,.263,c.walnut[3])
    for s in (-1,1):
        x=s*13.658
        b.eased((x,2.761,15.336),(4.651,5.925,30.643),.342,c.walnut[4])
        b.box(x,-.197,15.526,2.184,.457,30.769,c.ash[4])
        for z in (1.589,25.733):
            b.eased((x,2.754,z),(4.776,6.528,1.656),.328,c.iron[2])
            b.bore((x,-.469,z),(x,-.913,z),.418,c.gold[3],8)
        b.bore((s*12.842,.823,22.547),(s*6.692,.823,29.584),1.293,c.walnut[3],6)
    for z,h,d,mat in [(.66,1.324,7.707,c.walnut[3]),(1.582,.637,8.034,c.oak[4]),
                      (29.658,2.398,8.114,c.walnut[3]),(31.231,1.649,8.381,c.walnut[4])]:
        b.eased((0,7.957-d*.5,z),(31.983,d,h),.286,mat,n=2)
    b.eased((0,1.488,30.868),(3.43,9.727,2.421),.331,c.walnut[3])
    b.lathe((0,-2.431,28.598),[(0,.767,c.iron[3]),(.469,1.223,c.gold[4]),(1.096,1.665,c.iron[2])])
    for j in range(4):
        b.hoop((0,-2.431,27.99-j*1.208),.751,.19,c.iron[3],-Y if j%2 else X,12,6)
    b.lathe((0,-2.431,11.936),[(0,.442,c.gold[4]),(.826,1.338,c.gold[3]),
                                (1.524,1.425,c.gold[4]),(2.147,.69,c.iron[2]),
                                (2.608,1.071,c.iron[3]),(3.346,1.012,c.gold[3]),
                                (3.958,1.713,c.gold[4]),(4.268,1.717,c.iron[3]),
                                (4.915,.797,c.iron[2]),(8.928,.427,c.iron[2]),(9.259,.776,c.gold[4]),
                                (9.882,.773,c.gold[3]),(10.448,1.217,c.iron[3]),(10.909,.858,c.iron[2]),
                                (11.589,.34,c.gold[4])],16)
    for i in range(5):
        a=tau*i/5-pi*.5
        x,y=10.391*cos(a),3.858*sin(a)
        def p(d,z):
            return Vector((x*d,-2.431+y*d,z))
        b.bend([p(d,z) for d,z in [(0,15.949),(.283,15.581),(.59,14.931),(.79,15.037),
                                    (.937,15.64),(1,16.414),(1,17.163)]],.396,c.iron[2],8)
        b.bend([p(d,z) for d,z in [(.93,16.171),(.851,17.11),(.649,17.48),(.531,17.242),(.51,16.784)]],
               .192,c.gold[3],6)
        b.lathe(p(1,16.916),[(0,1.385,c.gold[2]),(.256,1.574,c.gold[4]),(.637,1.651,c.gold[3]),
                               (.873,1.172,c.gold[4]),(1.058,.831,c.iron[3]),(1.438,.988,c.iron[2]),
                               (1.683,.94,c.gold[4]),(2.076,.987,c.lit),(4.938,1.041,c.cream),
                               (5.316,.919,c.cream),(5.45,.616,c.lit)],12)
        bead(b,p(1,22.246),Z*1.648,.525,[c.lit,c.cream],9)
    b.finish()


surround()
fire()
chandelier()
export(MODELS/"northstar_furnishings"/"hearth.glb")
room_studio(scene,source,studio,c,"hearth",[("Chandelier",-16,0,0),("Hearth",16,0,0),("Coals",16,0,0)],
            camera=(10,-94,49),focus=(0,-.66,15.466),lens=49,wall=47,depth=42,
            back=11,width=1450,height=906,samples=20)
