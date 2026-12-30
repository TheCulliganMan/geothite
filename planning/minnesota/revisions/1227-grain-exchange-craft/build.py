"""Original Minneapolis grain exchange inspection and trade furniture."""
import json,sys
from pathlib import Path
from PIL import Image,ImageDraw
ROOT=Path(__file__).resolve().parents[4];DATA=ROOT/"planning/minnesota/revisions/rooms-v01"
tiles={};pals={}
for f in DATA.glob("*.json"):
 d=json.loads(f.read_text());tiles.update(d.get("tiles",{}));pals.update(d.get("palettes",{}))
plan=json.loads((DATA/"minneapolis.json").read_text())["MnMinneapolisGrainExchange"]
def base():
 a=Image.new("L",(32,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,30,24),fill=1);d.line((2,1,29,1),fill=0)
 d.line((2,23,29,23),fill=2);d.rectangle((1,25,30,29),fill=2,outline=3)
 d.line((3,26,28,26),fill=0);d.point((4,28),fill=0);d.point((27,28),fill=0)
 return a,d
def dial(d,cx,cy,r):
 d.ellipse((cx-r,cy-r,cx+r,cy+r),fill=0,outline=3)
 d.arc((cx-r+2,cy-r+2,cx+r-2,cy+r-2),185,350,fill=2)
 d.line((cx,cy,cx+3,cy-3),fill=3);d.point((cx,cy),fill=2)
def bag(d,x,y,w,h,opened=False):
 d.polygon([(x+2,y+4),(x+w-3,y+4),(x+w-1,y+h-3),(x+w-3,y+h),(x+2,y+h),(x,y+h-3)],fill=0,outline=3)
 d.line((x+3,y+3,x+w-4,y+3),fill=2,width=2)
 if opened:
  d.ellipse((x+1,y,x+w-2,y+5),fill=2,outline=3)
  for xx in range(x+3,x+w-3,2):d.point((xx,y+2),fill=0)
 else:d.line((x+4,y+1,x+w-5,y+1),fill=3)
 d.line((x+2,y+h-3,x+w-3,y+h-3),fill=2)
def scale(kind):
 a,d=base()
 if kind==0:
  # Auction official's calibrated spring-dial scale and broad tray.
  d.rectangle((12,10,20,20),fill=2,outline=3);dial(d,16,9,7)
  d.polygon([(5,18),(26,18),(24,21),(7,21)],fill=0,outline=3)
  d.line((7,22,24,22),fill=2)
 elif kind==1:
  # Traditional two-pan balance, beam and brass weights.
  d.line((16,4,16,22),fill=3,width=2);d.line((6,8,26,8),fill=3,width=2)
  for x in (7,25):
   d.line((x,8,x-4,16),fill=2);d.line((x,8,x+4,16),fill=2)
   d.arc((x-5,13,x+5,19),0,180,fill=3,width=2)
  d.rectangle((11,21,21,23),fill=2,outline=3)
  d.rectangle((3,14,5,16),fill=0,outline=2)
 else:
  # Modern platform sensor with readout above actual grain load.
  d.rectangle((5,13,26,21),fill=2,outline=3)
  d.rectangle((7,11,24,14),fill=0,outline=3)
  bag(d,10,5,10,7,True)
  d.line((23,4,23,11),fill=3,width=2)
  d.rectangle((21,3,28,7),fill=2,outline=3);d.line((22,4,27,4),fill=0)
 return a
def quality_sensor():
 a,d=base()
 d.rectangle((4,5,18,18),fill=2,outline=3)
 d.rectangle((6,6,16,10),fill=0,outline=3);d.line([(7,9),(9,7),(11,8),(14,7)],fill=2)
 d.ellipse((7,12,12,16),fill=1,outline=3);d.ellipse((13,12,16,15),fill=1,outline=3)
 d.rectangle((22,9,28,17),fill=0,outline=3);d.line((24,10,26,15),fill=2)
 d.line((17,16,20,20,25,20,25,17),fill=3)
 return a
