"""Original harbor co-op equipment cells, authentic Superior cold packing."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,sys
root=Path(__file__).resolve().parents[4]
p=json.loads((root/"planning/minnesota/towns/world-city-north/room-art.json").read_text())
pal=p["palettes"]["WcnMaraisPalette"]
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
catch,d=table(64)
# Deep water return basin beside open cold tray, not fake species.
for x in (4,35):
 d.rectangle((x,4,x+24,22),fill=0,outline=3)
 d.rectangle((x+2,7,x+22,19),fill=2,outline=3)
 d.line((x+2,8,x+22,8),fill=0)
for x,y in [(8,10),(14,12),(20,10),(23,15),(10,16),(17,17)]:
 d.polygon([(x,y),(x+3,y-1),(x+5,y+2),(x+2,y+4),(x-1,y+2)],fill=0,outline=1)
for x,y in [(40,10),(48,14),(42,17),(53,9)]:d.line((x,y,x+4,y),fill=0)
# Return basin hose and drain path on right.
d.line((58,5,60,4,60,2,55,2),fill=3,width=2)
d.rectangle((5,26,58,28),fill=2,outline=3)
buoys,d=table(64)
# Two distinct red navigation buoys plus coiled rope/mesh net.
for x in (9,25):
 d.polygon([(x,4),(x+3,7),(x+3,10),(x+5,13),(x+5,19),(x+2,21),(x-3,21),(x-6,19),(x-6,13),(x-3,10),(x-3,7)],fill=2,outline=3)
 d.line((x-3,13,x+2,13),fill=0);d.line((x-3,17,x+3,17),fill=0)
 d.line((x,4,x,1),fill=3)
 d.line((x-2,22,x+2,23),fill=3)
d.ellipse((36,5,58,20),fill=0,outline=3)
for x in (39,44,49,54):d.line((x,8,x,17),fill=2)
for y in (10,14,17):d.line((38,y,56,y),fill=2)
d.line((45,19,41,23),fill=3,width=2)
d.rectangle((4,26,59,28),fill=2,outline=3)
cold,d=table(64)
# Closed insulated chest, open ice storage and a closed crate, each
# with a different recognizable silhouette rather than repeated bins.
for x,w in [(4,17),(23,18),(43,16)]:
 d.rectangle((x,7,x+w,25),fill=2,outline=3)
 d.polygon([(x,7),(x+3,4),(x+w-2,4),(x+w,7),(x+w,17),(x,17)],fill=0,outline=3)
 d.line((x+2,18,x+w-2,18),fill=1)
 d.rectangle((x+5,20,x+w-5,22),fill=0,outline=3)
d.rectangle((25,6,39,15),fill=2,outline=3)
for x,y in [(27,8),(32,8),(29,12),(36,12)]:
 d.polygon([(x,y),(x+2,y-1),(x+4,y+2),(x+1,y+3)],fill=0,outline=1)
crates,d=table(32)
# Two staggered slatted shipping crates, actual corner bands and freight tag.
d.rectangle((3,11,27,28),fill=2,outline=3)
for y in (14,19,24):d.line((4,y,26,y),fill=0)
d.rectangle((3,11,6,28),fill=3);d.rectangle((24,11,27,28),fill=3)
d.polygon([(5,3),(24,3),(28,7),(28,16),(7,16),(3,12),(3,7)],fill=1,outline=3)
d.line((5,6,24,6),fill=0);d.line((8,10,26,10),fill=2)
d.rectangle((15,11,21,15),fill=0,outline=3)
desk,d=table(32)
# Working beam scale and ledger at the original buying desk.
d.rectangle((4,7,16,20),fill=2,outline=3)
d.ellipse((5,4,15,14),fill=0,outline=3)
d.line((10,11,13,7),fill=3,width=1)
d.rectangle((18,4,27,20),fill=0,outline=3)
for y in (7,11,15):d.line((20,y,25,y),fill=2)
d.rectangle((6,25,26,28),fill=2,outline=3)
specs=[
("packingRail",catch,2,2,4,[["4444"]*4,["4411"]*4]),
("netRack",buoys,10,2,4,[["3333","3333","1111","1111"],["3311","3311","1111","1111"]]),
("coldBins",cold,2,6,4,[["4444"]*4,["4411"]*4]),
("shippingCrates",crates,12,6,2,[["1111"]*2,["1111"]*2]),
("buyingDesk",desk,2,8,2,[["1111"]*2,["1111"]*2])]
new={}
for name,a,ox,oy,w,inks in specs:
 for y in range(2):
  for x in range(w):
   c=a.crop((x*16,y*16,x*16+16,y*16+16))
   new[f"craft_Marais_{name}{x}_{y}"]={"inks":inks[y][x],"rows":["".join(str(c.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"palettes":{},"tiles":new,"rooms":{}},indent=2)+"\n")
if len(sys.argv)>1:
 before=Image.open(sys.argv[1]).convert("RGB");assert before.size==(256,192);after=before.copy()
 for name,a,ox,oy,w,inks in specs:
  for y in range(2):
   for x in range(w):
    pos=((ox+x)*16,(oy+y)*16)
    orig=p["tiles"][f"WcnMarais{name}{x}_{y}"]
    assert before.crop((*pos,pos[0]+16,pos[1]+16)).tobytes()==render(orig).tobytes(),(name,x,y)
    after.paste(render(new[f"craft_Marais_{name}{x}_{y}"]),pos)
 out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
 sheet=Image.new("RGB",(1050,430),"#101c2e");d=ImageDraw.Draw(sheet)
 d.text((8,6),"ACTUAL NATIVE GUIDE BEFORE",fill="white");d.text((532,6),"EXACT CLASSIC SOURCE PROJECTION AFTER",fill="white")
 sheet.paste(before.resize((512,384),Image.Resampling.NEAREST),(8,30));sheet.paste(after.resize((512,384),Image.Resampling.NEAREST),(532,30));sheet.save(out/"marais-before-source-after.png")
 print("Verified all 32 native harbor equipment tiles.")
