"""Actual hand-finished foundry artifact exhibits on the native existing cases."""
from pathlib import Path
from PIL import Image, ImageDraw
import json
ROOT=Path(__file__).resolve().parents[4];DATA=ROOT/"planning/minnesota/revisions/rooms-v01"
plan=json.loads((DATA/"minneapolis.json").read_text())["MnMinneapolisFoundryMuseum"]
tiles={};pals={}
for f in ("homes.json","urban.json","woodwork.json","public-woodwork.json","landmark-gallery.json","mill-rooms.json"):
 d=json.loads((DATA/f).read_text());tiles.update(d["tiles"]);pals.update(d["palettes"])
def case():
 a=Image.new("L",(32,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,30,28),fill=2);d.rectangle((2,2,29,24),fill=0,outline=1)
 d.line((3,25,28,25),fill=3);d.line((2,27,29,27),fill=1)
 for x in (3,28):d.point((x,3),fill=3);d.point((x,23),fill=3)
 return a,d
def plinth():
 a=Image.new("L",(32,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,30,23),fill=1)
 for xx in (2,29):
  d.line((xx,3,xx,22),fill=2);d.point((xx,4),fill=0)
 d.line((3,22,28,22),fill=2)
 d.line((2,1,29,1),fill=0);d.line((2,23,29,23),fill=0)
 d.rectangle((2,24,29,29),fill=2,outline=3)
 d.rectangle((11,25,20,27),fill=1,outline=3)
 for x in (3,28):d.point((x,25),fill=0)
 return a,d
def wheel(d,cx,cy,r):
 d.ellipse((cx-r,cy-r,cx+r,cy+r),fill=2,outline=3,width=1)
 d.ellipse((cx-r+2,cy-r+2,cx+r-2,cy+r-2),fill=0,outline=3)
 for dx,dy in [(-r,0),(r,0),(0,-r),(0,r),(-r+2,-r+2),(r-2,r-2),(r-2,-r+2),(-r+2,r-2)]:
  d.line((cx,cy,cx+dx,cy+dy),fill=3)
 d.ellipse((cx-2,cy-2,cx+2,cy+2),fill=2,outline=3);d.point((cx,cy),fill=0)
def gear():
 a,d=case()
 for x,y,r in [(10,11,6),(21,16,7)]:
  wheel(d,x,y,r)
  for dx,dy in [(0,-r),(r,0),(0,r),(-r,0)]:d.rectangle((x+dx-1,y+dy-1,x+dx+1,y+dy+1),fill=3)
 d.line((6,23,24,23),fill=2)
 return a
def rail():
 a,d=case();d.line((4,22,27,22),fill=3)
 d.rectangle((5,11,23,18),fill=2,outline=3)
 d.rectangle((7,7,13,14),fill=2,outline=3);d.rectangle((9,9,11,11),fill=0)
 d.rectangle((19,7,21,12),fill=3);d.line((18,7,22,7),fill=3)
 d.rectangle((15,12,24,14),fill=1,outline=3)
 d.polygon([(24,16),(28,19),(23,19)],fill=2,outline=3)
 for x in (8,15,22):d.ellipse((x-2,17,x+2,21),fill=3);d.point((x,19),fill=0)
 d.line((8,19,22,19),fill=1)
 return a
def boat():
 a,d=case()
 d.polygon([(4,16),(27,16),(24,21),(8,21)],fill=2,outline=3)
 d.line((7,18,24,18),fill=0)
 d.rectangle((9,10,22,15),fill=1,outline=3)
 for x in [11,15,19]:d.rectangle((x,11,x+2,13),fill=2,outline=3)
 d.line((13,6,13,10),fill=3,width=2);d.line((20,5,20,10),fill=3,width=2)
 d.line((6,23,27,23),fill=2)
 return a
def lathe(kind):
 a,d=plinth()
 d.rectangle((4,19,27,22),fill=2,outline=3)
 d.rectangle((4,7,11,18),fill=2,outline=3)
 d.rectangle((6,9,9,13),fill=0,outline=3)
 d.ellipse((10,10,15,16),fill=2,outline=3)
 d.line((14,13,25,13),fill=0,width=2)
 d.line((14,14,25,14),fill=3)
 d.rectangle((24,9,27,18),fill=2,outline=3)
 d.rectangle((15,17,21,19),fill=2,outline=3)
 d.line((18,16,18,12),fill=3)
 d.ellipse((23,19,28,23),fill=1,outline=3);d.point((25,21),fill=0)
 if kind==1:
  d.line((15,9,22,9),fill=0);d.point((18,10),fill=3)
 return a
def runner():
 a,d=plinth();wheel(d,15,13,10);d.rectangle((13,2,17,6),fill=2,outline=3)
 d.line((15,14,24,22),fill=3,width=2)
 return a
def press():
 a,d=plinth()
 d.rectangle((5,4,8,21),fill=2,outline=3);d.rectangle((23,4,26,21),fill=2,outline=3)
 d.rectangle((5,4,26,8),fill=2,outline=3);d.line((7,5,24,5),fill=0)
 d.rectangle((12,8,19,13),fill=0,outline=3);d.line((15,8,15,16),fill=3,width=2)
 d.rectangle((10,16,21,18),fill=2,outline=3);d.rectangle((8,20,23,22),fill=2,outline=3)
 return a
