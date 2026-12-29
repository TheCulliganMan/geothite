"""Ground flora for the regional trail marks. Each specimen has a real stem and folded leaves."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Verge plants")
c=HousePaint()

from northstar_art import blade, ramp
from northstar_yard import field_study


green=ramp("Loamy green","153632 275143 36734c 479347 78b34c a5cb5f c9e385 e8eb98",.81)
dry=ramp("Little bluestem","4f3437 724b39 a06942 c3894d daa15a e8b764 f9d575 fff1ad",.83)


def rosette(b,p,r,n,a=0,pal=green,wide=False):
    for i in range(n):
        v=ray(a+i*tau/n)
        side=Z.cross(v)
        length=r*(.739+.249*sin(i*2.798+.68))
        blade(b,p,v*length+Z*(.162+length*(.156+.077*(i%3))),
              side*length*(.289 if wide else .172),Z*.337*length,
              [pal[1],pal[2+i%3],pal[3+i%3]],wide)


def flowers(thistle):
    b=Joinery("Thistle" if thistle else "Aster",c)
    rosette(b,Z*.074,6.083,10,wide=thistle)
    for i,(x,y,h) in enumerate([(-3.966,-.594,2.983),(1.744,2.982,4.394),(2.537,-2.674,2.451)]):
        p=Vector((x,y,h))
        start=p*.623-Z*(h*.623-.048)
        b.bore(start,p,.138,green[2],6,.097)
        for s in (-1,1):
            v=ray(s*1.58+i*2.439)
            blade(b,start.lerp(p,.31),v*2.539+Z*1.04,Z.cross(v)*.726,Z*.734,
                  [green[1],green[4],green[3]],True)
        if thistle:
            bead(b,p-Z*.645,Z*1.516,.981,green[2:4],8)
            for j in range(8):
                v=ray(tau*j/8)
                blade(b,p+v*.23,v*1.328+Z*.83,Z.cross(v)*.446,Z*.21,
                      [green[1],green[3],green[4]])
                bead(b,p+v*.241,v*.691+Z*1.548,.298,c.plum[3:5],5)
            bead(b,p+Z*.948,Z*1.221,.463,[c.plum[4],c.plum[6]],7)
            continue
        size=[1.685,2.124,1.429][i]
        for j in range(10):
            v=ray(j*tau/10+i*2.22)
            t=Z.cross(v)
            blade(b,p+v*.274,v*size+Z*(.173+.124*cos(j*1.963)),t*.391,
                  -Z*.169,[c.plum[2],c.red[4+j%2],c.plum[5]],True)
        bead(b,p-Z*.085,Z*.608,.728,c.sun[4:6],9)
        for j in range(4):
            bead(b,p+ray(j*1.571)*.315+Z*.314,Z*.298,.178,c.sun[5:7],5)
    b.finish()


def grain():
    b=Joinery("Wheat",c)
    for i,(x,y,h) in enumerate([(-2.66,1.398,2.16),(.618,1.734,3.91),(1.832,-.974,2.297)]):
        p=Vector((-3.917+i*1.493,-4.621,.068))
        base=Vector((x,y,h))
        v=(base-p).normalized()
        ortho=Z.cross(v).normalized()
        b.bore(p,base+v*3.434,.109,green[3],6,.059)
        for s in [-1,1]:
            tip=Vector((s*3.179,3.114,.756))
            blade(b,p+v*.319,tip,ortho*.462,Z*.77,[green[2],green[4],green[5]])
            for j in range(4):
                start=base+v*(j*.752+.193*s)
                d=v*1.371+ortho*(s*.646)+Z*.053
                bead(b,start,d,.383,[dry[2+(i+j)%2],dry[5+j%2]],6)
                b.bore(start+d*.895,start+d*.79+v*.86,.052,dry[5],5,.019)
        bead(b,base+v*2.934,v*1.254,.348,dry[5:7],6)
    b.finish()


def ferns():
    b=Joinery("Fern",c)
    p=Vector((-.282,-.426,.068))
    for j in range(6):
        v=ray(j*tau/6+.66)
        side=Z.cross(v)
        def at(t):
            return p+v*t*(6.959-.656*(j%3))+Z*((3.512-.588*(j%3))*sin(2.72*t)+.375*t)
        points=[at(i*.16666) for i in range(7)]
        b.bend(points,.079,green[4],5)
        for i in range(5):
            t=.189+i*.143
            for s in (-1,1):
                d=side*s*(1.487-.178*i)+v*(.895+.127*t)+Z*(.124+.068*j)
                blade(b,at(t+.041*s),d,v*.433,Z*.209,
                      [green[1],green[2+(i+j)%3],green[4+i%2]],True)
        blade(b,at(.83),v*1.629-Z*.697,side*.362,Z*.269,[green[2],green[4],green[5]])
    b.finish()


def clover():
    b=Joinery("Clover",c)
    for i,(x,y,h) in enumerate([(-3.812,1.958,1.372),(.841,3.314,2.384),
           (3.219,-1.438,1.743),(-1.839,-2.386,1.014),(-4.37,-4.552,.625)]):
        p=Vector((x,y,h))
        b.bore(p-Z*(h-.06)+X*.81,p,.093,green[2],5)
        for j in range(3):
            v=ray(i*2.47+j*tau/3)
            side=Z.cross(v)
            for s in (-1,1):
                blade(b,p,v*2.63+side*(s*.721)+Z*.316,side*.691,Z*.272,
                      [green[2],green[3+(j%2)],green[4+(i%2)]],True)
                b.bore(p+v*1.445+Z*.568,p+v*1.731+side*s*.823+Z*.588,.087,
                       green[6],5,.043)
    for x,y in [(-2.31,3.112),(3.14,-3.994)]:
        p=Vector((x,y,2.496))
        b.bore(p-Z*2.42,p,.083,green[2],6)
        for i in range(7):
            v=ray(i*tau/7)
            bead(b,p+v*.11,v*.791+Z*.779,.364,[c.plum[6],c.ivory[6]],6)
        bead(b,p+Z*.287,Z*1.07,.469,c.ivory[4:6],7)
    b.finish()


def sedges(winter):
    b=Joinery("Bent" if winter else "Sedge",c)
    pal=dry if winter else green
    for j,(x,y,h) in enumerate([(-10.1,-2.614,3.37),(-6.842,1.951,4.426),
            (-1.533,-1.722,3.762),(2.751,1.583,3.455),(9.833,.291,4.159)]):
        base=Vector((x,y,.058))
        for i in range(12):
            v=ray(i*2.396+j)
            t=i/12
            d=v*(2.639+.97*cos(i*1.743))+X*1.452+Z*(h*(.247+.717*t))
            if winter:d.x+=1.286;d.z*=.445
            blade(b,base,d,Z.cross(v)*(.287+.12*sin(i)),Z*(1.47-.695*t),
                  [pal[1],pal[2+(i+j)%3],pal[4+(i+j)%2]])
        p=base+Vector((2.84,.081,h*.437) if winter else (1.231,.481,h))
        b.bore(base,p,.094,dry[4],5,.073)
        bead(b,p,Vector((1.163,.056,.239) if winter else (.612,.028,1.416)),.351,dry[2:4],7)
        if winter:
            bead(b,p+Z*.21,Vector((1.032,0,.283)),.247,c.ivory[4:6],6)
    b.finish()


rime=ramp("Rime on fallen stems","425762 55737a 70888c 85a6a6 a5c4c7 c0d8dc d6e8eb f7f9f2",.75)


def seed_heads(thistle):
    b=Joinery("Burr" if thistle else "Seeds",c)
    rosette(b,Z*.071,5.123,7,1.131,dry,thistle)
    for i,(x,y,h) in enumerate([(-3.887,-.681,2.172),(1.744,2.982,3.264),(2.537,-2.674,1.982)]):
        v=ray(i*1.913+.337)
        p=Vector((x,y,h))
        start=Vector((x*.586,y*.586,.051))
        b.bend([start,start.lerp(p,.53)-v*.411,p],.127,dry[1],6)
        if thistle:
            bead(b,p-Z*.617,Z*1.618,1.004,dry[1:3],8)
            for j in range(8):
                u=ray(j*tau/8)
                blade(b,p+u*.398,u*.718+Z*1.364,Z.cross(u)*.377,Z*.082,dry[1:4])
            bead(b,p+Z*.391,Z*.977,1.089,rime[5:7],9)
            bead(b,p+Z*.459-v*.451,Z*.513,.686,rime[3:5],7)
        else:
            for j in range(7):
                u=ray(j*tau/7+.68)
                blade(b,p,u*1.06-Z*.928,Z.cross(u)*.331,Z*.088,dry[2:5],True)
                bead(b,p+u*.261,u*1.061+Z*(.467+.414*cos(j*2)),.133,rime[4:6],5)
            bead(b,p,Z*.64,.757,rime[5:7],8)
    b.finish()


def winter_floor():
    b=Joinery("Pressed",c)
    for i,(x,y) in enumerate([(-3.812,1.958),(.841,3.314),(3.219,-1.438),(-1.839,-2.386),(-4.37,-4.552)]):
        p=Vector((x,y,.146))
        for j in range(3):
            v=ray(i*2.47+j*tau/3)
            side=Z.cross(v)
            for s in (-1,1):
                blade(b,p,v*2.631+side*(s*.59)+Z*.232,side*.743,Z*.203,rime[1+i%2:4+i%2],True)
                b.bore(p+v*1.23+Z*.344,p+v*2.137+side*s*.699+Z*.329,.119,rime[6],5,.068)
    b.finish()
    b=Joinery("Curled",c)
    start=Z*.11
    for j in range(5):
        v=ray(j*tau/5+.614)
        radial=Z.cross(v)
        def at(t):
            return start+v*(6.26*t)+radial*(sin(3.94*t)*1.373)+Z*(1.153*sin(3.052*t)+.071)
        b.bend([at(i/8) for i in range(9)],.127,dry[2],5)
        for i in range(5):
            t=.131+i*.152
            for s in (-1,1):
                tip=radial*s*(1.491-.103*i)+v*.786+Z*.156
                blade(b,at(t),tip,v*.372,Z*.41,[rime[1],rime[2+i%2],rime[4]],True)
                b.bore(at(t)+Z*.219,at(t)+tip*.791+Z*.315,.11,rime[6],5,.077)
    b.finish()
    b=Joinery("Stubble",c)
    for i in range(3):
        root=Vector((-4.971+3.631*i,-3.122+i*.556,.059))
        for j in range(6):
            v=ray(j*2.311+i)
            p=root+v*1.44
            tip=p+v*.331+Y*(1.693+j%3*.512)+X*.768+Z*(.709+i*.302)
            b.bore(p,tip,.179,dry[3+j%3],6,.106)
            b.bore(tip-Z*.077,tip+Z*.138,.147,rime[5],6,.113)
        blade(b,root,v*2.941+Y*3.218+Z*.15,X*.451,Z*.431,dry[2:5])
    b.finish()


seed_heads(False)
seed_heads(True)
winter_floor()
flowers(True)
flowers(False)
grain()
ferns()
clover()
sedges(False)
sedges(True)
export(MODELS/"northstar_furnishings"/"pathflowers.glb")
sites=[
        ("Aster",-24.42,7.61),("Wheat",-8.14,7.38),("Thistle",7.984,7.667),("Clover",24.577,8.934),
        ("Fern",40.873,7.61),("Sedge",-47.967,7.334),
        ("Bent",-47.967,-8.361),("Curled",40.873,-8.284),("Burr",7.984,-8.056),
        ("Pressed",24.577,-7.5),("Stubble",-8.14,-7.53),("Seeds",-24.42,-8.216)]
field_study(scene,source,studio,c,"pathflowers",[(part,x+7.943,y) for part,x,y in sites],
    camera=(0,-103.322,169.121),focus=(0,0,1.124),area=(122,35),width=1576,height=566,earth=c.wool[3])
