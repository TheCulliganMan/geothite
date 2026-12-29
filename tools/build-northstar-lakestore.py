"""Linked shop cutaway using Ely's three-panel pine mural and north window."""
import json
from math import pi
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import ROOT
from northstar_rooms import Room, service_palette


r=Room("Ely outfitter",20,8,"Lake")
r.link(
    shopmarks="Samples Compass Postcards Pennant",
    directory=["TRAIL KIT"], outfit="Coatrack Display",
    retailwall="Wainscot PictureLeft PictureMiddle PictureRight OilLamp Scallop3",
    shopfloor="Backroom Bin Dresser Commode",
    checkout="TillRail TillStand Register",
    provisions="storeHarvest storeBread storePreserves",
    drygoods="storeFlasks storeLetters storePack storeRolls storeLantern storeChest",
    library="ledger", stationery="bell", portage="cord linen firewood",
    sewing="mitten", outfitter="boots",
    casements="Prairie PrairieWest PrairieEast", landviews="woodView4x1",
)
for y in range(8):
    for x in range(20):
        edge="W" if x==0 else "E" if x==19 else ""
        if y==7 and x not in (2,3):
            edge+="S"
        r.section(x,y,"pine",edge)
r.floorboards(0,0,19,7)
for x,y,tag in [(0,2,"Samples"),(19,2,"Compass"),(0,6,"Postcards"),(19,6,"Pennant")]:
    sign=1 if x==0 else -1
    r.place(tag,x,y,dx=-8*sign,yaw=sign*pi/2)
root=ROOT/"planning/minnesota"
service=json.loads((root/"landmarks/service-interiors/art.json").read_text(encoding="utf-8"))
trim=json.loads((root/"revisions/rooms-v01/public-woodwork.json").read_text(encoding="utf-8"))
store=trim["rooms"]["MnElyMart"]
palette=service_palette()
motifs=service["motifs"]
for x,key in enumerate(["spruceLeft","spruceRight"],2):
    r.weave(x,7,motifs[key],palette)
for x in [0,1,2,3,4,9,10,11]:
    r.place("Wainscot",x,0)
    if x<3:
        r.place(["PictureLeft","PictureMiddle","PictureRight"][x],x,0)
        tile=motifs["quietPines"+str(x)]
        u,v=r.pos(x,0)
        a=u-8+(1.024 if x==0 else 0)
        w=1 if x==1 else .936
        for j,row in enumerate(tile["rows"]):
            for i in range(len(row)):
                ink=r.ink(tile,palette,j,i)
                r.threads.box(a+(i+.5)*w,v-2.695,27.445-(j+.5)*.892,w+.001,.081,.893,ink)
    elif x in (3,11):
        r.place("OilLamp",x,0)
        r.glow("Oil light",x,.675,20.1,(1.,.551,.226),388,3.219)
    else:
        r.place("Scallop3",x,0)
r.place("woodView4x1",6.5,0)
for x in range(5,9):
    r.place("Prairie",x,0)
r.place("PrairieWest",5,0)
r.place("PrairieEast",8,0)
r.glow("Over the pines",6.5,.73,18.629,(.672,.855,1),1684,11.172)

for y,base,goods,h in [(1,"TillRail","ledger",.908),(2,"TillStand","Register",1.),
                       (3,"TillRail",None,1.),(4,"TillRail","bell",.78)]:
    r.place(base,2,y,yaw=pi/2)
    if goods:
        r.place(goods,2,y,10.329,yaw=pi/2,scale=h)


def stock(x,y,key):
    node={"mittens":"mitten","pack":"storePack","beacon":"storeLantern",
          "fieldBottles":"storeFlasks"}.get(key,key)
    yaw=-pi/2 if x==11 and y>=4 else 0
    if y==1 and x in (4,9,10):
        base,h,scale="Backroom",7.99,.802 if node=="storeLantern" else .898
    elif (y==1 and x in range(5,9)) or (y==5 and x<11):
        base,h,scale="Bin",4.36,.748
    else:
        warm=node in ("storeBread","storePreserves","storeHarvest")
        base,h,scale="Commode" if warm else "Dresser",7.677,.921
    r.place(base,x,y,yaw=yaw)
    r.place(node,x,y,h,dy=-1.557 if base=="Backroom" else 0,yaw=yaw,scale=scale)
    if node=="storeLantern":
        r.glow("For sale",x-.22,y+.23,h+6.29,(1,.456,.143),107,2.632)


for block in service["rooms"]["MnElyMart"]["details"]:
    bx,by=block["at"]
    for i,name in enumerate(block["tiles"].split()):
        x,y=2*bx+i%2,2*by+i//2
        if (y==1 and x!=2) or (y==5 and x!=10) or (x==11 and y>=4):
            stock(x,y,name)
for x,y,_,name in store["stock"]:
    stock(x,y,name)

# This wing is opened at load time. Its blocked islands never continue
# across the two aisles in the installed service plan.
plans=json.loads((root/"revisions/1227-service-interiors/plans.json").read_text(encoding="utf-8"))
wing=next(plan for plan in plans if plan["id"]=="MnElyMart")
for x in range(12,20):
    r.place("Wainscot",x,0)
    if x not in range(14,18):
        r.place("OilLamp" if x%2 else "Scallop3",x,0)
        if x%2:
            r.glow("Sconce",x,.758,20.1,(1.,.551,.226),388,3.219)
    equipment=wing["draw"][20+x].split("|")[0]
    stock(x,1,equipment)
r.place("TRAIL KIT",15.5,0)
r.place("Coatrack",12.5,4.5)
r.place("storePack",12.5,4.5,8.839,-7.215,4.427,scale=.839)
r.place("boots",12.5,4.5,5.859,-6.243,-7.91,scale=.835)
r.place("Display",16.5,4.5)
r.place("storePack",16.5,4.5,9.607,-6.734,.084,-.163,.91)
r.place("storeLantern",16.5,4.5,9.607,6.734,.084,.163,.844)
r.glow("Sample",16.91,4.58,15.61,(1,.412,.191),144,2.868)
r.save("lakestore",(21,-354,307),(0,-4,8.351),lens=45,width=2136,height=1058,samples=18)
