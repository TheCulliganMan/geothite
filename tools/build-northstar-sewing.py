"""A working loom, winter woollens and the pieces of the pattern studio."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Pattern house")
c=HousePaint()


def loom(name,r,x,y,z):
    b=Joinery(name,c)
    p=Vector((x,y,z))
    def timber(a,d,h,w,l,t,ink):
        b.eased(p+r*Vector((a,d,h)),(r*w,r*l,r*t),.118*r,ink,n=2)
    for d in (-1,1):
        timber(4.163*d,0,.426,1.622,7.836,.851,c.walnut[3])
        timber(4.163*d,-.631,5.717,1.074,1.234,11.182,c.oak[3])
        timber(4.163*d,-1.217,5.753,.432,.157,10.216,c.oak[5])
        for j in (-1,1):
            b.bore(p+r*Vector((4.162*d,j*3.232,.769)),
                   p+r*Vector((4.162*d,-.475,4.256)),.439*r,c.walnut[4],6)
        for h in (1.697,8.828,10.683):
            b.bore(p+r*Vector((4.163*d,-1.254,h)),p+r*Vector((4.163*d,-1.452,h)),
                   .253*r,c.gold[4],8)
    timber(0,1.917,1.727,9.916,.628,.786,c.oak[4])
    timber(0,-.439,10.632,10.921,1.312,1.036,c.walnut[4])
    for h in (1.721,9.538):
        b.bore(p+r*Vector((-5.363,-.412,h)),p+r*Vector((5.363,-.412,h)),
               r*.416,c.ash[4],10)
    # Individual heddles, the leading pick of weaving and a red shuttle.
    for i in range(13):
        x=-3.057+.512*i
        b.bore(p+r*Vector((x,-.819,1.696)),p+r*Vector((x,-.814,9.548)),
               .067*r,c.ivory[5-i%2],5)
    timber(0,-.923,3.803,6.474,.228,4.572,c.teal[3])
    for i in range(12):
        x=(i-5.5)*.529
        for j in range(7):
            d=(i-2)%6
            if name=="FloorLoom":
                dist=abs(d-2)+abs(j-3)
                ink=(c.wool[5] if dist==2 else c.plum[4] if dist<2 else
                     c.teal[3+(i+j)%2] if j>0 and j<6 else c.sun[5])
            else:
                dist=abs(j-(2+abs(d-2)))
                ink=c.ivory[5] if dist==0 else c.sun[5] if dist==1 else c.plum[2+(i+j)%2]
            q=p+r*Vector((x,-1.072-.048*((i+j)%2),2.122+.567*j))
            b.box(q.x,q.y,q.z,.518*r,.199*r,.518*r,ink)
    timber(0,-1.043,6.384,6.876,.457,.328,c.oak[4])
    b.bore(p+r*Vector((-2.287,-1.639,6.686)),p+r*Vector((1.116,-1.638,7.323)),
           .361*r,c.red[3],8)
    for i in range(7):
        t=p+r*Vector((-2.814+.932*i,-1.282,1.837))
        b.bore(t,t-Z*.781*r,.154*r,c.wool[5],6)
    b.finish()


def spool(b,x,y,r,ink):
    p=Vector((x,y,0))
    b.lathe(p,[(0,1.947*r,c.ash[2]),(.377*r,2.134*r,c.ash[4]),
              (.791*r,2.024*r,c.ash[5]),(.842*r,1.723*r,ink[3]),
              (5.682*r,1.649*r,ink[3]),(5.784*r,2.087*r,c.oak[3]),
              (6.336*r,2.109*r,c.oak[4]),(6.498*r,1.867*r,c.oak[5]),
              (6.519*r,.522*r,c.ash[3]),(5.869*r,.442*r,c.walnut[1])],15)
    for j in range(9):
        tall=1.024+.518*j
        b.lathe(p+Z*r*tall,[(0,1.724*r,ink[2]),(.329*r,1.796*r,ink[4+j%2]),
              (.518*r,1.673*r,ink[3])],14)
    b.bend([p+(ray(t*.229+2.127)*1.823+Z*(1.061+.152*t))*r for t in range(28)],
           .113*r,ink[5],6)


def thread():
    b=Joinery("thread",c)
    spool(b,-.316,.872,1.469,c.plum)
    b.bend([(-.345,-1.752,3.211),(.954,-1.749,1.041),(1.754,-1.925,.232),
            (2.439,-2.287,.193),(2.695,-3.144,.119),(.573,-3.421,.088),
            (-.151,-3.089,.158),(-1.945,-3.614,.127)],.129,c.plum[4],7)
    b.finish()
    b=Joinery("spools",c)
    for i,(y,r,palette) in enumerate([(1.559,.981,c.teal),(-1.618,1.117,c.sun),(1.508,.984,c.red)]):
        spool(b,(i-1)*3.887,y,r,palette)
    b.finish()


def mittens():
    b=Joinery("mitten",c)
    for s in (-1,1):
        x=s*2.069
        p=c.teal if s<0 else c.plum
        # Bellied silhouette from the cuff to the rounded four-finger cap.
        last=None
        for y,w,d,h in [(-3.251,1.29,.739,.825),(-1.441,1.51,.85,.891),
                        (1.481,1.713,.937,.963),(2.543,1.546,.931,.963),
                        (3.335,1.167,.819,.958),(3.812,.723,.483,.961),(4.088,.131,.118,.958)]:
            loop=b.verts((x+w*cos(tau*j/14),y,h-d*sin(tau*j/14)) for j in range(14))
            if last:
                offset=len(b.polys)
                b.connect(last,loop,p[3])
                b.polished.extend(range(offset,len(b.polys)))
            last=loop
        b.face(last,p[4])
        base=Vector((x+1.142*s,-.94,.751))
        bead(b,base,Vector((s*1.674,2.516,.387)),.754,[p[3],p[4]],9)
        b.eased((x,-3.375,.801),(3.337,2.183,1.598),.631,c.ivory[4])
        for j in range(8):
            b.bore((x-1.363+.391*j,-4.231,1.566),(x-1.363+.391*j,-2.541,1.566),
                   .151,c.wool[5+j%2],6)
        q=Vector((x,.651,1.9))
        for j in range(6):
            d=ray(tau*j/6)
            v=Z.cross(d)
            b.bore(q,q+d*1.267-Z*.178,.109,c.wool[6],6)
            for t in (-1,1):
                b.bore(q+d*.712-Z*.066,q+d*.966+v*t*.344-Z*.129,.087,c.wool[5],5)
        b.bore(q-Z*.038,q+Z*.184,.294,c.sun[5],8)
    b.finish()


def cloth():
    b=Joinery("cloth",c)
    for i,ink in enumerate((c.teal,c.plum,c.juniper)):
        z=.763+1.522*i
        b.eased((-.164*i,.052,z),(10.476-.153*i,8.992,1.521),.681,ink[3])
        b.eased((-.164*i,-4.221,z),(9.956-.099*i,.593,.447),.161,ink[2])
        for s in (-1,1):
            b.box(s*3.539,-4.453,z,.572,.192,1.311,c.wool[4])
    for i in range(5):
        for j in range(4):
            x=(i-2)*1.961-.313
            y=(j-1.5)*1.883
            b.box(x,y,4.577,1.246,1.246,.114,c.juniper[5],pi*.25)
            b.box(x,y,4.639,.824,.824,.076,[c.wool,c.sun][(i+j)%2][5],pi*.25)
    for j in range(12):
        x=-4.879+.819*j
        b.bend([(x,-4.01,4.613),(x,-4.49,4.407),(x,-4.561,4.018),
                (x-.121,-4.669,3.662)],.117,c.wool[5],5)
    b.finish()


def easel():
    b=Joinery("canvas",c)
    for s in (-1,1):
        b.bore((4.104*s,-2.936,.181),(s*.983,.671,11.535),.41,c.walnut[4],6)
    b.bore((0,3.119,.272),(0,.143,11.699),.467,c.oak[3],6)
    b.eased((0,-2.937,2.479),(11.72,1.706,.681),.132,c.oak[4])
    tilt=Matrix.Rotation(-.183,3,"X")
    def pos(x,z,t):
        return Vector((0,-2.722,2.764))+tilt@Vector((x,-t,z))
    def slab(x,z,w,h,t,color):
        q=pos(x,z,t)
        b.eased(q,(w,h,.159),.131,color,n=1,turn=tilt@Matrix.Rotation(pi*.5,3,"X"))
    slab(0,4.248,10.471,8.498,.182,c.walnut[4])
    slab(0,4.24,10.284,8.334,.291,c.ivory[6])
    slab(0,4.236,9.319,7.481,.388,c.teal[6])
    b.bore(pos(1.533,5.665,.431),pos(1.533,5.665,.66),1.287,c.sun[5],17)
    slab(0,2.544,9.344,4.119,.529,c.sky[4])
    for j in range(3):
        slab(1.473+.438*cos(j*2.061),4.087-j*.724,2.732-j*.619,.292,.684,c.sun[6])
    for s in (-1,1):
        bank=[pos(x*s,z,.651) for x,z in ((4.636,1.146),(1.986,1.146),
              (1.689,1.504),(3.947,3.572),(4.619,3.481))]
        b.prism(bank[::-s],tilt@(-Y*.178),c.juniper[3])
        for j in range(3):
            x=(3.162+.392*j)*s
            z=3.016+.759*j
            b.prism([pos(x-.599,z,.851),pos(x+.607,z,.851),pos(x,z+2.046,.851)],
                    tilt@(-Y*.146),c.juniper[1+j%2])
    b.box(0,-1.451,11.17,2.613,.817,.771,c.oak[4])
    b.finish()


loom("loom",.943,0,.526,0)
loom("FloorLoom",1.407,0,.731,0)
mittens()
cloth()
thread()
easel()
export(MODELS/"northstar_furnishings"/"sewing.glb")
items=[]
labels=("FloorLoom","thread","spools","canvas")
for j,label in enumerate(labels):
    x=(j-1.5)*16
    items.extend([("Hutch" if j else "sideboard",x,5,0),(label,x,4.103,10.025)])
for j,label in enumerate(("mitten","loom","cloth")):
    x=(j-1)*16
    items.extend([("walnutDrawers",x,-11,0),(label,x,-11.422,10.024)])
room_studio(scene,source,studio,c,"sewing",items,camera=(17,-91,61),
            focus=(0,-4.823,11.541),lens=48,wall=44,back=17,depth=56,
            references={"cabinetry":["Hutch","sideboard","walnutDrawers"]},width=1440,height=852)
