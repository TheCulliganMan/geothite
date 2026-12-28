"""Gray/rose Minnesota granite and authentic existing cutting benches."""
from pathlib import Path
from PIL import Image, ImageDraw
import json,sys
ROOT=Path(__file__).resolve().parents[4];DATA=ROOT/"planning/minnesota/revisions/rooms-v01"
tiles={};pals={}
for f in DATA.glob("*.json"):
 d=json.loads(f.read_text());tiles.update(d.get("tiles",{}));pals.update(d.get("palettes",{}))
p=next(r for r in json.loads((ROOT/"planning/minnesota/revisions/1227-service-interiors/plans.json").read_text()) if r["id"]=="MnStCloudStoneWorks")
def base():
 a=Image.new("L",(32,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,30,24),fill=1);d.line((2,1,29,1),fill=0)
 d.rectangle((1,25,30,29),fill=2,outline=3);d.line((3,26,28,26),fill=0)
 d.point((4,28),fill=0);d.point((27,28),fill=0)
 return a,d
def slabs(display):
 a,d=base()
 for x in (2,17):
  if display:
   # Finished dressed samples with a narrow polished bevel and grain.
   d.polygon([(x+1,5),(x+10,3),(x+12,6),(x+12,19),(x+10,22),(x+1,22)],fill=1,outline=3)
   d.line((x+2,6,x+10,4),fill=0);d.line((x+2,6,x+2,20),fill=0)
   d.line((x+12,7,x+12,18),fill=2)
  else:
   # Unpolished quarry faces retain uneven grain, chipped corners.
   d.polygon([(x,7),(x+4,4),(x+10,5),(x+13,9),(x+11,20),(x+7,23),(x+1,21)],fill=1,outline=3)
   d.line((x+2,8,x+5,5,x+10,6),fill=0);d.line((x+9,8,x+11,11,x+9,18),fill=2)
  for yy in range(8,20):
   for xx in range(x+4,x+10):
    if (xx*13+yy*7+xx*yy)%11 in (1,2):d.point((xx,yy),fill=(2 if yy%3 else 0))
  d.line((x+3,23,x+10,23),fill=2)
 return a
def vise(advanced):
 a,d=base()
 d.rectangle((3,18,28,23),fill=2,outline=3)
 d.rectangle((4,6,11,18),fill=2,outline=3);d.line((5,7,10,7),fill=0)
 d.rectangle((11,11,21,17),fill=0,outline=3)
 d.line((12,12,20,12),fill=2)
 d.rectangle((22,6,28,18),fill=2,outline=3);d.line((23,7,27,7),fill=0)
 d.line((14,19,26,19),fill=0);d.line((26,15,26,23),fill=3,width=2)
 d.ellipse((22,18,30,24),outline=3);d.point((26,21),fill=0)
 if advanced:
  d.rectangle((6,3,9,6),fill=2,outline=3);d.line((8,3,23,3),fill=3);d.line((23,3,23,6),fill=3)
  d.line((12,15,20,15),fill=2)
 return a
def cutter():
 a,d=base()
 d.rectangle((4,19,27,23),fill=2,outline=3)
 d.rectangle((4,3,9,18),fill=2,outline=3);d.line((5,4,8,4),fill=0)
 d.rectangle((8,3,23,7),fill=2,outline=3)
 d.line((19,7,19,11),fill=3,width=2)
 d.ellipse((13,9,25,22),fill=1,outline=3,width=1)
 d.ellipse((15,11,23,20),fill=0,outline=2)
 d.ellipse((17,13,21,17),fill=2,outline=3)
 for x,y in [(13,15),(17,9),(24,13),(24,18),(19,22),(14,19)]:d.point((x,y),fill=0)
 d.polygon([(6,20),(11,16),(16,18),(15,22),(6,22)],fill=1,outline=3)
 return a
def sample_bench():
 a,d=base()
 d.rectangle((2,3,15,18),fill=2,outline=3)
 for (x,y) in [(4,5),(10,5),(5,11),(10,12)]:
  d.polygon([(x,y+3),(x+1,y),(x+4,y+1),(x+4,y+4),(x+1,y+5)],fill=0,outline=3)
  d.point((x+2,y+2),fill=2)
 # actual engraved stone and short handled hammer, lying on the bench
 d.rectangle((18,11,28,19),fill=0,outline=3);d.line((20,13,26,13),fill=2);d.line((20,15,26,15),fill=2)
 d.line((20,9,26,4),fill=3,width=2);d.rectangle((24,3,29,6),fill=2,outline=3)
 return a
groups=[
 (0,2,"cutting",cutter(),["mplsLatheLeft","mplsLatheRight","walnutDrawers","sideboard"],"cloudGranite"),
 (2,2,"viseRaw",vise(False),["cloudViseNW","cloudViseNE","cloudViseSW","cloudViseSE"],"cloudGranite"),
 (2,6,"rough",slabs(False),["cloudGraySlab","cloudRoseSlab","cloudGrayCut","cloudRoseCut"],"cloudGranite"),
 (12,0,"polished",slabs(True),["cloudGraySlab","cloudRoseSlab","cloudGrayCut","cloudRoseCut"],"cloudGranite"),
 (14,0,"viseFine",vise(True),["cloudViseNW","cloudViseNE","cloudViseSW","cloudViseSE"],"cloudGranite"),
 (14,4,"samples",sample_bench(),["displayrock","rightBenchmallet","benchL","benchR"],"studio")]
art={};receipt=[]
for sx,sy,n,a,names,pal in groups:
 for q,old in enumerate(names):
  x=sx+q%2;y=sy+q//2;block=p["blocks"][y//2*10+x//2];assert block==2
  name=f"stoneworks_{n}_{q}";c=a.crop((q%2*16,q//2*16,q%2*16+16,q//2*16+16))
  if n in ("rough","polished"):ink=6 if q%2==0 else 7
  elif n=="samples":ink=1
  else:ink=4
  inks=str(ink)*2+"00" if pal=="cloudGranite" and q>=2 else str(ink)*4
  art[name]={"inks":inks,"rows":["".join(str(c.getpixel((xx,yy))) for xx in range(16)) for yy in range(16)]}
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
 proof=Image.new("RGB",(1304,348),"#101c2e");d=ImageDraw.Draw(proof);d.text((8,5),"Historical native Stone Works",fill="white");d.text((656,5),"Exact source projection",fill="white")
 proof.paste(old.resize((640,320),Image.Resampling.NEAREST),(8,24));proof.paste(new.resize((640,320),Image.Resampling.NEAREST),(656,24));proof.save(ROOT/"target-stoneworks-comparison.png");print("24 exact old native 16px matches")
