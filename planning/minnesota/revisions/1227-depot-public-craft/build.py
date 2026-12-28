"""Authentic Union Depot concourse oak benches and heritage bronze mosaic."""
import json,sys
from pathlib import Path
from PIL import Image,ImageDraw
ROOT=Path(__file__).resolve().parents[4];DATA=ROOT/"planning/minnesota/revisions/rooms-v01"
seat_data=json.loads((DATA/"public-woodwork.json").read_text());depot_data=json.loads((DATA/"saint-paul-depot.json").read_text())
tiles={**seat_data["tiles"],**depot_data["tiles"]};pals={**seat_data["palettes"],**depot_data["palettes"]}
def raw(t):a=Image.new("L",(16,16));a.putdata([int(v) for row in t["rows"] for v in row]);return a
def joined(names):
 a=Image.new("L",(16*len(names),16))
 for x,n in enumerate(names):a.paste(raw(tiles[n]),(x*16,0))
 return a
seatnames=["depotSeatL","depotSeat","depotSeat","depotSeatR"]
marknames=["depotWingL","depotEngineL","depotEngineR","depotWingR"]
seat=Image.new("L",(64,16),0);d=ImageDraw.Draw(seat)
# Single long, joined walnut bench rather than four little repeated chairs.
d.rounded_rectangle((2,0,61,7),radius=2,fill=2,outline=3)
for l,r in [(5,17),(19,31),(33,45),(47,58)]:
 d.rounded_rectangle((l,1,r,6),radius=1,fill=1,outline=2)
 d.line((l+1,2,r-1,2),fill=0)
 d.line((l+1,5,r-1,5),fill=2)
d.rectangle((3,7,60,11),fill=1,outline=3)
d.line((4,8,59,8),fill=0);d.line((4,10,59,10),fill=2)
# Real sculpted armrests and three paired wooden supports with brass caps.
for x in (2,60):
 d.line((x,3,x,12),fill=3,width=2);d.line((x,7,x+1,10),fill=2)
for x in (5,31,58):
 d.rectangle((x,11,x+1,14),fill=3);d.point((x,12),fill=0)
 d.line((x-1,15,x+2,15),fill=3)
mark=joined(marknames);d=ImageDraw.Draw(mark)
# Keep original tile border and flooring. Central art deco steam emblem
# reads as inlaid bronze, not a raised obstacle or alternative path.
d.rectangle((1,1,62,13),fill=1)
for y,l,r in [(3,3,24),(5,7,24),(7,11,24),(9,15,24),(11,19,24)]:
 d.line((l,y,r,y),fill=3);d.point((l+1,y-1),fill=0)
 d.line((63-r,y,63-l,y),fill=3);d.point((62-l,y-1),fill=0)
d.ellipse((24,0,39,15),fill=2,outline=3)
d.ellipse((26,2,37,13),fill=1,outline=0)
d.rectangle((28,4,35,11),fill=3)
d.rectangle((30,3,33,5),fill=3);d.rectangle((29,6,34,7),fill=0)
d.line((29,9,34,9),fill=0);d.point((30,10),fill=1);d.point((33,10),fill=1)
d.polygon([(28,11),(35,11),(37,13),(26,13)],fill=3)
art={}
for name,a,names in [("seat",seat,seatnames),("mark",mark,marknames)]:
 for i,src in enumerate(names):
  c=a.crop((i*16,0,i*16+16,16))
  art[f"depot_craft_{name}_{i}"]={"inks":tiles[src]["inks"],"rows":["".join(str(c.getpixel((x,y))) for x in range(16)) for y in range(16)]}
# A shallow etched Art Deco octagonal frame encloses the original train
# mosaic on the existing dry concourse. Use the native limestone index
# palette and the original tile joints; no new semantic obstacle.
frame=Image.new("L",(128,48))
for yy in range(3):
 for xx in range(8):frame.paste(raw(tiles["capitolTile"]),(xx*16,yy*16))
fd=ImageDraw.Draw(frame)
fd.line([(9,16),(9,11),(15,5),(112,5),(118,11),(118,36),(112,42),(15,42),(9,36),(9,16)],fill=3)
fd.line([(13,14),(18,9),(109,9),(114,14),(114,33),(109,38),(18,38),(13,33),(13,14)],fill=2)
for x in (17,110):
 for y in (13,34):
  fd.polygon([(x,y-2),(x+2,y),(x,y+2),(x-2,y)],fill=3)
for yy in range(3):
 for xx in range(8):
  if yy==1 and 2<=xx<=5:continue
  c=frame.crop((xx*16,yy*16,xx*16+16,yy*16+16))
  art[f"depot_craft_frame_{xx}_{yy}"]={"inks":"0000","rows":["".join(str(c.getpixel((x,y))) for x in range(16)) for y in range(16)]}
Path(__file__).with_name("art.json").write_text(json.dumps({"tiles":art,"palettes":{},"rooms":{}},indent=2)+"\n")
def render(t,p):
 a=Image.new("RGB",(16,16))
 for y,row in enumerate(t["rows"]):
  for x,v in enumerate(row):
   c=p[int(t["inks"][(y//8)*2+x//8])][int(v)*3:int(v)*3+3];a.putpixel((x,y),tuple((i<<3)|(i>>2) for i in c))
 return a
if __name__=="__main__":
 old=Image.open(sys.argv[1]).convert("RGB");new=old.copy();groups=[(14,14,"seat",seatnames,"capitolStone"),(10,18,"seat",seatnames,"capitolStone"),(18,18,"seat",seatnames,"capitolStone"),(14,16,"mark",marknames,"unionDepot")]
 for sx,y,n,names,pal in groups:
  for i,t in enumerate(names):
   x=sx+i;assert old.crop((x*16,y*16,x*16+16,y*16+16)).tobytes()==render(tiles[t],pals[pal]).tobytes(),(x,y,t)
   new.paste(render(art[f"depot_craft_{n}_{i}"],pals[pal]),(x*16,y*16))
 for yy in range(3):
  for xx in range(8):
   key=f"depot_craft_frame_{xx}_{yy}"
   if key not in art:continue
   x=12+xx;y=15+yy
   assert old.crop((x*16,y*16,x*16+16,y*16+16)).tobytes()==render(tiles["capitolTile"],pals["capitolStone"]).tobytes(),(x,y)
   new.paste(render(art[key],pals["capitolStone"]),(x*16,y*16))
 proof=Image.new("RGB",(2072,796),"#101c2e");d=ImageDraw.Draw(proof);d.text((8,5),"Historical native Union Depot",fill="white");d.text((1040,5),"Exact source projection",fill="white")
 proof.paste(old.resize((1024,768),Image.Resampling.NEAREST),(8,24));proof.paste(new.resize((1024,768),Image.Resampling.NEAREST),(1040,24));proof.save(ROOT/"target-depot-public-comparison.png");print("36 exact old native 16px matches")
