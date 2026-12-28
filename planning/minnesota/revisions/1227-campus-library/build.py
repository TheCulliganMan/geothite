"""Original reading desks, atlas table, and newly furnished archive annex."""
from pathlib import Path
from PIL import Image,ImageDraw
import json, sys
ROOT=Path(__file__).resolve().parents[4];DATA=ROOT/"planning/minnesota/revisions/rooms-v01"
tiles={};pals={}
for f in DATA.glob("*.json"):
 d=json.loads(f.read_text());tiles.update(d.get("tiles",{}));pals.update(d.get("palettes",{}))
d=json.loads((ROOT/"planning/minnesota/revisions/1227-interior-quality/art.json").read_text());tiles.update(d["tiles"]);pals.update(d["palettes"])
plan=next(x for x in json.loads((ROOT/"planning/minnesota/revisions/1227-interior-quality/plans.json").read_text()) if x["id"]=="MnStCloudCampusLibrary")
def table():
 a=Image.new("L",(32,32),1);d=ImageDraw.Draw(a)
 d.rectangle((0,0,31,28),fill=3)
 d.rectangle((1,1,30,24),fill=1,outline=2)
 d.line((2,2,29,2),fill=0);d.line((2,23,29,23),fill=2)
 for y in [7,14,20]:d.line((2,y,29,y),fill=2)
 d.rectangle((1,25,30,28),fill=2,outline=3)
 d.line((4,26,27,26),fill=0)
 d.line((3,29,3,31),fill=3,width=2);d.line((28,29,28,31),fill=3,width=2)
 return a,d
