"""Recessed utility channels and mineral emblems on the mapped cave floor."""
from math import cos, sin, tau
from pathlib import Path
import sys
import random

import bpy

sys.dont_write_bytecode = True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Work, aim, begin, export, light, preview, ramp
from northstar_enamel import Enamel, glaze

scene,source,studio = begin("Cave inscriptions")
ink = glaze()


def trilume():
    b = Enamel("Trilume",ink)
    b.inlay([(-.933,-.165),(-.742,.267),(-.537,.529),(-.214,.608),(-.09,.749),
             (.091,.749),(.217,.61),(.53,.51),(.79,.28),(.938,-.146),(.754,-.489),
             (.37,-.661),(0,-.581),(-.39,-.664),(-.8,-.43)],.046,3)
    b.inlay([(-.771,.03),(-.503,.326),(0,.19),(.492,.32),(.756,.026),(.689,-.297),
             (.282,-.458),(0,-.394),(-.34,-.444),(-.696,-.318)],.064,2)
    for k in [-1,1]:
        def side(poly,z,index):
            b.inlay([(k*x,y) for x,y in poly],z,index)
        side([(.219,.509),(.454,.448),(.689,.26),(.893,-.096),(.773,-.187),
              (.453,.124),(.238,.183)],.093,1)
        side([(.239,.509),(.454,.45),(.652,.289),(.425,.368),(.24,.426)],.109,0)
        side([(.127,-.068),(.614,.024),(.691,-.113),(.578,-.268),(.206,-.317)],.082,3)
        side([(.243,-.119),(.506,-.07),(.54,-.187),(.263,-.24)],.113,0)
        side([(.54,-.433),(.697,-.341),(.794,-.629),(.636,-.573)],.096,1)
        side([(.16,-.46),(.322,-.456),(.404,-.698),(.21,-.585)],.084,2)
    b.inlay([(-.226,.243),(-.132,.593),(0,.705),(.135,.596),(.211,.231),(0,-.058)],.116,1)
    b.inlay([(-.163,.245),(-.093,.556),(0,.685),(.013,.247),(0,.052)],.133,0)
    b.finish()


def channels():
    b = Enamel("Twin",ink)
    for x in (-.375,.375):
        b.box(x,0,.021,.221,2.,.037,ink[3])
        b.bore((x,-1.,.023),(x,1.,.023),.086,ink[2],10)
        b.bore((x-.013,-1.,.086),(x-.013,1.,.086),.028,ink[1],6)
        b.bore((x,.261,.022),(x,.422,.022),.107,ink[1],10)
        b.box(x,.31,.05,.49,.196,.089,ink[2])
        for k in (-1,1):
            b.pin(x+.164*k,.31,.123,.057,0)
    b.finish()
    b = Enamel("Stripe",ink)
    b.box(0,.162,.021,2.,.289,.038,ink[3])
    b.box(0,.163,.044,2.,.146,.035,ink[1])
    b.box(0,.163,.066,.431,.341,.061,ink[2])
    for x in (-.146,.146):
        b.pin(x,.163,.113,.046,0)
    b.finish()
    b = Enamel("Drain",ink)
    b.bed(1.814,1.329,.038,3)
    for j in range(10):
        x = -.729+j*.162
        b.box(x,0,.061,.087,1.029,.072,ink[2])
    for k in (-1,1):
        b.box(0,k*.539,.065,1.748,.132,.066,ink[1])
        for x in (-.754,.754):
            b.pin(x,k*.539,.129,.061,0)
    b.finish()
    b = Enamel("Rivet",ink)
    for x in (-.701,.0,.701):
        b.box(x,0,.026,.112,1.249,.042,ink[3])
    for y in (-.421,.421):
        b.box(0,y,.053,1.764,.511,.058,ink[2])
        b.box(0,y+.218,.088,1.742,.057,.036,ink[1])
        for x in (-.71,.71):
            b.pin(x,y,.111,.086,0)
    b.finish()
    b = Enamel("Tread",ink)
    for j in range(3):
        for delta,w,shade in [(-.064,.145,2),(.118,.087,1)]:
            # Individual diagonal strips meet the edge of the same square.
            r = (j-1)*1.033+delta
            a,d = max(-.89,-.89-r),min(.89,.89-r-w)
            b.inlay([(a,a+r),(d,d+r),(d,d+r+w),(a,a+r+w)],.073,shade)
    b.finish()
    b = Enamel("VentPlate",ink)
    b.pin(0,0,.041,.838,3)
    b.ring(0,0,.066,.851,.059,1)
    for i in range(4):
        b.inlay([(r*cos(a+i*tau/4),r*sin(a+i*tau/4))
                for r,a in ((.071,.01),(.619,.089),(.731,.286),(.69,.764),(.42,.981),(.14,.88))],
                .083,2)
    b.pin(0,0,.109,.195,0)
    b.finish()


