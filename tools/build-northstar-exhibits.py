"""Museum island, pottery turntable and standing enamel mount."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The makers of the upper river")
c=HousePaint()



def stiles(b,ink):
    for s in (-1,1):
        x=s*13.846
        for y in (-11.347,10.655):
            b.lathe((x,y,0),[(0,1.482,c.iron[2]),(.349,1.528,c.iron[3]),(.674,1.273,c.gold[4]),
                             (.961,1.083,c.gold[3]),(1.279,.664,c.gold[4]),(1.503,.711,c.gold[2]),
                             (6.526,.667,ink[3]),(6.989,.83,c.gold[3]),(7.255,.706,c.gold[5]),
                             (11.817,.424,c.gold[3]),(12.501,.784,c.gold[4]),(12.758,.716,c.gold[3]),
                             (12.927,.513,c.gold[2]),(13.372,.897,c.gold[4]),(14.007,.91,c.gold[4]),
                             (14.398,.561,c.gold[5]),(14.536,.317,c.gold[4])],12)
        for j in range(2):
            b.bend([(x,-11.347+22.002*k/12,12.446-3.806+3.806*((k-6)/6)**2
                     +(.083 if j else -.071)) for k in range(13)],.331,c.plum[3+j],8)
        b.bore((x,-11.342,4.281),(x*.763,-8.042,4.281),.736,ink[3],8)
        b.bore((x,10.682,4.281),(x*.7,8.716,4.281),.736,ink[3],8)
        # Shield the lamps so the glow is visible mainly from the object side.
        p=Vector((s*11.058,-9.744,9.649))
        d=Vector((-s,.981,.337)).normalized()
        b.lathe(p,[(0,.781,c.iron[3]),(.789,.872,c.iron[2]),(1.338,1.24,c.gold[4]),
                   (1.457,1.193,c.gold[5]),(1.461,.939,c.iron[2]),(1.317,.861,c.cream)],12,d)
        b.bore(p-Z*1.296,p,.458,c.iron[2],8)


def ticket(b):
    b.eased((0,-11.638,3.394),(16.672,4.858,6.778),1.331,c.walnut[2])
    b.eased((0,-11.731,6.582),(17.287,5.346,.651),.893,c.ash[3])
    turn=Matrix.Rotation(.383,3,"X")
    p=Vector((0,-12.535,8.146))
    def tile(x,y,z,w,d,h,r,ink):
        b.eased(p+turn@Vector((x,y,z)),(w,d,h),r,ink,turn=turn)
    tile(0,0,-.409,16.755,5.915,2.365,.557,c.walnut[4])
    tile(0,0,.885,15.671,5.179,.273,.386,c.gold[4])
    tile(0,0,1.018,15.032,4.687,.226,.294,c.paper[4])
    tile(-4.71,0,1.193,3.736,3.37,.144,.253,c.teal[3])
    for j in range(4):
        a=tau*j/4
        b.bore(p+turn@Vector((-4.71,0,1.296)),
               p+turn@Vector((-4.71+1.422*cos(a),1.392*sin(a),1.296)),.507,c.gold[5],4,.031)
    for i,w in enumerate((6.676,8.052,5.766,7.079)):
        tile(-1.861+w*.5,1.263-.828*i,1.186,w,.477 if not i else .203,.151,.081,
             c.teal[2] if not i else c.sky[3])
    b.front((0,-14.193,3.346),(13.663,.757,2.496),.377,c.walnut[4])
    for i in range(7):
        b.front(((i-3)*1.813,-14.663,3.37),(.841,.292,.971),.241,c.gold[3])


def stand():
    for label,ink in (("Island",c.juniper),("Rotunda",c.teal)):
        b=Joinery(label,c)
        for z,w,d,h,r,col in [(.644,26.445,22.519,1.288,1.721,c.iron[2]),
                             (1.399,26.879,23.024,.446,1.766,c.gold[4]),
                             (4.383,25.837,22.064,5.651,1.661,ink[3]),
                             (6.896,26.431,22.611,.682,1.789,c.walnut[3]),
                             (7.429,26.887,23.154,.452,1.737,c.ash[4]),
                             (7.845,27.012,23.332,.568,1.843,c.gold[4]),
                             (8.363,26.675,22.977,.682,1.732,ink[1])]:
            b.eased((0,0,z),(w,d,h),r,col,n=4)
        for j in range(9):
            for s in (-1,1):
                b.eased((s*12.927,(j-4)*2,4.183),(.237,1.449,4.826),.076,ink[4],n=1)
                if j<2:
                    b.eased((s*(8.891+2.103*j),-11.083,4.178),(1.342,.346,4.738),
                            .151,ink[4],n=1)
        if label=="Island":
            b.eased((0,1.021,8.86),(23.309,18.729,.344),1.388,c.gold[3])
            b.eased((0,1.021,9.168),(22.62,17.998,.508),1.228,c.red[1])
            b.eased((0,1.021,9.393),(21.754,17.094,.062),1.119,c.plum[2])
        else:
            b.lathe((0,1.021,8.695),[(0,10.172,ink[1]),(.684,10.377,ink[4]),(.992,10.158,ink[3]),
                                     (1.177,9.718,c.gold[4]),(1.203,9.361,c.gold[5]),
                                     (1.427,9.16,c.iron[2]),(2.688,8.978,ink[3]),
                                     (2.973,9.568,ink[4]),(3.601,9.894,c.gold[4]),(3.823,9.319,c.paper[3])],28)
            for j in range(18):
                v=ray(tau*j/18)
                b.bore(v*9.041+Y*1.021+Z*10.051,v*9.011+Y*1.021+Z*11.418,.187,c.gold[3],6)
        stiles(b,ink)
        ticket(b)
        b.finish()


def tripod():
    b=Joinery("Easel",c)
    for x in (-6.638,6.638):
        b.bore((x,1.689,0),(x*.342,2.191,16.732),.751,c.walnut[4],8)
        b.bore((x*.342,2.191,16.732),(x*.801,6.112,0),.562,c.walnut[3],8)
    b.eased((0,1.934,14.717),(13.656,1.789,1.493),.427,c.walnut[3])
    b.eased((0,-.516,1.778),(21.933,5.51,1.266),.366,c.ash[4])
    b.eased((0,-.516,2.309),(22.016,5.621,.369),.188,c.gold[4])
    for s in (-1,1):
        b.eased((s*7.089,-2.688,2.656),(1.398,1.109,1.177),.289,c.walnut[3])
    b.finish()


stand()
tripod()
export(MODELS/"northstar_furnishings"/"exhibits.glb")
items=[]
for i,(node,size,yaw) in enumerate([("Owletch",1.551,0),("pine",1.561,0),("gear",1.708,-.181),
                                    ("train",1.683,.237),("boat",1.581,-.237),("bowl",1.714,.148)]):
    x=(i%3-1)*32
    y=16-32*(i//3)
    round_top=node in {"pine","bowl"}
    items.append(("Rotunda" if round_top else "Island",x,y,0))
    if node=="Owletch":
        items.append(("Easel",x,y+1.021,9.424))
        items.append(("Owletch",x,y+1.021,21.598,0,size))
    else:
        items.append((node,x,y+1.021,12.518 if round_top else 9.424,yaw,size))
room_studio(scene,source,studio,c,"exhibits",items,camera=(19,-125,109),focus=(0,-1.722,11.654),
            lens=46,wall=63,depth=103,back=36,width=1632,height=1080,
            references={"fairday":["train"],"florist":["pine"],"outfitter":["boat"],
                        "benchtools":["gear"],"plaques":["Owletch"],"stoneware":["bowl"]})
