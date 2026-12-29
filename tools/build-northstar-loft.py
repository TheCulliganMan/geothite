"""Winona loft, hand-pieced north star, bentwood and a little field desk."""
from math import cos, pi, sin, tau
from pathlib import Path
from random import Random
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Work, begin, export, ray
from northstar_housewares import HousePaint, Joinery, Y, Z, room_studio


scene,source,studio=begin("Winona attic")
c=HousePaint()
rng=Random(4141)


def bed():
    b = Joinery("Cot",c)
    for x in (-14.81,14.81):
        for y in (-6.87,6.87):
            top = 10.29 if x < 0 else 4.348
            b.lathe((x,y,0),[(0,.666,c.walnut[1]),(.36,.791,c.walnut[3]),
                    (.61,.729,c.walnut[5]),(1.77,.462,c.walnut[3]),
                    (2.07,.871,c.oak[3]),(top-.6,.748,c.walnut[4]),
                    (top-.48,.811,c.gold[3]),(top,.837,c.gold[4]),
                    (top+.32,.592,c.ash[4]),(top+.67,.681,c.oak[4]),
                    (top+1.212,.46,c.oak[5]),(top+1.35,.233,c.oak[6])],10)
    for y in (-6.72,6.72):
        b.box(0,y,2.867,28.69,1.02,2.682,c.walnut[3])
        for z in (1.991,3.52):
            b.box(0,y*1.07,z,28.62,.521,.235,c.oak[4])
        for x in (-11.,11.):
            b.bore((x,y,2.81),(x,y*1.098,2.81),.283,c.gold[4],8)
    b.eased((-14.828,0,6.73),(1.388,13.61,7.628),.37,c.walnut[3])
    for y in range(-5,6,2):
        b.eased((-14.024,y,8.27),(.39,1.825,4.024),.177,c.walnut[4])
    b.eased((-14.666,0,10.525),(2.061,14.341,.841),.3,c.oak[4])
    b.eased((.51,0,3.856),(29.48,14.58,1.211),.86,c.ash[5])
    b.eased((.44,0,5.233),(28.137,13.176,2.287),1.31,c.wool[4])
    b.eased((-8.967,0,6.482),(9.75,13.082,1.05),.916,c.ivory[4])
    # Stuffed pillow with piping and stitched seams. Squared ellipses
    # tighten toward each button, in place of a hard bevel on the top.
    last = None
    center = Vector((-9.37,0,7.439))
    def point_on_pillow(r,a,z):
        u,v = cos(a),sin(a)
        x=3.964*r*(abs(u)**.51)*(1 if u>=0 else -1)
        y=6.359*r*(abs(v)**.51)*(1 if v>=0 else -1)
        return center+Vector((x+.04*y,y-.04*x,z+.096*cos(7*a)*r**3))
    for r,z in ((.69,-.91),(.867,-.683),(.933,-.237),(1.,-.054),
                (1.,.066),(.923,.118),(.904,.479),(.761,1.006),(.482,1.404),(.155,1.549)):
        ring=b.verts(point_on_pillow(r,i*tau/36,z) for i in range(36))
        if last:
            first=len(b.polys)
            b.connect(last,ring,c.sun[5] if r==1. else c.wool[5])
            b.polished.extend(range(first,len(b.polys)))
        else:
            b.face(ring[::-1],c.wool[3])
        last=ring
    b.face(last,c.wool[5])
    for i in range(32):
        b.bend([point_on_pillow(.905,(i+t)*tau/32,.51) for t in (0,.55)],
               .051,c.wool[3],4)
    # Bias-cut flannel, bent over the mattress and gathered into little
    # stitched squares. The applique and edge tape follow the sewn relief.
    def point(u,v,lift=0):
        drop = max((abs(v)-6.54)*1.91,(u-14.38)*1.92,0)
        t = 1.74*u+.151*sin(v*1.614)
        soft = .14*cos(v*.893+u*.18)+.08*cos(t)
        puff = abs(sin(pi*u/3.55)*sin(pi*v/3.55))*.322
        fold = .797*max(0,1-abs(u+4.328)*.71)
        return Vector((u, v, 7.084+puff+soft+fold-drop**1.22*.996+lift))
    def patch(u,v):
        a,d=abs(u-4.77),abs(v)
        if u < -5.27:
            return c.wool[4]
        if u < -4.91:
            return c.red[4]
        if u < -3.52:
            return c.wool[6]
        if u < -3.1:
            return c.gold[4]
        if abs(v)>7.036 or u>14.96:
            return c.juniper[2]
        if 6.241<abs(v)<=6.655 or 13.9<u<14.27:
            return c.sun[5]
        if d+a<1.42:
            return c.red[4] if d+a<.784 else c.sun[4]
        if max(a,d)+2.29*min(a,d)<5.69 or max(a,d)<2.652 and abs(a-d)<1.008:
            return c.wool[6] if u<4.77 or v<0 else c.sun[6]
        if max(a,d)+2.29*min(a,d)<6.279 or max(a,d)<3.076 and abs(a-d)<1.29:
            return c.juniper[5]
        if abs(a-6.213)+d<.926:
            return c.sun[4]
        return c.juniper[3+(int((v+16)/3.55)+int((u+7)/3.55))%2]
    w,h = 58,44
    uv=lambda i,j: (-5.88+i*21.518/w,-7.769+j*15.538/h)
    rows = [b.verts(point(*uv(i,j)) for i in range(w+1)) for j in range(h+1)]
    for j in range(h):
        for i in range(w):
            b.polished.append(len(b.polys))
            b.face([rows[j][i],rows[j][i+1],rows[j+1][i+1],rows[j+1][i]],
                   patch(*uv(i+.5,j+.5)))
    for j in (0,h):
        b.bend([point(*uv(k,j),.027) for k in range(w+1)],.139,c.sun[5],5)
    for i in (0,w):
        b.bend([point(*uv(i,k),.017) for k in range(h+1)],.16,c.juniper[2],5)
    for side in (-1,1):
        for i in range(27):
            u=-2.837+i*.591
            b.bend([point(u,side*5.996,.044),point(u+.348,side*5.996,.044)],
                   .051,c.wool[4],4)
    b.finish()