def book(d,x,y,w,h,mark=False):
 d.polygon([(x,y+1),(x+w//2,y),(x+w,y+1),(x+w,y+h),(x+w//2,y+h-1),(x,y+h)],fill=0,outline=3)
 d.line((x+w//2,y+1,x+w//2,y+h-1),fill=2)
 for yy in range(y+3,y+h-1,3):
  d.line((x+2,yy,x+w//2-2,yy),fill=2);d.line((x+w//2+2,yy,x+w-2,yy),fill=2)
 if mark:d.line((x+w//2+1,y+h-3,x+w//2+1,y+h+1),fill=3)
def lamp(d,x,y):
 d.polygon([(x+3,y),(x+6,y),(x+9,y+6),(x,y+6)],fill=0,outline=3)
 d.line((x+4,y+7,x+4,y+13),fill=3)
 d.line((x+1,y+13,x+7,y+13),fill=3,width=2);d.point((x+4,y+12),fill=0)
def atlas():
 a,d=table()
 d.rectangle((3,3,21,17),fill=0,outline=3)
 d.polygon([(5,6),(12,5),(16,8),(20,8),(18,12),(12,14),(9,12),(5,14)],fill=1,outline=2)
 d.line([(5,5),(9,8),(10,12),(15,10),(20,14)],fill=3,width=2)
 d.line((5,16,11,16),fill=2)
 book(d,22,4,6,14)
 d.line((4,20,18,20),fill=3);d.line((4,21,18,21),fill=0)
 d.ellipse((22,20,28,22),fill=2,outline=3)
 return a
def studyA():
 a,d=table()
 for x,y in [(3,6),(4,11),(3,15)]:
  d.rectangle((x,y,x+12,y+3),fill=0,outline=3);d.line((x+2,y+1,x+10,y+1),fill=2)
 lamp(d,21,4)
 d.line((20,21,26,17),fill=3);d.point((25,17),fill=0)
 return a
def studyB():
 a,d=table();book(d,3,4,20,13,True)
 d.ellipse((24,6,28,10),fill=2,outline=3);d.point((26,7),fill=0)
 d.line((25,11,22,19),fill=3);d.line((5,20,17,20),fill=3);d.line((5,21,17,21),fill=0)
 return a
def shelf():
 a=Image.new("L",(64,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,62,29),fill=2);d.line((2,1,61,1),fill=0)
 for lo,hi in [(3,30),(34,60)]:
  for top,bot in [(3,13),(16,25)]:
   d.rectangle((lo,top,hi,bot),fill=3)
   for i,x in enumerate(range(lo+1,hi-1,4)):
    h=6+(x+top+i)%4
    d.rectangle((x,bot-h,x+2,bot-1),fill=0 if i%3==0 else 1,outline=2)
    d.point((x+1,bot-h+1),fill=0)
    d.line((x,bot-2,x+2,bot-2),fill=0)
 d.line((31,2,31,26),fill=0);d.line((32,2,32,26),fill=2)
 d.rectangle((2,27,61,29),fill=1,outline=3)
 return a
def annexdesk():
 a,d=table();book(d,4,5,19,13)
 d.rectangle((25,5,28,10),fill=2,outline=3);d.point((26,6),fill=0)
 d.line((25,16,28,20),fill=3)
 return a
def catalogue():
 a=Image.new("L",(32,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,30,29),fill=2);d.line((2,1,29,1),fill=0)
 for y in (3,12,21):
  for l,r in ((3,14),(17,28)):
   d.rectangle((l,y,r,y+7),fill=1,outline=3)
   d.rectangle((l+2,y+2,r-2,y+3),fill=0,outline=2)
   d.line(((l+r)//2-1,y+5,(l+r)//2+1,y+5),fill=2)
 d.line((2,29,29,29),fill=0)
 return a
groups=[
(6,4,"atlas",atlas(),["leftBenchmap","rightBenchbook","leftApronquill","rightApronglass"],"cloudLibrary",1),
(2,6,"studyA",studyA(),["leftBenchstack","rightBenchlamp","leftApronbook","rightApronquill"],"cloudLibrary",1),
(10,6,"studyB",studyB(),["leftBenchbook","rightBenchquill","leftApronlamp","rightApronstack"],"cloudLibrary",1),
(14,2,"shelf",shelf(),[f"qi_books_long_{x}_{y}" for y in range(2) for x in range(4)],"qiStudy",1),
(18,2,"annexDesk",annexdesk(),[f"qi_desk_{x}_{y}" for y in range(2) for x in range(2)],"qiStudy",1),
(16,6,"catalogue",catalogue(),["deskVolumes","deskBoxes","deskVolumes","deskBoxes"],"capitolWalnut",1)]
art={};receipt=[]
for sx,sy,n,a,names,pal,ink in groups:
 w=a.width//16
 for q,old in enumerate(names):
  x=sx+q%w;y=sy+q//w;owner=plan["blocks"][y//2*11+x//2];assert owner==2
  name=f"campus_craft_{n}_{q}";crop=a.crop((q%w*16,q//w*16,q%w*16+16,q//w*16+16))
  # Match the established room construction colors; selected interior
  # object quadrants retain colored map, ink, and book accents.
  base_ink = 2 if n=="shelf" else (5 if q<2 else 2) if n=="annexDesk" else ink
  accents={
      "atlas":{(1,1):4,(2,1):2},
      "studyA":{(1,1):7,(3,0):5},
      "studyB":{(1,1):5,(2,1):4},
      "shelf":{(1,1):3,(3,1):4,(5,1):3,(6,2):5}
  }.get(n,{})
  inks="".join(str(accents.get((q%w*2+gx,q//w*2+gy),base_ink)) for gy in range(2) for gx in range(2))
  art[name]={"inks":inks,"rows":["".join(str(crop.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
  receipt.append({"at":[x,y],"source":old,"palette":pal,"block":owner,"finish":name,"group":n})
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
 proof=Image.new("RGB",(1432,348),"#101c2e");d=ImageDraw.Draw(proof);d.text((8,5),"Historical native Campus Library",fill="white");d.text((721,5),"Exact source projection",fill="white")
 proof.paste(old.resize((704,320),Image.Resampling.NEAREST),(8,24));proof.paste(new.resize((704,320),Image.Resampling.NEAREST),(721,24));proof.save(ROOT/"target-campus-library-comparison.png");print("28 exact old native 16px matches")
