"""Outfitter's dry compass, postcard board, pennants and paddle sample."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Rolling country")
c=HousePaint()


def compass():
    b=Joinery("Compass",c)
    g=c.gold
    p=(0,1.691,20.814)
    b.lathe(p,[(0,5.874,c.walnut[3]),(.395,6.426,c.walnut[5]),(.77,6.266,c.walnut[4]),
               (1.027,5.961,c.walnut[2]),(1.146,5.694,g[4]),(1.137,5.321,g[5]),
               (1.103,5.193,c.juniper[2])],32,-Y)
    b.hoop((0,.412,p[2]),5.508,.156,g[4],Y,32,6)
    b.hoop((0,.487,p[2]),4.268,.044,c.wool[5],Y,28,5)
    for i in range(32):
        a=i*tau/32
        v=Vector((cos(a),0,sin(a)))
        u=Vector((-sin(a),0,cos(a)))
        o=Vector((0,.501,p[2]))
        b.bore(o+v*4.588,o+v*5.13,.126 if i%4==0 else .057,g[5] if i%4==0 else c.wool[4],5)
        if i%4==0:
            arm=4.041 if i%8==0 else 2.782
            for s in (-1,1):
                tip=o+v*arm
                inner=o+u*.664*s+v*1.534
                text=c.red if i==8 else g if i%8 else c.wool
                b.panel([o-Y*.33,tip,inner] if s==1 else [o-Y*.33,inner,tip],text[3 if s>0 else 6])
    b.bore((0,.431,p[2]),(0,.124,p[2]),.695,g[3],12,.551)
    b.bore((0,.229,p[2]),(0,-.093,p[2]),.267,g[5],9,.173)
    b.finish()


def gallery():
    b=Joinery("Postcards",c)
    w=c.walnut
    b.front((0,1.389,20.577),(13.868,.747,11.57),.791,w[3])
    b.front((0,.981,20.577),(13.39,.359,11.021),.577,c.oak[5])
    b.front((0,.68,20.577),(12.871,.292,10.414),.366,c.ash[3])
    for i,(x,z,a,v,ink) in enumerate([(-2.853,22.258,.173,.441,c.teal),
                                         (2.683,21.908,-.183,.334,c.iris),
                                         (.742,18.447,-.126,.156,c.red)]):
        def pt(u,h):
            return (x+u*cos(a)-h*sin(a),z+u*sin(a)+h*cos(a))
        def piece(pts,y,dye):
            b.relief([pt(u,h) for u,h in pts],y,.058,dye)
        def rect(l,r,h,k,y,dye):
            piece([(l,h),(r,h),(r,k),(l,k)],y,dye)
        rect(-3,3,-2.097,2.172,v,c.paper[5])
        rect(-2.676,2.674,-1.445,1.838,v-.057,ink[5])
        piece([(1.346+.711*cos(i*tau/12),.831+.698*sin(i*tau/12)) for i in range(12)],v-.11,c.sun[5])
        piece([(-2.676,-1.448),(2.674,-1.448),(2.674,-.051),(1.896,.248),
               (.43,-.115),(-.211,.222),(-1.506,.792),(-2.676,-.061)],v-.164,ink[2])
        rect(-2.676,2.674,-1.448,-.644,v-.214,c.sky[4])
        rect(-1.981,-.164,-1.02,-.957,v-.266,c.sky[6])
        rect(.817,1.847,-1.282,-1.169,v-.271,c.sky[6])
        u,h=pt(.112,1.897)
        b.bore((u,v-.114,h),(u,v-.617,h),.218,c.gold[4],8,.282)
        b.bore((u,v-.615,h),(u,v-.686,h),.171,c.gold[6],8,.116)
    b.finish()


def race():
    b=Joinery("Pennant",c)
    b.bore((-6.741,.691,26.988),(6.741,.691,26.988),.171,c.gold[3],8)
    for x in (-6.623,6.623):
        b.bore((x,1.773,26.928),(x,.343,26.928),.308,c.gold[5],9,.434)
    for s,ink in [(-1,c.red),(1,c.juniper)]:
        x=s*3.081
        for inset,y,tone in [(0,.701,ink[3]),(.316,.608,c.wool[4]),(.693,.521,ink[4])]:
            r=2.979-inset
            z=14.141+inset*1.345+s*.836
            b.relief([(x-r,26.924-inset*.09),(x+r,26.924-inset*.09),
                      (x+r,z+r),(x,z),(x-r,z+r)],y,.112,tone)
        b.relief([(x+cos(i*pi/4)*r,21.426+sin(i*pi/4)*r*1.376)
                  for i,r in enumerate([1.912,.749,2.382,.749]*2)],.411,.124,c.wool[6])
        for off in (-1.587,1.587):
            b.hoop((x+off,.688,26.811),.446,.094,ink[5],X,10,5)
    b.finish()


def paddles():
    b=Joinery("Samples",c)
    for z in (17.196,24.431):
        b.front((0,1.471,z),(12.576,.491,1.682),.421,c.walnut[3])
        for x in (-5.337,5.337):
            b.bore((x,1.521,z),(x,1.007,z),.238,c.gold[4],8,.196)
    for s,ink in [(-1,c.juniper),(1,c.red)]:
        u=Vector((.601*s,0,.799))
        v=Vector((.799,0,-.601*s))
        o=Vector((0,.672-.293*s,20.93))
        b.bore(o-u*7.459,o+u*4.396,.294,c.oak[4],8)
        b.bore(o-u*7.384-v*.721,o-u*7.384+v*.721,.276,c.walnut[4],8)
        path=[(2.721,-.4),(3.719,-1.177),(6.99,-1.428),(7.735,-.874),(7.938,.053),
              (7.735,.874),(6.99,1.428),(3.719,1.177),(2.721,.4)]
        def stripe(pts,y,tone):
            ps=[o+u*h+v*d for h,d in pts]
            b.relief([(p.x,p.z) for p in ps],o.y+y,.297,tone)
        stripe(path,.134,c.oak[4])
        stripe([(5.226,-1.285),(5.226,1.285),(6.719,1.392),(6.719,-1.392)],.099,ink[3])
        stripe([(5.58,-1.285),(5.58,1.285),(5.941,1.343),(5.941,-1.343)],.081,c.paper[5])
    b.finish()


compass()
gallery()
race()
paddles()
export(MODELS/"northstar_furnishings"/"shopmarks.glb")
parts=[]
for i,n in enumerate(["Compass","Postcards","Pennant","Samples"]):
    x=(i-1.5)*16
    parts.extend([("Lake",x,0,0),(n,x,0,0)])
room_studio(scene,source,studio,c,"shopmarks",parts,camera=(4,-89,32),focus=(0,0,19.476),
            lens=46,depth=51,wall=12,back=6,width=1328,height=616,references={"panelling":["Lake"]})
