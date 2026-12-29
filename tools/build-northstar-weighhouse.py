"""St. Paul dispatch counter. Spring scale, folded receipt roll and sack truck."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, channels, room_studio
from northstar_mailroom import folders, mail, parcel
from northstar_rail import clock_face, compass, enamel


scene,source,studio=begin("Pounds and ounces")
c=HousePaint()
enamel(c)
a,t,m,i,o,g=c.gold,c.tin,c.claret,c.iron,c.oak,c.juniper


def scale():
    b=Joinery("Scale",c)
    x=6.533
    for s in (-1,1):
        for k in (-1,1):
            b.lathe((x+5.381*s,8.721*k,0),[(0,.972,i[1]),(.583,1.072,i[2]),
                       (1.387,1.142,a[3])],n=9)
    for z,w,d,h,ink in [(1.491,16.811,22.549,1.097,i[2]),(2.219,16.354,22.277,.521,a[4]),
                        (3.875,15.823,21.483,2.914,t[3]),(5.467,15.411,20.932,.476,t[4]),
                        (5.927,14.713,20.591,.489,t[2])]:
        b.eased((x,0,z),(w,d,h),1.718,ink)
    b.front((x,-10.522,3.681),(9.613,.74,2.671),.584,a[3])
    b.front((x,-10.993,3.636),(8.361,.356,1.917),.337,t[2])
    for j in range(6):
        b.box(x-2.968+1.179*j,-11.212,3.631,.592,.311,.875,c.pan[5])
    for s in (-1,1):
        b.bore((x+s*3.77,3.234,5.846),(x+s*3.77,3.234,8.579),1.097,i[4])
        b.hoop((x+s*3.77,3.234,7.136),1.089,.262,a[3],n=10,sides=6)
    b.eased((x,3.217,8.617),(15.47,13.031,1.217),1.341,i[4])
    b.eased((x,3.212,9.268),(16.731,13.869,.649),1.328,i[6])
    parcel(b,(x,3.216,9.579),(11.617,9.391,6.878),c.pan,g,.823)
    b.lathe((x,-7.981,5.778),[(0,2.114,t[2]),(1.388,2.261,t[4]),(2.037,1.771,a[4]),
               (2.774,1.781,t[2]),(6.432,1.429,t[4]),(7.315,2.071,a[4])],n=12)
    dial=(x,-6.319,14.033)
    b.lathe(dial,[(0,4.988,t[2]),(.634,5.481,t[4]),(3.967,5.719,t[3]),
              (4.817,5.782,a[3]),(5.064,5.353,a[5]),(5.194,5.046,i[2]),
              (4.871,4.721,c.pan[6])],n=32,axis=-Y)
    ctr=Vector((x,-11.353,14.033))
    for j in range(27):
        q=tau*(j-13)/34
        v=Vector((sin(q),0,cos(q)))
        col=m[3] if j>20 else i[2]
        b.bore(ctr+v*4.51,ctr+v*(3.491 if j%3==1 else 4.133),.119 if j%3==1 else .087,col,6)
    b.bore(ctr-X*1.08-Z*.883-Y*.107,ctr+X*3.379+Z*2.183-Y*.107,.295,m[3],7,.074)
    b.bore(ctr,ctr-Y*.734,.672,t[1],12,.467)
    b.bore(ctr-Y*.734,ctr-Y*.932,.337,a[4],10)
    b.box(x,-11.391,11.132,2.421,.231,.483,i[2])
    parcel(b,(-8.762,.722,0),(12.726,16.399,10.772),o,c.pan,1.091)
    b.finish()


def hand_truck():
    b=Joinery("Truck",c)
    turn=Matrix.Rotation(-.182,3,"X")
    def at(x,y,z):
        return Vector((0,4.141,1.557))+turn@Vector((x,y,z))
    b.eased(at(0,-6.228,1.014),(20.217,14.394,1.579),.591,i[4],turn=turn)
    b.bore((-12.733,6.732,4.543),(12.733,6.732,4.543),.789,i[2],9)
    for s in (-1,1):
        b.lathe((9.877*s,6.732,4.543),[(0,3.316,i[2]),(.361,4.211,i[1]),
               (.833,4.542,i[2]),(2.766,4.542,i[2]),(3.323,4.172,i[1]),(3.674,3.457,t[3]),
               (3.569,2.978,t[4]),(3.499,1.738,i[3]),(4.163,1.464,a[4]),(4.472,.763,i[2])],
               n=18,axis=s*X)
        b.bend([at(8.151*s,0,1.034),at(8.151*s,0,27.499),at(8.151*s,1.242,28.709),
                at(8.151*s,5.14,30.657)],.972,m[3],sides=9)
        b.bore(at(8.151*s,1.242,28.709),at(8.151*s,5.14,30.657),1.177,t[1],9)
        for h in (5.316,13.781,22.663):
            b.bore(at(8.151*s,-.613,h),at(8.151*s,-1.244,h),.639,a[3],8)
    for z in (5.316,13.781,22.663):
        b.eased(at(0,.34,z),(16.604,1.01,2.819),.466,m[2],turn=turn)
    b.finish()


scale()
hand_truck()
export(MODELS/"northstar_furnishings"/"weighhouse.glb")
pieces=[("PressTable",-16,0,0),("Scale",-16,0,10.255),("Truck",16,0,0,-.16)]
room_studio(scene,source,studio,c,"weighhouse",pieces,camera=(11,-84,52),
            focus=(0,0,15.754),lens=47,back=18,depth=53,wall=45,width=1264,height=875,
            references={"pressroom":["PressTable"]})
