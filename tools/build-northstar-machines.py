"""Operator equipment. Running parts have a local axle at X=Y=0.

One unit is one visual map cell. The strip on each side of the drill and
the approach half of the console stay clear for the player and NPCs.
"""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, Work, aim, begin, export, light, preview, reference_meshes
from northstar_cavern import point
from northstar_karst import X, Y, Z, joint
from northstar_machinery import Machine, WorksPaint
import bpy

scene,source,studio = begin("Iron Range controls")
c = WorksPaint()
s = c.steel


def housing(b,w,d,h,mat):
    for z,dx,dy,r,tone in [
        (.109,w,d,.201,s[1]),(.263,w*.975,d*.976,.109,s[3]),
        (.5*h+.106,w*.961,d*.958,h-.17,mat[2]),
        (h-.036,w*.986,d*.985,.164,mat[4]),(h+.067,w*.91,d*.902,.078,mat[3])]:
        b.box(0,0,z,dx,dy,r,tone)
    for k in (-1,1):
        x = k*(w*.472-.1)
        b.box(x,-d*.473,h*.546,.192,.149,h*.861,mat[4])
        b.bolt((x,-d*.47-.084,h*.849),.056)
    for k in [-1,1]:
        for j in [-1,1]:
            b.bolt((k*(w*.43-.05),j*(d*.42-.05),h+.109),.077,Z)


def drill():
    b = Machine("Headstock",c)
    housing(b,7.871,3.779,1.013,c.blue)
    b.stripe((0,-1.89,.581),6.778,.227,18)
    for j in (-1,1):
        x = j*2.868
        b.box(x,0,1.288,1.685,3.613,.44,c.green[3])
        for y in (-1.147,1.147):
            b.seam((x,y,1.32),(x,y,3.426),.254,s[5])
            b.bore((x,y,1.405),(x,y,2.186),.354,c.copper[3],12)
            b.bore((x,y,2.131),(x,y,2.289),.39,c.gold[4],12)
            b.bore((x,y,2.274),(x,y,2.311),.334,s[1],12)
            b.bore((x,y,3.026),(x,y,3.413),.386,c.green[3],10)
        b.box(x,0,3.427,1.428,3.361,.584,c.green[3])
        b.box(x,0,3.736,1.456,3.423,.092,c.green[5])
        for y in (-1.076,1.076):
            b.bolt((x,y,3.805),.146,Z)
        b.panel_bolts(x,-1.695,3.447,1.106,.319,.082)
        b.bore((x,0,3.744),(x,0,3.863),.357,s[2],9)
        b.bore((x,0,3.861),(x,0,3.986),.246,c.amber[4],9,.226)
        b.tube([(x,1.304,3.016),(x+j*.457,1.344,2.793),
                (x+j*.554,1.344,2.308),(x+j*.494,1.344,1.763),(x,1.286,1.317)],.081,c.red[3])
        b.seam((j*.819,0,3.296),(2.451*j,0,3.296),.283,c.copper[4])
        b.box(1.701*j,0,3.301,1.657,.827,.384,s[3])
        b.cable((x,-.253,3.627),(j*.539,-.173,3.716),.278,.067,c.rope[1])
        for y in (-.937,.937):
            joint(b,(1.799*j,y,1.104),(x,y,1.899),.21,.161,s[3])
    b.bore((0,0,1.067),(0,0,1.309),1.126,s[1],16)
    b.bore((0,0,1.287),(0,0,1.409),1.014,c.copper[4],16)
    for z,r,h,ink in [(3.04,.903,.32,s[1]),(3.348,1.077,.19,c.amber[3]),
                      (3.531,.955,.353,s[2]),(3.832,.85,.13,s[4])]:
        b.bore((0,0,z),(0,0,z+h),r,ink,16)
    for i in range(12):
        a = i*tau/12.
        b.bolt((.737*cos(a),.737*sin(a),3.953),.072,Z)
        b.bolt((.911*cos(a),.911*sin(a),1.413),.056,Z)
    b.finish()
    b = Machine("Spindle",c)
    b.bore((0,0,1.133),(0,0,3.304),.462,s[4],14)
    for z in [1.523,2.139,2.75]:
        b.bore((0,0,z-.099),(0,0,z+.162),.612,c.copper[3],14)
    # Twin raised helical cutters with a ground edge on each leading face.
    for a in (0.,pi):
        for j in range(37):
            angle = tau*j/22.+a
            def pt(r,z):
                return (cos(angle)*r,sin(angle)*r,1.494+j*.0385+z)
            ring = b.verts([pt(.437,0.),pt(.437,.168),pt(.771,.109),pt(.743,.052)])
            if j:
                b.connect(last,ring,[s[2],c.copper[5],s[5],c.copper[1]])
            else:
                b.face(ring[::-1],c.copper[1])
            last = ring
        b.face(last,c.copper[4])
    b.finish()