def sampler(kind):
 a,d=base()
 if kind==0:
  # Hopper and labeled sacks waiting to be sampled.
  d.polygon([(4,4),(17,4),(15,13),(11,16),(11,21),(8,21),(8,16),(5,13)],fill=2,outline=3)
  d.line((6,5,15,5),fill=0);d.line((7,8,14,8),fill=1)
  bag(d,20,7,9,13,True)
 elif kind==1:
  # Three differently sorted grain samples in a measured tray.
  for x,y in [(4,5),(13,5),(22,5)]:
   d.rectangle((x,y,x+6,y+12),fill=2,outline=3)
   for xx in range(x+1,x+6,2):
    for yy in range(y+2,y+11,3):d.point((xx,yy),fill=0)
  d.line((5,21,28,21),fill=3)
 elif kind==2:
  # Open sample bag with hinged scoop and visible grain.
  bag(d,3,5,15,15,True)
  d.ellipse((21,5,28,12),fill=2,outline=3);d.ellipse((22,6,27,10),fill=0,outline=2)
  d.line((24,12,19,20),fill=3,width=2)
 elif kind==3:
  # Tote barrow and bulk sack; supports and wheel silhouettes.
  d.polygon([(5,8),(23,8),(20,17),(9,17)],fill=2,outline=3)
  bag(d,10,3,11,9,True)
  d.line((21,17,27,20),fill=3,width=2)
  d.ellipse((7,18,13,24),fill=3);d.point((10,21),fill=0)
 elif kind==4:
  # Moisture test small sampling compartments and probe handle.
  d.rectangle((4,4,18,19),fill=2,outline=3)
  for x,y in [(6,6),(12,6),(6,12),(12,12)]:
   d.rectangle((x,y,x+4,y+4),fill=0,outline=3);d.point((x+2,y+2),fill=2)
  d.line((21,19,27,5),fill=3,width=2);d.rectangle((25,3,29,6),fill=2,outline=3)
 else:
  # Two burlap bags with different tags and stable rolled seams.
  bag(d,3,5,12,15,False);bag(d,18,6,11,14,True)
  d.rectangle((8,10,12,13),fill=1,outline=2);d.rectangle((22,12,26,15),fill=1,outline=2)
 return a
def ledger(kind):
 a,d=base()
 d.polygon([(4,6),(12,4),(20,6),(20,18),(12,17),(4,18)],fill=0,outline=3)
 d.line((12,5,12,17),fill=2)
 for y in [8,11,14]:
  d.line((6,y,10,y),fill=2);d.line((14,y,18,y),fill=2)
 if kind==0:
  d.rectangle((23,5,28,10),fill=2,outline=3);d.line((25,10,25,17),fill=3);d.line((22,18,28,18),fill=3)
 else:
  d.rectangle((23,6,28,16),fill=2,outline=3);d.rectangle((24,8,27,10),fill=0,outline=3);d.point((26,13),fill=0)
 return a
groups=[
 (28,2,"officialScale",scale(0),4),(12,10,"beamScale",scale(1),4),(4,18,"sensorScale",scale(2),4),
 (30,6,"hopper",sampler(0),1),(32,6,"sampleTray",sampler(1),1),(4,10,"scoop",sampler(2),1),
 (6,10,"register",ledger(0),1),(26,10,"barrow",sampler(3),1),(8,18,"moistureProbe",sampler(4),1),
 (26,20,"sensor",quality_sensor(),4),(28,20,"bagTags",sampler(5),1),
 (20,6,"bidLedger",ledger(1),1),(22,6,"sampleNotes",ledger(0),1)]
art={};receipt=[]
for sx,sy,n,a,ink in groups:
 for q in range(4):
  x=sx+q%2;y=sy+q//2;token=plan["drawing"][y].split()[x];pal,old=token.split(":") if ":" in token else (plan["palette"],token)
  block=plan["blocks"][y//2][x//2];assert block==9
  name=f"grain_craft_{n}_{q}";c=a.crop((q%2*16,q//2*16,q%2*16+16,q//2*16+16))
  art[name]={"inks":str(ink)*4 if q<2 else str(ink)*2+"00","rows":["".join(str(c.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
  receipt.append({"at":[x,y],"source":old,"palette":pal,"block":block,"finish":name})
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
 proof=Image.new("RGB",(1176,416),"#101c2e");d=ImageDraw.Draw(proof);d.text((8,5),"Historical native grain exchange",fill="white");d.text((592,5),"Exact source projection",fill="white")
 proof.paste(old,(8,24));proof.paste(new,(592,24));proof.save(ROOT/"target-grain-exchange-comparison.png")
 q=Image.new("RGB",(832,800),"#101c2e");dr=ImageDraw.Draw(q)
 for i,(x,y,n,a,ink) in enumerate(groups):
  xx=i%7*116;yy=i//7*400
  dr.text((xx+5,yy+3),n,fill="white")
  q.paste(old.crop((x*16,y*16,x*16+32,y*16+32)).resize((112,112),Image.Resampling.NEAREST),(xx,yy+20))
  q.paste(new.crop((x*16,y*16,x*16+32,y*16+32)).resize((112,112),Image.Resampling.NEAREST),(xx,yy+154))
 q.save(ROOT/"target-grain-exchange-artifact-detail.png");print("52 exact old native 16px matches")
