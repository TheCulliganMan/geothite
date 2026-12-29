"""Parcel lockers, depot clock, folded route map and outgoing station mail."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Glacier Line • mail and left luggage")
c=HousePaint()


from northstar_rail import clock_face, compass, enamel, studio_view


enamel(c)
t=c.tin
a=c.gold
i=c.iron


from northstar_housewares import channels


def marks():
    import json
    from itertools import groupby

    red=c.claret
    b=Joinery("Envelope",c)
    b.front((-7,-7.121,13.129),(10.461,.568,7.219),.631,a[3])
    b.front((-7,-7.433,13.129),(9.841,.336,6.632),.383,c.pan[6])
    b.relief([(-11.852,16.241),(-2.148,16.241),(-7,11.431)],-7.551,.143,c.paper[6])
    for s in (-1,1):
        b.bore((-7+s*4.813,-7.785,16.199),(-7,-7.785,11.823),.202,red[2],7)
        b.bore((-7+s*4.624,-7.69,10.201),(-7+s*1.455,-7.69,13.064),.151,c.pan[2],7)
    b.bore((-7,-7.737,11.931),(-7,-7.993,11.931),.692,red[3],10)
    b.finish()
    # The script changes only the left door when the player earns a
    # stamp. Use its actual die, including the pale half-tones.
    file=Path(__file__).resolve().parents[1]/"planning/minnesota/revisions/echoes-v01/last-post.json"
    cards=json.loads(file.read_text(encoding="utf-8"))["cards"]
    for card in cards:
        b=Joinery(card["id"],c)
        b.front((-7,-7.172,12.038),(11.485,.592,10.2),.816,a[4])
        b.front((-7,-7.482,12.038),(10.983,.372,9.643),.659,c.claret[3])
        for j,line in enumerate(card["stamp"]):
            x=-7-6*.842
            for index,segment in groupby(line):
                w=len(list(segment))*.842
                ink=[c.pan[6],a[5],None,i[1]][int(index)]
                if ink:
                    b.box(x+w*.5,-7.721,12.038+(4.5-j)*.842,w,.221,.842,ink)
                x+=w
        b.finish()


def post():
    b=Joinery("Post",c)
    red=c.claret
    for z,w,d,h,r,ink in [
            (.752,30.245,14.27,1.46,1.46,i[1]),(1.907,29.726,13.91,1.338,1.238,red[2]),
            (2.808,29.499,13.769,.513,.911,a[4]),(11.953,29.117,13.324,18.472,1.345,red[3]),
            (20.979,30.435,14.164,.776,1.113,a[4]),(21.644,31.176,14.661,.91,1.547,red[4]),
            (22.442,30.618,14.372,1.043,2.387,red[3])]:
        b.eased((0,.262,z),(w,d,h),r,ink,n=4)
    # A folded envelope relief and the deep letter slot opposite it.
    for x in (-6.999,6.999):
        b.front((x,-6.438,11.611),(13.397,.607,16.889),.772,red[1])
        b.front((x,-6.795,11.611),(13.026,.492,16.551),.763,red[4])
        for z in (4.461,18.829):
            for dx in (-5.486,5.486):
                b.bore((x+dx,-7,z),(x+dx,-7.202,z),.233,a[5],9,.156)
    b.front((7,-7.134,14.393),(10.792,.655,3.547),.447,a[4])
    b.front((7,-7.543,14.339),(9.516,.224,2.637),.33,i[0])
    b.eased((7,-7.632,15.779),(10.573,1.381,.568),.349,red[2])
    b.front((7,-7.161,9.826),(9.911,.386,3.547),.447,a[3])
    b.front((7,-7.394,9.826),(9.528,.245,3.117),.249,c.paper[5])
    for j in range(3):
        b.box(6.791,-7.544,9.222+.59*j,6.471+.644*j,.136,.222,i[3])
    for z in (5.803,7.449):
        b.bore((7,-7,z),(7,-7.341,z),.478,a[4],11)
    b.bore((7,-7.477,5.808),(7,-7.477,7.434),.231,i[1],7)
    for s in (-1,1):
        b.box(s*14.569,-.13,12.617,.174,7.825,11.172,red[2])
        b.box(s*14.687,-.13,12.617,.177,7.237,10.636,red[4])
        for z in (7.714,17.52):
            b.box(s*14.832,-.13,z,.23,5.832,.171,a[5])
    # Bent brass legend stands proud above the drop and collection door.
    b.front((0,-7.276,19.452),(15.683,.611,4.891),1.579,red[2])
    b.front((0,-7.574,19.452),(15.077,.443,4.313),1.494,red[3])
    channels(b,"POST",3.448,19.458,2.637,[(-7.926,.474,c.pan[6])])
    b.finish()


def cabinet(b,x,w):
    b.eased((x,2.43,.711),(w,10.657,1.389),.783,t[1])
    b.eased((x,2.43,1.611),(w,10.657,.438),.441,a[4])
    b.eased((x,2.496,11.758),(w-.213,10.114,20.374),.74,t[3])
    b.eased((x,2.43,21.833),(w,10.683,.641),.529,a[3])
    b.eased((x,2.43,22.498),(w,10.927,.994),.766,t[1])
    for s in (-1,1):
        b.front((x+s*(w*.5-1.239),-2.794,11.594),(.77,.811,18.811),.297,a[4])


def clock(b,x,y,z,r):
    b.lathe((x,y,z),[(0,r*.87,t[2]),(.563,r,a[2]),(1.581,r,a[4]),(1.892,r*.887,a[6]),
                     (1.941,r*.811,t[1]),(2.124,r*.775,c.pan[6])],axis=-Y,n=32)
    for j in range(12):
        q=j*tau/12
        vec=Vector((sin(q),0,cos(q)))
        point=Vector((x,y-2.192,z))
        b.bore(point+vec*r*.728,point+vec*r*(.581 if j%3==0 else .668),
               .185 if j%3==0 else .113,t[1],7)
    b.bore((x,y-2.111,z),(x,y-2.473,z),.52,c.claret[4],11,.349)


def parcels():
    b=Joinery("Cloakroom",c)
    cabinet(b,0,31.963)
    for j in range(5):
        for k in range(3):
            x=(j-2)*5.468
            z=5.698+k*5.722
            b.front((x,-2.63,z),(5.276,.433,5.521),.397,t[1])
            b.front((x,-2.86,z),(4.939,.312,5.094),.441,t[4-j%2])
            b.front((x,-3.033,z+.989),(3.168,.285,1.426),.243,a[3])
            b.box(x,-3.199,z+1.036,2.355,.183,.778,c.pan[6] if (j+k)%3 else c.claret[3])
            b.bore((x,-2.961,z-1.072),(x,-3.623,z-1.072),.459,a[4],8,.594)
    for s in (-1,1):
        for z in (22.76,23.417):
            b.eased((s*8.411,2.31,z),(13.23,8.852,.601),.421,t[3])
        b.lathe((s*12.1,2.82,23.66),[(0,.868,a[2]),(.523,.883,a[4]),(.756,.526,a[3]),
                                      (1.669,.936,a[4]),(2.394,.438,a[5])],n=12)
    b.front((0,2.034,24.794),(13.826,4.492,9.684),4.139,t[2])
    clock(b,0,-.442,26.188,6.729)
    b.finish()


def notice(route):
    b=Joinery("Stops" if route else "Departures",c)
    cabinet(b,0,15.974)
    b.front((0,-2.828,11.733),(12.35,.87,18.443),1.113,t[1])
    b.front((0,-3.354,11.733),(11.823,.388,17.822),.942,a[3])
    b.front((0,-3.666,11.733),(11.326,.392,17.125),.678,c.pan[6] if route else c.pane[2])
    b.front((0,-3.91,18.899),(9.842,.309,1.582),.418,t[3] if route else c.claret[3])
    for u in (-2.582,1.137,3.237):
        b.box(u,-4.116,18.899,2.643 if u<0 else 1.381,.111,.568,c.glaze)
    if route:
        stops=[(-3.467,-4.034,16.561),(-1.018,-4.034,14.235),(.489,-4.034,11.936),
               (.489,-4.034,9.398),(3.113,-4.034,6.143)]
        b.bend(stops,.233,t[3])
        for j,(x,y,z) in enumerate(stops):
            s=-1 if j>1 else 1
            b.bore((x,y+.232,z),(x,y-.296,z),.731,c.claret[4],10)
            b.bore((x,y-.202,z),(x,y-.387,z),.323,c.paper[6],9)
            b.box(x+s*2.63,y+.05,z,2.918,.29,.518,t[3])
            b.box(x+s*2.11,y+.05,z-.652,1.902,.29,.254,c.pan[2])
        compass(b,(3.733,-4.076,15.736),1.249,a)
    else:
        for j in range(6):
            z=16.316-j*2.145
            b.front((0,-3.921,z),(10.187,.223,1.836),.251,i[1])
            for k in range(5):
                x=(k-2)*1.978
                b.box(x,-4.143,z,1.78,.323,1.597,i[2])
                b.box(x,-4.327,z,.714+(j+k)%3*.282,.161,.65,
                      c.pan[6] if k!=4 else (c.sun[4] if j%3==1 else c.cool))
                b.box(x,-4.476,z+.018,1.747,.083,.124,i[0])
    b.eased((0,-3.083,2.939),(12.996,3.19,.641),.526,c.walnut[4])
    b.finish()


post()
marks()
parcels()
notice(True)
notice(False)
clock_face(c,"SmallDial",26.188,2.603,5.18)
export(MODELS/"northstar_rail"/"waybills.glb")
clock_face(c,"ShortHands",26.188,2.603,5.18,studio=True)
studio_view(scene,source,studio,c,"waybills",
            [("Cloakroom",-32,0,0),("SmallDial",-32,0,0),("ShortHands",-32,0,0),
             ("Stops",-8,0,0),("Departures",8,0,0),
             ("Post",32,0,0),("Envelope",32,0,0)],
            (49,-146,75),(0,0,12.6),lens=52,width=1464,height=756,ground=False)
