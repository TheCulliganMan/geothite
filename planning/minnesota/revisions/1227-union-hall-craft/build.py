"""Original harbor crew meeting rooms and archive furniture, existing footprints."""
import json,sys
from pathlib import Path
from PIL import Image,ImageDraw
ROOT=Path(__file__).resolve().parents[4];DATA=ROOT/"planning/minnesota/revisions/rooms-v01"
tiles={};pals={}
for f in DATA.glob("*.json"):
 d=json.loads(f.read_text());tiles.update(d.get("tiles",{}));pals.update(d.get("palettes",{}))
d=json.loads((ROOT/"planning/minnesota/revisions/1227-interior-quality/art.json").read_text());tiles.update(d["tiles"]);pals.update(d["palettes"])
plans={r["id"]:r for r in json.loads((ROOT/"planning/minnesota/revisions/1227-interior-quality/plans.json").read_text())}
def table(w=64):
 a=Image.new("L",(w,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,w-2,24),fill=1,outline=2);d.line((2,2,w-3,2),fill=0)
 d.line((2,23,w-3,23),fill=0)
 d.rectangle((1,25,w-2,28),fill=2,outline=3);d.line((3,26,w-4,26),fill=1)
 for x in (3,w-4):d.line((x,29,x,31),fill=3,width=2)
 return a,d
