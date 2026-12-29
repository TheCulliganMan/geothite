"""Shoring, winding gear and pressure systems made for the Iron Range."""
from math import cos, pi, sin, tau
from pathlib import Path
import random
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, begin, export
from northstar_cavern import point, studio_wall
from northstar_karst import X, Y, Z, lamp, joint
from northstar_machinery import Machine, WorksPaint

scene, source, studio = begin("Underground plant")
c = WorksPaint()
s = c.steel
rng = random.Random(884)


def shoring(name,timber):
    b = Machine(name,c)
    half = 3.11 if timber else 1.445
    mat = c.wood if timber else c.steel
    for k in (-1,1):
        x = k*half
        b.box(x,-.12,1.976,.537,.64,3.9,mat[3])
        if timber:
            for i in range(4):
                p = x+rng.uniform(-.2,.17)
                z = rng.uniform(.5,2.)
                b.prism([(p,-.443,z),(p+.031,-.443,z+.182),(p-.063,-.443,z+1.572)],
                        (0,-.012,0),mat[2+i%2])
        else:
            b.box(x,-.476,1.91,.418,.08,3.41,mat[2])
            for u in (-.217,.217):
                b.box(x+u,-.523,1.91,.062,.098,3.42,mat[4])
        for h in (.337,3.571):
            b.box(x,-.139,h,.711,.846,.46,s[2])
            b.box(x,-.12,h+.181,.72,.917,.064,s[4])
            b.box(x,-.12,h-.182,.72,.917,.064,s[4])
            b.panel_bolts(x,-.57,h,.48,.183,.049)
        b.box(x,-.081,.125,.826,.828,.189,s[1])
        span = 1.07 if timber else .709
        joint(b,(x,-.041,3.71-span),(x-span*k,-.041,3.89),.311,.53,mat[4])
        b.box(x,-.525,2.23,.416,.128,.34,c.amber[3])
        b.stripe((x,-.615,2.23),.447,.249,2)
    b.box(0,-.081,3.96,2*half+.651,.811,.524,mat[3])
    for h in (3.74,4.18):
        b.box(0,-.49,h,2*half+.656,.1,.07,mat[4])
    for k in (-1,1):
        b.box(half*k,-.534,3.96,.437,.151,.582,s[2])
        b.bolt((half*k,-.611,3.95),.094)
    for n in range(2):
        b.cable((-half,-.248,3.428+n*.22),(half,-.248,3.394+n*.22),.541+n*.185,.039,s[n])
    b.finish()