def meters():
    b = Machine("Meters",c)
    housing(b,3.733,2.713,1.051,c.green)
    for x in (-.854,.854):
        # Inclined bezels without fixed readings. Live pressure belongs
        # to the two existing switch scripts.
        p = Vector((x,0,1.004))
        n = Vector((0,-.43,.90))
        for low,r,h,ink in [(-.241,.771,.493,s[1]),(.231,.741,.107,c.copper[3]),
                            (.336,.672,.165,c.gold[3]),(.492,.578,.037,s[1]),
                            (.521,.504,.043,c.glass[4])]:
            b.bore(p+n*low,p+n*(low+h),r,ink,20)
        v = n.cross(X)
        center = p+n*.565
        for i in range(11):
            t = i*.346-.13
            d = X*cos(t)+v*sin(t)
            b.bore(center+d*.324,center+d*.433,.021,c.blue[2],4)
        b.bore(center-X*.249-v*.124,center+X*.249-v*.124,.057,c.glass[6],4)
        b.box(x,-1.301,.687,.799,.127,.27,c.copper[4])
        b.panel_bolts(x,-1.373,.687,.633,.163,.034)
    b.finish()


def valve():
    b = Machine("Valve",c)
    housing(b,3.72,2.92,.855,c.blue)
    b.seam((-1.952,0,1.095),(1.952,0,1.095),.392,c.green[4])
    b.bore((0,0,.981),(0,0,1.391),.667,c.green[3],14,.561)
    b.bore((0,0,1.384),(0,0,1.57),.738,c.copper[4],14)
    for i in range(10):
        t = i*tau/10
        b.bolt((.727*cos(t),.727*sin(t),1.542),.062,Z)
    b.bore((0,0,1.457),(0,0,2.123),.164,s[4],12)
    b.wheel((0,0,2.045),Z,1.158,c.red[4])
    b.stripe((0,-1.439,.514),1.68,.181,7)
    b.finish()


def control():
    b = Machine("Lever",c)
    b.box(0,1.073,.102,3.832,1.834,.202,c.blue[2])
    b.box(0,1.617,.347,3.79,.638,.588,c.blue[3])
    b.box(0,1.59,.65,3.758,.692,.085,s[5])
    for x in (-1.813,1.813):
        b.box(x,.911,.241,.156,1.64,.278,c.copper[3])
        b.bolt((x,.377,.396),.064,Z)
    for x in (-1.077,-.619):
        b.seam((x,1.36,.396),(x,.832,.819),.078,s[3])
    b.bore((-1.403,.806,.814),(-.314,.806,.814),.154,c.red[4],10)
    for i in range(5):
        b.box(.352+i*.28,1.493,.711,.181,.32,.116,s[1])
        b.box(.352+i*.28,1.456,.807,.135,.18,.095,c.amber[3] if i==0 else s[4])
    b.finish()


def extractor():
    b = Machine("FanCase",c)
    housing(b,3.738,3.739,.981,c.blue)
    b.bore((0,0,1.014),(0,0,1.183),1.717,s[0],24)
    for i in range(24):
        t0,t1 = tau*i/24,tau*(i+1)/24
        for r,z,width,ink in [(1.635,1.443,.114,c.copper[4]),
                              (1.547,1.678,.089,s[3]),(.786,1.68,.046,s[3])]:
            b.bore((r*cos(t0),r*sin(t0),z),(r*cos(t1),r*sin(t1),z),width,ink,8)
        if i%3==0:
            x,y = 1.586*cos(t0),1.586*sin(t0)
            b.bore((0,0,1.69),(x,y,1.69),.046,s[2],6)
            b.bore((x,y,1.029),(x,y,1.731),.085,s[2],6)
            b.bolt((x,y,1.72),.071,Z)
    b.bore((0,0,1.618),(0,0,1.794),.38,s[1],12)
    b.bolt((0,0,1.823),.133,Z)
    b.finish()
    b = Machine("Rotor",c)
    for i in range(7):
        a = i*tau/7
        b.prism([(r*cos(a+t),r*sin(a+t),1.253) for r,t in [
            (.23,0.),(1.111,.14),(1.474,.34),(1.466,.74),(.918,.747),(.237,.49)]],
            (0,0,.107),c.green[4+i%2])
    b.bore((0,0,1.237),(0,0,1.483),.373,c.copper[3],16)
    b.finish()