def book(d,x,y,w,h,rows=3):
 d.polygon([(x,y+1),(x+w//2,y),(x+w,y+1),(x+w,y+h),(x+w//2,y+h-1),(x,y+h)],fill=0,outline=3)
 d.line((x+w//2,y+1,x+w//2,y+h-1),fill=2)
 for i in range(rows):
  yy=y+3+i*3
  if yy<y+h:d.line((x+2,yy,x+w//2-2,yy),fill=2);d.line((x+w//2+2,yy,x+w-2,yy),fill=2)
def shift_table():
 a,d=table()
 # Shared crew roster pinned down at the main meeting desk, flanked by
 # dispatch-board charts and open shift book. Clear space for members.
 d.rectangle((5,4,22,19),fill=0,outline=3)
 for y in [7,10,13,16]:d.line((7,y,20,y),fill=2)
 d.line((11,6,11,18),fill=3);d.line((17,6,17,18),fill=3)
 d.rectangle((26,7,37,16),fill=0,outline=3)
 d.line((28,10,35,10),fill=2);d.line((28,13,35,13),fill=2)
 book(d,41,4,17,15)
 d.line((25,21,38,21),fill=3);d.line((25,22,38,22),fill=0)
 return a
def log_table():
 a,d=table()
 book(d,5,4,23,16,4);book(d,34,4,23,16,4)
 d.ellipse((29,6,32,9),fill=2,outline=3);d.point((30,7),fill=0)
 d.line((29,18,34,12),fill=3);d.line((29,19,34,13),fill=0)
 return a
def desk():
 a,d=table(32);book(d,3,5,17,15,4)
 d.ellipse((24,6,29,10),fill=2,outline=3);d.point((26,7),fill=0)
 d.line((26,12,23,19),fill=3);d.line((22,20,28,20),fill=2)
 return a
def files(variant):
 a=Image.new("L",(32,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,30,29),fill=2);d.line((2,1,29,1),fill=0)
 d.rectangle((2,3,29,15),fill=3)
 if variant==0:
  for y in [4,8,12]:
   d.rectangle((4,y,25,y+2),fill=1,outline=3);d.line((5,y+1,19,y+1),fill=0);d.rectangle((21,y,25,y+2),fill=2);d.point((23,y+1),fill=0)
 else:
  for i,x in enumerate([4,9,14,19,24]):
   h=8+i%3;d.rectangle((x,14-h,x+3,13),fill=1 if i%2 else 2,outline=3);d.point((x+1,15-h),fill=0);d.line((x+1,11,x+2,11),fill=0)
 d.rectangle((2,17,14,26),fill=1,outline=3);d.rectangle((17,17,29,26),fill=1,outline=3)
 for x in [6,21]:d.rectangle((x,19,x+4,20),fill=0,outline=2);d.line((x+1,23,x+3,23),fill=2)
 d.line((2,28,29,28),fill=0)
 return a
def couch():
 a=Image.new("L",(32,32),0);d=ImageDraw.Draw(a)
 d.rectangle((1,3,30,26),fill=3)
 d.rectangle((3,4,28,13),fill=2,outline=3);d.line((4,5,27,5),fill=0)
 d.line((15,5,15,13),fill=3)
 d.rectangle((3,15,14,22),fill=1,outline=3);d.rectangle((17,15,28,22),fill=1,outline=3)
 d.line((4,16,13,16),fill=0);d.line((18,16,27,16),fill=0)
 d.rectangle((1,11,3,24),fill=2,outline=3);d.rectangle((28,11,30,24),fill=2,outline=3)
 d.line((3,27,3,29),fill=3,width=2);d.line((28,27,28,29),fill=3,width=2)
 return a
def logcabinet():
 a=files(1);d=ImageDraw.Draw(a)
 d.rectangle((3,16,29,26),fill=3)
 for y in (17,20,23):
  d.rectangle((4,y,27,y+2),fill=0,outline=2);d.line((6,y+1,25,y+1),fill=1)
 return a
groups={
 "MnDuluthUnionHall1F":[(16,2,"shiftDesk",desk(),"qiCivic",2),(20,2,"dispatchCabinet",files(0),"capitalOak",1),
 (22,2,"registerCabinet",files(1),"capitalOak",1),(18,6,"meeting",shift_table(),"qiCivic",2),(22,6,"waiting",couch(),"qiCivic",3)],
 "MnDuluthUnionHall2F":[(2,12,"crewFiles",files(0),"capitalOak",1),(4,12,"crewVolumes",logcabinet(),"capitalOak",1),
 (10,12,"logShelf",logcabinet(),"capitolWalnut",1),(6,14,"logTable",log_table(),"qiStudy",2)]}
art={};receipt={}
for mapid,gs in groups.items():
 plan=plans[mapid];stride=plan["width"]*2;notes=[]
 for sx,sy,n,a,pal,ink in gs:
  w=a.width//16
  for q in range(w*2):
   x=sx+q%w;y=sy+q//w;source,palette=plan["draw"][y*stride+x].split("|");assert palette==pal
   block=plan["blocks"][y//2*plan["width"]+x//2];assert block==10
   name=f"union_craft_{n}_{q}";c=a.crop((q%w*16,q//w*16,q%w*16+16,q//w*16+16))
   # Preserve dark walnut edges, but retain muted green/blue bound
   # records in interior shelf quadrants rather than one brown palette.
   acc={(1,1):4,(2,1):6} if n in ("registerCabinet","crewVolumes","logShelf") and pal=="capitalOak" else {}
   inks="".join(str(acc.get((q%w*2+gx,q//w*2+gy),ink)) for gy in range(2) for gx in range(2))
   art[name]={"inks":inks,"rows":["".join(str(c.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
   notes.append({"at":[x,y],"source":source,"palette":pal,"block":block,"finish":name,"group":n})
 receipt[mapid]=notes
Path(__file__).with_name("art.json").write_text(json.dumps({"tiles":art,"palettes":{},"rooms":{}},indent=2)+"\n")
Path(__file__).with_name("receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
def render(t,p):
 a=Image.new("RGB",(16,16))
 for y,row in enumerate(t["rows"]):
  for x,v in enumerate(row):
   c=p[int(t["inks"][(y//8)*2+x//8])][int(v)*3:int(v)*3+3];a.putpixel((x,y),tuple((i<<3)|(i>>2) for i in c))
 return a
if __name__=="__main__":
 base=Path(sys.argv[1]);proof=Image.new("RGB",(1680,1080),"#101c2e");d=ImageDraw.Draw(proof)
 for j,(mapid,notes) in enumerate(receipt.items()):
  old=Image.open(next(base.glob(f"room-{mapid.lower()}-day-*.png"))).convert("RGB");new=old.copy()
  for r in notes:
   x,y=r["at"];assert old.crop((x*16,y*16,x*16+16,y*16+16)).tobytes()==render(tiles[r["source"]],pals[r["palette"]]).tobytes(),r
   new.paste(render(art[r["finish"]],pals[r["palette"]]),(x*16,y*16))
  y=0 if j==0 else 410
  d.text((8,y+5),mapid+" historical native",fill="white");d.text((844,y+5),"Exact source projection",fill="white")
  proof.paste(old.resize((old.width*2,old.height*2),Image.Resampling.NEAREST),(8,y+24));proof.paste(new.resize((new.width*2,new.height*2),Image.Resampling.NEAREST),(844,y+24))
 proof.save(ROOT/"target-union-hall-comparison.png");print({k:len(v) for k,v in receipt.items()})