def fitting(name,style):
    b = Machine(name,c)
    width = 1.66 if style=="drain" else 3.79
    tank = style=="vessel"
    copper = style in ("feed","vessel")
    # Pipe standoffs held by two deep steel straps. All the wall-side
    # elbows turn into the rock so the runs have no open ends.
    for k in (-1,1):
        x = width*k*.667
        b.box(x,.02,2.82,.431,.412,2.34,s[2])
        for z in (1.778,3.886):
            b.box(x,-.183,z,.49,.22,.271,s[3])
            b.bolt((x,-.299,z),.072)
    for z,r,ink in [(3.257,.258,c.copper[4] if copper else c.green[4]),(2.167,.165,s[4])]:
        run = width-.421
        y = -.299
        b.bore((-run,y,z),(run,y,z),r,ink,12)
        for k in (-1,1):
            p = Vector((k*run,y,z))
            bend = [p+Vector((k*.293*sin(t*pi/10),.293*(1.-cos(t*pi/10)),0)) for t in range(6)]
            b.tube([p-X*k*.097]+bend+[bend[-1]+Y*.42],r,ink)
            for t in (.667,.683,.357):
                d = X*r*(.292 if t==.667 else .116)
                axis = Vector((width*k*t,y,z))
                b.bore(axis-d,axis+d,r*(1.255 if t==.667 else 1.27),
                       s[2] if t==.667 else (c.gold[3] if t==.357 else s[4]),12)
            b.bolt((width*k*.667,y-r*1.25,z),.069)
    if tank:
        body = [(1.,.46,s[1]),(1.156,.94,c.green[2]),(1.34,1.,c.green[3]),
                (1.40,1.08,s[1]),(1.65,1.08,s[2]),(1.72,1.,s[4]),(3.481,1.,c.green[3]),
                (3.58,1.08,c.green[5]),(3.761,1.08,s[2]),(3.81,1.,s[4]),
                (4.,.811,c.green[4]),(4.117,.29,c.green[5]),(4.268,.26,s[2])]
        for j,(z,r,tone) in enumerate(body):
            ring = b.verts((r*1.275*cos(a*tau/18),r*.731*sin(a*tau/18),z) for a in range(18))
            if j:
                b.connect(last,ring,tone)
            else:
                b.face(ring[::-1],tone)
            last = ring
        b.face(last,s[4])
        for z in (1.53,3.65):
            for a in range(9):
                t = (-.917+a*.107)*pi
                b.bolt((1.351*cos(t),.777*sin(t),z),.058)
        b.gauge((0,-.767,2.848),.429,1.795)
        b.box(0,-.751,1.98,.73,.083,.249,c.gold[3])
        b.panel_bolts(0,-.81,1.98,.602,.132,.024)
        for k in (1,-1):
            x = 1.625*k
            b.seam((x,-.249,1.47),(x,-.249,3.292),.093,c.copper[3])
            b.bore((.79*k,-.249,1.54),(x,-.249,1.54),.098,c.copper[4],9)
    elif style=="intake":
        b.box(0,-.206,.857,3.31,.58,1.53,s[0])
        for i in range(11):
            b.box((i-5)*.315,-.517,.888,.129,.225,1.513,c.green[3])
        for z in (.16,1.592):
            b.box(0,-.51,z,3.71,.315,.183,c.green[4])
            for j in (-1.6,0,1.6):
                b.bolt((j,-.667,z))
        for x in (-.89,.89):
            b.seam((x,-.127,1.119),(x,-.127,2.266),.213,c.green[3])
    else:
        x = 0. if style=="drain" else -.323
        b.seam((x,-.335,2.139),(x,-.335,3.318),.18,c.blue[3])
        b.bore((x,-.28,2.747),(x,-.747,2.747),.14,s[3])
        b.wheel((x,-.731,2.747),-Y,.339 if style=="drain" else .54,c.red[4])
        if style=="feed":
            b.gauge((.556,-.622,3.261),.343,1.25)
            b.tube([(-2.29,-.037,2.23),(-2.29,-.037,1.619),(-1.95,-.037,1.354),
                    (.62,-.037,1.354),(.941,-.037,1.61),(.941,-.037,2.25)],.106,c.copper[2])
    b.finish()


def winch():
    b = Machine("Winch",c)
    b.box(0,.031,2.471,6.66,.413,2.691,s[1])
    b.box(0,-.273,1.18,7.265,.923,.365,s[3])
    b.stripe((0,-.74,1.151),6.876,.202,17)
    for k in (-1,1):
        x = k*2.164
        b.box(x,-.208,2.54,.561,.906,2.349,c.red[2])
        b.box(x,-.206,2.482,.63,.994,1.367,c.red[3])
        b.panel_bolts(x,-.708,2.481,.422,1.18,.069)
    b.bore((-2.98,-.082,2.53),(3.19,-.082,2.53),.322,s[4],12)
    for i in range(27):
        x = (i-13)*.118
        b.bore((x-.057,-.071,2.58),(x+.057,-.071,2.58),.62+.038*sin(i*.68),
               c.rope[2+i%2],14,.591)
    for k in (-1,1):
        x = k*1.678
        b.bore((x-.111,-.063,2.58),(x+.111,-.063,2.58),.812,c.copper[3],18)
        b.bore((x-.062,-.063,2.58),(x+.062,-.063,2.58),.829,c.amber[3],18)
    b.cable((-1.24,-.492,2.07),(2.49,-.472,1.14),.293,.068,c.rope[4])
    b.box(-2.884,-.277,2.56,.77,.56,1.471,c.blue[3])
    b.gauge((-2.87,-.593,2.744),.31)
    b.wheel((2.887,-.562,2.53),-Y,.527,c.amber[3])
    for i in range(2):
        b.cable((-3.63,-.318,3.978-i*.22),(3.68,-.317,4.106),.55+i*.136,.048,c.rope[i+1])
    b.finish()


