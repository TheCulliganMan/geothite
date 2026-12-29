"""Compare both lantern installations on their original room footprints."""
from math import cos, pi, sin, tau
from pathlib import Path
import json
import sys
import bpy
from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import ROOT
from northstar_housewares import Joinery
from northstar_rooms import Room

modern="pier" in sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else False
name="MnGrandMaraisLighthouseLantern" if modern else "MnR11SplitRockLighthouseLantern"
data=ROOT/"crates/crystal-voxel-view/src/mesh/northstar_room_relief/plans.json"
plan=next(p for p in json.loads(data.read_text()) if p["map"]==name)
w,h=plan["width"],plan["height"]
room=Room("Signal gallery",w,h,None)
room.link(shoreglass="CliffSash PierSash cliffView8x0 pierView8x0",
          breakwater="PierCoping PierPost PierLanding PierRail CliffCoping CliffPost CliffLanding CliffRail",
          fresnel="CliffPedestal CliffPrisms CliffCarriage Pinion PierPedestal PierPrisms PierCarriage",
          optics="Calibration ShoreModel Chart BreakwaterScope CliffScope",
          binnacle="Readout Clockwork Voltage Breaker",
          brasswork="Winder")
c=room.c
b=Joinery("Deck and gallery",c)
cap=c.iron if modern else c.ash
wall=c.sky if modern else c.wool
sig="Pier" if modern else "Cliff"
cx=6.5 if modern else 7.5
cy=4.5 if modern else 5.5
for y,line in enumerate(plan["rows"]):
    for x in range(w):
        code,role=line[3*x:3*x+2],line[3*x+2]
        if role=="." and code=="3e":
            continue
        room.section(x,y,"plate" if modern else "oak")
        u,v=room.pos(x,y)
        if modern:
            b.eased((u,v,-.064),(15.989,15.989,.249),.153,c.sky[4])
            for s in (-1,1):
                for t in (-1,1):
                    b.bore((u+s*6.61,v+t*6.61,0),(u+s*6.61,v+t*6.61,.113),.436,c.iron[3],7)
        if role=="W":
            if y==1 and code=="29":
                b.box(u,v+5.36,15,16,5.238,30,wall[4])
                room.place(sig+"Sash",x,y,dy=-4.73)
            elif y<2:
                recess=2.64 if y==1 and x in (2,3) else 0
                b.box(u,v+recess/2,15,15.992,15.163-recess,30,wall[5])
                for a in [1.2,8.1,26.68,29.37]:
                    b.box(u,v+recess/2,a,15.986,15.58-recess,1.176,cap[4])
                    b.box(u,v-7.824+recess,a+.131,15.996,.23,.321,c.gold[4])
                if not modern:
                    for j in range(4):
                        b.box(u,v-7.561+recess,8.88+j*4.26,15.985,.237,.219,c.ash[4])
                        b.box(u+(-3 if j%2 else 3),v-7.564+recess,11.022+j*4.26,.21,.241,4.117,c.ash[4])
            else:
                front=y+2>=h
                side=1 if x<w/2 else -1
                level=1.1 if front else 2.8
                angle=pi if front else side*pi/2
                b.box(u,v,level/2,15.992,15.653,level,wall[5])
                room.place(sig+"Coping",x,y,level,yaw=angle)
                i,j=(x,y-1) if front else (x+side,y)
                if plan["rows"][j][i*3+2]!="W":
                    room.place(sig+"Rail",x,y,level,yaw=angle)
                    if not front and y%4==2:
                        room.place(sig+"Post",x,y,level,dx=-side*1.14,yaw=angle)
                        room.glow("Lantern",x,y,level+10,(1,.643,.332),1031,3)
        if code=="09":
            # Studio markers for the live flat stair art.
            for j in range(4):
                b.box(u,v+(j-1.5)*4,.106,15.97,3.861,.116,c.iron[4])
                b.box(u,v+(j-1.5)*4-1.418,.188,15.973,.484,.164,c.gold[3])
        if role=="M" and ((modern and (x,y) in {(2,8),(3,8),(3,9),(10,9),(11,8)})
                          or (not modern and (x,y)==(13,8))):
            b.box(u,v,1.214,15.999,15.986,2.274,wall[4])
            b.box(u,v,2.463,15.999,15.992,.441,cap[4])

room.place(sig.lower()+"View8x0",7.5,1,dy=-4.73)
room.place(sig+"Landing",2.5,1,dy=-5.36)
room.place("Readout" if modern else "Clockwork",w-5,1,16.927,dy=-5.851)
p=Vector((*room.pos(cx,cy),.162))
angle=-.449
for part in ("Pedestal","Prisms","Carriage"):
    room.place(sig+part,cx,cy,.13,yaw=0 if part=="Pedestal" else angle)

r=45 if modern else 37
trim=c.ivory[5] if modern else c.gold[4]
for i in range(144):
    def ring(j,t):
        a=tau*j/144
        return p+Vector((t*cos(a),t*sin(a),0))
    b.panel([ring(i,r+3.68),ring(i+1,r+3.68),ring(i+1,r-3.68),ring(i,r-3.68)],c.teal[1])
    if i%3==0:
        a=tau*i/144
        major=i%18==0
        b.box(*(ring(i,r+(0 if major else 1.032))+Vector((0,0,.075))),
              4.88 if major else 2.21,1.221 if major else .546,.082,trim,a)
for radius in (r-3.06,r+3.06):
    b.hoop(p,radius,.45,trim,n=104,sides=6)
b.finish()

if modern:
    room.place("BreakwaterScope",10,8,.13,yaw=1.627)
    room.place("Voltage",3,10.5,.13)
    room.place("Breaker",10,10.5,.13)
else:
    for s in (-1,1):room.place("Pinion",cx,cy,.13,dx=s*11.137,dy=-11.137,yaw=-angle*6)
    for item,x,y in (("Calibration",12.5,2.5),("CliffScope",12,8),("ShoreModel",12.5,9),
                     ("Chart",2.5,10.5),("Winder",12.5,10.5)):
        room.place(item,x,y,.13)
    room.glow("Lamp",3.1,10.2,12.1,(1,.523,.235),1313,3.17)
room.glow("Reflected water",7.5,3.412,27,(.513,.811,1),10442,16.8)
room.save("shorelamp" if modern else "rocklight",(29,-294 if modern else -306,248 if modern else 266),
          (0,0,8.2),lens=47,width=1514,height=1148,samples=17)
