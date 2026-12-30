"""Duluth • canal lookout and suspended gear in the original open lift trusses."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The canal crossing • Duluth")
c=HousePaint()

from northstar_districts import District, courses, faces, lamp, nameboard, outline, seamed_roof, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_navigation import panes, rotate
from northstar_yard import exhibit

m=District(c)
tin=m.tin
snow=m.snow
lime=m.lime
milk=m.milk

import bpy
import json
from northstar_art import Work, paint
from northstar_marine import light, vent
from northstar_shipyard import cable, life_ring

iron=m.zinc
m.enamel=milk
m.paint=m.red
blue=m.blue
gold=c.gold
red=m.red


def lookout():
    b=Joinery("Lookout",c)
    cap=Joinery("LookoutSnow",c)
    # Rest on the horizontal chord at 55.20, across the two center bays.
    for x in (55.093,72.92):
        brace(b,(x,51.358,54.367),(x,51.358,56.289),1.431,4.272,tin[4])
        b.box(x,55.257,55.281,1.221,15.727,1.235,tin[2])
        b.bore((x,52.216,48.491),(x,61.529,55.054),.574,iron[4],8)
    b.eased((64.,54.892,55.917),(24.517,16.417,1.047),.493,tin[4])
    b.eased((64.,54.892,56.383),(23.948,15.881,.484),.391,iron[5])
    rect=(54.642,49.697,73.358,61.536)
    outline(b,cap,rect,56.377,4.181,blue[3],.022)
    outline(b,cap,rect,60.272,.651,milk[4],.416)
    outline(b,cap,rect,60.866,6.438,tin[1],.083)
    for j,(a,p,width) in enumerate(faces(rect)):
        rotate(b,a,p)
        n=5 if not j%2 else 3
        w=(width-.771)/n
        for k in range(n):
            x=.385+(k+.5)*w
            b.front((x,-.073,63.907),(w-.371,.431,5.459),.352,m.warm if k!=1 else c.cream,2)
            b.box(x,-.318,65.529,w-.184,.283,.344,tin[3])
            b.box(x,-.383,66.282,w-.389,.217,1.104,m.pane[4+k%2])
            b.box(x-w/2,-.069,63.9,.434,.742,6.233,blue[3])
        b.eased((width-.29,-.116,63.992),(.728,.866,6.534),.163,blue[3],n=2)
        b.eased((width/2,-.265,60.972),(width+.833,1.154,.337),.137,iron[5],n=1)
        vent(b,width*.5,-.031,58.368,6.14,3)
        rotate(b)
    outline(b,cap,rect,66.773,1.366,iron[4],1.066)
    outline(b,cap,rect,68.117,1.058,tin[3],1.466,.633,snow=snow[6])
    b.lathe((69.097,56.296,69.154),[(0.,1.17,iron[2]),(1.176,.982,iron[3]),
            (1.899,.441,tin[1]),(5.839,.344,iron[3]),(6.187,.191,milk[4])],12)
    b.bore((67.222,56.296,74.263),(71.132,56.296,74.263),.212,iron[5],7)
    p=Vector((57.023,55.268,69.092))
    b.lathe(p,[(0.,1.865,tin[2]),(.847,1.561,iron[4]),(1.274,1.17,iron[3]),
               (2.766,1.028,m.warm),(3.672,.573,c.cream),(3.761,.173,c.cream)],12)
    for z in (58.414,60.146):
        b.bore((52.463,47.282,z),(75.882,47.282,z),.162,iron[4],6)
    for j in range(6):
        x=52.517+j*4.657
        b.bore((x,47.282,56.489),(x,47.282,60.223),.219,tin[4],7)
    life_ring(b,m,(73.741,46.763,59.073),2.141)
    light(b,(54.928,48.674,66.786),s=.638,ink=c.cool)
    b.finish()
    cap.finish()


def hanger():
    # One independently fading tie, never thicker than a pixel. The center
    # tie is at x64 even when the bridge belongs to the edge of a streamed map.
    b=Joinery("Tie",c)
    b.lathe((0,0,0),[(2.051,.464,iron[1]),(8.74,.453,iron[3]),(8.893,.425,tin[1]),
             (10.515,.441,iron[5]),(11.663,.272,tin[3]),(12.883,.308,iron[2]),
             (14.106,.441,iron[4]),(17.241,.457,tin[3]),(18.385,.267,iron[4]),
             (35.581,.276,iron[3]),(36.837,.445,iron[5]),(38.297,.466,tin[4])],
             n=8)
    b.finish()


def transverse():
    b=Joinery("CrossTie",c)
    # The horizontal chords stand above the road, at 8.95 and 9.65 cells.
    for z in (71.6,77.2):
        b.eased((0,32.,z),(1.321,60.087,1.264),.153,tin[3],n=1)
        for s in (-1,1):
            b.box(0.,32.,z+s*.491,2.015,60.279,.319,iron[4])
    for j in range(9):
        y=2.283+7.431*j
        b.box(0.,y,74.367,.811,1.166,5.242,iron[3])
        for z in (71.6,77.2):
            b.eased((0.,y,z),(2.167,2.183,1.592),.284,tin[3],n=2)
            for s in (-1,1):
                b.bore((0.,y,z),(1.325*s,y,z),.367,iron[5],6)
        if j<8:
            b.bore((0.,y,72.027),(0.,y+7.431,76.96),.377,iron[4],6)
            b.bore((0.,y,76.96),(0.,y+7.431,72.027),.377,iron[4],6)
    cable(b,(0.,7.129,72.011),(0.,56.817,72.138),3.249,.196,tin[1])
    # Rounded clearance fixture fixed to the street-facing tower.
    b.eased((0.,1.759,46.363),(5.222,1.487,4.321),.391,tin[2])
    b.front((0.,.558,46.363),(4.918,1.891,4.431),.976,iron[4],3)
    light(b,(0.,-.296,46.363),s=1.563,ink=m.warm)
    b.finish()


def crest():
    # Bent glass tubes follow cast brass letters. The paired compass roses
    # are mounted above the diagonal members, clear of the lifting cables.
    b=Joinery("Crest",c)
    z=50.018
    b.front((64.,1.482,z),(40.772,1.015,10.317),1.975,tin[2],3)
    b.front((64.,.963,z),(40.037,.491,9.782),1.971,gold[4],3)
    b.front((64.,.646,z),(39.193,.439,8.984),1.586,blue[1],3)
    for y,r,ink in ((.366,.674,tin[0]),(.069,.563,gold[4]),(-.284,.393,c.cream)):
        casting(b,"DULUTH",lambda a,h:Vector((64.+a*1.296,y,z+h*1.325)),ink,r)
    for s in (-1,1):
        x=64.+s*22.61
        for j in range(3):
            w=11.2-j*2.173
            h=z+2.383-j*2.326
            b.front((x+s*w/2,1.711,h),(w,1.,2.311),.61,tin[1],2)
            b.front((x+s*w/2,1.077,h),(w-.25,.67,1.823),.651,m.pane[4],2)
            b.front((x+s*w/2,.641,h+.21),(w-.96,.39,.604),.215,milk[5],1)
        p=Vector((x,2.464,z))
        b.lathe(p,[(0.,5.114,tin[1]),(1.596,5.114,tin[3]),(1.74,4.806,gold[4]),
                     (2.237,4.757,gold[5]),(2.318,4.394,tin[1]),(2.389,4.317,m.pane[2])],
                     24,-Y)
        star(b,p-Y*2.414,4.144,gold)
        b.hoop(p-Y*2.45,3.352,.134,c.cool,Y,24,5)
        for dx in (-1.,1.):
            b.bore((x+dx*1.413,1.642,52.),(x+dx*3.148,2.291,54.48),.458,tin[2],6)
        b.bore((x,-.694,z),(x,-1.184,z),.672,c.cream,12)
    b.finish()


def running_lights():
    # Single side. Place the other run directly over the far truss.
    b=Joinery("Festoons",c)
    for s in (-1,1):
        x=64.+s*51.118
        guide=64.+s*17.463
        b.eased((x,3.151,68.612),(1.481,2.651,2.783),.349,tin[3],n=1)
        b.bore((x,3.151,68.612),(x,3.151,70.55),.358,gold[3],7)
        b.eased((guide,3.151,55.254),(1.525,2.24,.844),.239,iron[4],n=1)
        b.lathe((guide,3.151,55.35),[(0.,.557,tin[1]),(1.327,.41,tin[3]),
                (3.982,.296,tin[3]),(4.31,.541,gold[4]),(4.805,.351,gold[5])],8)
        wire=cable(b,(x,3.151,69.841),(guide,3.151,59.418),3.229,.167,tin[1],n=18)
        for j in (2,5,8,11,14):
            p=wire[j]
            b.lathe(p-Z*2.811,[(0.,.242,m.warm),(.228,.541,c.cream),(.621,.583,c.cream),
                   (1.161,.485,m.warm),(1.238,.766,tin[1]),(1.624,.426,tin[3]),
                   (1.683,.229,gold[4]),(2.949,.182,tin[2])],8)
    b.finish()


crest()
running_lights()
lookout()
hanger()
transverse()
export(MODELS/"northstar_furnishings"/"bridgehouse.glb")


def arrange():
    # All context below belongs exclusively to the working scene. Rescale
    # the existing galvanized members from their original source bounds.
    store={}
    def steel(part,x,y,z,w,d,h):
        if part not in store:
            data=json.loads((MODELS/"northstar_landmarks"/("duluth_lift_"+part+".mesh.json")).read_text())
            lo=Vector(data["bounds"]["min"])
            dims=Vector(data["bounds"]["max"])-lo
            elem=Work("Existing "+part)
            for chunk in data["primitives"]:
                def rgb(v):
                    return round(255*(v*12.92 if v<.00313 else 1.055*v**(1/2.4)-.055))
                color="".join("%02x"%rgb(t) for t in chunk["base_color"][:3])
                ink=paint("Lift "+chunk["material"],color,.468,.629)
                vertices=chunk["positions"]
                ids=chunk["indices"]
                start=len(elem.points)
                for j in range(0,len(vertices),3):
                    p=(Vector(vertices[j:j+3])-lo)
                    elem.points.append(Vector((p.x/dims.x,1.-p.z/dims.z,p.y/dims.y)))
                for j in range(0,len(ids),3):
                    elem.face([start+k for k in ids[j:j+3]],ink)
            obj=elem.finish()
            source.objects.unlink(obj)
            store[part]=obj
        else:
            obj=store[part].copy()
        studio.objects.link(obj)
        obj.location=(x,y,z)
        obj.scale=(w,d,h)

    def mounting(node,positions):
        original=bpy.data.objects[node]
        for j,p in enumerate(positions):
            o=original if not j else original.copy()
            if j:studio.objects.link(o)
            o.location=p
    mounting("Tie",[(11.6+i*17.46666667,y+1.08,0) for y in (1.76,50.) for i in range(7)])
    mounting("Festoons",[(0.,0.,0.),(0.,48.24,0.)])
    mounting("CrossTie",[(8.,0.,0.),(120.,0.,0.)])
    for y in (1.76,50.):
        steel("span",10.,y,36.8,108.,2.72,18.4)
        for x in (2.8,113.6):steel("tower",x-.2,y+.08,4.64,11.44,11.44,80.4)
    b=Work("The through lane")
    b.box(64.,32.,-4.656,127.998,35.837,9.312,m.ledge[3])
    for x,y in ((-16.,80.),(144.,48.)):
        b.box(x,y,-4.656,31.99,32.,9.312,m.ledge[2])
    for i in range(16):
        for y in (17.431,46.569):
            b.box(4.+i*8.,y,.071,7.938,2.811,.136,iron[3])
            b.box(4.+i*8.,y,.164,7.938,.614,.29,gold[4])
        for j in range(2):
            x=2.+i*8.+4.*j
            b.box(x,32.,.071,3.953,26.164,.136,iron[3+(i+j)%2])
            b.box(x-1.592,32.,.143,.295,26.132,.091,iron[5])
    deck=b.finish()
    source.objects.unlink(deck)
    studio.objects.link(deck)


arrange()
exhibit(scene,source,studio,c,"bridgehouse",camera=(114.,-242.,136.),focus=(63.,32.,36.5),
        width=1624,height=1037,lens=55,samples=18,water=(-8.51,m.sage[3]),
        snow_camera=(-41.,-227.,151.),references={
            "liftworks":[(name,128.*i,64.*i,0.,pi*i) for i in range(2)
                         for name in ("LiftEdge","LiftEdgeSnow")],
            "switchhouse":[(name,x,y,0.) for x,y,extra in [(-32.,64.,"Brake"),(128.,32.,"Signal")]
                           for name in ("Bank","BankSnow",extra)]})