def impeller(b,center,r):
    hub = Vector(center)
    def v(t):
        return X*cos(t)+Z*sin(t)
    for i in range(8):
        a = tau*i/8
        blade = [hub+v(a+t)*(r*w) for t,w in ((0,.18),(.1,.84),(.37,.95),(.62,.899),(.57,.46),(.26,.16))]
        b.prism(blade,-Y*.052,c.green[3+i%2])
    b.bore(hub,hub-Y*.143,r*.19,s[3],12)
    b.bolt(hub-Y*.154,r*.074)
    for j in range(4):
        d = v(j*pi*.25+pi*.125)*r
        b.bore(hub-d-Y*.174,hub+d-Y*.174,.029,s[1],5)
    for i in range(2):
        b.arch(hub.x,hub.y-.177,hub.z,r*(.543+.46*i),r*(.029+.041*i),.048,
               s[2+i],0,tau,24)


def air(name,radiator):
    b = Machine(name,c)
    b.box(0,.007,2.42,7.085,.573,3.276,s[2])
    b.box(0,-.32,2.42,6.62,.151,2.796,s[0])
    for x in (-3.34,0,3.34):
        b.box(x,-.439,2.42,.18,.155,3.12,s[3])
        for h in (.95,2.42,3.88):
            b.bolt((x,-.531,h),.061)
    for z in (.88,3.93):
        b.box(0,-.377,z,7.214,.194,.151,s[4])
    for x in (-1.686,1.686):
        if radiator:
            for j in range(13):
                b.box(x+(j-6)*.214,-.532,2.342,.134,.265,2.381,s[3+j%2])
            for z in (1.272,3.49):
                b.seam((x-1.27,-.691,z),(x+1.27,-.691,z),.123,c.copper[4])
            b.stripe((x,-.655,.957),2.876,.138,9)
        else:
            b.bore((x,-.28,2.396),(x,-.467,2.396),1.397,c.blue[2],20)
            impeller(b,(x,-.47,2.4),1.302)
            b.panel_bolts(x,-.461,2.396,2.754,2.39,.079)
    b.finish()


def crane_light(name,tone,core,brass=False):
    b = Machine(name,c)
    # Hook line, suspension ring, flared glass, cage, cap and spill tray.
    b.box(0,.056,3.14,.454,.454,1.226,s[2])
    for z in (2.718,3.603):
        b.bolt((0,-.18,z),.079)
    b.box(0,-.247,3.507,.196,.873,.157,c.gold[3] if brass else s[3])
    joint(b,(0,-.147,3.),(0,-.56,3.434),.094,.108,s[2])
    b.bore((0,-.522,3.467),(0,-.522,3.276),.034,s[4],6)
    old = c.glow,c.flame
    c.glow,c.flame = tone,core
    lamp(b,(0,-.522,2.577),1.31,c)
    c.glow,c.flame = old
    if not brass:
        for k in (-1,1):
            b.box(k*.264,-.51,2.513,.055,.117,.575,s[2])
        b.bore((0,-.522,2.977),(0,-.522,3.046),.363,c.amber[3],12,.297)
        b.box(0,-.13,2.56,.593,.287,1.246,s[1])
    else:
        for i in range(2):
            b.arch(0,-.23,2.724,.747+i*.114,.057,.09,c.gold[2+i],-.42,pi+.42,14)
    b.finish()


shoring("Headframe",True)
shoring("IronRib",False)
winch()
air("Duct",False)
air("Radiator",True)
for name in ("Drain","Feed","Intake","Vessel"):
    fitting(name,name.lower())
crane_light("Carbide",c.glow,c.flame)
crane_light("OilLight",c.glow,c.flame,True)
crane_light("PumpLight",c.green_light,c.green_core)
crane_light("ArcLight",c.blue_light,c.green_core)
crane_light("Alarm",c.red_light,c.flame)
export(MODELS/"northstar_geology"/"ironworks.glb")

point("Amber",(-4.25,-1.13,2.54),(1,.53,.156),109,.59)
point("Pressure",(4.19,-1.18,2.54),(.21,1,.65),124,.69)
point("Cold",(11.26,-2.22,3.19),(.35,.72,1),213,1.82)
point("Rail head",(-10.63,-2.68,3.58),(1,.65,.32),193,1.68)
studio_wall(scene,source,studio,c,"ironworks",[
    ("Headframe",-8.67,0,0),("Winch",-8.67,-.11,-.046),("Carbide",-4.25,-.16,0),
    ("Vessel",0,0,0),("PumpLight",4.28,0,0),("Duct",8.74,0,0)],
    camera=(2.23,-29.3,8.26),target=(.2,-.49,2.16),lens=38,
    fill=(.69,.81,1.),width=1728,height=603,samples=19)
