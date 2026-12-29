"""Ryan and Adena's window bench and blue sofa. The front rug is walkable."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("A place by the window")
c=HousePaint()



def pillow(b,center,w,d,h,angles,ink,striped):
    # Slowly taper the stuffing into a pinched outer cord. Bias-cut colour
    # patches conform to the same surface, including around the corners.
    turn=(Matrix.Rotation(angles[0],3,"Z") @ Matrix.Rotation(angles[1],3,"Y")
          @ Matrix.Rotation(angles[2],3,"X"))
    n=16
    def point(i,j,face=-1):
        u,v=i/n*2-1,j/n*2-1
        t=max(0,(1-u*u)*(1-v*v))
        x=.5*w*u*(.963+.08*v*v-.151*(u*v)**8)
        z=.5*h*v*(.954+.08*u*u-.145*(u*v)**8)
        y=.5*d*face*(.137+.842*t**.537)
        return Vector(center)+turn@Vector((x,y,z))
    for s in (-1,1):
        rows=[b.verts(point(i,j,s) for i in range(n+1)) for j in range(n+1)]
        for j in range(n):
            for i in range(n):
                col=ink[3] if s==1 else c.wool[5]
                if s<0:
                    if striped:
                        k=i%6
                        col=[ink[4],ink[4],c.wool[4],c.paper[6],c.wool[5],c.paper[6]][k]
                    else:
                        u,v=abs(i-7.5),abs(j-7.5)
                        if u+v in (5,6):
                            col=ink[3]
                        elif u+v<3 or u+v in (9,10):
                            col=c.sun[4]
                        elif min(u,v)<1. and max(u,v)<5.:
                            col=ink[4]
                        elif max(u,v)>6 and min(u,v)>5:
                            col=ink[2]
                a=[rows[j][i],rows[j][i+1],rows[j+1][i+1],rows[j+1][i]]
                b.polished.append(len(b.polys))
                b.face(a[::-1] if s>0 else a,col)
        def ends(i):
            return [rows[0][i],rows[i][n],rows[n][n-i],rows[n-i][0]]
        seam=[a for side in zip(*(ends(i) for i in range(n))) for a in side]
        if s==-1:
            front=seam
        else:
            b.connect(front,seam,ink[3])
    for side in range(4):
        pts=[]
        for i in range(n+1):
            a,j=[(i,0),(n,i),(n-i,n),(0,n-i)][side]
            pts.append(point(a,j,-1))
        b.bend(pts,.091,ink[4],6)


def sofa(label,ink):
    b=Joinery(label,c)
    for s in (-1,1):
        x=s*13.741
        for y in (-5.298,5.411):
            b.lathe((x,y,0),[(0,.926,c.walnut[2]),(.377,1.084,c.walnut[4]),(.724,1.061,c.gold[3]),
                             (1.147,.837,c.walnut[3]),(2.094,1.144,c.walnut[4]),
                             (2.488,1.244,c.walnut[2])],10)
    b.eased((0,0,2.812),(30.561,14.307,1.419),.988,c.walnut[3])
    b.eased((0,0,3.491),(30.982,14.602,.438),.878,c.ash[5])
    b.eased((0,-.163,4.753),(30.451,14.359,2.327),1.113,ink[2])
    b.front((0,6.491,10.618),(30.461,2.193,15.282),1.639,ink[2],5)
    b.eased((0,6.332,18.159),(30.911,2.917,1.407),.655,c.walnut[4],n=4)
    b.eased((0,6.343,18.729),(30.149,2.626,.553),.495,c.ash[4])
    for s in (-1,1):
        x=14.366*s
        b.eased((x,.497,7.151),(2.482,13.928,8.818),.491,c.walnut[3])
        b.eased((x,5.971,11.349),(2.548,3.429,14.492),.442,c.ash[3])
        b.eased((x,.187,11.768),(2.931,14.987,1.991),.784,c.oak[4])
        b.eased((x,-.468,12.499),(2.44,12.991,.649),.484,c.oak[5])
        b.front((x,-6.351,7.568),(1.524,.633,5.546),.449,c.ash[4])
        b.bore((x,-6.622,8.954),(x,-6.98,8.954),.437,c.gold[4],9)
        b.cushion((6.497*s,-1.405,6.716),12.966,12.702,3.676,ink[4],ink[6])
        r=Matrix.Rotation(1.374,3,"X")
        b.cushion((6.39*s,3.987,12.059),13.246,11.429,4.292,ink[3],ink[5],r)
        for j in range(3):
            t=Vector((6.39*s,3.987,12.059))+r@Vector(((j-1)*3.357,1.448,1.835))
            b.bore(t+Y*.488,t-Y*.325,.357,ink[2],9,.273)
    pillow(b,(-8.3,.064,11.551),7.764,3.71,7.422,(.282,-.283,-.462),c.red,False)
    pillow(b,(8.093,.411,11.382),8.223,3.769,7.304,(-.342,.236,-.377),c.sun,True)
    b.finish()


def seat():
    b=Joinery("Seat",c)
    b.eased((0,.134,.659),(30.748,13.337,1.318),.382,c.walnut[3])
    b.eased((0,0,1.381),(31.151,13.792,.428),.215,c.oak[5])
    b.eased((0,.123,4.469),(30.712,13.131,5.854),.492,c.ash[3])
    for s in (-1,1):
        b.drawer(7.418*s,-6.637,4.337,14.114,5.067,c.ash,2)
    b.eased((0,.017,7.419),(31.765,14.413,1.359),.547,c.oak[4])
    b.cushion((0,.439,9.271),31.011,13.077,2.551,c.juniper[4],c.wool[4])
    pillow(b,(8.917,3.778,14.042),9.232,4.417,8.486,(-.267,.179,-.412),c.juniper,False)
    b.finish()



def runner():
    b=Joinery("Runner",c)
    b.eased((0,0,.101),(30.867,13.687,.202),.343,c.sky[1],n=2)
    b.eased((0,0,.215),(29.837,12.669,.101),.216,c.walnut[4],n=2)
    b.eased((0,0,.283),(29.31,12.165,.083),.151,c.iron[2],n=2)
    for s in (-1,1):
        for y,w,shade in [(4.529,.332,c.red[4]),(5.079,.264,c.wool[4]),(5.599,.222,c.sun[4])]:
            b.box(0,s*y,.33,29.161,w,.043,shade)
        b.box(s*14.123,0,.347,.396,11.341,.071,c.sky[5])
        for i in range(25):
            b.box(s*15.383,(i-12)*.534,.148,1.129,.362,.171,c.wool[3+i%2])
    for i in range(7):
        x=(i-3)*3.91
        for k,r in enumerate((1.249,.767,.441)):
            colors=[c.sun[4],c.red[3],c.wool[5]] if i%2 else [c.sky[5],c.juniper[3],c.wool[4]]
            b.box(x,0,.334+.044*k,2*r,2*r,.047,colors[k],pi/4)
        for s in (-1,1):
            b.box(x,3.197*s,.342,.627,.627,.067,c.wool[4],pi/4)
    b.finish()


sofa("Baptism",c.sky)
sofa("Northwood",c.juniper)
seat()
runner()
export(MODELS/"northstar_furnishings"/"parlor.glb")
items=[("Baptism",16,5,0),("Runner",16,-11,0),("Seat",-16,5,0),("stack",-22,5,10.541,-.156)]
room_studio(scene,source,studio,c,"parlor",items,camera=(15,-86,57),focus=(0,.219,8.443),
            lens=45,wall=46,depth=51,back=14,width=1450,height=836,
            references={"library":["stack"]})
