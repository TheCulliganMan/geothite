"""Linked model of the 10 by 8 Baptism River room, at in-game scale."""
import json
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import ROOT
from northstar_rooms import Room


r=Room("Ryan and Adena",10,8,"Pine")
r.link(
    parlor="Baptism Seat", library="stack",
    hearth="Hearth Coals Chandelier", galley="Bar Stool Kitchen", stoneware="kettle",
    casements="North NorthWest NorthEast", lakeviews="lakeView4x1",
)
for y in range(8):
    for x in range(10):
        edge="W" if x==0 else "E" if x==9 else ""
        if y==7:
            if x in (5,6):
                r.entrance.add((x,y))
            else:
                edge+="S"
        r.section(x,y,"boards",edge)
r.floorboards(0,0,9,7)

art=json.loads((ROOT/"planning/minnesota/revisions/ryans-cabin-timber-v01/cabin.json")
               .read_text(encoding="utf-8"))
palette=art["palettes"]["baptism"]
for j,row in enumerate([["runnerWestSW","runnerWestSE","runnerWestSE","runnerEastSE"],
                        ["sillNW","sillNE","sillNE","joistsNE"]]):
    for i,name in enumerate(row):
        r.weave(i,5+j,art["tiles"][name],palette,left=8 if i==0 else 0,right=8 if i==3 else 16)
for i,name in enumerate(["matWestSE","matEastSW"]):
    r.weave(5+i,7,art["tiles"][name],palette)
r.place("lakeView4x1",1.5,0)
for x in range(4):
    r.place("North",x,0)
    r.glow("Lake light",x,1.22,18.23,(.674,.865,1.),1969,7.345)
r.place("NorthWest",0,0)
r.place("NorthEast",3,0)
r.place("Seat",.5,1)
r.place("stack",.5,1,10.541,dx=-6,yaw=-.156)
r.place("Baptism",1.5,3)
r.place("Chandelier",4.5,0)
r.glow("Lamplight",4.5,.854,17.411,(1,.58,.206),912,5.126)
r.place("Hearth",6.5,0)
r.place("Coals",6.5,0)
r.glow("Firelight",6.5,.768,5.471,(1,.276,.039),668,4.671)
r.place("Kitchen",8.5,.5)
r.place("kettle",8.5,.5,13.493,-11.846,1.106,.312,.873)
r.place("Bar",8.5,2)
r.place("Stool",8,3,yaw=-.119)
r.place("Stool",9,3,yaw=.111)
r.save("rivercabin",(-19,-233,199),(3.661,-3.662,6.421),lens=45,width=1600,height=1100,samples=18)
