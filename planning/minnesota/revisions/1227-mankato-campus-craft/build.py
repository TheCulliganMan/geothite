"""Native Mankato geology classroom: sediment strata, fossils and field lab."""
import json,sys
from pathlib import Path
from PIL import Image,ImageDraw
ROOT=Path(__file__).resolve().parents[4];DATA=ROOT/"planning/minnesota/revisions/rooms-v01"
tiles={};pals={}
for f in DATA.glob("*.json"):
 d=json.loads(f.read_text());tiles.update(d.get("tiles",{}));pals.update(d.get("palettes",{}))
for f in ["1227-interior-quality/art.json","1227-duluth-architecture/art.json"]:
 d=json.loads((ROOT/"planning/minnesota/revisions"/f).read_text());tiles.update(d.get("tiles",{}));pals.update(d.get("palettes",{}))
plan=next(r for r in json.loads((ROOT/"planning/minnesota/revisions/1227-interior-quality/plans.json").read_text()) if r["id"]=="MnMankatoCampusHall")
def case(w=32):
 a=Image.new("L",(w,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,w-2,28),fill=2);d.rectangle((2,2,w-3,24),fill=0,outline=1)
 d.line((3,25,w-4,25),fill=3);d.line((2,27,w-3,27),fill=1)
 return a,d
def geo():
 a,d=case()
 # Actual sediment section: irregular horizontal river-deposited beds,
 # small pebble conglomerate and lighter top layer.
 for j,(y,ink) in enumerate([(5,1),(10,2),(15,1),(19,2)]):
  d.polygon([(4,y),(10,y-1),(16,y+1),(24,y-1),(28,y),(28,y+4),(22,y+3),(14,y+4),(7,y+3),(4,y+4)],fill=ink,outline=3)
  for x in range(6,27,4):
   yy=y+1+(x+j)%2;d.point((x,yy),fill=0)
 d.line((4,23,27,23),fill=2)
 return a
def fossil():
 a,d=case()
 d.ellipse((4,4,19,19),fill=1,outline=3)
 # Coiled shell / articulated ribbed fossil in original shaded tray.
 for i in range(3):
  d.arc((6+i*2,6+i*2,17-i*2,17-i*2),10,340,fill=3,width=1)
 for x,y in [(7,8),(10,5),(14,6),(16,10),(15,15),(11,17),(7,14)]:d.point((x,y),fill=0)
 d.polygon([(21,5),(27,7),(29,12),(27,18),(21,19),(19,14)],fill=2,outline=3)
 d.line((22,8,26,14),fill=0);d.line((21,12,27,16),fill=0)
 d.rectangle((7,21,24,23),fill=1,outline=2);d.line((9,22,21,22),fill=3)
 return a
def chart():
 a,d=case()
 # A river valley cross-section in perspective, deposited terraces,
 # water channel at center and arrows to sample locations.
 d.rectangle((4,4,27,22),fill=0,outline=3)
 d.polygon([(5,9),(10,8),(13,13),(18,15),(21,10),(26,8),(26,21),(5,21)],fill=2,outline=3)
 d.line([(5,13),(10,12),(13,17),(18,18),(22,13),(26,12)],fill=0,width=1)
 d.line([(5,17),(10,16),(13,20),(19,20),(24,17),(26,17)],fill=1)
 d.line((13,14,18,14),fill=0,width=2)
 for x,y in [(8,8),(24,9),(16,14)]:d.line((x,y-2,x,y+2),fill=3);d.point((x-1,y-2),fill=3)
 return a
def shelves():
 a,d=case()
 d.rectangle((3,3,28,13),fill=3)
 for i,x in enumerate([4,8,12,16,20,24]):
  h=6+i%3;d.rectangle((x,13-h,x+2,12),fill=1 if i%2 else 2,outline=3)
  d.point((x+1,14-h),fill=0);d.line((x,11,x+2,11),fill=0)
 d.rectangle((3,15,15,23),fill=1,outline=3);d.rectangle((17,15,28,23),fill=1,outline=3)
 for x in [7,21]:d.rectangle((x,17,x+3,19),fill=0,outline=2);d.point((x+1,18),fill=3)
 return a
