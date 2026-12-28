"""Grand Marais field station's existing weather and shoreline equipment."""
import json,sys
from pathlib import Path
from PIL import Image,ImageDraw
ROOT=Path(__file__).resolve().parents[4];DATA=ROOT/"planning/minnesota/revisions/rooms-v01"
tiles={};pals={}
for f in DATA.glob("*.json"):
 d=json.loads(f.read_text());tiles.update(d.get("tiles",{}));pals.update(d.get("palettes",{}))
plan=next(r for r in json.loads((ROOT/"planning/minnesota/revisions/1227-service-interiors/plans.json").read_text()) if r["id"]=="MnGrandMaraisFieldStation")
def cabinet():
 a=Image.new("L",(32,32),3);d=ImageDraw.Draw(a)
 d.rectangle((1,1,30,27),fill=2);d.line((2,1,29,1),fill=0)
 d.rectangle((2,3,29,19),fill=1,outline=3)
 d.rectangle((2,21,29,27),fill=1,outline=3)
 d.line((4,22,27,22),fill=0);d.line((11,24,20,24),fill=2)
 d.line((3,28,28,28),fill=0)
 return a,d
def radio(kind):
 a,d=cabinet()
 if kind==0:
  # Working compact coastal-band transmitter, speaker grille, tuning dial
  # and coiled microphone lead; no real station logo.
  d.rectangle((4,5,27,17),fill=2,outline=3)
  d.rectangle((5,6,18,11),fill=0,outline=3)
  for x in [7,10,13,16]:d.line((x,8,x,10),fill=2)
  d.ellipse((20,7,26,13),fill=1,outline=3);d.line((23,8,25,10),fill=0)
  for y in [13,15]:d.line((6,y,18,y),fill=3)
  d.line((25,15,23,18,19,19,17,17),fill=3);d.rectangle((15,15,17,18),fill=2,outline=3)
  d.line((5,4,12,2),fill=3)
 else:
  # Weather receiver with three separate observing instruments: pressure
  # dial, moving graph, battery/volume. Still same original radio footprint.
  d.rectangle((4,5,27,17),fill=2,outline=3)
  d.ellipse((5,7,14,16),fill=0,outline=3);d.line((10,11,13,8),fill=3)
  d.rectangle((16,6,25,11),fill=0,outline=3);d.line([(17,9),(19,7),(21,10),(24,8)],fill=2)
  d.ellipse((17,13,21,16),fill=1,outline=3);d.ellipse((23,13,26,16),fill=1,outline=3)
  d.line((6,4,9,2),fill=3)
 return a
def chart(kind):
 a,d=cabinet()
 # Coastline chart on an actual timber working surface, nearshore bays,
 # depth marks and point of harbor; separate written field record.
 d.rectangle((4,4,27,18),fill=0,outline=3)
 if kind==0:
  d.polygon([(5,5),(12,5),(14,8),(17,8),(18,11),(22,13),(27,12),(27,17),(5,17)],fill=1,outline=2)
  d.line([(7,8),(11,9),(13,12),(18,13),(21,16)],fill=3)
  d.line((18,7,25,7),fill=2);d.line((20,9,26,9),fill=2)
  d.point((17,10),fill=0);d.line((23,5,23,10),fill=3)
 else:
  d.polygon([(5,5),(15,5),(16,9),(20,10),(19,14),(27,15),(27,17),(5,17)],fill=2,outline=3)
  d.line([(6,7),(12,7),(14,11),(17,12),(16,15)],fill=0)
  for x,y in [(22,8),(25,11),(24,16)]:d.point((x,y),fill=3)
  d.line((6,16,13,16),fill=0)
 return a
def gear():
 a,d=cabinet()
 # Wall-mounted pack and oilskin with straps and rolled dry kit.
 d.rectangle((5,4,15,17),fill=2,outline=3)
 d.ellipse((7,3,13,7),fill=1,outline=3)
 d.rectangle((7,8,13,14),fill=1,outline=3);d.line((8,9,12,9),fill=0)
 d.polygon([(18,5),(23,4),(28,8),(26,13),(24,11),(24,18),(18,18)],fill=1,outline=3)
 d.line((22,5,22,17),fill=2);d.line((20,7,24,7),fill=0)
 d.line((6,18,14,18),fill=0)
 return a
groups=[
 (0,0,"radioMain",radio(0),["outpostRadioA","outpostRadioB","outpostRadioC","outpostRadioD"],"fieldLodge",2),
 (10,0,"surveyChart",chart(0),["rangerTableA","rangerTableB","rangerTableC","rangerTableD"],"fieldLodge",2),
 (12,0,"weatherRadio",radio(1),["outpostRadioA","outpostRadioB","outpostRadioC","outpostRadioD"],"fieldHarbor",2),
 (14,0,"gear",gear(),["rangerBag","rangerCoat","rangerShelvesBaseL","rangerShelvesBaseR"],"rangerStation",2),
 (12,4,"shoreDesk",chart(1),["rangerChartL","rangerChartR","rangerDeskFront","rangerDeskFront"],"rangerStation",3)]
art={};receipt=[]
for sx,sy,n,a,names,pal,ink in groups:
 for q,old in enumerate(names):
  x=sx+q%2;y=sy+q//2;block=plan["blocks"][y//2*9+x//2]
  name=f"marais_field_craft_{n}_{q}";c=a.crop((q%2*16,q//2*16,q%2*16+16,q//2*16+16))
  inks=str(ink)*4 if q<2 else str(ink)*2+"00"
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
 proof=Image.new("RGB",(1176,284),"#101c2e");d=ImageDraw.Draw(proof);d.text((8,5),"Historical native Grand Marais field station",fill="white");d.text((592,5),"Exact source projection",fill="white")
 proof.paste(old.resize((576,256),Image.Resampling.NEAREST),(8,24));proof.paste(new.resize((576,256),Image.Resampling.NEAREST),(592,24));proof.save(ROOT/"target-marais-fieldstation-comparison.png");print("20 exact old native 16px matches")
