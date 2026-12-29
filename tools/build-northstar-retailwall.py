"""Mahogany picture rail, pleated cotton valances and a glass pendant."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The Ely Mercantile")
c=HousePaint()


def casing():
    b=Joinery("Wainscot",c)
    w=c.walnut
    b.box(0,3.719,14.835,15.999,8.525,29.67,w[1])
    for i in range(7):
        x=(i-3)*16/7
        b.box(x,-.776,14.664,2.247,.573,28.815,c.juniper[[1,2,2,1,2,1,2][i]])
        b.box(x-.992,-1.083,14.669,.089,.111,28.749,c.juniper[3])
        b.box(x+.997,-1.078,14.667,.108,.142,28.77,c.juniper[0])
    for z,h,d,ink in [(.593,1.185,3.988,w[2]),(1.621,.92,4.664,w[4]),(2.198,.25,3.828,c.gold[3]),
                       (10.712,1.682,3.686,w[3]),(11.554,.435,4.281,w[5]),(11.941,.404,3.887,c.oak[4]),
                       (27.791,1.441,1.97,w[3]),(28.646,.438,2.523,c.oak[4]),(29.248,.894,3.344,w[4]),
                       (29.869,.461,3.845,c.gold[5]),(30.38,.696,4.419,w[4]),(30.971,.579,4.832,w[5])]:
        b.box(0,(7.991-d)/2,z,15.994,7.991+d,h,ink)
    for s in (-1,1):
        b.front((s*3.975,-1.622,5.985),(7.775,.926,7.934),.198,w[3],2)
        b.front((s*3.975,-2.116,5.985),(6.661,.552,6.871),.355,w[2],2)
        b.front((s*3.975,-2.412,5.985),(5.584,.365,5.614),.292,w[4],2)
    b.finish()


def moulding(name,start,end):
    b=Joinery(name,c)
    w=c.walnut
    for y,d,z,h,ink in [(-1.653,1.085,20.326,15.69,w[1]),(-2.318,.437,20.307,15.361,c.paper[4])]:
        b.box(0,y,z,15.997,d,h,ink)
    for s in (-1,1):
        for off,y,size,ink in [(7.772,-2.515,1.337,w[4]),(8.218,-2.997,.562,w[3]),
                               (7.419,-3.272,.466,c.gold[3]),(7.108,-2.829,.201,w[2])]:
            b.box(0,y,20.304+off*s,15.998,.874,size,ink)
    for s,vertical in [(-1,start),(1,end)]:
        if not vertical:
            continue
        b.box(s*7.365,-2.541,20.308,1.252,.923,16.156,w[4])
        b.box(s*7.657,-3.009,20.308,.633,.821,16.356,w[3])
        b.box(s*6.985,-3.266,20.308,.466,.811,15.356,c.gold[3])
        for z in (12.711,27.91):
            b.relief([(s*7.181+cos(i*pi/2)*.717,z+sin(i*pi/2)*.689) for i in range(4)],
                     -3.636,.169,c.gold[4])
            b.bore((s*7.18,-3.782,z),(s*7.18,-4.061,z),.231,c.gold[5],8,.129)
    b.finish()


def sconce():
    b=Joinery("OilLamp",c)
    g=c.gold
    # Bent shepherd arm and three brass suspension rings.
    b.front((0,-1.488,24.684),(4.97,.907,5.969),1.989,c.walnut[2])
    b.front((0,-2.025,24.852),(4.068,.624,5.31),1.829,g[3])
    b.lathe((0,-2.253,25.734),[(0,1.656,g[2]),(.436,1.631,g[4]),(.668,1.239,g[2]),
             (.899,.918,g[5]),(1.029,.843,g[2])],16,-Y)
    b.bend([(0,-3.,25.728),(0,-3.594,26.813),(0,-4.386,27.384),(0,-5.072,27.389),
            (0,-5.718,26.997),(0,-5.97,26.327),(0,-5.97,25.663)],.265,g[4],9)
    for z,v in [(23.419,1),(26.613,-1)]:
        for s in (-1,1):
            b.bore((s*1.073,-2.131,z),(s*1.073,-2.518,z),.209,g[6],7,.118)
    b.hoop((0,-5.97,25.254),.747,.14,g[3],Y)
    b.hoop((0,-5.97,24.129),.651,.155,g[4],X)
    p=(0,-5.97,20.819)
    # Seeded amber glass. The darker brass rolls below the shade cast a
    # small shadow line on the milk glass even under a ceiling light.
    b.lathe(p,[(-3.334,.262,g[3]),(-3.14,.758,g[4]),(-2.857,.851,g[2]),
               (-2.721,1.187,c.lit),(-2.215,1.752,c.lit),(-1.489,2.039,c.cream),
               (-.485,2.092,c.cream),(.122,1.932,c.cream),(.465,1.717,c.lit)],22)
    b.lathe(p,[(-.187,3.875,c.cream),(0,4.194,g[4]),(.291,4.256,g[4]),(.432,4.154,g[5]),
               (.583,3.765,c.teal[3]),(1.426,2.607,c.teal[3]),(1.87,2.186,c.teal[4]),
               (2.012,1.643,c.teal[3]),(2.208,1.485,g[4]),(2.483,.844,g[2]),
               (2.927,.751,g[4]),(3.076,.485,g[5])],24)
    b.hoop((0,p[1],20.59),3.914,.108,g[5],Z,24,6)
    for i in range(8):
        a=pi*i/4
        b.bend([Vector(p)+ray(a)*r+Z*h for h,r in [(1.926,1.984),(1.451,2.584),(.615,3.728)]],
               .062,c.teal[5],5)
    b.finish()


def valance(number,ink):
    b=Joinery("Scallop"+str(number),c)
    b.bore((-7.997,-4.161,28.628),(7.997,-4.161,28.628),.366,c.gold[4],10)
    # A deep fold at each seam. The lower, rounded hem is double stitched.
    def cloth(x,u,v):
        w=(x+8)*pi/2
        bell=.43+.57*v
        bottom=18.896-1.164*sin(u*pi)**.65
        y=-4.376-v*1.428-bell*(.63*cos(w)+.171*cos(w*2+.7))-.69*sin(v*pi)
        return Vector((x,y,28.333*(1-v)+bottom*v))
    for i in range(4):
        x0=-8+4*i
        tone=c.wool if i%2 else ink
        for j in range(8):
            u=j/8
            t=(j+1)/8
            x=x0+u*4
            xx=x0+t*4
            rows=[0,.116,.39,.621,.873,.9,.962,1.]
            for k,(a,d) in enumerate(zip(rows,rows[1:])):
                paint=tone[4 if i%2==0 else 5]
                if k==4:
                    paint=c.wool[4] if i%2==0 else ink[4]
                elif k==6:
                    paint=tone[3]
                q=[cloth(x,u,a),cloth(x,u,d),cloth(xx,t,d),cloth(xx,t,a)]
                b.panel(q,paint)
            b.panel([cloth(x,u,1),cloth(x,u,1)+Y*.106,cloth(xx,t,1)+Y*.106,cloth(xx,t,1)],tone[2])
        x=x0+2
        b.hoop((x,-4.161,28.562),.605,.124,c.gold[4],X,12,5)
        b.box(x,-4.24,27.931,.633,.293,.819,tone[3])
        b.bore((x,-4.343,27.839),(x,-4.62,27.839),.19,c.gold[5],8,.14)
    b.finish()


casing()
sconce()
for k,ink in enumerate([c.red,c.juniper,c.sky,c.iris,c.sun],2):
    valance(k,ink)
for spec in [("PictureLeft",True,False),("PictureMiddle",False,False),("PictureRight",False,True),
             ("Picture",True,True)]:
    moulding(*spec)

export(MODELS/"northstar_furnishings"/"retailwall.glb")
parts=[]
for i,n in enumerate(["OilLamp","Scallop2","Scallop3","Scallop4","Scallop5","Scallop6","OilLamp"]):
    x=(i-3)*16
    parts.extend([("Wainscot",x,0,0),(n,x,0,0)])
room_studio(scene,source,studio,c,"retailwall",parts,camera=(-11,-148,53),focus=(0,-1,17.2),
            lens=45,depth=57,wall=21,back=11,width=1440,height=624)