def gate():
    b = Machine("Shutter",c)
    b.box(0,0,.044,3.963,3.961,.088,s[1])
    for k in (-1,1):
        x = 1.677*k
        b.box(x,0,1.141,.551,1.615,2.22,c.blue[2])
        b.box(x,0,2.227,.599,1.692,.236,c.blue[4])
        b.box(x,0,2.39,.319,.542,.112,c.red_light)
        for y in (-.72,.72):
            b.box(x,y,.317,.579,.443,.517,c.copper[3])
            b.bolt((x,y,.594),.082,Z)
        b.box(x,-.814,1.373,.286,.099,1.441,s[1])
        for z in (.829,1.893):
            b.bolt((x,-.898,z),.077)
    b.box(0,0,.981,3.19,.621,1.836,s[1])
    for i in range(4):
        b.box(0,0,.32+i*.423,2.971,.775,.359,s[3])
        b.box(0,0,.449+i*.423,2.967,.796,.057,s[4])
    b.box(0,0,1.986,3.221,.886,.456,c.amber[2])
    b.stripe((0,-.453,1.961),2.846,.362,8)
    for i in range(8):
        b.box(-1.246+i*.35,0,2.221,.156,.71,.033,s[0],pi*.23)
    b.finish()


drill()
meters()
valve()
control()
extractor()
gate()
export(MODELS/"northstar_geology"/"machines.glb")
source.hide_render = True
source.hide_viewport = True
for name,x,y,z in [
        ("Headstock",0,1.23,0),("Spindle",0,1.23,0),
        ("Meters",-6.07,1.17,0),("Valve",-4.67,-3.173,0),
        ("FanCase",-.37,-3.183,0),("Rotor",-.37,-3.183,0),
        ("Shutter",6.14,1.12,0),("Lever",4.51,-4.163,.061)]:
    copy = source.objects[name].copy()
    studio.objects.link(copy)
    copy.location = x,y,z
b = Work("Deck | studio")
for z in range(-6,6):
    for x in range(-8,8):
        b.box(x*2+1,z*2+1,-.196,1.986,1.984,.38,c.shale[1+(x+z*7)%2])
for y in (-1.,3.63):
    b.box(0,y,.001,38,.174,.024,c.amber[2])
    for x in range(-24,24):
        b.box(x*.791,y,.024,.377,.191,.023,s[0],.276)
for x in range(-12,12):
    b.box(x*1.76,5.07,2.82,1.759,.702,6.37,s[2])
    for z in range(5):
        b.box(x*1.76,4.67,.47+z*1.28,1.659,.141,1.15,c.blue[1])
obj = b.finish(.012)
source.objects.unlink(obj)
studio.objects.link(obj)
cam = bpy.data.objects.new("Pump gallery",bpy.data.cameras.new("Pump gallery"))
studio.objects.link(cam)
cam.location = (3.85,-20.55,12.37)
aim(cam,(0,-.34,1.313))
cam.data.lens = 43
scene.camera = cam
scene.world = bpy.data.worlds.new("Service floor")
scene.world.color = (.089,.115,.173)
light("Roof",(-3,-1,8.467),(1,0,1),(.56,.79,.96),863,7.124)
light("Gallery",(-6.56,-6.964,3.716),(-4,0,1),(1,.653,.294),505,4.27)
light("Sump",(7.66,-2.94,4.854),(5,0,1),(.28,.97,1.),446,4.024)
light("Rim",(1.16,4.31,5.234),(0,0,1),(1,.497,.221),829,3.521)
point("Hand lamp",(.12,-1.47,2.464),(1,.549,.208),87)
preview("machines",1560,787,18)
