"""Oak timetable desk, bell and loose claim checks in the four smaller stations."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Glacier Line • schedule desk")
c=HousePaint()


from northstar_rail import compass, enamel, studio_view


enamel(c)
t=c.tin
a=c.gold
i=c.iron


o=c.oak
w=c.walnut


def bell(b,p):
    x,y,z=p
    b.lathe(p,[(0,3.582,w[1]),(.553,3.724,w[2]),(.812,3.527,w[4]),
               (.93,3.203,a[5]),(1.36,3.043,i[1]),(1.437,3.314,a[2]),
               (1.745,3.374,a[4]),(1.828,3.124,a[5]),(2.536,3.011,a[3]),
               (3.394,2.56,a[4]),(4.045,1.725,a[5]),(4.364,.826,a[6]),
               (4.522,.394,a[3]),(5.331,.288,i[4]),(5.461,.975,a[3]),
               (5.841,1.018,a[4]),(6.037,.863,a[6])],n=20)
    for j in range(2):
        for s in (-1,1):
            x1=x+s*4.631
            b.bore((x1,y+1.96*j-.977,z),(x1,y+1.96*j-.977,z+.292),.286,a[5],8,.228)


def desk():
    b=Joinery("Bell",c)
    for z,width,y,d,h,ink in [
            (.823,31.671,.144,30.941,1.593,w[2]),(1.898,31.042,.145,30.411,.742,a[3]),
            (7.632,30.171,.161,29.29,10.974,o[3]),(13.233,30.87,.145,30.106,.852,w[3]),
            (13.823,31.242,0,30.399,.549,a[4]),(14.674,31.718,0,31.473,1.229,o[5])]:
        b.eased((0,y,z),(width,d,h),.85,ink)
    for s in (-1,1):
        for y in (-10.872,-3.676,3.676,10.872):
            b.box(s*15.049,y,7.651,.554,6.84,8.756,o[2])
            b.box(s*15.32,y,7.621,.317,6.317,8.162,o[4])
        for z in (5.021,10.228):
            b.drawer(s*7.312,-14.34,z,13.627,4.934,o)
    b.eased((0,12.243,21.622),(30.402,4.482,14.619),.881,w[3])
    b.eased((0,12.083,28.617),(31.211,5.747,.682),.651,a[3])
    b.eased((0,11.979,29.385),(31.58,6.356,1.114),.982,w[3])
    # Split-flap schedule over the two drawers.
    b.front((-6.237,9.957,21.822),(15.511,1.164,11.486),.683,a[3])
    b.front((-6.237,9.472,21.822),(14.728,.891,10.822),.58,t[1])
    for j in range(3):
        z=25.003-j*3.155
        b.front((-6.237,8.944,z),(13.443,.54,2.727),.341,i[2])
        for k in range(6):
            x=-11.591+k*2.138
            b.box(x,8.603,z,1.978,.296,2.35,i[1])
            b.box(x,8.42,z,1.133+.263*((j+k)%2),.117,1.054,c.pan[5] if k<5 else c.glaze)
            b.box(x,8.311,z,1.91,.102,.163,i[2])
    b.front((7.826,9.771,21.803),(11.051,1.131,11.517),.669,w[1])
    b.front((7.826,9.249,21.877),(10.417,.68,10.712),.476,c.pan[5])
    b.front((7.826,8.865,25.767),(8.727,.31,1.313),.314,c.claret[4])
    for j in range(4):
        b.box(7.446-j*.332,8.814,23.87-1.74*j,7.873-.686*j,.334,.513,t[3])
    b.eased((5.341,-5.293,15.413),(16.034,14.661,.323),1.148,t[2])
    b.eased((5.351,-5.293,15.609),(15.82,14.48,.174),1.227,t[3])
    bell(b,(5.132,-5.961,15.632))
    # Numbered claim slips on an oak spindle, a small stamp pad, and a
    # pen resting across the carbon copy of this morning's manifest.
    for j in range(5):
        b.folio((-9.811,3.347,15.219+j*.413),7.927,5.034,.398,
                c.pan if j%2 else c.ivory,j*.059-.263)
    b.bore((-11.479,3.738,16.403),(-11.479,3.738,20.395),.178,a[4],8,.107)
    b.eased((-.711,4,15.879),(5.971,4.183,1.194),.511,c.claret[3])
    b.eased((-.711,4,16.432),(5.318,3.74,.374),.393,c.claret[1])
    b.folio((-8.811,-7.726,15.294),8.115,10.08,.332,c.paper,.16)
    for j in range(5):
        b.box(-9.02+j*.192,-5.46-j*1.298,15.689,5.862-j*.714,.419,.132,c.sky[3],.16)
    b.bore((-5.144,-12.671,15.987),(-9.451,-4.273,15.987),.419,t[2],8)
    b.bore((-9.451,-4.273,15.987),(-10.027,-3.111,15.987),.423,a[5],8,.069)
    b.finish()


desk()
export(MODELS/"northstar_furnishings"/"callcounter.glb")
studio_view(scene,source,studio,c,"callcounter",[("Bell",0,0,0)],(36,-64,54),
            (0,0,13.821),lens=53,width=1176,height=992,ground=False)
