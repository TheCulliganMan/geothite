"""An open hutch, cabin chests and continuous trestles for the four-square tables."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The carpenter’s bench")
c=HousePaint()


# Four independent segments meet flush at a centre joint. The outside arrises
# carry a carved bead, dovetail and welt. Top surface at ten pixels.
def corner(label,s,d):
    b=Joinery(label,c)
    x,y=s*5.412,d*5.412
    p=c.walnut
    b.lathe((x,y,0),[(0,.916,p[1]),(.286,1.044,p[2]),(.62,.993,p[4]),
            (.973,.625,p[3]),(2.689,.778,p[4]),(3.089,.948,p[2]),
            (3.276,1.012,c.oak[4]),(3.654,.621,p[4]),(4.246,.815,p[4]),
            (4.51,1.073,p[3]),(5.189,.998,p[4]),(5.511,.716,p[2])],10)
    b.eased((x,y,6.844),(2.245,3.018 if d==1 else 2.244,3.628),.211,p[4],n=2)
    b.box(x,-d*1.18,7.208,1.219,13.6,2.47,p[3])
    b.box(-s*1.18,y,7.21,13.6,1.215,2.47,p[3])
    for j in range(3):
        bx=s*(3.136-4.224*j)
        by=d*(3.136-4.224*j)
        b.front((bx,y+.609*d,7.342),(3.861,.236,1.822),.332,p[2],1)
        b.front((bx,y+.696*d,7.316),(3.417,.159,1.325),.283,p[4],1)
        b.eased((x+.609*s,by,7.342),(.167,3.831,1.822),.047,p[2],n=1)
        b.eased((x+.724*s,by,7.316),(.163,3.409,1.33),.052,p[4],n=1)
    for a,t,w,ink in [(8.421,14.861,.702,p[2]),(8.841,15.616,.642,c.oak[4]),
                      (9.371,16,.688,p[4])]:
        off=(t-16)/2
        b.box(s*off,d*off,a,t,t,w,ink)
    for j in range(4):
        b.box((j-1.5)*4,0,9.718,3.979,15.999,.151,c.oak[3+(j+(s==1))%2])
    for q in (0,1):
        b.bore((x,y+d*.967,6.734+1.148*q),(x,y+d*1.291,6.734+1.148*q),.217,c.gold[4],8)
        b.bore((x+.986*s,y,6.734+1.148*q),(x+1.291*s,y,6.734+1.148*q),.217,c.gold[4],8)
    # Hand-bound linen with a narrow berry stripe and checked corners.
    b.box(-.783*s,-.783*d,9.88,14.434,14.434,.222,c.wool[5])
    for off,width,ink in [(6.054,.547,c.red[2]),(5.59,.192,c.red[4]),
                          (4.26,.174,c.oak[4]),(3.973,.208,c.ash[3])]:
        b.box(off*s,-.819*d,10.006,width,14.356,.05,ink)
        b.box(-.819*s,off*d,10.035,14.356,width,.043,ink)
    for j in range(6):
        pos=4.715-j*2.123
        b.box(pos*s,4.98*d,10.062,.445,.448,.052,c.red[3],pi*.25)
        if j:
            b.box(4.98*s,pos*d,10.062,.445,.448,.052,c.red[3],pi*.25)
    b.finish()


def case(b,wood,panel,depth=13.2,pulls=2,diff=False):
    # A slight recess at the foot makes the skirt legible against the floor.
    for s in (-1,1):
        for d in (-1,1):
            b.eased((s*5.984,d*(depth*.5-.812),.916),(1.754,1.747,1.832),
                    .267,wood[3],n=2)
    b.eased((0,0,4.925),(14.641,depth,7.411),.24,wood[1],n=2)
    for s in (-1,1):
        b.box(6.819*s,-depth*.5,5.077,1.035,.827,7.289,wood[3])
        b.box(6.819*s,-depth*.5-.439,5.077,.424,.147,6.528,wood[5])
        for t in (-1,1):
            b.box(s*7.307,t*(depth*.5-.651),5.055,.503,1.076,6.876,wood[4])
        b.box(s*7.326,0,5.062,.363,depth-3.071,6.282,wood[2])
        b.box(s*7.538,0,5.069,.171,depth-4.284,5.519,wood[3])
    b.eased((0,0,1.599),(15.587,depth+.966,.988),.262,wood[4],n=2)
    b.box(0,0,8.577,15.31,depth+.763,.798,wood[3])
    b.eased((0,0,9.417),(15.946,depth+1.836,1.166),.383,wood[4])
    for i in range(3):
        b.box(0,depth*(i-1)*.267,10.001,15.541,.047,.021,wood[3])
    for s in (-1,1):
        b.box(s*6.987,0,10.014,.173,depth+.196,.044,wood[5])
        for d in (-1,1):
            b.box(s*6.987,d*(depth*.5-.684),10.037,.621,.621,.049,panel[2],pi*.25)
            b.box(s*6.987,d*(depth*.5-.684),10.065,.293,.293,.037,c.gold[4],pi*.25)
    for i in range(2):
        if diff and i:
            for x in (-3.093,3.093):
                b.drawer(x,-depth*.5-.026,6.626,6.039,2.789,wood,1)
        else:
            b.drawer(0,-depth*.5-.025,3.593+3.021*i,12.299,2.873,panel,pulls)


def hutch(label,wood,panel):
    b=Joinery(label,c)
    case(b,wood,panel)
    # An open niche with a stepped high back. Leave the top clear so a
    # short display can be read from the high overworld camera.
    b.front((0,6.569,16.927),(14.943,1.179,14.786),.572,wood[2])
    for j in range(5):
        x=(j-2)*2.746
        b.box(x,5.937,16.863,2.714,.402,13.762,panel[3+j%2])
        b.box(x-1.298,5.705,16.871,.098,.064,13.746,panel[5])
    for s in (-1,1):
        b.eased((s*6.96,5.277,16.841),(1.446,3.811,14.673),.332,wood[3],n=2)
        b.eased((s*6.96,3.413,16.862),(.511,.367,12.389),.133,wood[5],n=1)
        for z in (11.297,22.322):
            b.bore((s*6.96,3.49,z),(s*6.96,3.108,z),.262,c.gold[4],8)
        b.box(6.914*s,2.521,10.531,1.48,8.146,1.049,wood[4])
        b.bore((6.919*s,-.982,10.529),(6.919*s,4.246,14.768),.494,wood[3],6)
    for z,d,w,h,ink in [(23.511,3.417,15.674,.628,wood[4]),(24.044,3.942,15.909,.319,c.gold[4]),
                        (24.621,4.572,15.967,.91,wood[3]),(25.101,4.111,15.463,.301,wood[4])]:
        b.eased((0,7.18-.5*d,z),(w,d,h),.214,ink,n=2)
    b.finish()


def chest():
    b=Joinery("travelChest",c)
    b.eased((0,0,4.916),(14.583,11.738,9.624),.932,c.juniper[2])
    b.eased((0,0,.469),(14.989,11.951,.717),.405,c.walnut[3])
    b.eased((0,0,7.178),(14.963,11.991,1.411),.317,c.walnut[4])
    b.eased((0,0,7.511),(15.039,12.066,.195),.389,c.gold[4])
    b.eased((0,0,9.031),(14.747,11.788,2.248),.918,c.juniper[3])
    for s in (-1,1):
        x=s*4.619
        b.front((x,-5.964,4.877),(1.186,.328,9.109),.254,c.ash[3])
        b.eased((x,0,10.184),(1.214,10.459,.248),.172,c.ash[4])
        for d in (-1,1):
            for j in range(7):
                t,u=j*pi/14,(j+1)*pi/14
                b.eased((x,d*(5.206+.801*sin((u+t)*.5)),9.273+.911*cos((u+t)*.5)),
                        (1.172,.273,.214),.046,c.ash[3+j//6],n=1,
                        turn=Matrix.Rotation(-d*(t+u)*.5,3,"X"))
        for h in (1.53,5.785,8.932):
            b.bore((x,-6.123,h),(x,-6.246,h),.192,c.gold[5],8)
        for d in (-1,1):
            for z in (1.246,8.685):
                b.eased((6.612*s,5.145*d,z),(1.696,1.738,1.961),.41,c.gold[3])
        b.bend([(s*7.177,-1.548,5),(s*7.613,-1.522,4.682),
                (s*7.637,-1.245,3.426),(s*7.637,1.245,3.426),
                (s*7.613,1.522,4.682),(s*7.177,1.548,5)],.221,c.gold[4])
    b.front((0,-6.116,6.446),(2.663,.438,2.966),.52,c.gold[4])
    b.knob((0,-6.381,6.463),.559,c.iron)
    b.bend([(-1.567,0,10.19),(-1.331,0,11.431),(-.97,0,11.618),
            (.97,0,11.618),(1.331,0,11.431),(1.567,0,10.19)],.312,c.walnut[2])
    for x in (-1.621,1.621):
        b.box(x,0,10.363,1.214,1.352,.412,c.gold[3])
    b.finish()


layout=[]
for j,(label,s,d) in enumerate([
    ("BenchNW",-1,1),("BenchNE",1,1),("BenchSW",-1,-1),("BenchSE",1,-1)
]):
    corner(label,s,d)
    layout.append((label,8*s-18,8*d-19,0))
hutch("Hutch",c.walnut,c.oak)
hutch("Mariner",c.oak,c.juniper)
for name,wood,panel in [("walnutDrawers",c.walnut,c.walnut),("sideboard",c.oak,c.ash),
                        ("Counter",c.walnut,c.juniper)]:
    b=Joinery(name,c)
    case(b,wood,panel,diff=name=="walnutDrawers")
    b.finish()
chest()

export(MODELS/"northstar_furnishings"/"cabinetry.glb")
layout.extend([("Hutch",-26,7,0),("Mariner",-10,7,0),("Counter",6,7,0),
               ("walnutDrawers",22,7,0),("sideboard",27,-15,0,-.27),("travelChest",8,-23,0,.15)])
room_studio(scene,source,studio,c,"cabinetry",layout,camera=(28,-102,61),
            focus=(-3.6,-6,9.64),lens=43,wall=44,back=17,depth=71,width=1440,height=896)