def shelves():
    b=Joinery("JuniperBooks",c)
    b.box(0,3.942,14.416,14.988,.741,26.313,c.walnut[1])
    for s in (-1,1):
        x=s*7.014
        b.eased((x,0,14.208),(1.106,8.884,27.124),.24,c.walnut[3])
        b.front((x,-4.41,14.347),(.661,.348,26.901),.21,c.oak[4])
        for y in (-3.85,3.85):
            b.box(x,y,1.051,1.346,1.346,2.102,c.walnut[2])
    for z in (1.334,7.686,14.413,21.179,27.898):
        b.eased((0,0,z),(14.757,8.824,.621),.156,c.ash[4],n=2)
        b.box(0,-4.429,z-.082,13.496,.173,.436,c.oak[5])
    b.eased((0,0,28.49),(15.721,9.33,.813),.223,c.oak[4])
    for x in (-3.214,3.214):
        b.drawer(x,-3.87,4.51,6.379,5.698,c.juniper)
        b.front((x,-4.309,5.67),(3.26,.228,.876),.15,c.gold[3])
        b.box(x,-4.44,5.67,2.78,.067,.481,c.paper[3])
    for j,z in enumerate((7.996,14.723,21.489)):
        x=-6.421
        palettes=[c.sun,c.sky,c.red,c.juniper,c.iris,c.walnut,c.teal]
        for i in range((6,4,5)[j]):
            w=rng.uniform(.852,1.457)
            h=rng.uniform(3.81,5.672)
            b.book((x+w/2,-.85,z),(w,5.49,h),palettes[(i+3*j)%7])
            x+=w+.082
        if j==0:
            for i in range(4):
                b.folio((3.782,-.95,z+i*1.01),4.482,5.671,1.01,palettes[3+i],.025*i)
        elif j==1:
            for i in range(2):
                b.book((x+1.517+i*1.163,-.88,z),(1.062,5.36,4.97),palettes[i],-.19)
            b.sprig((3.827,-1.126,z),1.642,c.teal)
        else:
            b.eased((3.278,.04,z+2.449),(5.68,6.413,4.898),.353,c.juniper[2])
            b.box(3.278,-3.187,z+2.506,4.962,.186,3.971,c.juniper[4])
            for k in range(3):
                b.box(1.479+k*1.618,-3.316,z+2.431,.083,.163,3.21,c.juniper[6])
            b.front((3.224,-3.576,z+2.62),(3.61,.29,1.391),.21,c.gold[4])
            b.box(3.224,-3.757,z+2.62,3.1,.118,.913,c.paper[3])
    b.finish()


