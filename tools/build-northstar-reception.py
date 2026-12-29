"""A broad clinic reception counter with a low writing bay."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northstar care desk")
c=HousePaint()

from northstar_care import heart, keyboard


def counter():
    b=Joinery("Reception",c)
    pearl=c.ivory
    rose=c.plum
    t=c.teal
    # The only solid frontage is inside the six original counter cells.
    for z,x,width,depth,h,r,ink in [
        (.516,0,91.325,11.819,1.029,3.527,c.iron[1]),
        (1.217,0,92.726,12.704,.763,3.651,t[2]),
        (1.649,0,93.328,13.026,.41,3.73,pearl[3]),
        (4.889,0,93.925,13.278,6.457,3.931,pearl[4]),
        (4.752,0,94.327,13.602,4.667,3.988,rose[3]),
        (2.625,0,94.341,13.65,.487,3.98,rose[4]),
        (6.911,0,94.32,13.655,.347,3.979,rose[5]),
        (8.273,0,94.71,14.486,.742,4.104,pearl[2]),
        (8.796,0,94.782,14.734,.51,4.169,pearl[5]),
        (9.52,0,95.323,15.309,1.308,4.282,pearl[6])]:
        b.eased((x,0,z),(width,depth,h),r,ink,n=6)
    for s in (-1,1):
        for i in range(10):
            x=s*(32.764+i*.968)
            b.front((x,-6.767,4.789),(.458,.368,2.977),.196,rose[2],2)
        b.front((s*27.294,-6.869,4.758),(7.647,.424,2.618),.875,rose[2],3)
        b.front((s*27.294,-7.081,4.758),(6.553,.217,1.951),.914,rose[4],3)
        for i in range(3):
            x=s*(27.321+(i-1)*1.734)
            b.bore((x,-7.167,4.745),(x,-7.426,4.745),.47,c.cream,10,.351)
    b.front((6.759,-6.645,4.737),(11.378,1.597,7.136),2.968,pearl[3],5)
    b.front((6.759,-7.465,4.737),(10.388,.529,6.828),2.641,pearl[6],4)
    heart(b,(6.759,-7.631,4.641),3.17,rose[3],rose[5])
    for x,w in [(-11.474,23.752),(18.175,10.652)]:
        b.front((x,-6.937,4.657),(w,.282,.316),.137,rose[6])
    b.eased((7.973,.152,10.169),(14.741,10.761,.319),1.789,t[2])
    b.eased((7.973,.152,10.338),(14.154,10.154,.146),1.517,t[4])
    b.eased((7.973,.152,10.424),(13.639,9.678,.144),1.251,t[3])
    # Inscribed pin for the signature pad, tethered below the lip.
    b.bend([(12.931,-3.372,10.631),(13.254,-4.96,10.537),(15.37,-5.061,10.437),
            (16.459,-3.587,10.421),(16.41,-2.374,10.406),(17.246,-2.102,10.286)],
           .086,c.iron[3],6)
    a=Vector((12.916,-3.341,10.696))
    d=Vector((11.017,2.693,10.698))
    b.bore(a,d,.302,pearl[5],9)
    b.bore(d,d+(d-a).normalized()*.752,.298,c.iron[3],9,.053)
    b.bore(a,a+(d-a)*.26,.311,c.iron[3],9)
    b.finish()


def supplies():
    b=Joinery("Trays",c)
    for s,t in [(-1,c.juniper),(1,c.sky)]:
        x=s*3.556
        for z,w,d,h,tone in [(.302,6.288,9.469,.571,c.ivory[3]),(.644,6.592,9.957,.332,t[4]),
                             (.959,6.744,10.225,.443,c.ivory[6]),(1.165,5.746,9.349,.287,t[3])]:
            b.eased((x,0,z),(w,d,h),1.141,tone,n=4)
        for j in range(3):
            v=(j-1)*2.658
            b.lathe((x-2.075,v,2.397),[(0,1.064,c.wool[4]),(.339,1.157,c.wool[6]),
                      (1.53,1.137,c.wool[5]),(1.775,1.17,t[4]),(2.357,1.168,t[4]),
                      (2.498,1.121,c.wool[6]),(3.91,1.114,c.wool[5]),(4.173,.969,c.wool[6])],12,X)
            b.hoop((x+2.117,v,2.397),.654,.127,c.wool[4],X,10,6)
    b.finish()


def till():
    b=Joinery("Triage",c)
    b.eased((0,.32,.464),(13.417,10.897,.917),1.548,c.iron[2])
    b.eased((0,.32,1.131),(13.827,11.477,1.064),1.383,c.ivory[4])
    b.eased((0,.32,1.587),(13.946,11.338,.431),1.449,c.teal[4])
    b.eased((0,.32,1.889),(13.386,11.017,.351),1.313,c.ivory[5])
    keyboard(b,0,3.075,2.076,11.291,c)
    b.front((0,-2.482,4.051),(11.718,3.938,5.391),.968,c.teal[3],4)
    for s in (-1,1):
        b.front((0,-2.417+s*1.968,4.525),(10.831,.485,3.597),.799,c.iron[2])
        b.front((0,-2.417+s*2.208,4.525),(10.182,.161,2.965),.632,c.teal[1])
        for j in range(6):
            x=1.512*(j-2.5)
            b.front((x,-2.417+s*2.333,4.451),(1.152,.249,1.759),.429,
                    c.cream if j<2 else c.cool,3)
    b.finish()


counter()
supplies()
till()
export(MODELS/"northstar_furnishings"/"reception.glb")
room_studio(scene,source,studio,c,"reception",[
    ("Reception",0,0,0),("Trays",-24,0,10.186),("Triage",-8,0,10.186),
    ("bell",24,-.759,10.186,0,.761),("Cabinet",-32,24,0),("Console",-8,16,0)],
    camera=(28,-127,87),focus=(0,8,12),lens=47,depth=71,back=42,wall=38,
    width=1664,height=856,samples=16,references={"stationery":["bell"],"treatment":["Cabinet","Console"]})
