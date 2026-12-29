"""Buried narrow-gauge line, surveyor's brass and thin mineral deposits.

One square is four source cells. Rails meet 0.685 cells off centre, with
the complete iron head just above the grit. All inlays sit under a boot.
"""
from math import atan2, cos, pi, sin, tau
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Work, aim, begin, export, light, preview, ray
from northstar_machinery import WorksPaint


scene, source, studio = begin("Taconite, Cedar and Granite")
c = WorksPaint()
rng = Random(590)
gauge = .685


def arc(b, p, r, w, a, end, n, z, h, ink):
    # Rings are open at the ray seams so adjoining sections can share a head.
    last = None
    for i in range(n+1):
        d = ray(a+(end-a)*i/n)
        center = Vector((*p, z)) + d*r
        cross = b.verts([center+d*s*w+Vector((0,0,t*h))
                         for s,t in ((-.5,0),(-.5,1),(.5,1),(.5,0))])
        if last:
            b.connect(last, cross, ink)
        else:
            b.face(cross[::-1], c.steel[1])
        last = cross
    b.face(last, c.steel[2])


def tie(b, x, y, a, w=2.08):
    a += rng.uniform(-.033,.033)
    along = ray(a)
    side = ray(a+pi/2)
    b.box(x,y,.009,w+.11,.289,.022,c.wood[0],a)
    b.box(x,y,.022,w,.223,.038,c.wood[rng.randrange(2,5)],a)
    for j in (-1,1):
        t = Vector((x,y,0))+along*(w*.5-.161)*j
        b.box(t.x,t.y,.043,.321,.234,.01,c.wood[1],a)
        r = Vector((x,y,0))+along*(gauge+.125)*j
        b.box(r.x,r.y,.05,.089,.091,.015,c.steel[3],a)
    for _ in range(3):
        pos = Vector((x,y,0))+along*rng.uniform(-.49,.49)+side*rng.uniform(-.08,.08)
        b.box(pos.x,pos.y,.042,rng.uniform(.11,.37),.013,.004,c.wood[rng.choice([1,5])],a)


def ballast(b, x, y, w, count):
    for _ in range(count):
        p = x+rng.uniform(-w,w)
        q = y+rng.uniform(-w,w)
        r = rng.uniform(.035,.104)
        if max(abs(p),abs(q)) > 2-r:
            continue
        b.bore((p,q,-.014),(p,q,.024),r,rng.choice([c.bluff[3],c.shale[3],
               c.shale[4],c.iron[4],c.iron[3]]),5,r*.75)


def rail(b, x, y, length, a=0):
    b.box(x,y,.045,.173,length,.034,c.steel[0],a)
    b.box(x,y,.064,.102,length,.024,c.copper[1],a)
    b.box(x,y,.082,.101,length,.018,c.steel[4],a)
    d = ray(a)*.025
    b.box(x-d.x,y-d.y,.092,.029,length,.004,c.steel[5],a)


def elbow(b, p, radius, a=-pi/2, lift=0):
    for z,w,h,ink in ((.028,.177,.034,c.steel[0]),(.052,.112,.026,c.copper[1]),
                      (.076,.103,.016,c.steel[4]),(.092,.031,.004,c.steel[5])):
        arc(b,p,radius,w,a,a+pi/2,14,z+lift,h,ink)


def straight(name, kind):
    b = Work(name)
    split = kind == "east"
    end = kind == "stop"
    for y in (.44,1.25) if end else (-1.53,-.536,.464,1.424):
        tie(b,0,y,0)
        ballast(b,0,y,.882,13)
    for side in (-1,1):
        rail(b,side*gauge,1 if end else 0,2 if end else 4)
        if split:
            elbow(b,(2,2),2+side*gauge,pi,.007)
    if end:
        # Old flush timber stop with two brass pipe end plates.
        for y in (-.245,.013):
            b.box(0,y,.067,2.3,.254,.127,c.wood[4])
            b.box(0,y-.093,.13,2.21,.025,.016,c.wood[6])
        for side in (-1,1):
            x = side*gauge
            b.box(x,-.118,.129,.206,.524,.033,c.steel[1])
            for y in (-.261,.016):
                b.bore((x,y,.137),(x,y,.163),.065,c.gold[3],7)
        ballast(b,0,-.475,.9,32)
    if split:
        tie(b,1.607,.052,1.425)
        for i in (-1,1):
            # Cast frog and bridle bars in the turnout.
            b.box(.455*i,-.43,.068,.052,.738,.051,c.steel[3])
            b.bore((1.257,-1.492+i*.163,.01),(1.257,-1.492+i*.163,.077),.107,c.gold[2],8)
        b.box(gauge,-.342,.057,.312,.423,.035,c.copper[3])
        b.box(.446,-1.487,.056,1.576,.117,.081,c.copper[4])
        b.box(1.258,-1.487,.083,.11,.424,.043,c.steel[4])
    b.finish()


