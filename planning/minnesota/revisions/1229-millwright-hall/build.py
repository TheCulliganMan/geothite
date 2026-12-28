"""Authentic linked wheelwright model and service stations on exact cells."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,sys
root=Path(__file__).resolve().parents[4]
folder=root/"planning/minnesota/revisions/rooms-v01"
sources=[json.loads((folder/f).read_text()) for f in ["northern-districts.json","brainerd-homes.json","woodwork.json","homes.json"]]
pal=sources[0]["palettes"]["northWorkshop"]
def render(t):
 a=Image.new("RGB",(16,16))
 for y,row in enumerate(t["rows"]):
  for x,c in enumerate(row):
   v=pal[int(t["inks"][(y//8)*2+x//8])];vals=v[int(c)*3:int(c)*3+3]
   a.putpixel((x,y),tuple((c<<3)|(c>>2) for c in vals))
 return a
def table(w):
 a=Image.new("L",(w,32),1);d=ImageDraw.Draw(a)
 d.rectangle((1,1,w-2,30),fill=2,outline=3);d.line((2,2,w-3,2),fill=0)
 d.rectangle((3,4,w-4,23),fill=1,outline=3)
 d.line((3,24,w-4,24),fill=0)
 return a,d
mill,d=table(64)
# Continuous water channel, visible wood wheel/axle and downstream gate.
d.rectangle((4,10,59,24),fill=2,outline=3)
d.rectangle((5,12,58,21),fill=1,outline=3)
for x in (7,17,28,41,52):
 d.line((x,19,x+4,19),fill=0)
# Three-quarter wheel with side thickness and metal central axle.
d.ellipse((6,2,25,21),fill=3,outline=2)
d.ellipse((3,1,22,20),fill=2,outline=3)
d.ellipse((6,4,19,17),fill=0,outline=3)
for x,y in [(12,2),(20,6),(21,13),(15,19),(5,16),(4,6)]:
 d.line((12,10,x,y),fill=2,width=2);d.point((x,y),fill=0)
d.ellipse((9,7,15,13),fill=3,outline=2)
d.line((12,10,27,10),fill=0,width=2);d.rectangle((25,8,28,13),fill=2,outline=3)
# Gate on the downstream side of the same actual channel.
for x in (36,51):
 d.rectangle((x,3,x+3,22),fill=2,outline=3)
d.rectangle((35,3,55,6),fill=1,outline=3)
d.line((45,2,45,13),fill=3,width=2)
d.ellipse((42,1,48,5),fill=0,outline=3)
d.rectangle((39,8,50,13),fill=2,outline=3)
d.line((40,10,49,10),fill=0)
d.line((40,17,46,17,46,19,50,16,46,14,46,16,40,16),fill=0)
d.rectangle((4,26,59,28),fill=2,outline=3)
gauge,d=table(32)
# Pressure gauge fixed to manifold, with pointer and readable needle.
d.ellipse((4,3,19,17),fill=3,outline=2)
d.ellipse((6,5,17,15),fill=0,outline=3)
d.line((11,10,15,7),fill=3,width=1);d.point((7,8),fill=2)
d.rectangle((10,17,13,20),fill=2,outline=3)
d.line((5,20,25,20),fill=3,width=2)
d.rectangle((22,8,27,19),fill=2,outline=3)
d.ellipse((20,5,28,9),fill=0,outline=3)
d.rectangle((5,26,27,28),fill=1,outline=3)
bench,d=table(32)
# Repair vice and unmistakable oil can with spout (grease the axle).
d.rectangle((4,6,14,18),fill=2,outline=3)
d.rectangle((3,8,8,13),fill=0,outline=3)
d.rectangle((10,8,15,13),fill=0,outline=3)
d.line((7,11,19,11),fill=3,width=1)
d.line((18,8,18,14),fill=0,width=2)
d.ellipse((19,14,27,22),fill=2,outline=3)
d.rectangle((22,12,24,16),fill=1,outline=3)
d.line((24,12,29,8),fill=3,width=2)
d.line((5,20,15,20),fill=3,width=2)
spares,d=table(32)
# Two gear/stamped bearing sizes with actual hollow centers and bolts.
for x,y,r in [(9,12,6),(23,11,5)]:
 d.ellipse((x-r,y-r,x+r,y+r),fill=2,outline=3)
 d.ellipse((x-r+2,y-r+2,x+r-2,y+r-2),fill=1,outline=0)
 d.ellipse((x-2,y-2,x+2,y+2),fill=3,outline=0)
 for dx,dy in [(-r,0),(r,0),(0,-r),(0,r)]:
  d.rectangle((x+dx-1,y+dy-1,x+dx+1,y+dy+1),fill=2,outline=3)
for x in (5,12,20,25):d.rectangle((x,21,x+3,24),fill=1,outline=3)
specs=[
("MillModel",mill,2,2,4,["northMillA","northMillB","districtMillSluiceA","districtMillSluiceB","northMillC","northMillD","districtMillSluiceC","districtMillSluiceD"],["1111","1111","1111","1111","4411","4411","4411","4411"]),
("MillGauge",gauge,8,2,2,["districtMillPressure0_0","districtMillPressure0_1","districtMillPressure1_0","districtMillPressure1_1"],["6666","6666","6611","6611"]),
("MillBench",bench,2,6,2,["districtBenchA","districtBenchB","districtBenchC","districtBenchD"],["1111","1111","1111","1111"]),
("MillSpares",spares,8,6,2,["districtMillSpare0_0","districtMillSpare0_1","districtMillSpare1_0","districtMillSpare1_1"],["6666","6666","6611","6611"])]
new={}
for name,a,ox,oy,w,old,inks in specs:
 for y in range(2):
  for x in range(w):
   c=a.crop((x*16,y*16,x*16+16,y*16+16))
   new[f"craft_{name}{x}_{y}"]={"inks":inks[y*w+x],"rows":["".join(str(c.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"palettes":{},"tiles":new,"rooms":{}},indent=2)+"\n")
if len(sys.argv)>1:
 before=Image.open(sys.argv[1]).convert("RGB");assert before.size==(192,160);after=before.copy()
 for name,a,ox,oy,w,old,inks in specs:
  for y in range(2):
   for x in range(w):
    pos=((ox+x)*16,(oy+y)*16)
    orig=next(a["tiles"][old[y*w+x]] for a in sources if old[y*w+x] in a["tiles"])
    assert before.crop((*pos,pos[0]+16,pos[1]+16)).tobytes()==render(orig).tobytes(),(name,x,y)
    after.paste(render(new[f"craft_{name}{x}_{y}"]),pos)
 out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
 sheet=Image.new("RGB",(1176,532),"#101c2e");d=ImageDraw.Draw(sheet)
 d.text((8,6),"ACTUAL NATIVE GUIDE BEFORE",fill="white");d.text((592,6),"EXACT CLASSIC SOURCE PROJECTION AFTER",fill="white")
 sheet.paste(before.resize((576,480),Image.Resampling.NEAREST),(8,30));sheet.paste(after.resize((576,480),Image.Resampling.NEAREST),(592,30));sheet.save(out/"millwright-before-source-after.png")
 print("Verified all 20 native millwright tiles.")
