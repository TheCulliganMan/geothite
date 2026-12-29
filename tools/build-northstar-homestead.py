"""Nelson and Lind farm kitchens. Each continuous side run occupies the
same narrow strip of floor as the original plank, hearth and hutch drawings.
"""
from math import cos, pi, sin, tau
from random import Random
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The two farm kitchens")
c=HousePaint()
rng=Random(2264)


def kettle(b,x,y,z):
    b.lathe((x,y,z),[(0,2.44,c.iron[1]),(.309,2.842,c.gold[2]),(1.191,3.306,c.plum[3]),
            (2.832,3.103,c.plum[4]),(3.652,2.414,c.plum[4]),(3.854,2.317,c.gold[5]),
            (4.194,2.402,c.gold[4]),(4.586,1.122,c.plum[4]),(4.692,.463,c.iron[1]),
            (5.264,.711,c.iron[2]),(5.497,.555,c.iron[3])],18)
    b.bend([(x+3.543*cos(t*pi/14),y,z+2.275+5.29*sin(t*pi/14))
            for t in range(15)],.269,c.iron[1])
    b.bend([(x+3.543*cos(t*pi/14),y,z+2.275+5.29*sin(t*pi/14))
            for t in range(5,10)],.477,c.walnut[4])
    for sign in (-1,1):
        b.bore((x+sign*2.733,y,z+2.382),(x+sign*3.756,y,z+2.382),.522,c.gold[4])
    v=Vector((x-1.85,y-1.082,z+1.655))
    d=Vector((-2.734,-.185,1.875))
    b.bore(v,v+d,1.206,c.plum[4],12,.772)
    b.bore(v+d,v+d+Z*.512,.842,c.gold[5],12)
    b.bore(v+d+Z*.501,v+d+Z*.538,.672,c.iron[1],12)


