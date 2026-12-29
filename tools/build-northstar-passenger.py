"""The mason’s sill and winter register, night switch, porter's canoe case and paddle."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Glacier Line • things people keep")
c=HousePaint()


from northstar_rail import compass, enamel, studio_view


enamel(c)
t=c.tin
a=c.gold
i=c.iron


from northstar_housewares import channels

w=c.walnut
o=c.oak


def limestone(b,x,y,z,wid,d,h):
    b.eased((x,y,z),(wid,d,h),.414,c.pan[4],.146)
    for j in range(9):
        u=sin(j*7.359+z)
        b.box(x+.396*wid*u,y-d/2,z+.294*h*sin(1.737*j),.217+.577*abs(u),
              .056,.114,c.pan[3+j%3])


def ledger(name,winter):
    b=Joinery(name,c)
    wood=c.oak if winter else c.walnut
    b.eased((0,0,.642),(15.886,15.707,1.249),.665,t[1])
    b.eased((0,0,1.585),(15.789,15.28,.73),.448,a[4])
    b.eased((0,.098,7.117),(15.112,14.766,10.366),.5,wood[3])
    for s in (-1,1):
        b.eased((s*6.673,-6.773,7.128),(1.177,1.989,10.381),.344,wood[4])
        b.box(s*6.693,-7.789,7.227,.338,.254,9.751,a[3])
    b.front((0,-7.324,7.133),(11.473,.489,8.929),.451,wood[2])
    b.front((0,-7.531,7.133),(10.853,.379,8.296),.553,wood[4])
    compass(b,(0,-7.817,7.221),3.677,a)
    b.eased((0,5.586,17.512),(15.683,4.472,13.062),.648,t[3])
    b.eased((0,5.576,23.733),(15.784,4.657,.738),.496,a[4])
    b.eased((0,5.576,24.441),(15.979,4.917,.947),.713,t[1])
    b.front((0,3.284,19.08),(13.951,.953,7.506),.631,a[4])
    b.front((0,2.881,19.08),(13.406,.743,6.969),.689,t[1] if winter else c.claret[2])
    channels(b,"ICE" if winter else "LOG",3.894,19.227,3.839,[(2.304,.57,c.pan[6])])
    if winter:
        limestone(b,0,-1.154,12.782,15.969,13.463,2.293)
    else:
        b.eased((0,-1.154,12.782),(15.969,13.463,2.293),.632,o[4])
    # A readable seam and rolled page blocks under the open double spread.
    b.eased((0,-1.091,14.159),(13.571,9.351,.572),.521,c.claret[3])
    for s in (-1,1):
        b.eased((s*3.228,-1.125,14.733),(6.243,8.989,.641),.461,c.pan[4])
        for k in range(4):
            x1=s*(.213+1.511*k)
            x2=s*(.213+1.511*(k+1))
            z1=15.034+.435*sin(k*.801)
            z2=15.034+.435*sin((k+1)*.801)
            pt=[(x1,-5.627,z1),(x2,-5.627,z2),(x2,3.229,z2),(x1,3.229,z1)]
            b.panel(pt if s==1 else pt[::-1],c.paper[6])
        for j in range(5):
            b.box(s*3.153,-4.483+1.462*j,15.544,3.625+.713*cos(j),.299,.14,
                  c.pane[3] if j!=4 else c.claret[3])
    b.box(0,-2.224,15.774,.554,9.023,.179,c.claret[4])
    b.bore((.311,-6.711,14.23),(6.283,-6.959,14.23),.341,c.sun[5],6)
    b.bore((.311,-6.711,14.23),(-.73,-6.656,14.23),.332,w[2],6,.063)
    b.bore((5.471,-6.919,14.23),(6.385,-6.973,14.23),.354,c.claret[4],6)
    b.finish()


def window():
    b=Joinery("Switch",c)
    b.eased((0,.211,.689),(31.867,15.428,1.336),.716,w[1])
    b.eased((0,.349,6.523),(30.834,14.527,10.848),.546,w[2])
    for x in (-11.004,-3.668,3.668,11.004):
        b.drawer(x,-6.633,8.031,6.919,5.914,o)
        for j in range(6):
            b.box(x-2.687+j*1.033,-6.923,3.373,.91,.269,3.228,w[4])
    b.eased((0,0,12.08),(31.898,15.733,1.225),.652,o[4])
    b.eased((0,5.433,20.888),(31.664,4.479,17.941),.426,w[2])
    b.eased((0,5.117,29.97),(31.929,5.398,1.341),.673,t[2])
    b.eased((0,5.112,30.809),(31.664,5.29,.582),.477,a[4])
    for x in (-10,0,10):
        b.front((x,3.156,21.281),(9.636,.994,15.574),.608,t[2])
        for k in range(2):
            b.front((x,2.682,17.747+7.278*k),(8.979,.724,6.93),.381,c.pane[3+k])
        for j in range(6):
            p=(x+j*1.347-3.49,2.227,16.729+.432*sin(j))
            b.box(*p,1.237,.258,.477,c.glaze if j%3==1 else c.pan[3])
        b.box(x,2.134,17.772,.313,.536,6.638,t[1])
        b.box(x,2.134,25.194,.313,.536,6.638,t[1])
    for j in range(3):
        b.folio((9.966,-2.641,12.663+1.351*j),7.239,6.561,1.336,
                (c.claret,t,c.pan)[j],j*.153-.171)
    b.eased((.898,-2.913,14.521),(6.633,5.373,3.619),.147,c.pan[3])
    b.box(.761,-2.886,14.556,.397,5.531,3.832,a[6])
    b.box(.843,-2.746,14.585,6.873,.47,3.821,a[6])
    b.lathe((-9,-2.567,12.683),[(0,3.41,i[2]),(1.153,3.657,t[2]),(1.843,3.084,a[3]),
              (2.479,2.633,t[3]),(3.625,2.948,c.lit),(7.933,2.398,c.cream),
              (8.87,2.787,c.lit),(9.231,3.144,a[4]),(9.837,3.232,t[3]),
              (10.823,1.861,t[2]),(11.651,1.861,t[1]),(12.054,2.104,a[5])],n=16)
    for s in (-1,1):
        b.bend([(-9+s*x,-2.612,z) for x,z in [(2.115,13.88),(3.447,15.406),
            (3.796,17.225),(3.717,21.722),(3.365,22.918),(1.173,24.137)]],.403,t[2])
    b.hoop((-9,-2.621,25.571),1.731,.249,a[4],axis=Y,n=16)
    b.finish()


def paddle():
    b=Joinery("Paddle",c)
    # Rest on edge with the grip under the outside seat.
    b.bore((-27.36,0,1.817),(11.927,0,1.817),.561,o[5],9)
    b.bore((-27.699,0,.623),(-27.699,0,2.988),.623,w[4],8)
    for x,m in [(-26,a[4]),(-20.683,c.claret[3]),(-19.711,c.pan[5]),(9.427,w[3])]:
        b.bore((x-.463,0,1.817),(x+.463,0,1.817),.589,m,8)
    outline=[(10.647,1.486),(15.94,.618),(21.044,.136),(25.419,.118),
             (27.608,.546),(28.354,1.776),(27.707,3.029),(25.132,3.565),
             (20.974,3.475),(15.971,3.001),(10.642,2.253)]
    b.relief(outline,.343,.639,w[3])
    for k in range(4):
        x0=15.634+k*1.533
        b.relief([(x0,.823-k*.126),(x0+1.612,.707-k*.126),
                  (x0+2.349,3.093+k*.13),(x0+.717,3.041+k*.13)],-.298,.153,
                 [c.claret[4],a[4],c.pan[6],c.claret[4]][k])
    b.bore((11.124,-.334,1.823),(26.128,-.423,1.823),.217,o[5],8,.126)
    b.finish()


def portage():
    b=Joinery("Portage",c)
    for y in (-8.712,8.712):
        b.eased((0,y,.746),(14.837,11.628,1.438),.811,w[1])
        b.eased((0,y,3.322),(12.882,8.913,4.48),.629,o[3])
        for x in (-5.041,5.041):
            b.eased((x,y,4.611),(1.886,5.387,7.428),.937,w[2])
            b.eased((x,y,8.493),(2.262,5.873,.726),.759,a[4])
            b.bore((x,y-2.711,5.64),(x,y-2.883,5.64),.393,a[4],9)
    # Shaped canvas, oak laths and two leather straps wrap the hull.
    b.cushion((0,0,9.484),10.444,30.466,8.428,c.juniper[3],o[4])
    b.cushion((0,0,12.516),9.713,30.723,5.667,t[4],c.pan[3])
    for s in (-1,1):
        y=7.899*s
        for j in (-.498,0,.498):
            b.bend([(x,y+j,z) for x,z in [(-4.211,7.644),(-5.177,9.619),(-4.866,12.521),
                    (-4.578,13.914),(-3.328,14.898),(0,15.499),(3.261,14.883),
                    (4.443,14.136),(4.955,12.483),(5.249,9.711),(4.121,7.816)]],
                   .345,w[3],sides=7)
        b.eased((.487,y,15.668),(2.391,1.971,.419),.412,a[4])
        b.box(.544,y,15.891,1.724,1.394,.153,w[2])
        b.box(.788,y,15.993,.971,.349,.226,a[5])
    b.bend([(0,y,h) for y,h in [(-3,15.22),(-2.414,17.313),(-1.281,17.771),
            (1.953,17.771),(2.692,17.341),(3.121,15.16)]],.557,w[4],sides=9)
    b.front((0,-14.737,11.361),(5.928,1.138,4.047),.769,c.claret[3])
    b.front((0,-15.316,11.361),(5.511,.342,3.628),.647,c.claret[4])
    for j in range(5):
        x=(j-2)*.972
        for z in (9.974,12.735):
            b.bore((x-.139,-15.57,z-.224),(x+.132,-15.57,z+.248),.103,c.pan[5],5)
    compass(b,(0,-15.588,11.414),1.371,c.pan)
    b.finish()


ledger("IceLog",True)
ledger("SignalLog",False)
paddle()
portage()
window()
export(MODELS/"northstar_rail"/"passenger.glb")
studio_view(scene,source,studio,c,"passenger",
            [("Switch",-31,15.771,0),("SignalLog",-7,15.771,0),("IceLog",9,15.771,0),
             ("Portage",34,5,0),("Paddle",-12,-21.9,0)],
            (61,-126,89),(-1,1,13.551),lens=51,width=1496,height=864,ground=False,
            lamps=[(-40,10.486,18.334,178)])
