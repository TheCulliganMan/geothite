"""How to Hide a Cake. Two oak cases beside the lodge doors."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("A corner of checked linen")
c=HousePaint()


# Line paths on a 3 x 5 grid. The other page is deliberately empty.
marks={
    "A":["0003142320","0222"], "C":["23140301001020"],
    "D":["00041423211000"], "E":["20000424","0222"],
    "H":["0004","0222","2024"], "I":["0020","1014","0424"],
    "K":["0004","240220"], "O":["10010314232110"],
    "T":["0424","1410"], "W":["0400112024"],
}


def book():
    b=Joinery("Cookbook",c)
    for side in (-1,1):
        b.eased((side*3.599,0,.221),(7.292,10.69,.442),.24,c.red[3])
        def page(x,y,z=0):
            return (x,y,1.131+.612*sin(abs(x)*pi/7.684)+.241*abs(x)/7+z)
        for j in range(12):
            x0=(.121+6.803*j/12)*side
            x1=x0+side*6.803/12
            path=[page(x0,-5.02),page(x1,-5.02),page(x1,5.02),page(x0,5.02)]
            if side<0:
                path.reverse()
            loop=b.verts(path)
            b.connect(b.verts((x,y,.42) for x,y,z in path),loop,c.paper[3])
            b.face(loop,c.paper[5])
        for z in (.687,.896,1.103):
            b.box(3.517*side,-5.033,z,6.834,.057,.072,c.paper[1])
            b.box(6.939*side,0,z,.065,10.052,.071,c.paper[1])
    b.bend([(0,5.711,.244),(0,5.169,1.127),(0,4.624,1.257),(0,-4.781,1.278),
            (0,-5.182,1.188),(.253,-5.417,.58),(.778,-6.492,.17)],.153,c.gold[3],6)
    for i,line in enumerate(("HOW","TO","HIDE","A","CAKE")):
        scale=.308 if i in (0,2,4) else .224
        for j,ch in enumerate(line):
            x=-3.512+(j-(len(line)-1)*.5)*scale*4.176
            y=3.679-1.796*i
            for path in marks[ch]:
                pts=[page(x+(int(q)-1)*scale,y+(int(t)-2)*scale,.063)
                     for q,t in zip(path[::2],path[1::2])]
                b.bend(pts,.092,c.plum[2] if i in (2,4) else c.iron[1],5)
    for y in (-4.611,4.63):
        b.bend([page(-6.296+.466*j,y,.052) for j in range(13)],.065,c.gold[3],5)
    b.finish()


def case(name,hidden):
    b=Joinery(name,c)
    for x in (-13.831,13.831):
        for y in (-5.448,5.448):
            b.lathe((x,y,0),[(0,1.388,c.walnut[3]),(.266,1.337,c.walnut[4]),
                    (.942,1.079,c.ash[3]),(1.953,1.104,c.walnut[4])],9)
    b.eased((0,.235,1.916),(31.854,14.128,1.272),.462,c.walnut[3])
    b.eased((0,.207,2.673),(31.182,13.446,.329),.146,c.ash[4])
    b.box(0,6.398,7.648,29.436,1.258,10.441,c.walnut[2])
    for x in (-14.943,.017,14.943):
        b.eased((x,.125,7.582),(1.531,13.529,10.743),.462,c.walnut[4])
        for z in (3.772,11.206):
            b.bore((x,-6.421,z),(x,-6.752,z),.349,c.gold[4],7)
    b.eased((0,.289,12.374),(31.479,14.208,1.068),.532,c.walnut[3])
    b.eased((0,.117,13.182),(31.984,14.979,1.197),.536,c.oak[4])
    b.front((0,-7.438,13.116),(31.379,.189,.29),.097,c.walnut[3])
    for side in (-1,1):
        x=-13.758 if side==-1 else 1.115
        for i,w in enumerate((1.849,1.784,1.821,2.763,1.966,2.02)):
            if hidden and side==1 and i>=3:
                break
            level=x+w*.5
            h=8.334-1.173*((5*i+side)%3)
            ink=[c.juniper,c.red,c.iron,c.teal,c.iris,c.ash][(3*side+7*i+hidden)%6]
            b.book((level,-1.14+.264*cos(i*2.671),2.829),(w,9.027,h),ink)
            x+=w+.157
    if hidden:
        # The dish sits inside the recess. Only the corner of the towel comes out.
        b.lathe((10.346,-.667,2.837),[(0,2.739,c.ivory[2]),(.432,3.331,c.ivory[4]),
            (.671,3.464,c.ivory[5]),(.804,3.425,c.teal[3]),(.832,2.972,c.wool[5]),
            (6.491,2.677,c.wool[4]),(6.846,2.411,c.wool[5])],14)
        def corner(k,j):
            u=k/8
            t=j/13
            x=10.333+6.999*(u-.5)+.227*sin(11*t)
            y=1-7.81*sin(t*pi*.497)-.319*sin(u*3*pi)*t
            z=9.834+.213*sin(14*u)*(.226+.774*t)-6.723*t**3.438
            return (x,y,z)
        for j in range(13):
            for k in range(8):
                mat=(c.wool[5],c.red[6],c.red[6],c.plum[3])[2*(k%2)+j%2]
                b.panel([corner(k,j),corner(k,j+1),corner(k+1,j+1),corner(k+1,j)],mat)
        b.bend([corner(k,13) for k in range(9)],.173,c.ivory[5],6)
    b.finish()


def baking():
    b=Joinery("Sifter",c)
    b.lathe((0,0,0),[(0,2.512,c.ivory[2]),(.426,2.553,c.juniper[3]),
        (.763,2.834,c.ivory[4]),(2.109,3.232,c.ivory[5]),(2.772,3.228,c.teal[4]),
        (2.912,2.997,c.ivory[5]),(2.381,2.875,c.ivory[4]),(.796,2.295,c.ivory[2])],16)
    b.bore((-.429,.157,1.534),(4.718,.986,5.767),.258,c.ash[4],7,.326)
    b.finish()


book()
case("Recipes",False)
case("Gingham",True)
baking()
export(MODELS/"northstar_furnishings"/"cookbooks.glb")
room_studio(scene,source,studio,c,"cookbooks",
    [("Recipes",-16,0,0),("Cookbook",-23.716,.076,13.785,-.104),
     ("Gingham",16,0,0),("stack",-8.449,.115,13.785,.173),("Sifter",9.911,0,13.785)],
    camera=(17,-81,55),focus=(0,-2.411,8.913),lens=48,wall=44,depth=51,back=10,
    width=1420,height=839,samples=16,references={"library":["stack"]})