def oven():
    b=Joinery("Hearth",c)
    g,t=c.gold,c.iron
    for i in range(6):
        for j in range(2):
            b.eased(((i-2.5)*7.964,(j-.5)*7.86,.231),(7.953,7.854,.452),.236,t[3+(i+j)%2],n=1)
    # Delft ribbons around the full fireproof lining. Most of the tile
    # centre disappears behind the stove, so join the bottom panels.
    b.box(0,6.942,10.682,41.76,1.19,20.638,c.juniper[1])
    for i in range(11):
        x=(i-5)*3.732
        for j in range(3):
            z=11.974+3.357*j
            b.box(x,6.201,z,3.638,.435,3.241,c.ivory[5-(i+j)%2])
            if (i+j)%2==1:
                for sign in (-1,1):
                    p=Vector((x,5.936,z))
                    bead(b,p,Vector((1.462*sign,0,0)),.272,[c.teal[2],c.teal[4]],4)
                    bead(b,p,Z*sign*1.325,.407,[c.teal[2],c.teal[5]],4)
    for z in (10.083,20.575):
        b.eased((0,6.131,z),(42.21,2.101,.816),.328,c.juniper[4],n=2)
        b.box(0,5.017,z+.227,41.624,.269,.203,c.teal[6])
    for x in (-11.791,11.791):
        for y in (-4.165,3.845):
            b.lathe((x,y,.446),[(0,1.252,t[1]),(.444,1.245,t[2]),(.972,.771,t[3]),
                                 (2.169,1.383,t[2]),(2.311,1.537,g[3])],9)
    b.eased((0,.274,2.898),(28.646,12.363,1.453),.693,t[1])
    b.eased((0,.402,6.971),(27.322,11.301,8.442),.782,c.juniper[2])
    b.eased((0,.283,10.768),(28.017,11.624,.655),.322,g[4])
    b.eased((0,.182,11.364),(28.73,12.463,.894),.482,t[2])
    for x,w in ((-9.103,7.291),(1.168,11.792),(10.618,5.28)):
        b.front((x,-5.473,6.96),(w,.832,6.557),.791,c.juniper[4])
        b.front((x,-5.926,6.929),(w-.857,.177,5.799),.444,c.juniper[3])
    b.front((1.237,-6.001,6.609),(10.054,.464,3.773),.766,t[0])
    for j in range(6):
        b.front((-2.392+1.471*j,-6.232,6.707),(.802,.184,2.273),.401,t[2])
    for x in (-2.961,5.414):
        b.bore((x,-5.931,9.159),(x,-7.085,9.159),.259,g[3])
    b.bore((-3.442,-7.085,9.159),(5.845,-7.085,9.159),.347,g[5])
    b.front((-9.103,-6.216,7.46),(6.052,.565,3.751),.482,t[1])
    b.front((-9.103,-6.562,7.421),(5.242,.19,2.707),.551,c.berry)
    for i in range(5):
        x=-11.225+i*1.022
        b.bore((x,-6.642,6.164),(x,-6.642,8.724),.162,t[0],6)
        bead(b,Vector((x+.47,-6.683,6.127)),Vector((-.193,0,1.25+i%3*.523)),.28,
             [c.sun[3],c.lit],5)
    b.knob((-9.112,-6.124,4.742),.697)
    for z in (5.864,8.271):
        b.knob((10.628,-6.016,z),.734)
    for x,y,r in ((-9.224,-.554,3.662),(.215,.822,3.918),(8.879,-1.76,2.631)):
        b.lathe((x,y,11.775),[(0,r,t[0]),(.208,r,t[1]),(.289,r-.322,t[3]),
                               (.336,r-.538,t[1])],16)
    kettle(b,-9.172,-.612,12.11)
    # A cast pan with a banded handle and an open brass hanging eye.
    b.lathe((.221,.691,12.091),[(0,2.748,t[0]),(.938,3.461,t[3]),(1.018,3.217,t[4]),
                                 (.27,2.786,t[2])])
    b.bore((2.666,-1.231,12.931),(7.638,-5.027,13.563),.393,c.walnut[4],8,.557)
    b.lathe((9.48,3.041,11.771),[(0,2.29,t[0]),(.509,2.274,t[3]),(.768,1.635,t[2]),
            (11.479,1.634,t[1]),(11.811,1.784,t[4]),(12.291,1.805,t[2]),
            (12.555,1.671,t[3]),(16.238,1.672,t[2])])
    b.bend([(9.48,3.041+2.688*(1-cos(i*pi/14)),27.99+2.688*sin(i*pi/14))
            for i in range(8)]+[(9.48,7.402,30.678)],1.668,t[2],15)
    b.bore((9.48,6.575,30.678),(9.48,7.402,30.678),2.479,t[3],16)
    for sign in (-1,1):
        x=sign*17.849
        b.box(x,.821,5.159,6.574,9.131,9.366,c.walnut[2])
        for z in (3.047,7.474):
            b.drawer(x,-3.791,z,6.253,4.256,c.oak)
        b.eased((x,.607,10.379),(7.051,10.965,1.118),.457,c.ash[5])
    jars(b,-17.827,1.406,10.961,5.397,2.479,c.juniper)
    b.lathe((17.742,.881,10.946),[(0,1.636,c.sky[2]),(.687,1.926,c.sky[3]),
            (4.299,2.166,c.sky[5]),(4.545,2.313,c.ivory[5]),(4.721,1.982,c.ivory[4]),
            (4.033,1.775,c.sky[1])],14)
    for i in range(3):
        a=Vector((17.742,.881,13.817))
        d=Vector(((i-1)*2.019,-.17-i*.39,4.383+(i%2)*1.784))
        b.bore(a,a+d,.239,c.oak[4],7)
        bead(b,a+d-.157*Z,d.normalized()*2.188,.692,[c.oak[4],c.oak[5]],8)
    b.finish()


def split_wood():
    b=Joinery("Kindling",c)
    for z in (1.193,5.838):
        b.eased((0,.773,z),(27.168,11.23,.948),.376,c.walnut[3],n=2)
    for x in (-12.85,12.85):
        for y in (-4.055,5.417):
            b.box(x,y,4.165,1.15,1.19,8.329,c.ash[3])
            b.eased((x,y,8.424),(1.483,1.49,.619),.246,c.ash[4],n=2)
        for z in (3.911,7.207):
            b.box(x,.687,z,1.067,9.476,.892,c.ash[4])
    for j in range(3):
        count=8-j if j else 8
        for i in range(count):
            r=1.25+rng.random()*.278
            x=(i-(count-1)*.5)*3.024
            z=(3.304,7.712,10.4)[j]
            p=Vector((x,-5.3-rng.random()*.982,z))
            a=Vector((rng.uniform(-.09,.09),1,rng.uniform(-.051,.051))).normalized()
            bark=c.walnut[rng.choice((1,2,3,4))]
            if (i+j)%4==1:
                bark=c.wool[4]
                for k in range(5):
                    v=p+a*(.554+2.149*k)+Z*r*(.964-.017*k)
                    b.bore(v-X*.499,v+X*.499,.089,c.ash[2],5)
            b.bore(p,p+a*11.599,r,bark,7,r*.886)
            b.bore(p,p-a*.167,r*.899,c.oak[i%2+4],7)
            b.bore(p-a*.166,p-a*.237,r*.456,c.oak[3],7)
            if i%3==1:
                b.bore(p-a*.249,p-a*.267+Z*r*.855+X*.34,.069,c.ash[2],4)
    b.finish()