def rolls():
 a,d=plinth()
 for y in [6,13,20]:
  d.rectangle((5,y-2,24,y+2),fill=2,outline=3)
  d.line((6,y-1,22,y-1),fill=0)
  d.ellipse((22,y-3,28,y+3),fill=1,outline=3);d.point((25,y),fill=3)
 return a
def mill():
 a,d=case()
 d.polygon([(4,12),(12,5),(21,12),(21,21),(4,21)],fill=1,outline=3)
 d.line((5,12,12,6,20,12),fill=2,width=2)
 for x in (7,10,13,16):d.line((x,13,x,20),fill=2)
 wheel(d,23,16,6)
 return a
def forge():
 a,d=plinth()
 d.rectangle((4,5,12,19),fill=2,outline=3)
 d.rectangle((6,8,10,12),fill=0,outline=3)
 d.polygon([(13,15),(26,15),(23,18),(19,18),(19,22),(15,22),(15,18)],fill=2,outline=3)
 d.line((17,15,25,15),fill=0);d.line((20,8,25,11),fill=3,width=2)
 return a
# The original room already owns these exact 2×2 equipment blocks.
groups=[(10,6,"gear",gear(),1),(14,6,"train",rail(),1),(18,6,"boat",boat(),1),
        (28,6,"latheA",lathe(0),4),(30,6,"rollsA",rolls(),7),
        (10,10,"latheB",lathe(1),4),(12,10,"runner",runner(),7),(26,10,"press",press(),4),
        (4,16,"mill",mill(),1),(6,16,"forge",forge(),1)]
art={};receipt=[]
for sx,sy,n,a,ink in groups:
 for q in range(4):
  x=sx+q%2;y=sy+q//2;token=plan["drawing"][y].split()[x];palette,old=token.split(":") if ":" in token else (plan["palette"],token)
  owner=plan["blocks"][y//2][x//2];assert owner==2
  name=f"foundry_craft_{n}_{q}";crop=a.crop((q%2*16,q//2*16,q%2*16+16,q//2*16+16))
  # Different material ink groups only on inner model quadrants.
  overrides={
      "gear":{(1,1):7,(2,1):7,(1,2):4,(2,2):7},
      "train":{(1,1):4,(2,1):3,(1,2):4,(2,2):4},
      "boat":{(1,1):4,(2,1):4,(1,2):4,(2,2):4},
      "mill":{(2,1):7,(2,2):7},
      "forge":{(1,1):4,(2,1):7,(1,2):3,(2,2):7},
  }.get(n,{})
  inks="".join(str(overrides.get((q%2*2+gx,q//2*2+gy),ink)) for gy in range(2) for gx in range(2))
  art[name]={"inks":inks,"rows":["".join(str(crop.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
  receipt.append({"at":[x,y],"source":old,"palette":palette,"block":owner,"finish":name})
Path(__file__).with_name("art.json").write_text(json.dumps({"tiles":art,"palettes":{},"rooms":{}},indent=2)+"\n")
Path(__file__).with_name("receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
def render(t,p):
 a=Image.new("RGB",(16,16))
 for y,row in enumerate(t["rows"]):
  for x,v in enumerate(row):
   c=p[int(t["inks"][(y//8)*2+x//8])][int(v)*3:int(v)*3+3]
   a.putpixel((x,y),tuple((i<<3)|(i>>2) for i in c))
 return a
if __name__=="__main__":
 import sys
 old=Image.open(sys.argv[1]).convert("RGB");new=old.copy()
 for r in receipt:
  x,y=r["at"];assert old.crop((x*16,y*16,x*16+16,y*16+16)).tobytes()==render(tiles[r["source"]],pals[r["palette"]]).tobytes(),r
  new.paste(render(art[r["finish"]],pals[r["palette"]]),(x*16,y*16))
 proof=Image.new("RGB",(1176,416),"#101c2e");d=ImageDraw.Draw(proof);d.text((8,5),"Historical native",fill="white");d.text((592,5),"Exact source projection",fill="white")
 proof.paste(old,(8,24));proof.paste(new,(592,24));proof.save(ROOT/"target-foundry-museum-comparison.png")
 q=Image.new("RGB",(640,672),"#101c2e");draw=ImageDraw.Draw(q)
 for i,(x,y,n,a,ink) in enumerate(groups):
  xx=(i%5)*128;yy=(i//5)*336
  draw.text((xx+5,yy+3),n,fill="white")
  q.paste(old.crop((x*16,y*16,x*16+32,y*16+32)).resize((128,128),Image.Resampling.NEAREST),(xx,yy+20))
  q.paste(new.crop((x*16,y*16,x*16+32,y*16+32)).resize((128,128),Image.Resampling.NEAREST),(xx,yy+164))
 q.save(ROOT/"target-foundry-museum-artifact-detail.png");print("40 exact old native 16px matches")