def mineral(name,crystals=False,ice=False):
    b = Enamel(name,ink)
    rng = random.Random(966 if crystals else 188)
    if ice:
        for i in range(6):
            a = i*tau/6
            def p(x,y):
                return (x*cos(a)-y*sin(a),x*sin(a)+y*cos(a))
            b.line([p(.044,0),p(.887,0)],.033,.026,0)
            for k in (-1,1):
                b.line([p(.429,0),p(.643,.209*k)],.032,.028,1)
        b.pin(0,0,.076,.148,0)
    else:
        for i in range(7 if crystals else 8):
            a = i*2.399
            center = .148+.079*i
            w = rng.uniform(.119,.251)
            def p(x,y):
                return ((center+x)*cos(a)-y*sin(a),(center+x)*sin(a)+y*cos(a))
            if crystals:
                w = rng.uniform(.132,.227)
                center = .263+.068*i
                b.inlay([p(-w,-.076),p(w*.19,-.126),p(w,.0),
                         p(w*.243,.104),p(-w,.066)],.077,1)
                b.inlay([p(-w,-.076),p(.104,-.086),p(w,0),p(-w,0)],.097,0)
            else:
                b.inlay([p(w*cos(k*tau/6),.69*w*sin(k*tau/6)) for k in range(6)],
                        rng.uniform(.059,.107),2 if i<6 else 1)
    b.finish()


def blazes():
    b = Enamel("OilMark",ink)
    b.inlay([(-.55,-.422),(-.413,.32),(.414,.32),(.55,-.422)],.061,3)
    b.inlay([(-.31,-.304),(-.254,.231),(.254,.231),(.31,-.304)],.079,1)
    b.inlay([(0,-.245),(-.15,-.118),(.07,.211),(.135,-.102)],.103,0)
    b.line([(.286*cos(t*tau/18),.489+.303*sin(t*tau/18)) for t in range(10)],.042,.04,2)
    b.line([(-.59,.365),(0,.592),(.59,.365)],.057,.063,1)
    b.line([(-.64,-.452),(.64,-.452)],.065,.061,2)
    b.finish()
    b = Enamel("MapleKey",ink)
    for side in (1,-1):
        b.inlay([(side*x,y) for x,y in [(0,-.312),(.28,.337),(.711,.806),(.829,.56),
                 (.59,.164),(.07,-.4)]],.066,2)
        b.line([(0,-.393),(.29*side,.191),(.757*side,.729)],.073,.032,1)
    b.line([(0,-.34),(-.175,-.779)],.048,.042,2)
    b.pin(0,-.332,.095,.124,1)
    b.finish()


trilume()
channels()
mineral("Spar",True)
mineral("Shale")
mineral("Frost",ice=True)
blazes()
export(MODELS/"northstar_geology"/"inscriptions.glb")
source.hide_render = True
source.hide_viewport = True
ground = ramp("Pressed stone","1f2234 363548 474457 515166 756766")
b = Work("Core samples | studio")
b.box(0,0,-.51,48,32,.41,ground[1])
for i,name in enumerate(["OilMark","Trilume","MapleKey","Spar","Frost","Shale",
                         "Tread","Twin","Drain","Stripe","Rivet","VentPlate"]):
    x = (i%6-2.5)*2.201
    y = (0.5-i//6)*2.341
    b.box(x,y,-.147,2.173,2.285,.294,ground[2+i%2])
    obj = source.objects[name].copy()
    obj.location = (x,y,.01)
    studio.objects.link(obj)
obj = b.finish(.041,2)
source.objects.unlink(obj)
studio.objects.link(obj)
cam = bpy.data.objects.new("Survey",bpy.data.cameras.new("Survey"))
studio.objects.link(cam)
cam.location = (1.297,-8.77,15.725)
aim(cam,(0,.01,0))
cam.data.lens = 43
scene.camera = cam
scene.world = bpy.data.worlds.new("Survey")
scene.world.color = (.119,.163,.23)
light("Ochre",(-5,-3.6,5.9),(-3,0,0),(1,.802,.59),874,3.4)
light("Blue", (4.36,3.612,6.26),(2,0,0),(.46,.82,1),927,4.2)
light("Glints",(2,.46,6.389),(1,0,0),(1,.86,.69),305,4.113)
preview("inscriptions",1476,619,15)
