"""Six authentic, non-repeated tackle-shop fixtures on original solid cells."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,sys
root=Path(__file__).resolve().parents[4]
folder=root/"planning/minnesota/revisions/rooms-v01"
sources=[json.loads((folder/f).read_text()) for f in ["northern-districts.json","brainerd-homes.json","woodwork.json","homes.json"]]
pal=sources[0]["palettes"]["northTackle"]
def rgb(v):return tuple((c<<3)|(c>>2) for c in v)
def render(t):
    a=Image.new("RGB",(16,16))
    for y,row in enumerate(t["rows"]):
        for x,c in enumerate(row):
            v=pal[int(t["inks"][(y//8)*2+x//8])];a.putpixel((x,y),rgb(v[int(c)*3:int(c)*3+3]))
    return a
def stand():
    a=Image.new("L",(32,32),1);d=ImageDraw.Draw(a)
    d.polygon([(1,7),(6,2),(29,2),(31,6),(31,26),(27,30),(2,30)],fill=2,outline=3)
    d.polygon([(2,7),(6,3),(29,3),(29,20),(2,20)],fill=0,outline=3)
    d.rectangle((3,22,28,27),fill=2,outline=3)
    d.line((4,23,27,23),fill=1)
    for x in (5,25):d.rectangle((x,28,x+2,30),fill=3)
    return a,d
tank,d=stand()
# Transparent aquarium front, lid plane, gravel and two dark native
# fish-shaped silhouettes, rather than a flat fish advertisement.
d.polygon([(4,6),(9,3),(28,3),(29,7),(26,9),(4,9)],fill=1,outline=3)
d.rectangle((4,9,28,21),fill=2,outline=3)
d.rectangle((6,10,26,19),fill=1)
d.line((7,10,24,10),fill=0)
d.line((6,18,10,19,14,18,20,19,25,18),fill=3)
for x,y in [(11,14),(20,16)]:
    d.polygon([(x-3,y),(x,y-2),(x+3,y),(x,y+2),(x-3,y),(x-5,y-2),(x-5,y+2)],fill=3)
    d.point((x+2,y),fill=0)
for x,y in [(8,11),(18,12),(23,11)]:d.point((x,y),fill=0)
d.line((7,19,7,16),fill=3);d.line((24,19,24,16),fill=3)
rack,d=stand()
# Real standing rod rack, tip guides, raised lower sockets, threaded reels.
d.rectangle((3,4,29,21),fill=1,outline=3)
d.rectangle((5,18,27,21),fill=2,outline=3)
for x in (7,13,19,25):
    d.line((x,19,x+1,3),fill=3)
    d.point((x+1,4),fill=0);d.point((x+1,8),fill=2)
    d.ellipse((x-1,13,x+2,16),fill=0,outline=3)
    d.line((x,16,x,20),fill=3);d.point((x,20),fill=0)
d.line((5,6,27,6),fill=2)
nets,d=stand()
# Landing net and bait canisters hanging over a real cabinet.
d.rectangle((3,5,29,21),fill=1,outline=3)
d.ellipse((5,6,17,15),fill=0,outline=3)
for x in (8,11,14):d.line((x,8,x,13),fill=2)
for y in (9,12):d.line((7,y,15,y),fill=2)
d.line((9,14,5,20),fill=3,width=2)
for x in (19,24):
    d.ellipse((x,7,x+4,11),fill=0,outline=3)
    d.rectangle((x,9,x+4,15),fill=2,outline=3)
    d.ellipse((x,12,x+4,16),fill=2,outline=3)
d.rectangle((16,17,27,19),fill=3,outline=2)
oars,d=stand()
# Two hand-shaped paddles lie at a slant across the top, as the room
# already depicts; their length fits 2×2 source cells.
for x,y in [(6,8),(14,10)]:
    d.line((x,y,x+14,y+10),fill=3,width=2)
    d.polygon([(x-1,y),(x,y-3),(x+4,y-4),(x+8,y),(x+7,y+3),(x+4,y+3)],fill=2,outline=3)
    d.line((x+1,y-2,x+5,y),fill=0)
    d.line((x+11,y+7,x+14,y+10),fill=1,width=2)
d.line((4,20,28,20),fill=3)
lures,d=stand()
# Different foreground rack: a shallow compartment tray with bright
# spoons, bobbers and hook cards seen from above, not identical rods.
d.rectangle((4,5,28,21),fill=2,outline=3)
for y in (6,11,16):
 for x in (5,13,21):
    d.rectangle((x,y,x+6,y+4),fill=0,outline=3)
for x,y in [(8,8),(16,8),(24,8)]:
    d.ellipse((x-2,y-1,x+1,y+1),fill=2,outline=3);d.point((x+2,y+1),fill=3)
for x,y in [(8,13),(16,13),(24,13)]:
    d.line((x-1,y-1,x+1,y-1,x+1,y+1,x-1,y+1),fill=2)
for x,y in [(8,18),(16,18),(24,18)]:
    d.line((x-1,y-1,x+1,y,x,y+1,x-1,y),fill=3);d.point((x,y),fill=1)
counter,d=stand()
# Spinning reels, tackle packets and a compact canister on the shop desk.
for x,y in [(7,7),(17,8)]:
    d.ellipse((x-2,y-2,x+7,y+6),fill=2,outline=3)
    d.ellipse((x,y,x+5,y+4),fill=0,outline=3)
    d.line((x+3,y+4,x+6,y+7),fill=3);d.point((x+7,y+7),fill=1)
d.rectangle((5,15,13,19),fill=1,outline=3);d.line((7,16,12,16),fill=3)
d.rectangle((17,15,26,19),fill=2,outline=3);d.point((21,16),fill=0)
specs=[
 ("TackleTank",tank,2,2,["lakeTankA","lakeTankB","lakeTankC","lakeTankD"],["1144","1144","4411","4411"]),
 ("TackleRodRack",rack,4,2,["districtTackleRackA","districtTackleRackB","districtTackleRackC","districtTackleRackD"],["1111","1111","1111","1111"]),
 ("TackleNets",nets,6,2,["nets","displaybait","lakeShelfB","lakeShelfB"],["1111","1177","1111","7111"]),
 ("TackleOars",oars,8,2,["lakeOarsA","lakeOarsB","lakeOarsC","lakeOarsD"],["1115","1511","1111","1111"]),
 ("TackleLures",lures,2,6,["districtTackleRackA","districtTackleRackB","districtTackleRackC","districtTackleRackD"],["1155","1155","3311","5511"]),
 ("TackleCounter",counter,8,6,["leftBenchtrout","rightBenchreel","leftApronjar","rightApronbait"],["1111","1111","1111","1111"]),
]
new={}
for name,a,x,y,old,inks in specs:
    for i,suffix in enumerate("ABCD"):
        u=i%2*16;v=i//2*16;crop=a.crop((u,v,u+16,v+16))
        new["craft_"+name+suffix]={"inks":inks[i],"rows":["".join(str(crop.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"palettes":{},"tiles":new,"rooms":{}},indent=2)+"\n")
if len(sys.argv)>1:
    before=Image.open(sys.argv[1]).convert("RGB");assert before.size==(192,160);after=before.copy()
    for name,a,x0,y0,old,inks in specs:
        for i,suffix in enumerate("ABCD"):
            x=(x0+i%2)*16;y=(y0+i//2)*16
            original=next(all_["tiles"][old[i]] for all_ in sources if old[i] in all_["tiles"])
            assert before.crop((x,y,x+16,y+16)).tobytes()==render(original).tobytes(),(name,old[i])
            after.paste(render(new["craft_"+name+suffix]),(x,y))
    out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True);before.save(out/"tackle-native-before.png");after.save(out/"tackle-source-after.png")
    sheet=Image.new("RGB",(1176,532),"#101c2e");d=ImageDraw.Draw(sheet)
    d.text((8,10),"ACTUAL NATIVE GUIDE BEFORE",fill="white");d.text((592,10),"EXACT CLASSIC SOURCE PROJECTION AFTER",fill="white")
    sheet.paste(before.resize((576,480),Image.Resampling.NEAREST),(8,36));sheet.paste(after.resize((576,480),Image.Resampling.NEAREST),(592,36));sheet.save(out/"tackle-before-source-after.png")
    print("Verified all 24 exact original native tiles.")