def television():
    b=Joinery("Tube",c)
    for x in (-6.42,6.42):
        for y in (-4.636,4.636):
            b.bore((x,y,0),(x*.9,y*.91,2.531),.481,c.walnut[2],7,.892)
    b.eased((0,0,3.776),(15.42,11.57,4.693),.662,c.walnut[3])
    b.box(0,-5.795,3.796,14.47,.24,3.336,c.walnut[1])
    b.drawer(-3.413,-5.698,3.813,7.15,3.205,c.walnut)
    for j in range(2):
        b.folio((3.729,-2.749,2.283+j*1.282),5.271,5.977,1.269,(c.red,c.teal)[j],.027*j)
    b.eased((0,0,6.023),(15.751,11.898,.932),.316,c.oak[4])
    for s in (-1,1):
        b.box(s*5,0,6.88,1.642,7.52,1.,c.iron[1])
    b.eased((0,0,11.557),(13.661,9.63,9.35),1.02,c.ivory[2])
    b.front((0,-4.582,11.49),(13.617,1.936,9.27),.999,c.ivory[4])
    b.front((-1.3,-5.513,11.541),(9.759,.641,8.131),1.011,c.iron[1])
    b.front((-1.3,-5.84,11.541),(8.773,.59,7.439),1.399,c.iron[3])
    b.front((-1.3,-6.092,11.541),(8.324,.381,6.969),1.398,c.sky[2])
    for i in range(4):
        b.front((-1.301,-6.28,9.632+i*.91),(7.503,.063,.932),.246,c.teal[2+i%2])
    # A tiny local weather broadcast, with a sun over a line of low hills.
    b.bore((-2.89,-6.26,12.701),(-2.89,-6.349,12.701),1.082,c.sun[5],16)
    for j in range(7):
        b.front((-4.514+j*1.071,-6.327,10.452+.246*cos(j*1.563)),
                (1.3,.117,.638),.212,c.sky[6])
    for z in (12.094,14.325):
        b.knob((5.015,-5.581,z),.883,c.iron)
    for j in range(5):
        b.front((5.048,-5.569,8.363+j*.435),(2.087,.218,.192),.059,c.iron[2],1)
    b.bore((4.073,-5.549,11.011),(4.073,-5.729,11.011),.232,c.berry,8)
    for side in (-1,1):
        for j in range(5):
            b.box(6.814*side,j*.716,12,.146,.286,3.965,c.iron[2])
    b.eased((0,1.32,16.341),(4.68,2.51,1.5),.72,c.iron[2])
    for sign in (-1,1):
        q=(sign*5.61,1.16,20.73)
        b.bore((sign*.84,1.23,16.741),q,.16,c.iron[5],7,.111)
        b.bore(q,(sign*5.94,1.16,20.951),.192,c.iron[1],7)
    b.finish()


bed()
shelves()
television()


def desk():
    # Cover the upright drawing on its original 32 by 16 shelf.
    b=Joinery("DraftingDesk",c)
    b.eased((0,0,7.09),(32.786,16.651,1.089),.462,c.walnut[2])
    b.eased((0,0,7.653),(32.45,16.463,.428),.323,c.oak[4])
    for x in (-15.108,0,15.108):
        b.box(x,-7.819,3.39,1.92,1.601,6.78,c.walnut[3])
        b.box(x,-8.61,3.64,.74,.24,5.697,c.oak[3])
        b.box(x,-7.88,.77,2.16,1.881,1.332,c.walnut[2])
    for x in (-7.506,7.506):
        b.drawer(x,-8.038,3.667,13.02,5.344,c.walnut,2)
    b.eased((1,-.634,7.899),(16.312,12.944,.131),.34,c.juniper[3])
    for i in range(3):
        b.folio((-10.64,1.866,7.905+i*1.662),8.489,7.844,1.662,
                [c.plum,c.teal,c.sun][i],[-.061,.084,-.024][i])
    for i in range(2):
        x=-1.9+i*6.04
        b.eased((x,-1.561,8.042),(6.071,8.61,.247),.251,c.walnut[2])
        b.eased((x,-1.561,8.326),(5.899,8.31,.403),.156,c.paper[4])
        for j in range(6):
            b.box(x,-4.786+j*1.053,8.532,4.269,.082,.043,c.sky[5])
    b.box(1.117,-2.081,8.529,.359,9.108,.157,c.red[4])
    for i in range(5):
        b.box(-2.088,-4.69+i*1.067,8.572,rng.uniform(2.02,3.871),.174,.061,c.sky[1],.057)
    # A pencil, compass rose and a cup of worn pencils.
    b.bore((1.82,-3.528,8.771),(6.04,1.342,8.771),.222,c.sun[4],6)
    b.bore((6.04,1.342,8.771),(6.556,1.914,8.771),.222,c.oak[6],6,.068)
    b.lathe((12.019,-3.071,7.904),[(0,1.739,c.iron[0]),(.34,2.04,c.gold[3]),
           (.704,2.04,c.gold[5]),(.841,1.831,c.gold[6]),(.827,1.61,c.paper[2])],20)
    for side in (-1,1):
        b.box(12.019+side*.438,-3.071+side*.59,8.779,1.467,.376,.117,
              c.red[3] if side>0 else c.iron[2],.942)
    b.lathe((11.418,3.831,7.886),[(0,1.608,c.juniper[2]),(.447,1.791,c.juniper[3]),
            (3.471,1.954,c.teal[3]),(3.77,2.112,c.gold[4]),(3.981,2.122,c.gold[5]),
            (3.985,1.832,c.gold[6]),(3.353,1.659,c.iron[1])])
    for i in range(6):
        d=ray(i*2.399)
        start=Vector((11.418,3.831,11.1))+.92*d
        end=start+.973*d+Z*rng.uniform(2.4,5.433)
        b.bore(start,end,.238,[c.red,c.juniper,c.sun][i%3][4],6)
        b.bore(end,end+Z*.611,.24,c.oak[6],6,.072)
    # Pivoting task light, below the top of the television.
    pivot=(-3.588,5.627,7.948)
    b.lathe(pivot,[(0,2.097,c.iron[1]),(.65,2.069,c.teal[2]),(.734,1.96,c.gold[4]),
            (1.214,1.31,c.teal[3]),(1.247,.7,c.teal[4])])
    b.bend([(-3.588,5.627,9.132),(-4.924,5.627,14.24),(-4.71,5.627,14.91),
            (-1.901,4.35,17.067)],.266,c.gold[4])
    b.bore((-4.809,4.971,14.433),(-4.809,6.28,14.433),.797,c.teal[2])
    b.knob((-4.809,4.97,14.433),.409)
    b.lathe((-2.026,4.448,17.231),[(-.472,.738,c.iron[1]),(.203,.909,c.iron[3]),
            (.367,1.327,c.gold[4]),(.941,1.61,c.teal[3]),(2.583,2.333,c.teal[4]),
            (2.719,2.379,c.gold[4]),(2.761,2.178,c.gold[5]),(2.426,1.661,c.lit),
            (3.037,.981,c.cream),(3.386,.51,c.cream)],18,Vector((.682,-.653,-.897)))
    b.finish()


