"""Trail notices, route guides, a miniature inlet and the forest waiting bench."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("South checkpoint bays")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen

from northstar_gates import miniature, compass


def notices():
    b=Joinery("Bulletin",c)
    bench(b,32,32,8.443,ink=c.walnut,top=c.ash,drawers=1)
    frame(b,32,32,9.62,23.491,5.371,c.ash)
    b.front((0,10.476,16.591),(28.139,.577,13.953),.53,c.ash[3])
    for i,(x,h,ink,a) in enumerate([(-8.192,16.474,c.juniper,.123),(-.969,16.919,c.plum,-.152),
                                    (8.271,16.389,c.teal,.049)]):
        b.origin=Vector((x,10.189-i*.131,h))
        b.rotation=Matrix.Rotation(a,3,"Y")
        b.front((0,0,0),(8.829,.211,11.308),.287,c.paper[4+i%2])
        b.front((0,-.143,2.971),(7.752,.136,2.711),.244,ink[4])
        for j in range(4):
            b.box(-.526,-.173,.311-j*1.361,5.526-j%2,.13,.286,c.walnut[2])
        b.bore((-.47,.17,4.895),(-.47,-.773,4.895),.465,c.gold[4],9)
    b.origin=Vector()
    b.rotation=Matrix.Identity(3)
    b.folio((6.447,-5.746,8.458),13.318,10.336,1.923,c.plum,.119)
    b.folio((6.117,-5.078,10.381),11.582,8.026,1.394,c.juniper,-.152)
    compass(b,-7.076,-5.97,8.461,5.216)
    b.finish()


def reports():
    b=Joinery("Reports",c)
    bench(b,32,32,9.184,drawers=1,ink=c.juniper,top=c.ash)
    # Routed blotter with a slim pencil well at the public edge.
    b.eased((0,-2.963,9.391),(29.423,20.641,.466),.961,c.juniper[2])
    b.eased((0,-2.963,9.654),(28.679,19.904,.19),.723,c.juniper[3])
    b.eased((0,10.97,9.524),(29.692,5.784,.886),.757,c.walnut[3])
    b.eased((0,10.97,9.975),(26.995,4.272,.141),.587,c.walnut[1])
    for j in range(3):
        x=8.37*(j-1)
        pen(b,(x-3.855,9.773,10.337),(7.55,2.116,0),[c.teal,c.red,c.oak][j])
    b.finish()


def rest():
    b=Joinery("Bench",c)
    for side in (-1,1):
        x=side*13.617
        for y in (-11.714,11.714):
            b.eased((x,y,3.468),(2.778,2.35,6.936),.535,c.walnut[3])
            b.eased((x,y,.761),(2.992,2.493,1.519),.447,c.gold[3])
        b.eased((x,0,5.822),(2.719,28.135,1.654),.919,c.ash[4])
        b.eased((x,12.789,9.476),(2.136,2.346,13.387),.629,c.walnut[3])
        for y in (10.239,-8.417):
            b.bore((x,y,6.627),(x,y,10.411),.755,c.gold[4],11)
        b.eased((x,1.671,10.768),(2.869,23.626,1.568),1.412,c.ash[4])
    for i in range(6):
        b.eased((0,8.614-i*4.186,6.897),(31.414,3.945,1.237),.526,c.ash[4+i%2])
    for i in (0,1,2):
        b.front((0,12.378,9.324+i*3.068),(31.082,1.391,2.673),.843,c.ash[4+i%2])
        for s in (-1,1):
            b.bore((13.626*s,11.859,9.352+i*3.068),(13.626*s,11.416,9.352+i*3.068),.336,c.gold[4],9)
    for side in (-1,1):
        b.cushion((side*5.991,-1.6,8.149),11.628,21.47,1.839,c.juniper[4],c.gold[4])
    b.finish()


def shore():
    b=Joinery("Shoreline",c)
    bench(b,32,32,6.391,ink=c.walnut,top=c.ash,drawers=1)
    b.eased((0,0,6.546),(30.021,29.854,.541),1.284,c.gold[4])
    b.eased((0,0,6.831),(29.23,29.097,.386),1.034,c.teal[3])
    line=[(-14.414,2.331),(-11.49,4.061),(-9.126,4.335),(-5.712,2.173),
          (-2.491,.121),(.559,-1.291),(2.736,-.786),(4.773,-2.01),
          (5.936,-5.44),(8.991,-6.57),(11.777,-4.763),(14.415,-2.187)]
    for j,(dy,ink) in enumerate([(-1.861,c.teal[5]),(-1.168,c.ash[6]),(0,c.leaf[3]),(.892,c.juniper[4])]):
        v=7.001+j*.293
        path=[(x,y+dy,v) for x,y in line]+[(14.415,13.467,v),(-14.414,13.467,v)]
        b.prism(path,Z*.327,ink)
    for i in range(7):
        for j in range(3):
            x=i*3.782-10.252+j*1.116
            h=3.241+cos(x*.941)*.986+j*.917
            miniature(b,(x,8.164+1.528*j+sin(i),8.163),h,(i+j)%2)
    for x,y in ((5.984,.629),(7.756,2.253),(8.776,-1.593),(11.117,-2.074)):
        miniature(b,(x,y,8.052),4.953+cos(x),0)
    for i in range(5):
        y=1.381-i*1.043
        b.box(-3.393,y,8.288,3.517,.979,.339,c.ash[4+i%2])
    for s in (-1,1):
        b.bore((-3.44+1.609*s,-2.875,6.97),(-3.44+1.609*s,-2.875,9.131),.297,c.walnut[3],8)
    for i in range(8):
        x=-10.43+i*2.831
        b.eased((x,-10.416+2.317*cos(i*2.276),7.067),(2.743,.437,.128),.221,c.sky[6])
    b.finish()


notices()
reports()
rest()
shore()
export(MODELS/"northstar_furnishings"/"checkpoints.glb")
room_studio(scene,source,studio,c,"checkpoints",
            [("Bulletin",-48,0,0),("Shoreline",-16,0,0),("Reports",16,0,0),("Bench",48,0,0),
             ("Ledger",23,-2.928,9.76,0,.928),("Gauge",8,-2.928,9.76,0,.928)],
            camera=(3,-122,114),focus=(0,-2,11),lens=40,back=18,wall=59,depth=88,
            width=1612,height=806,samples=15,references={"crossingdesk":["Ledger","Gauge"]})
