"""Winona station. Place the survey lot sources in their expanded room for review."""
import json
from pathlib import Path
import sys
from math import pi

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import ROOT, paint, light
from northstar_rooms import Room
from northstar_aquarium import tank
from northstar_fieldlab import study

plans=json.loads((ROOT/"planning/minnesota/revisions/1227-service-interiors/plans.json").read_text())
site=next(p for p in plans if p["id"]=="MnWinonaFieldStation")
w,h=site["width"]*2,site["height"]*2
room=Room("Winona River Survey",w,h,"Lake")
c=room.c
room.link(
    aquarium="Nursery",riverbed="Riffle",surveywall="ReceiverBay SampleBay",
    laboratory="Screens Research Readings",fieldtables="Selection Runner",revival="Optics",
    casements="North NorthWest NorthEast",lakeviews="lakeView2x1",
    annex="WallChart Wireless Drafting",gearlockers="Coat Stores",surveyseal="Rose")
blue=[paint("Slate "+str(j),tone) for j,tone in enumerate(("b0cada","b3cddd","e7f4ec","9cc3cf"))]
warm=[paint("Clay "+str(j),tone) for j,tone in enumerate(("d8cbaf","e0d8be"))]
for y in range(h):
    for x in range(w):
        if x>=10 and y>=10:
            continue
        room.section(x,y,"tile")
        u,v=room.pos(x,y)
        if y==11 and x in (4,5):
            room.entrance.add((x,y))
            for i,(dy,depth,ink) in enumerate([(0,15.996,c.iron[1]),(0,14.118,c.teal[2]),
                                             (5.832,.867,c.teal[5]),(-5.832,.867,c.teal[5])]):
                room.courses.box(u,v+dy,-.086+i*.036,16.,depth,.084,ink)
            continue
        if y>=6 and x in (4,5):
            room.courses.box(u,v,-.163,16,16,.23,blue[2])
            for sign in (-1,1):
                for side in (-1,1):
                    room.courses.box(u+sign*4,v+side*4,-.065,11.38,.42,.124,blue[3],sign*side*pi/4)
            continue
        room.courses.box(u,v,-.126,16,16,.14,c.sky[5] if x<10 else c.ash[6])
        for j in range(2):
            i=0 if ((x+j)//2+(y*2+j)*3)%5==0 else 1
            col=blue[i] if x<10 else warm[i]
            gap=.356 if (x+j)%2==0 else 0
            room.courses.box(u+gap*.5,v+4-8*j,-.0385,16-gap,7.747,.076,col)

for key,x,y in [
    ("ReceiverBay",1.5,.5), ("SampleBay",7.5,.5), ("Screens",.5,2),
    ("Readings",2.5,5),("Selection",7.5,3),("Runner",7,4),
    ("Research",7.5,6.5),("Nursery",1.5,6.5),("Riffle",1.5,6.5),
    ("WallChart",10.5,.5), ("Wireless",12.5,.5), ("Coat",14.5,.5),
    ("Stores",16.5,.5), ("Drafting",12.5,4.5)]:
    room.place(key,x,y)
    if key in ("ReceiverBay","SampleBay","Readings","WallChart","Drafting"):
        study(room.set,room.studio,c,key,*room.pos(x,y),0)
room.place("Rose",13.5,7.5)
room.place("Optics",7.5,6.5,11,dx=-17.5,dy=-4,scale=.84)
for x,side in ((4,"West"),(5,"East")):
    room.place("North",x,0)
    room.place("North"+side,x,0)
room.place("lakeView2x1",4.5,0)
tank(room.set,room.studio,c,64,32,(*room.pos(1.5,6.5),0))
room.glow("Cradle light",7,3.21,12,(1,.76,.43),383,6)
room.glow("Slide lamp",6.305,6.727,16,(.62,.89,.93),243,3)
room.glow("Chart lamp",10.5,.24,26,(1,.71,.31),495,5)
room.glow("Lake opening",4.5,1.2,22,(.45,.82,1.),4276,9)
room.save("riverlab",(24,-330,297),(0,2,8),lens=42,width=1880,height=1152,samples=20)
