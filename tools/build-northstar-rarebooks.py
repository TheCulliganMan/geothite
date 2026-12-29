"""Mill City. Book cases, half-bound atlases and linen hangers."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Marbled papers")
c=HousePaint()


o=c.oak
t=c.walnut
g=c.gold
racks=(c.juniper,c.red,c.iris,c.plum,c.teal,c.sun,c.oak,c.sky)


def carcass(b,w,z):
    for h,r,d,dz,m in ((.458,.83,20.714,.916,t[1]),(1.141,.361,21.137,.714,t[4]),
                       (1.687,.12,21.57,.362,g[3]),(5.117,.667,20.012,6.661,t[3]),
                       (8.614,.321,21.067,.481,o[2]),(9.128,.134,21.676,.633,o[5])):
        b.eased((0,0,h),(w-r,d,dz),.463,m,n=2)
    for s in (-1,1):
        for j in range(2):
            a=(w*.245-.125)*s
            b.drawer(a,-10.172,3.561+j*3.174,w*.486-1.494,3.163,t,2)
            b.front((a,-10.619,3.608+j*3.171),(4.844,.363,1.716),.191,g[3])
            b.box(a,-10.877,3.609+j*3.171,4.139,.158,1.109,c.paper[4])
            b.box(a,-10.983,3.608+j*3.171,3.172,.141,.323,t[2])
        b.eased(((w*.5-1.184)*s,-9.936,5.117),(1.511,1.494,6.841),.192,o[3])
        b.eased(((w*.5-1.667)*s,.888,9.411+(z-9.411)*.5),
                (2.079,16.437,z-9.411),.241,t[4])
        b.front(((w*.5-1.666)*s,-7.482,9.547+(z-9.411)*.5),
                (1.011,.71,z-10.769),.44,o[3])
    b.box(0,8.424,.5*(9.379+z),w-4.977,1.217,z-9.327,t[1])
    b.eased((0,.782,z-.43),(w-.451,17.659,1.142),.463,t[3])
    b.eased((0,.782,z+.359),(w-.1,18.54,.638),.361,o[4])
    b.eased((0,.782,z+.807),(w-.653,18.116,.222),.284,g[3])


def hanging(b):
    # Three pairs of paste papers on a dipping line. Curl at the bottom
    # reveals the unprinted face. Pattern bands follow the paper surface.
    for s in (-1,1):
        b.lathe((14.079*s,5.823,30.752),[(0,1.318,g[2]),(.519,1.341,g[4]),(1.325,.672,g[3]),
                (11.667,.513,t[3]),(11.911,.871,g[5]),(12.401,.89,g[4]),
                (13.238,.081,g[2])],n=9)
    b.bend([(j,5.821,41.163+.0083*j*j) for j in range(-14,15,2)],.122,t[2],6)
    for j in range(5):
        x=(j-2)*5.127
        h=6.353+1.125*sin(2.139*j)
        m=racks[(j+1)*3%8]
        def point(a,u):
            return (a+x,5.749-.383*sin(pi*u)-1.316*u**6,41.176+.0083*(x+a)**2-h*u)
        for l in range(6):
            u=l/6
            b.panel([point(-2.285,u),point(-2.285,u+1/6),point(2.285,u+1/6),point(2.285,u)],m[4])
        for k in range(5):
            u=.212+k*.156
            b.bend([Vector(point(a,u+.071*sin(3.256*a-j+k*.591)))-Y*.114
                    for a in [-2.161+i*.36 for i in range(13)]],
                   .17 if k%2 else .121,(m[2],m[6],g[4],m[6],m[3])[k],sides=5)
        b.front((x,5.622,40.626+.0083*x*x),(.818,.82,2.129),.238,o[5])
        b.bore((x,5.31,40.467+.0083*x*x),(x,5.091,40.467+.0083*x*x),.246,g[3],8)


def case(label,k):
    b=Joinery(label,c)
    carcass(b,32.,29.947)
    for i in range(2):
        if i:
            b.eased((0,1.133,19.621),(27.491,15.826,.867),.355,t[3])
            b.box(0,-6.873,19.721,27.16,.216,.245,g[4])
        z=(9.448,20.067)[i]
        if i!=k:
            for j in range(4):
                b.folio((7.224+.271*sin(j*4.181),.821,z+2.079*j),10.724,
                        13.551,2.035,racks[(i+2*j)%8],.047*cos(3.131*j))
        for j in range(5 if i!=k else 10):
            x=-11.593+j*2.551
            m=racks[(j+5*i+2*k)%8]
            b.book((x,.263+sin(j*.715)*.667,z),(2.432,11.753,8.573-.953*cos(j*1.718)**2),m,
                   .089 if j==9 else 0)
    if k==0:
        hanging(b)
    else:
        for j in range(2):
            b.folio((-5.924+.481*j,1.371,30.93+2.117*j),14.472,13.481,2.117,racks[3+j],.123*j-.077)
        cup(b,8.077,.419,30.926,c.juniper,1.217,filled=False)
    b.finish()


case("PastePaper",0)
case("Atlas",1)
export(MODELS/"northstar_furnishings"/"rarebooks.glb")
room_studio(scene,source,studio,c,"rarebooks",[("PastePaper",-16,0,0),("Atlas",16,0,0)],
            camera=(19,-98,58),focus=(0,.299,19.632),lens=48,depth=46,wall=57,back=15,
            width=1260,height=923)
