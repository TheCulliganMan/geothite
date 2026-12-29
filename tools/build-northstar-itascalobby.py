"""Fitted Itasca checkpoint in the expanded landmark room, with no actors or live UI."""
from pathlib import Path
import sys
import json
from math import pi

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import ROOT
from northstar_rooms import Room
from northstar_gates import title

halls=json.loads((ROOT/"planning/minnesota/revisions/1227-landmarks/rooms.json").read_text())
site=next(p for p in halls if p["id"]=="MnItascaGatehouse")
w,h=site["width"]*2,site["height"]*2
room=Room("Itasca crossing",w,h,None)
room.link(gatehouse="Transom SideRoof TrailLamp WestSeal EastSeal",riverviews="riverView4x0",
          casements="North NorthWest NorthEast",watchposts="Oars Cubbies",
          crossingdesk="Counter Join Gauge Notes Bell Ledger",
          annex="WallChart Drafting",watersheds="Headwaters HeadwaterRoute",
          portagerack="Carry Canoe Paddles Rainpack",
          checkpoints="Reports",crossweave="Source")
# Each linked mesh retains its own local name within its source library.
from northstar_art import reference_meshes
room.parts["Stream"]=reference_meshes("headwaters",["Headwaters"])["Headwaters"]
c=room.c
for z in range(h):
    for x in range(w):
        room.section(x,z,"timber")
room.floorboards(0,0,w-1,h-1)
for x in (0,9):
    s=1 if x==9 else -1
    for y in range(2,h):
        u,v=room.pos(x,y)
        if y in (4,5):
            room.courses.box(u,v,.106,16,15.998,.279,c.teal[2])
            for d in (-1,1):
                room.courses.box(u,v+5*d,.267,16,.749,.053,c.gold[4])
            for d in (-1,1):
                room.courses.box(u,v+1.8*d,.296,7.853,1.713,.166,c.ivory[5],-s*d*.548)
            room.courses.box(u+3.056*s,v,.336,1.44,1.66,.168,c.ivory[5],pi*.25)
        else:
            room.courses.box(u+7.73*s,v,3.16,1.889,16,6.31,c.walnut[3])
            room.courses.box(u+7.69*s,v,6.09,2.141,16,.927,c.ash[4])
    room.place("WestSeal" if x==0 else "EastSeal",x-.5*s,14.5)

room.place("Transom",4.5,0)
title(room.set,room.studio,c,site["id"],(*room.pos(4.5,0),0))
for label,x in [("riverView4x0",4.5),("NorthWest",3),("NorthEast",6)] + [
    ("North",x) for x in range(3,7)]:
    room.place(label,x,0).scale.z=.718
for x,rack in ((.5,"Cubbies"),(8.5,"Oars")):
    for key in ("SideRoof","TrailLamp",rack):
        room.place(key,x,.5)
    room.glow("Hanging lantern",x,.399,31.9,(1,.706,.416),2227,3.17)
room.glow("River light",4.5,1,17,(.555,.883,1),5883,10)
for x in (2,7):
    for z in (1,2):
        room.place("Join",x,z)
room.place("Counter",4.5,3)
for x,key in ((3,"Notes"),(6,"Gauge"),(7,"Bell")):
    room.place(key,x,3,11.818)
room.place("Source",4.5,4.5)
for key in ("Headwaters","WallChart"):
    room.place(key,.5,8.5)
for key in ("HeadwaterRoute","Drafting"):
    room.place(key,2.5,10.5)
for key in ("Carry","Canoe","Paddles","Rainpack"):
    room.place(key,8.5,8.5)
for x,z,prop in ((6.5,10.5,"Gauge"),(.5,12.5,"Notes")):
    room.place("Reports",x,z)
    room.place(prop,x,z,9.76,dx=-7,dy=-2.928,scale=.928)
    room.place("Ledger",x,z,9.76,dx=7,dy=-2.928,scale=.928)
room.place("Stream",4.5,14.5)
room.save("itascalobby",(17,-221,292),(0,-8.117,10.436),lens=47,width=1356,height=1460,samples=18)
