"""Native river cabin: authentic kept equipment, not a fishing shop."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,sys
root=Path(__file__).resolve().parents[4]
folder=root/"planning/minnesota/revisions/rooms-v01"
sources=[json.loads((folder/f).read_text()) for f in ["northern-districts.json","brainerd-homes.json","woodwork.json","homes.json"]]
pal=sources[0]["palettes"]["northCabin"]
def rgb(v):return tuple((c<<3)|(c>>2) for c in v)
def render(t):
    a=Image.new("RGB",(16,16))
    for y,row in enumerate(t["rows"]):
        for x,c in enumerate(row):
            v=pal[int(t["inks"][(y//8)*2+x//8])];a.putpixel((x,y),rgb(v[int(c)*3:int(c)*3+3]))
    return a
def surface():
    a=Image.new("L",(32,32),1);d=ImageDraw.Draw(a)
    for y in (0,8,16,24):
        d.line((0,y,31,y),fill=2);d.line((0,y+1,31,y+1),fill=0)
        d.line(((y*3)%27,y+2,(y*3)%27,y+7),fill=2)
    return a,d
tank,d=surface()
# Empty holding aquarium (dialogue says released fish). Show glass rim,
# visible water/back wall and gravel, no silhouette of an animal.
d.rectangle((2,16,29,28),fill=2,outline=3)
d.rectangle((5,20,14,26),fill=1,outline=3)
d.rectangle((17,20,26,26),fill=1,outline=3)
d.line((12,23,13,23),fill=0);d.line((18,23,19,23),fill=0)
d.polygon([(1,8),(6,2),(28,2),(30,5),(30,19),(1,19)],fill=1,outline=3)
d.polygon([(3,8),(7,4),(27,4),(28,7),(25,9),(3,9)],fill=0,outline=3)
d.rectangle((3,9,28,17),fill=1,outline=3)
d.line((4,10,27,10),fill=0)
d.line((4,15,7,16,12,15,18,16,23,15,27,16),fill=2)
d.line((6,11,6,14),fill=0);d.line((25,11,25,13),fill=0)
bench,d=surface()
# Homely window seat, layered plaid blanket, bent wooden arms.
d.rectangle((2,5,29,26),fill=2,outline=3)
d.rectangle((3,2,28,12),fill=2,outline=3)
d.line((4,3,27,3),fill=0)
d.rectangle((4,12,27,21),fill=1,outline=3)
d.rectangle((16,12,23,23),fill=2,outline=3)
for x in (17,20,22):d.line((x,13,x,23),fill=0)
for y in (15,19,23):d.line((16,y,23,y),fill=1)
d.rectangle((2,8,5,24),fill=2,outline=3);d.rectangle((26,8,29,24),fill=2,outline=3)
d.line((3,9,4,9),fill=0);d.line((27,9,28,9),fill=0)
for x in (5,25):d.rectangle((x,26,x+2,30),fill=3)
shelf,d=surface()
# Low chest with lamp, small tackle tin, spooled line and actual drawers.
d.rectangle((2,9,29,29),fill=2,outline=3)
d.polygon([(2,9),(6,5),(28,5),(30,9),(27,12),(2,12)],fill=1,outline=3)
for y in (14,22):
    d.rectangle((5,y,26,y+5),fill=1,outline=3)
    d.line((14,y+2,17,y+2),fill=0)
d.ellipse((6,3,12,7),fill=3);d.line((9,4,9,0),fill=3)
d.polygon([(5,1),(13,1),(15,5),(3,5)],fill=0,outline=3)
d.rectangle((18,5,26,9),fill=2,outline=3);d.point((22,6),fill=0)
oars,d=surface()
# Low river gear rack and long crossed paddles, blades have wood facets.
d.rectangle((2,8,29,25),fill=2,outline=3)
d.rectangle((5,10,26,22),fill=1,outline=3)
for x,y in ((5,6),(12,10)):
    d.line((x,y,x+14,y+10),fill=3,width=2)
    d.polygon([(x-1,y),(x,y-4),(x+4,y-5),(x+8,y),(x+6,y+3),(x+3,y+2)],fill=2,outline=3)
    d.line((x+1,y-3,x+5,y),fill=0)
    d.line((x+10,y+7,x+14,y+10),fill=0,width=1)
d.rectangle((6,24,26,27),fill=2,outline=3)
for x in (5,25):d.rectangle((x,27,x+2,30),fill=3)
specs=[
("RiverTank",tank,2,2,["lakeTankA","lakeTankB","lakeTankC","lakeTankD"],["4444","4444","1111","1111"]),
("RiverBench",bench,6,2,["lakeCoverA","lakeCoverB","lakeCoverC","lakeCoverD"],["1111","1111","1111","3111"]),
("RiverChest",shelf,6,4,["walnutDrawers","displaylamp","lakeShelfB","lakeShelfB"],["1111","1111","1111","1111"]),
("RiverOars",oars,2,6,["lakeOarsA","lakeOarsB","lakeOarsC","lakeOarsD"],["1111"]*4)]
new={}
for name,a,x,y,old,inks in specs:
    for i,suffix in enumerate("ABCD"):
        u=i%2*16;v=i//2*16;crop=a.crop((u,v,u+16,v+16))
        new["craft_"+name+suffix]={"inks":inks[i],"rows":["".join(str(crop.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"palettes":{},"tiles":new,"rooms":{}},indent=2)+"\n")
if len(sys.argv)>1:
    before=Image.open(sys.argv[1]).convert("RGB");assert before.size==(160,160);after=before.copy()
    for name,a,x0,y0,old,inks in specs:
        for i,suffix in enumerate("ABCD"):
            x=(x0+i%2)*16;y=(y0+i//2)*16
            original=next(all_["tiles"][old[i]] for all_ in sources if old[i] in all_["tiles"])
            assert before.crop((x,y,x+16,y+16)).tobytes()==render(original).tobytes(),(name,old[i])
            after.paste(render(new["craft_"+name+suffix]),(x,y))
    out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
    sheet=Image.new("RGB",(990,535),"#101c2e");d=ImageDraw.Draw(sheet)
    d.text((8,10),"ACTUAL NATIVE GUIDE BEFORE",fill="white");d.text((502,10),"EXACT CLASSIC SOURCE PROJECTION AFTER",fill="white")
    sheet.paste(before.resize((480,480),Image.Resampling.NEAREST),(8,36));sheet.paste(after.resize((480,480),Image.Resampling.NEAREST),(502,36));sheet.save(out/"river-cabin-before-source-after.png")
    print("Verified all 16 exact original native tiles.")