straight("Line","line")
straight("Junction","east")
straight("Stop","stop")
b = Work("Curve")
for j in range(4):
    a = (j+.5)*pi/8-pi/2
    x,y = -2+2*cos(a),2+2*sin(a)
    tie(b,x,y,a)
    ballast(b,x,y,.74,14)
for s in (-1,1):
    elbow(b,(-2,2),2+s*gauge)
b.finish()


def chalk(b, p, q, w=.053, z=.017):
    x,y = (p[0]+q[0])*.5,(p[1]+q[1])*.5
    d = Vector(q)-Vector(p)
    b.box(x,y,z,d.length,w,.012,c.paper[2],atan2(d.y,d.x))


def bolt(b,r):
    for z,k,ink in ((.014,1.37,c.steel[1]),(.025,1.16,c.copper[2]),
                    (.038,1,c.gold[4]),(.047,.64,c.gold[2]),(.056,.31,c.gold[5])):
        b.bore((0,0,z-.014),(0,0,z+.007),k*r,ink,12)
    for i in range(4):
        a = i*pi/2
        b.box(cos(a)*r*.885,sin(a)*r*.885,.048,.064,.029,.018,c.steel[2],a)


for name in ("Azimuth","Pin","Pointer"):
    b = Work(name)
    major = name == "Azimuth"
    bolt(b,.277 if major else .149)
    for j in range(4):
        a = j*pi/2
        e = ray(a)
        chalk(b,e*.168,e*(1.66 if major else .609))
        if major:
            e = ray(a+pi/4)
            chalk(b,e*.659,e*1.25,.105)
            for k in range(8):
                d = a+(k+.5)*pi/16
                chalk(b,ray(d)*1.261,ray(d)*1.133,.034)
            arc(b,(0,0),1.221,.067,a+.075,a+pi/2-.075,18,.011,.011,c.paper[1])
            arc(b,(0,0),1.31,.026,a+.066,a+1.486,16,.011,.011,c.paper[3])
    if name == "Pointer":
        chalk(b,(0,.36),(0,1.012),.113,.021)
        for side in (-1,1):
            chalk(b,(0,.995),(side*.584,.358),.123,.026+side*.002)
    b.finish()


for name, mirror in (("Fan",1),("Shale", -1)):
    b = Work(name)
    for i in range(56):
        x = rng.uniform(-1.819,1.819)
        q = .45+.182*cos(x*3.31)*mirror+.19*sin(x*5.76)
        y = 1.824-rng.random()*q
        w = rng.uniform(.023,.111)
        ink = rng.choice([c.green[1],c.green[2],c.green[3],c.shale[2],c.green[4],c.bluff[3]])
        b.bore((x,y,-.028),(x,y,.018+.033*w),w*1.38,ink,6,w)
    for j in range(9):
        x = (j-4)*.383+rng.uniform(-.054,.054)
        a = .85+.18*cos(x*2.79)*mirror
        arc(b,(x,2.39),a,.03,-1.781,-1.352,7,.024+j*.001,.011,c.green[rng.randrange(2,5)])
    b.finish()

export(MODELS/"northstar_geology"/"tramway.glb")
source.hide_render = True
source.hide_viewport = True


def show(name,x,y,a=0):
    obj=source.objects[name].copy()
    studio.objects.link(obj)
    obj.location=(x,y,0)
    obj.rotation_euler.z=a


show("Junction",-4,0)
show("Line",-4,-4)
show("Curve",-4,4,pi/2)
show("Stop",-8,4,-pi/2)
show("Line",0,0,pi/2)
show("Curve",4,0)
show("Stop",4,4,pi)
show("Azimuth",.05,-3.712)
show("Pointer",3.89,-4.076)
show("Pin",0,3.72)
show("Shale",-8,-4)
show("Fan",-8,0)
b = Work("Gallery floor")
b.box(0,0,-.292,48,25,.581,c.bluff[2])
for i in range(480):
    x,y = rng.uniform(-13,12),rng.uniform(-7.7,7.7)
    b.bore((x,y,-.121),(x,y,.006),.217,c.bluff[rng.randint(1,3)],6,.023+.083*rng.random())
obj=b.finish()
source.objects.unlink(obj)
studio.objects.link(obj)
cam=bpy.data.objects.new("Passage",bpy.data.cameras.new("Passage"))
studio.objects.link(cam)
cam.location=(2.81,-12.447,24.4)
aim(cam,(-1.839,.08,0))
cam.data.lens=49
scene.camera=cam
scene.world=bpy.data.worlds.new("Echoes")
scene.world.color=(.122,.144,.198)
light("East glow",(5.71,0,7.11),(3.2,1,0),(.374,.729,1.),699,8.7)
light("Hoist lamp",(-5.51,5.04,6.61),(-5.92,2.82,0),(1,.652,.357),1648,6.1)
light("Rake",(-8.29,-7.51,3.31),(-2.42,-3.12,0),(1,.708,.485),879,3.)
preview("tramway",1350,938,13)
