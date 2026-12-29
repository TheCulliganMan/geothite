"""Linked lobby and treatment wings. Pass -- urban for the St. Paul plan."""
import json
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import ROOT, paint
from northstar_rooms import Room, service_palette


root=ROOT/"planning/minnesota"
urban="urban" in sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else False
town="StPaul" if urban else "Ely"
name="Mn"+town+"Pokecenter1F"
plans=json.loads((root/"revisions/1227-service-interiors/plans.json").read_text(encoding="utf8"))
plan=next(p for p in plans if p["id"]==name)
width=plan["width"]*2
service=json.loads((root/"landmarks/service-interiors/art.json").read_text(encoding="utf8"))
wood=json.loads((root/"revisions/rooms-v01/public-woodwork.json").read_text(encoding="utf8"))
lobby=service["rooms"][name]
palette=service_palette()
motifs=service["motifs"]

r=Room("St. Paul diagnostics" if urban else "Ely field care",width,8,None)
r.link(
    treatment="Cabinet Console",vitreous="Heart TerminalBay Gallery Return",
    healthdesk="Storage PulseDesk Cart",reception="Reception Trays Triage",
    stationery="bell",waiting="Frame Blue Towel Caned Berry Blanket Spruce Bolster",
    library="book", florist="sprouts", sewing="mitten",
    clinictrim="Fanlight",recovery="Examination Daylight Bedside",
    pharmacy="Lockers Supplies", firstaid="Stove Satchel",hearth="Coals",
    monitors="Telemetry Trace",
)
c=r.c
chalk=paint("Pearl ceramic","bde1d7")
stripe=paint("Lacquered green","9dc6bc")
wall=paint("Clear blue","2b7882")
for y in range(8):
    for x in range(width):
        u,v=r.pos(x,y)
        r.section(x,y,"ceramic")
        r.courses.box(u,v,-.149,16,16,.272,stripe)
        r.courses.box(u,v,-.084,15.446,15.446,.163,chalk)
        r.courses.box(u-5.476,v+6.989,.012,3.924,.783,.044,c.ivory[6])
    for s in (-1,1):
        # Cutaway edge and the existing lobby rail. The stair leaves
        # the last west section open.
        if y==7 and s<0:
            continue
        u=s*(width*8+1.149)
        r.base.box(u,v,13.62,2.262,16,27.24,wall)
        r.courses.box(u-s*1.032,v,1.083,1.121,16,2.146,c.plum[4])
        r.courses.box(u-s*1.332,v,25.941,1.121,16,1.366,c.ash[5])
        r.courses.box(u-s*1.662,v,26.543,.877,16,.338,c.gold[4])
# Stair and exit retained at their authored addresses.
u,v=r.pos(0,7)
for j in range(7):
    h=7.234-j*.951
    r.courses.box(u-6.8+j*2.244,v,h/2,2.259,15.883,h,c.iris[1+j%2])
    r.courses.box(u-5.872+j*2.244,v,h,.477,15.962,.237,c.ivory[4])
    r.courses.box(u-6.8+j*2.244,v+7.667,h+1.627,2.278,1.173,3.417,c.iron[3])
for x,key in [(3,"rugL"),(4,"rugR")]:
    r.weave(x,7,motifs[lobby["variations"][key]],palette)

for block in lobby["details"]:
    left,top=block["at"]
    for j,key in enumerate(block["tiles"].split()):
        x,y=2*left+j%2,2*top+j//2
        if x in (3,4) and y in (4,5):
            r.weave(x,y,motifs[key],palette)
        if y or x not in (6,7,8):
            continue
        u,v=r.pos(7,0)
        w,h=40.519/48,12.389/16
        for j,row in enumerate(motifs[key]["rows"]):
            for i in range(len(row)):
                dye=r.ink(motifs[key],palette,j,i)
                r.threads.box(u+w*(16*(x-7)+i-7.5),v-4.801,20.065+h*(7.5-j),w+.001,.084,h+.001,dye)
r.place("Cabinet",.5,.5)
r.place("Heart",3.5,0)
r.place("Gallery",7,0)
r.place("TerminalBay",9,0)
r.place("Storage",9,1)
r.place("Console",2,1)
r.place("Return",5,1)
r.place("sprouts" if urban else "mitten",5,1,9.886,scale=.885 if urban else .86)
r.place("Reception",2.5,2)
r.place("Trays",1,2,10.186)
r.place("Triage",2,2,10.186)
r.place("bell",4,2,10.186,dy=-.759,scale=.761)
r.glow("Storage",9,1.29,19.484,(.148,.717,1.),243,2.773)
r.glow("Heart",3.5,.534,20.16,(1,.143,.134),339,4.117)
for x,y,_,chair in wood["rooms"][name]["details"]:
    r.place("Frame",x,y)
    if y==5:
        r.place("Blue",x,y)
        if chair=="chairTowel":
            r.place("Towel",x,y)
    elif chair=="chairCaned":
        r.place("Caned",x,y)
    elif chair=="chairBlanket":
        r.place("Berry",x,y)
        r.place("Blanket",x,y)
    else:
        r.place("Spruce",x,y)
        if chair=="chairBolster":
            r.place("Bolster",x,y)
        else:
            r.place("book",x,y,7.563,dy=-1.593,yaw=-.106,scale=.717)


for y in (0,4):
    for x in range(plan["old_width"]*2,width,2):
        u,v=x+.5,y+.5
        item=plan["draw"][y*width+x].split("|")[0]
        if y==0:
            r.place("Fanlight",u,v)
        if item=="rangerStoveA":
            r.place("Stove",u,v)
            r.place("Coals",u,v,6.831,4.635,5.914,scale=.919)
            r.place("Satchel",u,v,5.272,-2.611,-8.812,-.027,.821)
            r.glow("Stove",u+.293,v+.147,13.378,(1,.31,.057),597,3.597)
        elif item in ("clinicMonitor","clinicConsole"):
            r.place("Cart" if y else "PulseDesk",u,v)
            r.glow("Vitals",u,v+.33,18.3,(.148,.717,1),284,3.738)
        elif item in ("medStorageA","medSupplyKitA"):
            r.place("Lockers" if item=="medStorageA" else "Supplies",u,v)
        elif item=="medEcgA":
            r.place("Telemetry",u+1,v)
            r.place("Trace",u+1,v)
            r.glow("Phosphor",u+.354,v+.61,21.973,(.107,.698,1.),426,4.614)
        elif item=="si_exam_0_0":
            for part in ("Examination","Daylight","Bedside"):
                r.place(part,u+1,v)
            r.glow("Daylight",u+.415,v+.102,22.111,(.816,.916,1.),1070,3.141)

r.save("urbancare" if urban else "care",(-17 if urban else 17,-width*16.8,width*14.839),
       (0,-3.021,9.416),lens=41 if urban else 39,width=2112 if urban else 1872,height=1080,samples=18)
