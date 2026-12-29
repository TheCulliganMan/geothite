"""The complete Mothlight dining room in the lodge's 26 x 30 layout."""
from math import pi
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_rooms import Room


r=Room("Mothlight dining hall",26,30,None)
r.link(supper="Linen Bentwood Lamp Raspberry Napkins",
       marquetry="Inlay Gallery Runner Crest Border Exit",vault="Vault",hearth="Coals",
       library="stack",cookbooks="Cookbook Recipes Sifter Gingham",
       casements="North NorthEast NorthWest",
       eaves="Star Brace Stair Sill Cap "+" ".join("isleView2x"+str(i) for i in range(7)))

for y in range(8,30):
    for x in range(26):
        r.section(x,y,"boards")
r.floorboards(0,8,25,29)
for x in (4.5,20.5):
    r.place("Gallery",x,7.5)
    r.place("Inlay",x,7.5)
r.place("Vault",12.5,7.5)
r.place("Coals",12.5,7.5,-1.746,dy=16.916,scale=2.191)
r.glow("Firelight",12.5,7.746,14.481,(1,.267,.043),5228,7.651)
for row,view in enumerate([0,5,None,3,1,None,4,6,None,3],4):
    y=2*row+.5
    for s in (-1,1):
        x=12.5-11.5*s
        turn=s*pi/2
        if view is None:
            r.place("Star",x,y,yaw=turn)
            r.glow("Star",x+.71*s,y,16.48,(1,.638,.186),1052,6.46)
        else:
            r.place("Brace",x,y,yaw=turn)
            r.place("isleView2x"+str(view),x,y,yaw=turn)
            for i,drape in enumerate(("NorthWest","NorthEast")):
                r.place("North",x,y,dy=(i*16-8)*s,yaw=turn)
                r.place(drape,x,y,dy=(i*16-8)*s,yaw=turn)
            r.glow("Side light",x+.538*s,y,16.878,(.68,.849,1.),2194,9.461)
    if row in (5,9,13):
        r.place("Crest",12.5,y)
        for i in (-1,1):
            r.place("Border",12.5+i*2,y,yaw=pi if i==1 else 0)
    else:
        r.place("Runner",12.5,y)
r.place("Stair",20,8)
r.place("Exit",12.5,28.5)
for x in (.5,24.5):
    r.place("Cap",x,27.558)
for col in range(13):
    if col!=6:
        r.place("Sill",col*2+.5,28,yaw=pi)

for j,y in enumerate((13.5,21.5)):
    for i,x in enumerate((3.5,9.5,15.5,21.5)):
        r.place("Linen",x,y)
        r.place("Lamp",x,y,14.781)
        r.glow("Table light",x,y,21.374,(1,.598,.21),1158,4.918)
        if not i and not j:
            r.place("Raspberry",x,y,14.781,-7.26,7.26)
        elif (i+j)%2:
            r.place("Napkins",x,y,14.781)
        for k,(u,v) in enumerate([(-8,24),(24,8),(8,-24),(-24,-8)]):
            r.place("Bentwood",x,y,dx=u,dy=v,yaw=-k*pi/2)
r.place("Recipes",2.5,25)
r.place("Cookbook",2.5,25,13.785,-7.716,.076,-.104)
r.place("stack",2.5,25,13.785,7.551,.115,.173)
r.place("Gingham",4.5,25)
r.place("Sifter",4.5,25,13.785,-6.089)
r.save("lodgehall",(26,-602,492),(2,-64,19.156),lens=46,width=1920,height=1372,samples=18)
