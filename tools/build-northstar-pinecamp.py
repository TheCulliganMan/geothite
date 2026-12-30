"""Twin paddles, first catch and four hand-stitched covers in Brainerd."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("PineCamp")
c=HousePaint()
from northstar_camp import bed, cover, table
from northstar_outpost import paddle


def pegboard():
    b=Joinery("Mantel",c)
    b.eased((0,.193,14.266),(14.766,7.431,.94),.389,c.walnut[4])
    b.eased((0,.37,13.566),(14.343,6.55,.577),.263,c.oak[4])
    for x in (-5.34,5.34):
        # Two curved gallows brackets with brass screw heads.
        pts=[(3.94,13.483),(3.94,8.512),(2.764,8.453),(2.361,9.799),
             (1.525,11.129),(.346,11.767),(-1.598,12.126),(-1.826,13.438)]
        b.prism([(x-.659,y,h) for y,h in reversed(pts)],X*1.318,c.walnut[3])
        b.knob((x,2.519,9.282),.317)
    b.finish()

    b=Joinery("HookRail",c)
    b.front((0,3.51,20.274),(14.65,.897,2.939),.683,c.walnut[3])
    b.front((0,2.995,20.257),(14.138,.327,2.273),.42,c.ash[4])
    for i in (-1,0,1):
        x=5.012*i
        b.bend([(x,3.134,20.563),(x,2.273,19.822),(x,.996,19.783),(x,.416,20.59)],.247,c.gold[3])
        b.bore((x,.414,20.29),(x,.414,20.701),.412,c.gold[5])
    b.bend([(-5,.682,20.116),(-6.467,.842,19.428),(-6.805,1.438,18.169),
            (-6.82,.944,14.983),(-6.114,.366,13.673),(-4.573,.224,13.506),(-3.519,.694,14.07),
            (-3.164,1.287,16.146),(-3.402,1.146,18.813),(-4.416,.718,20.142),(-5,.682,20.116)],
           .373,c.walnut[4],8)
    b.front((-4.863,.749,12.217),(4.997,3.025,5.703),.749,c.walnut[3])
    b.front((-4.878,-.868,13.317),(5.217,.553,3.623),.873,c.oak[3])
    b.front((-4.878,-1.153,12.424),(1.036,.437,3.347),.337,c.walnut[2])
    b.knob((-4.876,-1.313,11.747),.398)
    b.hoop((.061,1.063,18.652),1.097,.184,c.gold[4],Y)
    for i in (-1,1):
        x=i*.59
        b.hoop((x,.911,17.204),.572,.159,c.gold[4],Y,10,5)
        b.bore((x,.911,16.73),(x,.898,14.869+i*.363),.171,c.gold[5],7)
        b.box(x+.258,.914,15.139+i*.363,.527,.362,.668,c.gold[4])
    b.finish()

    b=Joinery("ShelfTop",c)
    b.front((0,3.574,25.674),(15.637,.734,2.054),.174,c.walnut[2])
    b.eased((0,.04,26.996),(15.832,7.787,.98),.327,c.walnut[4])
    b.box(0,-3.726,26.632,15.491,.432,.411,c.oak[5])
    for s in (-1,1):
        b.front((5.696*s,3.286,23.343),(1.522,1.262,4.313),.297,c.walnut[3])
        b.bore((5.696*s,2.665,21.514),(5.696*s,-2.287,26.312),.427,c.walnut[3],7)
    b.folio((-2.051,.547,27.506),8.817,5.596,1.129,c.teal,.145)
    b.folio((-2.917,.478,28.635),7.872,5.653,1.429,c.walnut,-.059)
    jars(b,4.622,.334,27.496,3.829,1.769,c.juniper)
    b.finish()


def ledger():
    b=Joinery("CatchBook",c)
    # The coat hook has a wayward line caught in it. The hat hangs at
    # an angle, leaving the numeral on the brass tag just visible.
    for x in (-5.641,5.641):
        b.lathe((x,5.187,0),[(0,1.286,c.ash[2]),(.553,1.289,c.ash[3]),(.823,.83,c.oak[5]),
                 (8.951,.812,c.walnut[3]),(9.633,.616,c.walnut[4]),(10.078,.859,c.oak[5])],9)
    b.front((0,4.352,7.383),(13.712,1.314,4.258),.624,c.ash[4])
    b.front((0,3.721,7.376),(13.623,.179,3.446),.763,c.walnut[3])
    for i in (-1,1):
        b.knob((3.892*i,3.611,7.559),.723)
    top=Vector((3.512,2.367,6.328))
    front=Vector((.173,-.93,.427)).normalized()
    b.lathe(top,[(0,3.794,c.juniper[1]),(.228,3.921,c.juniper[3]),(.446,3.777,c.juniper[4]),
                  (.764,2.638,c.juniper[4]),(1.054,2.612,c.walnut[3]),(1.54,2.533,c.walnut[4]),
                  (1.57,2.516,c.gold[4]),(2.701,2.284,c.juniper[4]),(2.987,2.172,c.juniper[5]),
                  (3.194,1.671,c.juniper[5]),(3.103,1.323,c.juniper[3])],19,front)
    b.hoop(top+front*.292,3.886,.123,c.oak[5],front)
    b.bend([(-3.973,2.868,7.542),(-4.073,2.386,6.115),(-3.443,1.871,4.973),
            (-2.218,1.711,4.445),(-.975,1.783,4.631),(.12,1.54,5.361)],.094,c.ivory[5],6)
    b.bend([(-.007,1.56,5.237),(.491,1.085,6.142),(.23,.776,6.831),
            (-.596,.706,6.731),(-.756,.713,6.365)],.147,c.gold[5],6)
    b.hoop((-3.935,2.886,6.818),.687,.193,c.gold[4],Y)
    b.folio((-3.676,.059,0),6.976,9.461,1.649,c.red,.079)
    b.eased((-.622,-2.988,1.863),(13.276,8.425,.514),.452,c.juniper[2])
    for i in (-1,1):
        x=-.622+i*3.128
        b.eased((x,-2.865,2.276),(6.053,7.468,.474),.36,c.paper[4])
        for j in range(6):
            y=-.522-.927*j
            length=4.513-.333*((j+i)%3)
            b.box(x+.062,y,2.529,length,.111,.052,c.sky[4],.034*cos(j))
        b.box(x,.213,2.553,4.44,.267,.062,c.red[3])
    b.box(-.623,-3.956,2.553,.523,8.444,.093,c.red[4])
    b.bore((.256,-4.649,2.877),(5.177,-2.137,2.877),.318,c.sky[3],8)
    b.bore((.256,-4.649,2.877),(-.544,-5.04,2.877),.318,c.gold[4],8,.036)
    b.finish()


def lake_chart():
    b=Joinery("Contour",c)
    h=8.679
    table(b,30.715,30.464,h,c.juniper,c.ash)
    # The atlas folds along three shallow ridges. Its inlets and little
    # islands follow those ridges, including the dashed route to the pin.
    def chart(x,y,z=0):
        return Vector((x+.084*y,y-.082*x,h+.085+.123*abs(sin((x+.94)*.436))+z))
    for j in range(12):
        a=-13.3+j*2.221
        d=a+2.221
        b.prism([chart(x,y,-.062) for x,y in ((a,-10.346),(d,-10.346),(d,11.201),(a,11.201))],
                Z*.122,c.paper[4+(j//3)%2])
    line=[(-11.,4.5),(-9.,3.9),(-8.3,2.2),(-6.7,2.7),(-5.2,.9),(-4.4,-.8),
          (-5.2,-2.1),(-4.,-4.6),(-2.2,-5.2),(-2.6,-6.9),(-1.3,-7.3),
          (.1,-6.),(1.6,-6.3),(3.,-5.),(5.2,-5.2),(6.7,-3.7),(5.3,-2.4),(3.,-2.),
          (3.7,-.5),(6.,-.4),(6.5,.8),(4.1,2.2),(2.9,2.1),(-.9,3.8),
          (-1.4,6.),(-3.7,5.2),(-6.2,6.8),(-7.2,5.7),(-10.,6.8)]
    # A lake wash and a pair of canoe islands.
    for f,base,ink in [(1.105,.215,c.leaf[4]),(1.01,.266,c.teal[5]),(.872,.309,c.sky[4])]:
        b.prism([chart(x*f,y*f,base) for x,y in line],Z*.058,ink)
    for x,y,w in ((.39,.215,1.052),(-2.,-3.421,.627),(-3.47,2.457,.865)):
        b.bore(chart(x,y,.38),chart(x,y,.44),w,c.leaf[4],8)
    for i in range(11):
        x=-4.89+.913*i
        y=3.444*sin(i*.512)
        b.bore(chart(x,y,.478),chart(x+.507,y-.198+.454*cos(i*.512),.478),.121,c.paper[6],6)
    for x,y in ((4.476,-3.592),(-4.691,-.086)):
        p=chart(x,y,.221)
        b.bore(p,p+Z*1.465,.132,c.gold[5],7)
        bead(b,p+Z*.823,Z*1.537,.689,c.red[3:5],9)
    for i in range(5):
        b.box(-10.163,-3.125-i*.941,h+.322,4.226-i*.353,.226,.057,c.ash[3],-.082)
    b.bore((-9.592,-13.694,h+.395),(1.461,-12.445,h+.401),.368,c.sun[3],7)
    b.bore((1.461,-12.445,h+.401),(2.666,-12.305,h+.405),.372,c.walnut[3],7,.011)
    p=Vector((9.765,-8.887,h+.259))
    b.lathe(p,[(0,3.127,c.gold[1]),(.419,3.304,c.gold[3]),(.762,3.065,c.gold[5]),
               (.787,2.934,c.juniper[1]),(.83,2.782,c.ivory[4])],18)
    for j in range(12):
        a=j*tau/12
        b.bore(p+Z*.879+ray(a)*2.185,p+Z*.879+ray(a)*2.636,.091,c.teal[2],5)
    for s in (-1,1):
        b.prism([p+q+Z*.95 for q in (ray(.43)*.51*s,ray(1.999)*2.473*s,ray(.43)*(-.51)*s)],
                Z*.134,c.red[4] if s>0 else c.sky[3])
    b.bore(p+Z*.951,p+Z*1.319,.326,c.gold[4],9)
    b.hoop(p+Y*3.986+Z*.459,.888,.177,c.gold[3])
    b.finish()

def paintshop():
    b=Joinery("Twins",c)
    h=8.912
    table(b,62.806,30.926,h,c.walnut,c.oak)
    # Drop cloth, rolled at the back, marked where the brush was tested.
    b.eased((-1.634,.273,h+.114),(55.389,26.315,.232),.608,c.wool[4])
    b.bore((-28.637,12.772,h+.967),(25.637,12.772,h+.967),.908,c.wool[5],11)
    b.bore((-28.707,12.772,h+.967),(-28.631,12.772,h+.967),.414,c.walnut[3],9)
    for i in (1,-1):
        yaw=pi*.489 if i<0 else -pi*.484
        origin=Vector((-3.431,i*5.707,h+1.797))
        spin=Matrix.Rotation(yaw,3,'Z')
        first=len(b.points)
        paddle(b,0,0,0,2.845,c.red)
        turn=spin@Matrix.Rotation(-pi*.5,3,'X')
        for j in range(first,len(b.points)):
            b.points[j]=origin+turn@b.points[j]
        for v in (-12.842,10.711):
            p=origin+spin@Y*v
            width=6.775 if v>0 else 5.227
            thick=1.172 if v>0 else .516
            b.eased((p.x,p.y,h+thick*.5+.235),(3.025,width,thick),.349,c.walnut[2])
            b.eased((p.x,p.y,h+thick+.235),(3.06,width+.169,.218),.347,c.juniper[3])
        if i<0:
            # A stray bead of lacquer still runs off the nearer blade.
            base=origin+spin@Vector((3.423,14.355,.518))
            bead(b,base-Z*1.757,Z*1.662,.352,c.red[3:5],8)
            for j in range(3):
                q=origin+spin@Vector((2.883,13.957+j*.519,.536))
                b.bore(q,q+spin@Y*.432,.124,c.red[6],6)
            for x,y,r in ((14.673,-10.597,.747),(13.194,-10.971,.321),(16.121,-9.429,.351)):
                b.bore((x,y,h+.218),(x,y,h+.32),r,c.red[3],9)
    q=Vector((23.342,4.678,h+.233))
    b.lathe(q,[(0,3.416,c.iron[2]),(.311,3.557,c.iron[4]),(.52,3.412,c.ivory[4]),
               (5.33,3.427,c.teal[3]),(5.576,3.567,c.iron[5]),(5.723,3.517,c.iron[6]),
               (5.721,3.104,c.iron[4]),(5.286,3.051,c.red[3]),(5.267,2.916,c.red[4])],19)
    b.hoop(q+Z*3.921,3.429,.207,c.ivory[5])
    b.front((q.x,q.y-3.326,q.z+2.324),(4.198,.292,2.726),.228,c.red[4])
    b.bend([q+Vector((3.717*cos(t*pi/14),-2.983*sin(t*pi/14),3.683-2.99*sin(t*pi/14))) for t in range(15)],
           .138,c.iron[6])
    b.bend([q+Vector((-1.74,-2.973,5.518)),q+Vector((-1.695,-3.164,5.879)),
            q+Vector((-1.631,-3.274,5.278)),q+Vector((-1.433,-3.351,3.697))],.269,c.red[4])
    p=q+Y*.743+Z*4.897
    axis=Vector((.344,.523,.771)).normalized()
    b.lathe(p,[(0,.824,c.red[3]),(1.986,.904,c.red[4]),(3.449,.95,c.wool[3]),
               (3.741,.983,c.iron[4]),(4.829,.949,c.iron[6]),(5.181,.945,c.iron[3]),
               (5.724,.687,c.oak[3]),(8.986,.543,c.oak[4]),(10.173,.211,c.oak[5])],11,axis)
    b.hoop((21.82,-6.833,h+.626),3.443,.367,c.iron[5])
    b.bore((21.82,-6.833,h+.262),(21.82,-6.833,h+.679),3.312,c.red[3],16)
    for i in (-1,1):
        x=i*28.349
        b.bore((x,.055,h-.232),(x,.055,h+3.792),.441,c.iron[3])
        b.bore((x,-2.111,h+3.417),(x,2.111,h+3.417),.306,c.iron[5])
        b.eased((x,.055,h+1.195),(4.158,2.851,1.769),.223,c.iron[2])
        b.eased((x,.055,h+.353),(4.481,3.013,.381),.216,c.walnut[3])
    b.finish()


bed(c)
for i,(name,ink,contrast) in enumerate([
        ("SunCover",c.red,c.sun),("PaddleCover",c.red,c.sky),
        ("RaceCover",c.juniper,c.sun),("CreelCover",c.sky,c.teal)]):
    cover(c,name,ink,contrast,i)
pegboard()
ledger()
lake_chart()
paintshop()
export(MODELS/"northstar_furnishings"/"pinecamp.glb")
parts=[("Bunk",34,15,0),("RaceCover",34,15,0),
       ("Contour",-35,15,0),("glass",-41.393,21.621,8.993,-.163,.696),
       ("Twins",0,-18,0),("Mantel",-4,28,0),("clock",-4,28.22,14.736,0,.935),
       ("HookRail",-15,28,0),("ShelfTop",10,28,0),("sideboard",9,18,0),("CatchBook",9,18,10.082)]
room_studio(scene,source,studio,c,"pinecamp",parts,
            camera=(12,-112,105),focus=(0,-1,9.17),lens=49,back=32,depth=88,
            wall=55,width=1544,height=1016,samples=16,
            references={"fieldkit":["glass"],"study":["clock"],"cabinetry":["sideboard"]})