def pail():
    b=Joinery("Pail",c)
    b.lathe((0,0,0),[(0,3.756,c.iron[1]),(.409,3.791,c.iron[3]),(6.353,4.759,c.sky[4]),
            (6.455,4.939,c.iron[5]),(6.934,4.976,c.iron[6]),(6.847,4.442,c.iron[4]),
            (4.297,4.026,c.iron[2]),(4.172,4.062,c.teal[2])],18)
    b.bend([(4.936*cos(t*pi/16),1.819*sin(t*pi/16),5.735+5.812*sin(t*pi/16))
            for t in range(17)],.213,c.iron[2])
    b.bend([(4.936*cos(t*pi/16),1.819*sin(t*pi/16),5.735+5.812*sin(t*pi/16))
            for t in range(6,11)],.432,c.ash[4])
    for sign in (-1,1):
        b.bore((sign*4.327,0,5.821),(sign*5.074,0,5.821),.718,c.iron[5])
    # Draped linen follows both lips of the pail.
    lo=None
    for i in range(9):
        x=.072+i*.408
        q=(4.831**2-x*x)**.5
        r=sin(2.689*i)*.217
        row=b.verts((x,y-q+r,z+r*.6) for y,z in
                    ((1.789,5.216),(1.306,6.628),(.458,7.247),(-.332,7.29),
                     (-.643,6.831),(-.89,3.663),(-.906,3.111),(-1.063,2.623)))
        if lo:
            for j in range(7):
                b.face((lo[j],lo[j+1],row[j+1],row[j]),c.red[4] if j==5 or i in (2,7) else c.wool[5])
        lo=row
    b.finish()


def apples(b,x,y,z):
    b.lathe((x,y,z),[(0,3.114,c.walnut[2]),(.466,3.684,c.oak[3]),(1.891,4.823,c.oak[4]),
            (2.195,4.864,c.juniper[4]),(2.253,4.572,c.juniper[5]),(1.039,3.096,c.ash[2])])
    for i in range(8):
        d=ray(i*tau/7+.328)
        p=Vector((x,y,z+2.533))+d*3.006 if i<7 else Vector((x,y,z+3.423))
        ink=c.red if i%3!=1 else c.leaf
        b.lathe(p,[(0-.953,.711,ink[2]),(-.66,1.024,ink[3]),(.411,1.305,ink[4]),
                   (1.01,.9,ink[5]),(1.114,.421,ink[5]),(.869,.179,ink[3])],9)
        b.bore(p+Z*.782,p+Z*1.709+d*.295,.109,c.walnut[2],5)
        bead(b,p+Z*1.337,d*1.338+Z*.514,.311,[c.leaf[3],c.leaf[5]],5)


