"""Two boatbuilder's models laid up on cantilever racks, and a North Shore relief chart."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Duluth • Soundings and hulls")
c=HousePaint()


def stand(b):
    b.eased((0,0,.674),(31.346,12.886,1.348),.521,c.walnut[2])
    b.eased((0,0,1.488),(31.418,12.688,.427),.321,c.gold[4])
    for x in [-9.723,9.723]:
        b.eased((x,4.907,12.394),(1.938,2.224,22.317),.252,c.walnut[3])
        b.eased((x,4.907,23.542),(2.184,2.512,1.437),.368,c.oak[4])
        b.box(x,3.816,12.458,.733,.215,21.875,c.oak[5])
        b.bend([(x,4.833,5.527),(x,3.914,4.146),(x,-3.769,1.535)],.55,c.walnut[4])
        for h in [4.887,15.227]:
            b.bend([(x,4.727,h-1.422),(x,-2.248,h-1.422),(x,-4.096,h-.769),
                    (x,-4.824,h+1.13)],.413,c.iron[3])
            b.bore((x,-4.829,h+.336),(x,-4.832,h+1.399),.546,c.gold[4])
            for y in [1.054,-1.821]:
                b.eased((x,y,h-.242),(1.685,2.195,2.513),.483,c.walnut[3])
                b.eased((x,y,h+.928),(1.687,2.268,.454),.219,c.wool[3])


def skiffs():
    b=Joinery("Skiffs",c)
    stand(b)
    # Four changes of chine through each section. Widen the gunwales as
    # the sheer rises at the stem and slope the inner boards into the keel.
    for hand,base,ink in [(-1,4.887,c.red),(1,15.227,c.teal)]:
        def point(t,side,w,h):
            span=.421+3.281*(1-abs(t)**2.44)
            sweep=(3.363 if t>0 else 2.208)*abs(t)**4
            return Vector((14.814*t*hand,side*span*w*hand-.389,base+sweep+h))
        sections=[n/10 for n in range(-10,11)]
        for side in [-1,1]:
            outer=[(0,0),(.315,.064),(.644,.608),(.84,1.294),(.949,2.29),(1,3.393)]
            profile=outer+[(.871,3.413),(.795,2.442),(.725,1.506),(.529,.911),(.29,.528),(0,.486)]
            path=[c.iron[1],ink[2],ink[3],ink[4],c.wool[6],c.oak[5],
                  c.ash[4],c.oak[4],c.oak[3],c.oak[4],c.ash[4]]
            rows=[]
            for t in sections:
                rows.append(b.verts(point(t,side,width,h) for width,h in profile))
            for a,d in zip(rows,rows[1:]):
                for j,paint in enumerate(path):
                    face=[a[j],a[j+1],d[j+1],d[j]]
                    b.face(face if side==1 else face[::-1],paint)
            for row,s in [(rows[0],-1),(rows[-1],1)]:
                b.face(row if s==side else row[::-1],ink[3])
            for offset,z,r,mat in [(1,3.436,.196,c.walnut[4]),(.951,2.264,.103,c.gold[5]),
                                    (.824,1.273,.099,ink[2])]:
                b.bend([point(t,side,offset,z) for t in sections],r,mat,6)
        for t in [-1,1]:
            p=point(t,0,0,0)
            b.bore(p,p+3.671*Z,.453,c.oak[5],9)
            b.hoop(p+3.79*Z,.44,.103,c.gold[4],Y,10,5)
        for t in [-.661,-.391,-.134,.134,.391,.661]:
            rib=[]
            for s,w,z in [(-1,.861,3.23),(-1,.695,1.52),(-1,.42,.747),
                           (0,0,.547),(1,.42,.747),(1,.695,1.52),(1,.861,3.23)]:
                rib.append(point(t,s,w,z))
            b.bend(rib,.167,c.walnut[3],6)
        for t in [-.586,.034,.592]:
            p=point(t,0,0,2.819)
            b.eased(p,(1.683,abs(point(t,1,.885,0).y+.389)*2,.488),.211,c.oak[5])
        b.bend([point(t*hand,0,0,.48)+Y*(-2.369*hand) for t in [-.618,.676]],.196,c.walnut[4])
    b.finish()


def chart():
    b=Joinery("Chart",c)
    j,g,w=c.teal,c.gold,c.walnut
    b.eased((0,.314,.691),(30.38,12.78,1.382),.867,w[3])
    for x in [-10.765,10.765]:
        b.eased((x,1.439,6.191),(2.686,4.768,10.214),.343,w[4])
        b.eased((x,1.439,2.288),(3.443,5.192,2.214),.344,g[3])
        b.box(x,-.987,5.516,.939,.373,6.023,g[4])
    b.eased((0,-.092,8.513),(31.307,12.786,1.712),.618,c.oak[4])
    b.eased((0,-.092,8.116),(31.335,12.86,.488),.495,g[4])
    b.front((0,3.824,18.467),(30.986,2.374,20.729),.781,w[2])
    b.front((0,2.715,18.677),(29.124,1.117,19.194),.597,g[4])
    b.front((0,2.114,18.676),(28.311,.621,18.411),.468,c.paper[4])
    b.front((0,1.824,18.729),(26.736,.388,16.972),.437,c.leaf[3])
    # Height contours above the blue strait, following the two shores.
    left=[(-13,23.631),(-9.912,20.824),(-7.833,20.484),(-5.658,17.374),(-2.713,16.776),
          (-.51,15.369),(3.471,14.472),(4.797,14.433),(6.434,15.491),
          (7.124,17.384),(9.304,17.66),(12.954,20.564)]
    for i in range(3):
        bed=[(x,z+i*(.751+.104*cos(x))) for x,z in left]
        b.relief(bed+[(12.954,26.683),(-13,26.683)],1.671-.239*i,.268,j[5-i])
    for x,z in [(-7.743,17.649),(-5.443,14.596),(1.951,12.636),(9.983,16.236)]:
        b.lathe((x,.635,z),[(0,.316,c.red[2]),(.813,.16,g[3]),(.927,.577,c.red[3]),
                  (1.349,.561,c.red[5]),(1.659,.209,c.red[4])],10,-Y)
    b.bend([(x,.266,z) for x,z in [(-7.743,17.649),(-5.443,14.596),(1.951,12.636),
            (9.983,16.236)]],.121,c.wool[6])
    for i in range(3):
        coast=[(x,.883,z+2.838+i*.897) for x,z in left[2+i:10]]
        b.bend(coast,.112 if i==0 else .077,j[5-i%2],6)
    for x,z,angle in [(-4.116,24.021,.234),(6.311,23.84,-.36),(3.231,22.771,-.37)]:
        q=Vector((x,.873,z))
        u=Vector((cos(angle),0,sin(angle)))
        bead(b,q-.886*u,1.789*u,.461,[c.leaf[4],c.leaf[5]])
    p=Vector((-10.648,1.289,13.993))
    b.hoop(p,1.965,.143,c.ivory[6],Y,n=16)
    b.relief([(p.x+cos(a)*(2.262 if i%2==0 else .626),p.z+sin(a)*(2.262 if i%2==0 else .626))
              for i in range(8) for a in [i*pi/4]],1.214,.363,g[5])
    for t in (-1,1):
        b.knob((t*14.535,2.459,26.903),.468)
        b.knob((t*14.535,2.444,10.546),.468)
    for x in [-8.238,7.668]:
        b.lathe((x-5.382,-3.545,10.616),[(0,1.162,c.wool[5]),(3.671,1.177,c.wool[4]),
            (4.944,1.273,c.red[4]),(6.112,1.263,c.walnut[3]),(6.818,1.22,c.red[4]),
            (10.804,1.148,c.wool[5]),(10.804,.788,c.wool[3]),(10.537,.453,w[1])],12,X)
    b.finish()


chart()
skiffs()
export(MODELS/"northstar_furnishings"/"sailing.glb")
room_studio(scene,source,studio,c,"sailing",[("Chart",-17,0,0),("Skiffs",17,0,0)],
            camera=(13,-86,57),focus=(0,0,13.861),lens=43,depth=74,back=12,wall=48)
