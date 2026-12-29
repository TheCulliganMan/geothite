"""Linked assembly for adjusting the Duluth pottery workshop at game scale."""
import json
from math import pi
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import ROOT
from northstar_rooms import Room


r=Room("Duluth pottery",12,12,"Lake")
r.link(
    cabinetry="Mariner sideboard Counter BenchNW BenchNE BenchSW BenchSE",
    study="lantern", library="LowBooks", sewing="FloorLoom",
    stoneware="crock jar pitcher paint brushes bowl",
    casements="North NorthWest NorthEast",lakeviews="lakeView2x1",
    kiln="Kiln Throwing Finishing",
)
for y in range(2,10):
    for x in range(2,10):
        edge="W" if x==2 and 4<=y<=7 else ""
        if x==9 and 3<=y<=4:
            edge="E"
        r.section(x,y,"parquet",edge)
r.chevrons(2,2,9,9)
for y in range(3,6):
    r.section(1,y)
for y in range(5,10):
    r.section(10,y,edge="E")
for x in range(2,10):
    edge={2:"WS",9:"ES",6:"",7:""}.get(x,"S")
    r.section(x,10,edge=edge)

# The pottery house quilts are authored directly in the room's four inks.
art=json.loads((ROOT/"planning/minnesota/revisions/rooms-v01/homes.json").read_text(encoding="utf-8"))
home=art["rooms"]["MnDuluthPotteryHouse"]
palette=art["palettes"][home["palette"]]
for j in range(2):
    for i,tag in enumerate(["selvedge3x3L"+"AB"[j],"wovenbowl3"+"AC"[j],"wovenbowl3"+"BD"[j],
                             "selvedge3x3R"+"AB"[j]]):
        r.weave(3+i,4+j,art["tiles"][tag],palette)
    r.entrance.add((6+j,11))
    r.section(6+j,11)
    r.weave(6+j,11,art["tiles"]["cranberryExit"+"LR"[j]],palette)
r.place("Counter",2,2)
r.place("FloorLoom",2,2,10.022)
for x,y,item in [(3,2,"lantern"),(2,3,"LowBooks"),(3,3,"sideboard"),
                 (3,8,"lantern"),(2,9,"sideboard")]:
    r.place(item,x,y)
for x,y,item in [(1,3,"jar"),(1,4,"bowl"),(1,5,"paint"),(2,8,"crock"),(3,9,"bowl")]:
    if x==1:
        r.place("Mariner",x,y,yaw=pi/2)
        r.place(item,x,y,10.022,dx=1.219,yaw=pi/2)
    elif y==9:
        r.place("Counter",x,y)
        r.place(item,x,y,10.022)
    else:
        r.place("Mariner",x,y)
        r.place(item,x,y,10.022,dy=-1.219)
for i,wheel in enumerate(["Throwing","Finishing"]):
    x=4.5+i*2
    r.place("Kiln",x,2.5)
    r.place(wheel,x,2.5,dx=-8.565,dy=-8.283)
    r.place("pitcher",x,2.5,13.473,-8.711,4.734)
    r.glow(wheel,x+.425,3.555,6.216,(1,.31,.056),148,3.779)
r.place("lakeView2x1",8.5,2)
for i,curtain in enumerate(["NorthWest","NorthEast"]):
    r.place("North",8+i,2)
    r.place(curtain,8+i,2)
for i,item in enumerate(["jar","paint","brushes","bowl"]):
    x=7+i%2
    y=7+i//2
    r.place("Bench"+["NW","NE","SW","SE"][i],x,y)
    r.place(item,x,y,9.997,.867*(1-2*(i%2)),.863*(2*(i//2)-1))
for y in (2,8):
    r.glow("Lamplight",3,y+.475,16.756,(1,.54,.177),199,4.673)
r.glow("The lake",8.5,2.786,21.493,(.651,.817,1.),973,9.172)
r.save("atelier",(22,-226,229),(0,-12,7.45),lens=49,width=1600,height=1240,samples=20)