def hutch():
    b=Joinery("Hutch",c)
    for x in (-18.921,-7.136,7.136,18.921):
        for y in (-3.751,5.142):
            b.lathe((x,y,0),[(0,1.024,c.walnut[2]),(.614,1.263,c.walnut[3]),
                              (1.862,.751,c.walnut[3]),(2.282,1.178,c.oak[3])],8)
    b.eased((0,.714,5.879),(40.641,11.413,8.234),.568,c.juniper[2],n=2)
    b.eased((0,.714,2.078),(41.414,11.955,1.041),.476,c.juniper[4],n=2)
    for i in range(4):
        x=(i-1.5)*9.655
        if i in (0,3):
            for z in (4.507,8.074):
                b.drawer(x,-5.121,z,9.392,3.492,c.juniper,2)
        else:
            b.front((x,-5.114,6.222),(9.212,.833,6.957),.333,c.juniper[4],2)
            b.front((x,-5.56,6.222),(7.462,.212,5.763),.353,c.juniper[3],2)
            for j in (-1,0,1):
                b.box(x+2.343*j,-5.751,6.222,2.097,.314,5.168,c.juniper[3+(j==0)])
            b.knob((x*.341,-5.964,7.47),.536)
    b.eased((0,.198,10.622),(42.132,13.687,1.665),.726,c.walnut[3])
    b.eased((0,.198,11.483),(42.29,13.797,.523),.288,c.oak[4])
    for i in range(9):
        b.box((i-4)*4.455,6.415,18.94,4.373,1.183,14.682,c.ash[i%2+2])
    for x in (-19.749,19.749):
        b.eased((x,3.732,19.008),(1.329,6.993,14.75),.422,c.juniper[3],n=2)
        b.bore((x,4.778,16.883),(x,-.404,20.399),.546,c.juniper[4],7)
    for z in (20.731,26.617):
        b.eased((0,3.149,z),(41.843,8.147,.973),.335,c.ash[4],n=2)
        b.box(0,-1.007,z+.216,41.524,.266,.241,c.oak[5])
    # Stippled daisies on the arched cornice. Keep the fronts clear
    # so the white petals remain visible from the doorway.
    for x in (-14.833,-6.241,0,6.241,14.833):
        b.front((x,.836,27.484),(7.366,1.794,2.173),.789,c.juniper[4])
        p=Vector((x,-.19,27.478))
        for j in range(6):
            d=X*cos(j*tau/6)*1.137+Z*sin(j*tau/6)*.973
            bead(b,p,d,.233,[c.wool[5],c.ivory[6]],6)
        b.bore(p,p-Y*.307,.357,c.sun[5],8)
        for sign in (-1,1):
            bead(b,p+X*sign*1.397,X*sign*1.493+Z*.277,.292,[c.leaf[3],c.leaf[5]],5)
    for j in range(4):
        x=-16.063+j*4.81
        jars(b,x,2.308,21.214,(4.151,3.78,4.274,3.49)[j],2.203,(c.plum,c.leaf,c.teal,c.sun)[j])
    for i,ink in enumerate((c.teal,c.plum,c.juniper,c.sun)):
        x=2.655+4.405*i
        cup(b,x,2.188,21.214,ink,.91,filled=False)
        b.bore((x+1.622,2.202,20.381),(x+1.622,2.202,17.039),.175,c.gold[4],6)
        cup(b,x,2.202,15.716,ink,.873,filled=False)
    apples(b,-.476,-1.28,11.729)
    b.sprig((15.476,-1.187,11.738),2.714,c.plum)
    b.folio((-14.451,-.551,11.731),8.799,7.263,1.183,c.juniper,-.07)
    b.folio((-14.634,-.401,12.915),7.742,6.954,.78,c.red,.221)
    jars(b,-14.664,.071,13.706,5.123,2.482,c.ivory)
    b.finish()


def lamplight():
    b=Joinery("Lamplight",c)
    for x in (-5.297,5.297):
        for y in (-4.877,4.877):
            b.lathe((x,y,0),[(0,.658,c.ash[2]),(.731,.744,c.ash[4]),(1.375,.492,c.ash[3]),
                             (7.814,.994,c.walnut[4])],7)
    b.eased((0,0,2.379),(11.512,10.428,.865),.484,c.walnut[3])
    b.folio((0,-.112,2.814),8.044,7.298,1.089,c.plum,-.21)
    b.box(0,0,8.455,11.838,10.843,3.49,c.walnut[3])
    b.drawer(0,-5.344,8.455,11.262,3.11,c.ash)
    b.eased((0,0,10.461),(13.454,12.27,1.03),.696,c.oak[4])
    b.lathe((0,0,10.976),[(0,2.897,c.gold[2]),(.425,3.173,c.gold[4]),(.951,2.643,c.gold[5]),
            (1.119,1.323,c.teal[2]),(1.771,2.011,c.teal[3]),(3.148,2.254,c.teal[5]),
            (4.127,1.448,c.teal[4]),(4.221,1.438,c.gold[4]),(4.539,.516,c.gold[5]),
            (6.173,.441,c.gold[3]),(6.448,4.794,c.gold[3]),(6.664,4.806,c.gold[5]),
            (6.921,4.807,c.lit),(10.912,2.826,c.cream),(11.154,2.852,c.gold[4]),
            (11.47,2.811,c.gold[5]),(11.532,2.466,c.lit),(11.311,2.441,c.cream)],20)
    for i in range(10):
        d=ray(i*tau/10)
        b.bore(d*4.834+Z*17.669,d*2.798+Z*21.982,.117,c.sun[4],5)
    b.finish()


oven()
hutch()
pail()
split_wood()
lamplight()
export(MODELS/"northstar_furnishings"/"homestead.glb")
room_studio(scene,source,studio,c,"homestead",
            [("Hearth",-26,0,0),("Hutch",20,0,0),("Pail",-32,-15,0,.32),
             ("Kindling",-6,-15,0,.117),("Lamplight",49,.524,0,-.187)],
            camera=(38,-143,72),focus=(3.,-1.,10.5),lens=46,depth=74,wall=61)