def seat():
 a=Image.new("L",(32,32),0);d=ImageDraw.Draw(a)
 d.rectangle((1,3,30,26),fill=3)
 for y in range(4,13,3):d.rectangle((2,y,29,y+2),fill=1,outline=2);d.line((3,y,28,y),fill=0)
 d.rectangle((2,14,29,22),fill=2,outline=3);d.line((3,15,28,15),fill=0)
 d.line((3,23,3,28),fill=3,width=2);d.line((28,23,28,28),fill=3,width=2)
 return a
def lab():
 a=Image.new("L",(64,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,62,25),fill=1);d.line((2,2,61,2),fill=0)
 # Open field-note ledger, sieve/soil trays, and loupe for classroom work.
 d.polygon([(4,5),(13,4),(19,5),(19,15),(13,14),(4,15)],fill=0,outline=3)
 d.line((12,5,12,14),fill=2)
 for y in [7,10,13]:d.line((6,y,10,y),fill=2);d.line((14,y,17,y),fill=2)
 for x in [24,36]:
  d.rectangle((x,4,x+9,15),fill=0,outline=3)
  for i in range(3):
   xx=x+2+i*2;yy=7+(i*x)%4;d.polygon([(xx,yy),(xx+2,yy+1),(xx+2,yy+3),(xx,yy+3)],fill=2,outline=3)
 d.ellipse((49,4,58,13),fill=2,outline=3);d.ellipse((51,6,56,11),fill=0,outline=3)
 d.line((56,11,61,16),fill=3,width=2)
 d.line((5,20,59,20),fill=2);d.line((5,22,59,22),fill=0)
 d.rectangle((2,26,61,29),fill=2,outline=3)
 for x in [6,24,40,56]:d.line((x,28,x,31),fill=3,width=2)
 return a
groups=[
 (4,6,"strata",geo(),["caserockA","caserockB","caserockC","caserockD"],"hallBrickyard",1),
 (10,6,"fossil",fossil(),["fossilTray","displayrock","fieldJournals","ledger"],"hallBrickyard",6),
 (16,2,"riverChart",chart(),["dlChartA","dlChartB","dlChartC","dlChartD"],"duluthPort",4),
 (18,2,"sampleFiles",shelves(),["deskVolumes","deskBoxes","deskVolumes","deskBoxes"],"capitolWalnut",1),
 (16,6,"bench",seat(),[f"qi_seat_{x}_{y}" for y in range(2) for x in range(2)],"qiSchool",2),
 (18,6,"classLab",lab(),[f"qi_class_{x}_{y}" for y in range(2) for x in range(4)],"qiSchool",2)]
art={};receipt=[]
for sx,sy,n,a,names,pal,ink in groups:
 w=a.width//16
 for q,old in enumerate(names):
  x=sx+q%w;y=sy+q//w;block=plan["blocks"][y//2*12+x//2]
  name=f"mankato_craft_{n}_{q}";c=a.crop((q%w*16,q//w*16,q%w*16+16,q//w*16+16))
  art[name]={"inks":str(ink)*4,"rows":["".join(str(c.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
  receipt.append({"at":[x,y],"source":old,"palette":pal,"block":block,"finish":name,"group":n})
Path(__file__).with_name("art.json").write_text(json.dumps({"tiles":art,"palettes":{},"rooms":{}},indent=2)+"\n")
Path(__file__).with_name("receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
def render(t,p):
 a=Image.new("RGB",(16,16))
 for y,row in enumerate(t["rows"]):
  for x,v in enumerate(row):
   c=p[int(t["inks"][(y//8)*2+x//8])][int(v)*3:int(v)*3+3];a.putpixel((x,y),tuple((i<<3)|(i>>2) for i in c))
 return a
if __name__=="__main__":
 old=Image.open(sys.argv[1]).convert("RGB");new=old.copy()
 for r in receipt:
  x,y=r["at"];assert old.crop((x*16,y*16,x*16+16,y*16+16)).tobytes()==render(tiles[r["source"]],pals[r["palette"]]).tobytes(),r
  new.paste(render(art[r["finish"]],pals[r["palette"]]),(x*16,y*16))
 proof=Image.new("RGB",(1560,412),"#101c2e");d=ImageDraw.Draw(proof);d.text((8,5),"Historical native geology campus",fill="white");d.text((784,5),"Exact source projection",fill="white")
 proof.paste(old.resize((768,384),Image.Resampling.NEAREST),(8,24));proof.paste(new.resize((768,384),Image.Resampling.NEAREST),(784,24));proof.save(ROOT/"target-mankato-campus-comparison.png");print("28 exact old native 16px matches")