def clock():
    # The centre is open to the actual clock printed on the active wall.
    b=Joinery("Regulator",c)
    b.front((0,-.51,-8.088),(6.29,1.38,6.976),1.23,c.walnut[2])
    b.front((0,-1.21,-8.345),(4.61,.646,5.782),1.134,c.walnut[0])
    b.front((0,-.613,-11.39),(7.151,1.724,1.26),.381,c.walnut[4])
    b.front((0,-1.628,-8.04),(.336,.214,3.73),.133,c.gold[4])
    b.lathe((0,-1.62,-9.048),[(0,1.39,c.gold[1]),(.274,1.479,c.gold[3]),
            (.487,1.364,c.gold[5]),(.68,1.031,c.gold[3]),(.775,.737,c.gold[5])],18,-Y)
    for side in (-1,1):
        b.box(side*2.734,-1.309,-8.067,.456,.738,5.61,c.oak[4])
    profile=[(6.841,.226,c.walnut[2]),(6.974,1.248,c.walnut[3]),(6.44,1.626,c.walnut[5]),
             (6.117,1.648,c.gold[2]),(5.973,1.79,c.gold[5]),(5.628,1.719,c.gold[4]),
             (5.541,.303,c.walnut[1])]
    last=None
    for r,d,ink in profile:
        ring=b.verts((r*sin(tau*i/40),-d,r*cos(tau*i/40)) for i in range(40))
        if last:
            b.connect(ring,last,ink)
        else:
            first=ring
        last=ring
    b.connect(first,last,c.walnut[1])
    for j in range(12):
        a=tau*j/12
        b.bore((5.846*sin(a),-1.639,5.846*cos(a)),(5.846*sin(a),-1.876,5.846*cos(a)),
               .178 if j%3 else .249,c.walnut[2],7)
    b.finish()


desk()
clock()
export(MODELS/"northstar_furnishings"/"loft.glb")
# Show a dial behind the open bezel in the studio only. The game's own
# picture supplies the dial and hand positions in the terrain pass.
face=Work("Studio clock face")
face.bore((-16.918,8.61,23.671),(-16.918,8.195,23.671),5.78,c.wool[6],40)
face.box(-16.918,7.949,25.662,.526,.39,4.686,c.walnut[1])
face.box(-15.604,7.948,23.671,3.194,.391,.663,c.walnut[1])
face.bore((-16.918,7.781,23.671),(-16.918,7.482,23.671),.489,c.gold[4],12)
obj=face.finish()
source.objects.unlink(obj)
studio.objects.link(obj)
room_studio(scene,source,studio,c,"loft",[
    ("Cot",-17.624,.076,0),
    ("Tube",6.74,-1.94,0),
    ("JuniperBooks",23.031,-3.784,0),
    ("DraftingDesk",.333,-24.634,0),
    ("Regulator",-16.918,8.559,23.671),
],camera=(36.629,-113.38,61.72),focus=(-.83,-7.19,12.431),lens=50,
            back=8.78,wall=52,depth=140,width=1464,height=966,samples=15)
