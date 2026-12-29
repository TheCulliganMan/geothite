"""Carved watershed charts following the field desks’ original pins and coastlines."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northstar | Watershed relief")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen


from northstar_art import ramp

lakes=ramp("Gouache","123351 1a5064 247080 3498a2 6fbfbe 9adad3 d0ece3")
parks=ramp("Paper moss","19342f 346244 5d8959 91b379 b9cb8d ced9a4 e7ebc9")
# Original map pins in the desks' own 16-unit drawings.
shores=[(2,.24),(3.7,.32),(5.5,.48),(7,.48),(9.1,.68),(10.2,.57),(11.8,.80),(14,.56)]
stops=[(3.5,.4),(7.2,.53),(10.1,.63),(12.7,.77)]
west=[(2.3,11.5),(3.8,10.6),(5.3,8.7),(6.8,9.1),(8.3,7.4),(9.8,5.8),(11.3,6.3),(13.2,4.3)]
east=[(2.3,3.9),(3.7,5.8),(5.4,7.4),(6.8,7.),(8.2,8.6),(9.8,10.5),(11.4,9.5),(13.4,7.8)]
metro=[(3.5,12.),(7.5,4.),(10.8,11.7),(12.8,5.5)]
brook=[(2.1,10.8),(3.9,9.6),(5.5,8.1),(7.2,9.1),(9.1,10.1),(11.3,11.15),(13.8,12.55)]
markers=[(3.1,12.05),(7.1,7.9),(11.9,10.1)]


def sheet(name,wall):
    b=Joinery(name,c)
    if wall:
        b.origin=Vector((0,11.856,19.125))
    else:
        b.rotation=Matrix.Rotation(-1.30036,3,"X")
        b.origin=Vector((0,-.4,13.655))
    return b,7.941 if wall else 11.836


def spine(path):
    # A cardinal curve runs through all original waypoints.
    p=list(map(Vector,path))
    points=[p[0]]+p+[p[-1]]
    out=[]
    for a,b,c,d in zip(points,points[1:],points[2:],points[3:]):
        for k in range(6):
            t=k/6
            out.append(b+((c-a)+((a*2-b*5+c*4-d)+(b*3-a-c*3+d)*t)*t)*(.5*t))
    return out+[p[-1]]


def pin(b,x,z,i):
    ink=[c.plum,c.sun,c.teal,c.plum][i]
    b.lathe((x,0,z),[(0,.628,c.ash[4]),(.541,.721,c.gold[4]),(.678,.573,c.gold[6]),
             (.791,.286,c.iron[1]),(1.19,.278,c.iron[4]),(1.267,.479,ink[2]),
             (1.563,.57,ink[4]),(1.913,.453,ink[4]),(2.046,.194,ink[5])],12,-Y)


def compass(b,x,z):
    b.hoop((x,-.471,z),1.687,.083,c.ash[4],Y,n=24,sides=5)
    for i in range(8):
        a=pi*i/4
        u=Vector((cos(a),sin(a)))
        v=Vector((-sin(a),cos(a)))
        p=Vector((x,z))
        tip=p+u*(1.16 if i%2 else 2.01)
        b.relief([p-v*.34,p+v*.34,tip],-.36,.155,c.teal[3] if i%2 else c.walnut[3])
    b.bore((x,-.417,z),(x,-.675,z),.393,c.gold[5],10)


def coast(name,wall):
    b,h=sheet(name,wall)
    b.front((0,.118,0),(27.91,.41,h*2),.176,lakes[2])
    paths=spine([((x-8)*2.297,(t*2-1)*(h-.542)) for x,t in shores])
    for i,dy in enumerate((-1.52,-.591,-.08,.571)):
        edge=[(x,min(h-.172,z+dy)) for x,z in paths]
        b.relief([*edge,(edge[-1][0],h-.091),(edge[0][0],h-.091)],-.095-.119*i,
                 .146,[lakes[3],lakes[5],c.paper[4],parks[4]][i])
    for x,z in [(-6.447,.731),(.639,.751),(-8.717,.453),(-4.067,.525),(3.035,.723),(-1.615,.546)]:
        v=h*z
        b.relief([(x-1.081,v-.648),(x-.08,v+.835),(x+.823,v-.342),(x+.467,v-.535)],
                 -.614,.062,parks[2])
        b.relief([(x-.33,v+.449),(x-.08,v+.835),(x+.164,v+.519),(x+.044,v+.316)],
                 -.684,.044,c.paper[6])
    for j,(x,t) in enumerate(stops):
        pin(b,(x-8)*2.297,(t*2-1)*(h-.542),j)
    for k in range(5):
        x=-8.91+4.31*k
        z=-.829*h+(k%2)*1.977
        b.bend([(x+i*.296,-.174,z+sin(i*.667)*.202) for i in range(9)],.106,lakes[5],5)
    compass(b,10.284,-h*.487)
    b.finish()


def river(name,wall,course,points,north=False):
    b,h=sheet(name,wall)
    b.front((0,.136,0),(27.867,.46,h*2),.161,c.paper[5])
    for i in range(-4,5):
        b.box(i*2.923,-.116,0,.044,.053,h*1.92,c.paper[2])
    for i in range(-3,4):
        b.box(0,-.117,i*h*.284,27.462,.052,.044,c.paper[2])
    def project(x,z):
        return ((x-8)*2.042,(z-10.3)*(h/3.291) if north else (8-z)*(h/6.36))
    line=spine([project(x,z) for x,z in course])
    for j,(r,ink) in enumerate([(1.178,parks[4]),(.797,lakes[4]),(.498,lakes[2])]):
        b.relief([*((x,z-r) for x,z in line),*((x,z+r) for x,z in line[::-1])],
                 -.151-j*.127,.139,ink)
    b.bend([(x,-.632,z+.174) for x,z in line],.091,lakes[6],5)
    for i,(x,z) in enumerate(points):
        u,v=project(x,z)
        b.front((u,-.238,v),(2.034,.267,2.02),.652,c.teal[2])
        pin(b,u,v,i)
    compass(b,9.871 if north else -10.087 if wall else -.8,
            -.673*h if north else .69*h if wall else -.697*h)
    b.finish()

coast("Superior",True)
coast("LakePassage",False)
river("CityGuide",True,west,metro)
river("RiverCrossing",False,east,metro)
river("Headwaters",True,brook,markers,True)
river("HeadwaterRoute",False,brook,markers,True)

export(MODELS/"northstar_furnishings"/"watersheds.glb")
pieces=[("WallChart",-32,0,0),("Superior",-32,0,0),("Drafting",0,0,0),
        ("RiverCrossing",0,0,0),("WallChart",32,0,0),("Headwaters",32,0,0)]
room_studio(scene,source,studio,c,"watersheds",pieces,camera=(11,-118,81),focus=(0,-1,15),
            lens=45,depth=81,back=18,wall=58,width=1516,height=810,
            references={"annex":["Drafting","WallChart"]})
